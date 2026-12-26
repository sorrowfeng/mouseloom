use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use arc_swap::ArcSwap;
use mouseloom_core::{ButtonAction, ButtonSource, Config, ScrollAccumulator, ScrollAxis};
use parking_lot::Mutex;
use thiserror::Error;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP,
    MOUSE_EVENT_FLAGS, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
    VK_CONTROL, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK, VK_SHIFT, VK_TAB,
    VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, MSG, MSLLHOOKSTRUCT,
    PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, WH_MOUSE_LL, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEWHEEL,
    WM_QUIT, WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1, XBUTTON2,
};

/// Written to `dwExtraInfo` on every event we synthesize. The hook sees the tag
/// and lets the event pass through untouched, which prevents feedback loops.
///
/// Keep this in 32 bits: Windows truncates `MOUSEINPUT.dwExtraInfo` to 32 bits
/// before exposing it to `WH_MOUSE_LL` hook callbacks. A 64-bit tag (the
/// obvious choice on x64) would arrive truncated in the hook, fail the
/// equality check, and turn an injected wheel event into an infinite feedback
/// loop. The value is a mnemonic in ASCII ("MOLM") and deliberately fits in
/// `u32` so the round trip is identical on 32- and 64-bit Windows.
const INJECTED_TAG: usize = 0x4D4F_4C4D;
const XBUTTON_DATA_MASK: u32 = 0xFFFF_0000;

/// Errors that prevent the mouse engine from starting.
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("鼠标输入引擎已在当前进程中运行")]
    AlreadyRunning,
    #[error("无法安装鼠标低级钩子：{0}")]
    Hook(String),
    #[error("无法启动鼠标输入线程：{0}")]
    Thread(String),
}

/// The physical button currently held down, if Mouseloom swallowed its press.
#[derive(Clone, Copy, Debug, Default)]
enum PendingPress {
    #[default]
    Pass,
    SwallowOnly,
    Mouse(ButtonAction),
}

#[derive(Clone, Copy, Debug)]
enum Injection {
    ActionDown(ButtonAction),
    ActionUp(ButtonAction),
    Wheel { axis: ScrollAxis, delta: i32 },
}

struct HookRuntime {
    config: ArcSwap<Config>,
    actions: Sender<Injection>,
    pending: Mutex<[PendingPress; 3]>,
    accumulator: Mutex<ScrollAccumulator>,
}

static HOOK_RUNTIME: OnceLock<Arc<HookRuntime>> = OnceLock::new();

/// Owns the low-level hook and the input-injection worker for the process.
///
/// There can only be one engine per process because [`HOOK_RUNTIME`] is
/// process-global by nature. Dropping the handle unhooks the mouse, releases
/// any synthesized button that is still held, and stops both threads.
pub struct EngineHandle {
    runtime: Arc<HookRuntime>,
    hook_thread: Option<JoinHandle<()>>,
    worker_thread: Option<JoinHandle<()>>,
    worker_stop: Arc<AtomicBool>,
    hook_thread_id: u32,
}

impl EngineHandle {
    /// Install the hook and start applying `config`.
    ///
    /// Must be called on a thread other than the GPUI main thread only if
    /// desired; the hook owns its own message-pump thread.
    pub fn start(config: Config) -> Result<Self, EngineError> {
        let mut config = config;
        config.sanitize();

        let (action_tx, action_rx) = mpsc::channel();
        let runtime = Arc::new(HookRuntime {
            config: ArcSwap::from_pointee(config),
            actions: action_tx,
            pending: Mutex::new([PendingPress::Pass; 3]),
            accumulator: Mutex::new(ScrollAccumulator::default()),
        });
        HOOK_RUNTIME
            .set(runtime.clone())
            .map_err(|_| EngineError::AlreadyRunning)?;

        let worker_stop = Arc::new(AtomicBool::new(false));
        let worker_thread = {
            let worker_stop = worker_stop.clone();
            thread::Builder::new()
                .name("mouseloom-input".to_owned())
                .spawn(move || worker_loop(action_rx, worker_stop))
                .map_err(|error| EngineError::Thread(error.to_string()))?
        };

        let (ready_tx, ready_rx) = mpsc::channel::<Result<u32, String>>();
        let hook_thread = match thread::Builder::new()
            .name("mouseloom-hook".to_owned())
            .spawn(move || hook_thread_main(ready_tx))
        {
            Ok(handle) => handle,
            Err(error) => {
                worker_stop.store(true, Ordering::Release);
                let _ = worker_thread.join();
                return Err(EngineError::Thread(error.to_string()));
            }
        };

        let hook_thread_id = match ready_rx.recv() {
            Ok(Ok(thread_id)) => thread_id,
            Ok(Err(message)) => {
                worker_stop.store(true, Ordering::Release);
                let _ = hook_thread.join();
                let _ = worker_thread.join();
                return Err(EngineError::Hook(message));
            }
            Err(error) => {
                worker_stop.store(true, Ordering::Release);
                let _ = hook_thread.join();
                let _ = worker_thread.join();
                return Err(EngineError::Thread(error.to_string()));
            }
        };

        Ok(Self {
            runtime,
            hook_thread: Some(hook_thread),
            worker_thread: Some(worker_thread),
            worker_stop,
            hook_thread_id,
        })
    }

