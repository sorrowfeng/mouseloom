#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_os = "windows"))]
compile_error!("Mouseloom currently targets Windows 10 and 11 only.");

extern crate gpui_kit as gpui;

mod app;
mod backend;
mod icons;
mod theme;
mod tray;
mod tray_menu;
mod ui;
mod views;

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::component::TitleBar;
use gpui_kit::{AppContext, KeyBinding, QuitMode, TaskExt, WindowBounds, WindowOptions, px, size};
use mouseloom_core::{Config, load_or_init, save_config};

use crate::app::{
    APP_CONTEXT, AddProfile, CloseTrayMenu, EngineSlot, GoButtons, GoOverview, GoProfiles,
    GoScroll, GoSettings, MouseloomApp, OpenPalette, Quit, ToggleSidebar, ToggleTheme,
};
use crate::backend::EngineHandle;
use crate::tray_menu::TRAY_MENU_CONTEXT;

const APP_NAME: &str = "Mouseloom";
const WINDOW_WIDTH: f32 = 1320.0;
const WINDOW_HEIGHT: f32 = 880.0;
const MIN_WINDOW_WIDTH: f32 = 1140.0;
const MIN_WINDOW_HEIGHT: f32 = 740.0;

#[derive(Clone, Debug, PartialEq, Eq)]
struct LaunchOptions {
    config_path: PathBuf,
    no_hook: bool,
    minimized: bool,
    show_help: bool,
    show_version: bool,
}

fn main() {
    let options = match parse_args(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("Mouseloom: {error}\n\n使用 `mouseloom --help` 查看用法。");
            std::process::exit(2);
        }
    };

    if options.show_help {
        print_help();
        return;
    }
    if options.show_version {
        println!("{APP_NAME} {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if !options.no_hook && !backend::acquire_single_instance() {
        backend::show_already_running();
        return;
    }

    run(options);
}

fn run(options: LaunchOptions) {
    let (config, startup_notice) = load_config_or_recover(&options.config_path);
    let autostart_enabled = backend::is_autostart_enabled();

    let engine = if options.no_hook {
        EngineSlot::Preview
    } else {
        match EngineHandle::start(config.clone()) {
            Ok(engine) => EngineSlot::Running(engine),
            Err(error) => {
                let message = error.to_string();
                eprintln!("Mouseloom 无法启动鼠标引擎：{message}");
                EngineSlot::Failed(message)
            }
        }
    };

    let foreground_exe = backend::foreground_exe();
    let config_path = options.config_path.clone();
    let minimized = options.minimized;

    gpui_kit::application()
        .with_assets(crate::icons::AppAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            gpui_kit::init(cx);
            theme::install(cx);

            cx.bind_keys([
                KeyBinding::new("ctrl-q", Quit, None),
                KeyBinding::new("ctrl-k", OpenPalette, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-b", ToggleSidebar, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-shift-t", ToggleTheme, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-1", GoOverview, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-2", GoScroll, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-3", GoButtons, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-4", GoProfiles, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-5", GoSettings, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-,", GoSettings, Some(APP_CONTEXT)),
                KeyBinding::new("ctrl-n", AddProfile, Some(APP_CONTEXT)),
                KeyBinding::new("escape", CloseTrayMenu, Some(TRAY_MENU_CONTEXT)),
            ]);

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(
                    None,
                    size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)),
                    cx,
                )),
                window_min_size: Some(size(px(MIN_WINDOW_WIDTH), px(MIN_WINDOW_HEIGHT))),
                ..TitleBar::window_options()
            };

            let config = config.clone();
            let foreground_exe = foreground_exe.clone();
            let startup_notice = startup_notice.clone();
            let config_path = config_path.clone();
            gpui_kit::open_window(window_options, cx, move |window, cx| {
                window.set_window_title(APP_NAME);
                if minimized {
                    crate::tray::hide_main_window(window);
                } else {
                    window.activate_window();
                }
                cx.new(|cx| {
                    MouseloomApp::new(
                        window,
                        config_path.clone(),
                        config.clone(),
                        engine,
                        foreground_exe.clone(),
                        autostart_enabled,
                        startup_notice.clone(),
                        cx,
                    )
                })
            })
            .detach_and_log_err(cx);

            if !minimized {
                cx.activate(true);
            }
        });
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<LaunchOptions, String> {
    let mut options = LaunchOptions {
        config_path: default_config_path(),
        no_hook: false,
        minimized: false,
        show_help: false,
        show_version: false,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--config 后需要配置文件路径".to_owned())?;
                if value.trim().is_empty() {
                    return Err("--config 的路径不能为空".to_owned());
                }
                options.config_path = PathBuf::from(value);
            }
            "--no-hook" => options.no_hook = true,
            "--minimized" => options.minimized = true,
            "--help" | "-h" => options.show_help = true,
            "--version" | "-V" => options.show_version = true,
            other => return Err(format!("未知参数：{other}")),
        }
    }
    Ok(options)
}

fn print_help() {
    println!(
        "{APP_NAME} {} — 本地优先的 Windows 鼠标定制工具\n\n用法：\n  mouseloom [选项]\n\n选项：\n  --config <路径>   使用指定的 JSON 配置文件（默认：%APPDATA%\\Mouseloom\\config.json）\n  --no-hook         仅打开界面做预览，不安装鼠标钩子（开发/截图用）\n  --minimized       启动后隐藏到任务栏通知区域（开机自启动使用）\n  -h, --help        显示此帮助\n  -V, --version     显示版本\n\n提示：\n  点击关闭按钮可以选择“最小化到托盘”或“退出 Mouseloom”。\n  最小化到托盘后主窗口隐藏，鼠标规则继续生效，任务栏只保留通知区域图标。\n  点击该图标恢复主窗口；右键可暂停规则、切换滚轮反转/速度、打开设置或退出。\n  只有“退出 Mouseloom”或 Ctrl+Q 才会卸载鼠标钩子和输入线程。",
        env!("CARGO_PKG_VERSION")
    );
}

fn default_config_path() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join(APP_NAME).join("config.json");
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("mouseloom.json")
}

/// Load the config; if the file was damaged, preserve a timestamped backup
/// before replacing it with defaults.
fn load_config_or_recover(path: &Path) -> (Config, Option<String>) {
    match load_or_init(path) {
        Ok(config) => (config, None),
        Err(error) => {
            let default = Config::default();
            if !path.exists() {
                return (
                    default,
                    Some(format!(
                        "无法初始化配置：{error}。本次修改可能无法保存，请检查文件夹权限。"
                    )),
                );
            }
            let backup = match backup_config(path) {
                Ok(backup) => backup,
                Err(backup_error) => {
                    return (
                        default,
                        Some(format!(
                            "配置文件无法读取（{error}），且备份失败（{backup_error}）。原文件尚未被覆盖。"
                        )),
                    );
                }
            };
            match save_config(path, &default) {
                Ok(()) => (
                    default,
                    Some(format!(
                        "原配置无法读取，已备份到 {} 并恢复默认设置。原因：{error}",
                        backup.display()
                    )),
                ),
                Err(save_error) => (
                    default,
                    Some(format!(
                        "原配置无法读取（{error}），备份保存在 {}，但写入默认配置失败：{save_error}",
                        backup.display()
                    )),
                ),
            }
        }
    }
}

fn backup_config(path: &Path) -> std::io::Result<PathBuf> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config".to_owned());
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    let mut backup = parent.join(format!("{stem}.backup-{timestamp}.json"));
    let mut suffix = 1u32;
    while backup.exists() {
        backup = parent.join(format!("{stem}.backup-{timestamp}-{suffix}.json"));
        suffix += 1;
    }
    std::fs::copy(path, &backup)?;
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe_and_do_not_install_the_hook() {
        let options = parse_args(std::iter::empty::<String>()).unwrap();
        assert!(!options.no_hook);
        assert!(!options.minimized);
        assert_eq!(options.config_path.file_name().unwrap(), "config.json");
        let parent = options.config_path.parent().unwrap();
        assert_eq!(parent.file_name().unwrap(), "Mouseloom");
    }

    #[test]
    fn flags_and_custom_config_path_are_parsed() {
        let options = parse_args([
            "--no-hook".to_owned(),
            "--config".to_owned(),
            r"D:\tmp\demo.json".to_owned(),
            "--minimized".to_owned(),
        ])
        .unwrap();
        assert!(options.no_hook);
        assert!(options.minimized);
        assert_eq!(options.config_path, PathBuf::from(r"D:\tmp\demo.json"));
    }

    #[test]
    fn missing_or_unknown_arguments_return_actionable_errors() {
        let missing = parse_args(["--config".to_owned()]).unwrap_err();
        assert!(missing.contains("--config"));
        let unknown = parse_args(["--mouse-magic".to_owned()]).unwrap_err();
        assert!(unknown.contains("--mouse-magic"));
        assert!(parse_args(["--help".to_owned()]).unwrap().show_help);
        assert!(parse_args(["--version".to_owned()]).unwrap().show_version);
    }

    #[test]
    fn recovery_backs_up_damaged_json_and_replaces_it_with_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(&path, "{ this is not json").unwrap();

        let (config, notice) = load_config_or_recover(&path);
        assert_eq!(config, Config::default());
        let notice = notice.expect("recovery notice");
        assert!(notice.contains("已备份"));

        let backups: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with("config.backup-"))
            .collect();
        assert_eq!(backups.len(), 1);
        let backup = dir.path().join(&backups[0]);
        assert_eq!(
            std::fs::read_to_string(backup).unwrap(),
            "{ this is not json"
        );

        let (clean, no_notice) = load_config_or_recover(&path);
        assert_eq!(clean, Config::default());
        assert!(no_notice.is_none());
    }

    #[test]
    fn a_valid_config_is_loaded_without_a_notice() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut expected = Config::default();
        expected.settings.scrolling.speed = 1.5;
        save_config(&path, &expected).unwrap();

        let (config, notice) = load_config_or_recover(&path);
        assert_eq!(config, expected);
        assert!(notice.is_none());
    }
}