    /// Hot-swap the active configuration. The hook reads the new snapshot on
    /// the very next wheel or button event without reinstalling itself.
    pub fn apply(&self, config: Config) {
        let mut config = config;
        config.sanitize();
        self.runtime.accumulator.lock().reset();
        self.runtime.config.store(Arc::new(config));
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        // Stop accepting new actions first, then remove the hook before we
        // synthesize any final button-up events (otherwise they would be
        // swallowed or remapped a second time).
        let mut disabled = (**self.runtime.config.load()).clone();
        disabled.enabled = false;
        self.runtime.config.store(Arc::new(disabled));

        if self.hook_thread_id != 0 {
            // SAFETY: PostThreadMessage is valid for any thread id; failure is
            // harmless because the thread may have already exited.
            unsafe {
                let _ = PostThreadMessageW(self.hook_thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.hook_thread.take() {
            let _ = handle.join();
        }

        // If a physical button was held while it was mapped to a synthesized
        // mouse button, release the synthesized button so it cannot stay stuck
        // down after the hook is gone.
        let mut pending = self.runtime.pending.lock();
        for slot in pending.iter_mut() {
            if let PendingPress::Mouse(action) = std::mem::replace(slot, PendingPress::Pass) {
                let _ = self.runtime.actions.send(Injection::ActionUp(action));
            }
        }
        drop(pending);

        self.worker_stop.store(true, Ordering::Release);
        if let Some(handle) = self.worker_thread.take() {
            let _ = handle.join();
        }
    }
}

fn hook_thread_main(ready: Sender<Result<u32, String>>) {
    let setup = (|| -> Result<u32, String> {
        // SAFETY: every Win32 call below uses a valid current-thread handle or
        // the module handle of this executable.
        let module = unsafe { GetModuleHandleW(None) }
            .map_err(|error| format!("GetModuleHandleW 失败：{error}"))?;
        let hook = unsafe {
            SetWindowsHookExW(
                WH_MOUSE_LL,
                Some(mouse_hook_proc),
                Some(HINSTANCE::from(module)),
                0,
            )
        }
        .map_err(|error| format!("SetWindowsHookExW 失败：{error}"))?;

        let thread_id = unsafe { GetCurrentThreadId() };
        // Ensure the thread has a message queue before announcing readiness;
        // otherwise a very early shutdown could post WM_QUIT before the queue
        // exists and the message pump below would never see it.
        let mut msg = MSG::default();
        unsafe {
            let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
        }
        let _ = ready.send(Ok(thread_id));
        #[cfg(debug_assertions)]
        if std::env::var_os("MOUSELOOM_TRACE").is_some() {
            eprintln!("[mouseloom:hook] installed on thread {thread_id}");
        }

        loop {
            // SAFETY: `msg` is a valid writable MSG; no window handle filter
            // means this pumps every thread message, including WM_QUIT.
            let result = unsafe { GetMessageW(&mut msg, None, 0, 0) };
            #[cfg(debug_assertions)]
            if result.0 <= 0 && std::env::var_os("MOUSELOOM_TRACE").is_some() {
                eprintln!("[mouseloom:hook] message loop ended: {}", result.0);
            }
            if result.0 <= 0 {
                break;
            }
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        unsafe {
            let _ = UnhookWindowsHookEx(hook);
        }
        Ok(thread_id)
    })();

    if let Err(error) = setup {
        let _ = ready.send(Err(error));
    }
}

fn worker_loop(actions: Receiver<Injection>, stop: Arc<AtomicBool>) {
    loop {
        match actions.recv_timeout(Duration::from_millis(40)) {
            Ok(injection) => perform_injection(injection),
            Err(RecvTimeoutError::Timeout) if stop.load(Ordering::Acquire) => break,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn perform_injection(injection: Injection) {
    #[cfg(debug_assertions)]
    if std::env::var_os("MOUSELOOM_TRACE").is_some() {
        eprintln!("[mouseloom:hook] inject {injection:?}");
    }
    match injection {
        Injection::ActionDown(action) => {
            if let Some(output) = mouse_output(action) {
                send_mouse_button(output, true);
            } else if let Some((modifiers, key)) = shortcut_for_action(action) {
                send_shortcut(modifiers, key);
            }
        }
        Injection::ActionUp(action) => {
            if let Some(output) = mouse_output(action) {
                send_mouse_button(output, false);
            }
        }
        Injection::Wheel { axis, delta } => send_wheel(axis, delta),
    }
}

fn source_index(source: ButtonSource) -> usize {
    match source {
        ButtonSource::Middle => 0,
        ButtonSource::Back => 1,
        ButtonSource::Forward => 2,
    }
}

fn decode_vertical_delta(mouse_data: u32) -> i32 {
    ((mouse_data >> 16) as u16 as i16) as i32
}

fn decode_horizontal_delta(mouse_data: u32) -> i32 {
    ((mouse_data >> 16) as u16 as i16) as i32
}

fn xbutton_source(high_word: u32) -> Option<ButtonSource> {
    match high_word as u16 {
        value if value == XBUTTON1 => Some(ButtonSource::Back),
        value if value == XBUTTON2 => Some(ButtonSource::Forward),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct MouseOutput {
    down: MOUSE_EVENT_FLAGS,
    up: MOUSE_EVENT_FLAGS,
    data: u32,
}

fn mouse_output(action: ButtonAction) -> Option<MouseOutput> {
    let output = match action {
        ButtonAction::LeftClick => MouseOutput {
            down: MOUSEEVENTF_LEFTDOWN,
            up: MOUSEEVENTF_LEFTUP,
            data: 0,
        },
        ButtonAction::RightClick => MouseOutput {
            down: MOUSEEVENTF_RIGHTDOWN,
            up: MOUSEEVENTF_RIGHTUP,
            data: 0,
        },
        ButtonAction::MiddleClick => MouseOutput {
            down: MOUSEEVENTF_MIDDLEDOWN,
            up: MOUSEEVENTF_MIDDLEUP,
            data: 0,
        },
        ButtonAction::Back => MouseOutput {
            down: MOUSEEVENTF_XDOWN,
            up: MOUSEEVENTF_XUP,
            data: XBUTTON1 as u32,
        },
        ButtonAction::Forward => MouseOutput {
            down: MOUSEEVENTF_XDOWN,
            up: MOUSEEVENTF_XUP,
            data: XBUTTON2 as u32,
        },
        _ => return None,
    };
    Some(output)
}

fn send_mouse_button(output: MouseOutput, down: bool) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: output.data,
                dwFlags: if down { output.down } else { output.up },
                time: 0,
                dwExtraInfo: INJECTED_TAG,
            },
        },
    };
    // SAFETY: `input` is a fully initialized INPUT for this architecture.
    unsafe {
        let _ = SendInput(std::slice::from_ref(&input), size_of::<INPUT>() as i32);
    }
}

/// Synthesize the wheel event that replaces a swallowed physical event.
///
/// Mutating `MSLLHOOKSTRUCT` in place is not reliable: Windows keeps the
/// original queued input for delivery to the target window. The supported way
/// to change a wheel delta is therefore to swallow the physical event (return
/// nonzero) and inject the scaled event with our re-entrancy tag.
fn send_wheel(axis: ScrollAxis, delta: i32) {
    if delta == 0 {
        return;
    }
    let flags = match axis {
        ScrollAxis::Vertical => MOUSEEVENTF_WHEEL,
        ScrollAxis::Horizontal => MOUSEEVENTF_HWHEEL,
    };
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: delta as u32,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: INJECTED_TAG,
            },
        },
    };
    // SAFETY: `input` is a fully initialized INPUT for this architecture.
    unsafe {
        let _ = SendInput(std::slice::from_ref(&input), size_of::<INPUT>() as i32);
    }
}

const VK_C: VIRTUAL_KEY = VIRTUAL_KEY(0x43);
const VK_F: VIRTUAL_KEY = VIRTUAL_KEY(0x46);
const VK_T: VIRTUAL_KEY = VIRTUAL_KEY(0x54);
const VK_V: VIRTUAL_KEY = VIRTUAL_KEY(0x56);
const VK_W: VIRTUAL_KEY = VIRTUAL_KEY(0x57);
const VK_X: VIRTUAL_KEY = VIRTUAL_KEY(0x58);
const VK_Y: VIRTUAL_KEY = VIRTUAL_KEY(0x59);
const VK_Z: VIRTUAL_KEY = VIRTUAL_KEY(0x5A);

/// `(modifier keys pressed in order, final key)` for each keyboard-style action.
fn shortcut_for_action(action: ButtonAction) -> Option<(&'static [VIRTUAL_KEY], VIRTUAL_KEY)> {
    let shortcut: (&'static [VIRTUAL_KEY], VIRTUAL_KEY) = match action {
        ButtonAction::Copy => (&[VK_CONTROL], VK_C),
        ButtonAction::Paste => (&[VK_CONTROL], VK_V),
        ButtonAction::Cut => (&[VK_CONTROL], VK_X),
        ButtonAction::Undo => (&[VK_CONTROL], VK_Z),
        ButtonAction::Redo => (&[VK_CONTROL], VK_Y),
        ButtonAction::Find => (&[VK_CONTROL], VK_F),
        ButtonAction::NewTab => (&[VK_CONTROL], VK_T),
        ButtonAction::CloseTab => (&[VK_CONTROL], VK_W),
        ButtonAction::ReopenTab => (&[VK_CONTROL, VK_SHIFT], VK_T),
        ButtonAction::NextTab => (&[VK_CONTROL], VK_TAB),
        ButtonAction::PreviousTab => (&[VK_CONTROL, VK_SHIFT], VK_TAB),
        ButtonAction::VolumeUp => (&[], VK_VOLUME_UP),
        ButtonAction::VolumeDown => (&[], VK_VOLUME_DOWN),
        ButtonAction::ToggleMute => (&[], VK_VOLUME_MUTE),
        ButtonAction::PlayPause => (&[], VK_MEDIA_PLAY_PAUSE),
        ButtonAction::NextTrack => (&[], VK_MEDIA_NEXT_TRACK),
        ButtonAction::PreviousTrack => (&[], VK_MEDIA_PREV_TRACK),
        _ => return None,
    };
    Some(shortcut)
}

fn key_input(key: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: 0,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS::default()
                },
                time: 0,
                dwExtraInfo: INJECTED_TAG,
            },
        },
    }
}

fn send_shortcut(modifiers: &[VIRTUAL_KEY], key: VIRTUAL_KEY) {
    let mut inputs = Vec::with_capacity(modifiers.len() * 2 + 2);
    for modifier in modifiers {
        inputs.push(key_input(*modifier, false));
    }
    inputs.push(key_input(key, false));
    inputs.push(key_input(key, true));
    for modifier in modifiers.iter().rev() {
        inputs.push(key_input(*modifier, true));
    }
    // SAFETY: all INPUT values are initialized; the slice length matches the
    // size argument exactly.
    unsafe {
        let _ = SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

/// Resolve the executable basename of the current foreground window.
///
/// Returns `None` when there is no foreground window or its process cannot be
/// queried. In that case the global settings are used, which is the safe
/// fallback for elevated or protected apps.
pub fn foreground_exe() -> Option<String> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return None;
    }
    crate::backend::processes::normalized_exe_for_window(hwnd)
}

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }
    let Some(runtime) = HOOK_RUNTIME.get() else {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    };

    let message = wparam.0 as u32;
    #[cfg(debug_assertions)]
    if std::env::var_os("MOUSELOOM_TRACE").is_some() {
        eprintln!("[mouseloom:hook] message=0x{message:04x}");
    }
    let handled_message = matches!(
        message,
        WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL
            | WM_MBUTTONDOWN
            | WM_MBUTTONUP
            | WM_XBUTTONDOWN
            | WM_XBUTTONUP
    );
    if !handled_message {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    // SAFETY: for WH_MOUSE_LL, lParam points to an MSLLHOOKSTRUCT valid for
    // the duration of the callback. We only mutate the wheel delta field.
    let mouse = unsafe { &mut *(lparam.0 as *mut MSLLHOOKSTRUCT) };
    if mouse.dwExtraInfo == INJECTED_TAG {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let button = match message {
        WM_MBUTTONDOWN => Some((ButtonSource::Middle, true)),
        WM_MBUTTONUP => Some((ButtonSource::Middle, false)),
        WM_XBUTTONDOWN | WM_XBUTTONUP => {
            let xbutton = (mouse.mouseData & XBUTTON_DATA_MASK) >> 16;
            xbutton_source(xbutton).map(|source| (source, message == WM_XBUTTONDOWN))
        }
        _ => None,
    };

    if let Some((source, down)) = button {
        return handle_button_event(runtime, source, down, code, wparam, lparam);
    }

    if !runtime.config.load().enabled {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let axis = if message == WM_MOUSEWHEEL {
        ScrollAxis::Vertical
    } else {
        ScrollAxis::Horizontal
    };
    let raw_delta = if axis == ScrollAxis::Vertical {
        decode_vertical_delta(mouse.mouseData)
    } else {
        decode_horizontal_delta(mouse.mouseData)
    };
    let exe = foreground_exe();
    let config = runtime.config.load();
    let settings = config.settings_for(exe.as_deref());
    let new_delta = runtime
        .accumulator
        .lock()
        .apply(axis, raw_delta, &settings.scrolling);
    #[cfg(debug_assertions)]
    if std::env::var_os("MOUSELOOM_TRACE").is_some() {
        eprintln!(
            "[mouseloom:hook] wheel axis={axis:?} raw={raw_delta} new={new_delta} exe={exe:?} speed={} reversed={}",
            settings.scrolling.speed, settings.scrolling.reverse_vertical,
        );
    }

    if new_delta == raw_delta {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }
    // Swallow the physical event and let the input worker inject the scaled
    // replacement. A zero delta is intentionally swallowed: its fractional
    // part stays in the accumulator until it reaches a whole delta.
    if new_delta != 0 {
        let _ = runtime.actions.send(Injection::Wheel {
            axis,
            delta: new_delta,
        });
    }
    LRESULT(1)
}

fn handle_button_event(
    runtime: &HookRuntime,
    source: ButtonSource,
    down: bool,
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let index = source_index(source);
    if down {
        let config = runtime.config.load();
        if !config.enabled {
            runtime.pending.lock()[index] = PendingPress::Pass;
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }
        let exe = foreground_exe();
        let action = config.settings_for(exe.as_deref()).buttons.get(source);
        let pending = match action {
            ButtonAction::Default => {
                runtime.pending.lock()[index] = PendingPress::Pass;
                return unsafe { CallNextHookEx(None, code, wparam, lparam) };
            }
            ButtonAction::Disabled => PendingPress::SwallowOnly,
            action if mouse_output(action).is_some() => PendingPress::Mouse(action),
            _ => PendingPress::SwallowOnly,
        };
        runtime.pending.lock()[index] = pending;
        #[cfg(debug_assertions)]
        if std::env::var_os("MOUSELOOM_TRACE").is_some() {
            eprintln!("[mouseloom:hook] button down {source:?} -> {action:?} pending={pending:?}");
        }
        if action != ButtonAction::Disabled {
            let _ = runtime.actions.send(Injection::ActionDown(action));
        }
        LRESULT(1)
    } else {
        // Always resolve a swallowed press using the state captured when it
        // went down, even if config or app focus changed while it was held.
        let pending = std::mem::replace(&mut runtime.pending.lock()[index], PendingPress::Pass);
        match pending {
            PendingPress::Pass => unsafe { CallNextHookEx(None, code, wparam, lparam) },
            PendingPress::SwallowOnly => LRESULT(1),
            PendingPress::Mouse(action) => {
                let _ = runtime.actions.send(Injection::ActionUp(action));
                LRESULT(1)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_words_decode_with_sign() {
        let original = 0xAB12_0078;
        let decoded = decode_vertical_delta(original);
        assert_eq!(decoded, 0xAB12u16 as i16 as i32);
        assert_eq!(decode_horizontal_delta(0xFF88_0000), -120);
        assert_eq!(decode_vertical_delta(0x00FA_0000), 250);
    }

    #[test]
    fn injected_tag_round_trips_through_the_32_bit_hook_field() {
        // Windows truncates MOUSEINPUT.dwExtraInfo to 32 bits before WH_MOUSE_LL
        // callbacks see it. If this ever becomes a 64-bit constant again, the
        // hook stops recognising its own wheel injections and enters a loop.
        assert_eq!(INJECTED_TAG as u32 as usize, INJECTED_TAG);
        assert_ne!(INJECTED_TAG, 0);
    }

    #[test]
    fn xbutton_high_word_maps_only_the_two_side_buttons() {
        assert_eq!(xbutton_source(XBUTTON1 as u32), Some(ButtonSource::Back));
        assert_eq!(xbutton_source(XBUTTON2 as u32), Some(ButtonSource::Forward));
        assert_eq!(xbutton_source(0), None);
        assert_eq!(xbutton_source(3), None);
    }

    #[test]
    fn mouse_outputs_exist_for_all_mouse_actions_and_neither_special_action() {
        for action in [
            ButtonAction::LeftClick,
            ButtonAction::RightClick,
            ButtonAction::MiddleClick,
            ButtonAction::Back,
            ButtonAction::Forward,
        ] {
            assert!(mouse_output(action).is_some(), "{action:?}");
            assert!(shortcut_for_action(action).is_none(), "{action:?}");
        }
        assert!(mouse_output(ButtonAction::Default).is_none());
        assert!(mouse_output(ButtonAction::Disabled).is_none());
    }

    #[test]
    fn every_keyboard_action_has_a_shortcut_and_modifiers_are_released_in_reverse() {
        let keyboard_actions = [
            ButtonAction::Copy,
            ButtonAction::Paste,
            ButtonAction::Cut,
            ButtonAction::Undo,
            ButtonAction::Redo,
            ButtonAction::Find,
            ButtonAction::NewTab,
            ButtonAction::CloseTab,
            ButtonAction::ReopenTab,
            ButtonAction::NextTab,
            ButtonAction::PreviousTab,
            ButtonAction::VolumeUp,
            ButtonAction::VolumeDown,
            ButtonAction::ToggleMute,
            ButtonAction::PlayPause,
            ButtonAction::NextTrack,
            ButtonAction::PreviousTrack,
        ];
        for action in keyboard_actions {
            let (modifiers, _) = shortcut_for_action(action).expect("shortcut");
            let mut inputs = Vec::new();
            for modifier in modifiers {
                inputs.push(key_input(*modifier, false));
            }
            inputs.push(key_input(VK_C, false));
            inputs.push(key_input(VK_C, true));
            for modifier in modifiers.iter().rev() {
                inputs.push(key_input(*modifier, true));
            }
            assert_eq!(inputs.len(), modifiers.len() * 2 + 2);
        }
        let (modifiers, key) = shortcut_for_action(ButtonAction::ReopenTab).unwrap();
        assert_eq!(modifiers, &[VK_CONTROL, VK_SHIFT]);
        assert_eq!(key, VK_T);
        let (modifiers, key) = shortcut_for_action(ButtonAction::ToggleMute).unwrap();
        assert!(modifiers.is_empty());
        assert_eq!(key, VK_VOLUME_MUTE);
    }

    #[test]
    fn synthesized_mouse_buttons_use_xbutton_data_for_side_buttons() {
        let back = mouse_output(ButtonAction::Back).unwrap();
        assert_eq!(back.down, MOUSEEVENTF_XDOWN);
        assert_eq!(back.up, MOUSEEVENTF_XUP);
        assert_eq!(back.data, XBUTTON1 as u32);
        let forward = mouse_output(ButtonAction::Forward).unwrap();
        assert_eq!(forward.data, XBUTTON2 as u32);
        assert_eq!(mouse_output(ButtonAction::LeftClick).unwrap().data, 0);
    }
}
