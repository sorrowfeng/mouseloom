use crate::model::{Config, MAX_SCROLL_SPEED, MIN_SCROLL_SPEED, Scrolling};

/// Which wheel axis is being transformed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAxis {
    Vertical,
    Horizontal,
}

/// Smooth the fractional remainder across wheel events.
///
/// A physical wheel event carries an integer delta (usually 120). Multiplying
/// it by 0.75 produces 90, which is fine, but a high-resolution wheel sending
/// 15 must not lose 25% of its movement to integer truncation every time. The
/// accumulator carries those fractions to the next event on the same axis.
#[derive(Clone, Debug, Default)]
pub struct ScrollAccumulator {
    vertical: f32,
    horizontal: f32,
}

impl ScrollAccumulator {
    pub fn apply(&mut self, axis: ScrollAxis, delta: i32, settings: &Scrolling) -> i32 {
        let reverse = match axis {
            ScrollAxis::Vertical => settings.reverse_vertical,
            ScrollAxis::Horizontal => settings.reverse_horizontal,
        };
        let remainder = match axis {
            ScrollAxis::Vertical => &mut self.vertical,
            ScrollAxis::Horizontal => &mut self.horizontal,
        };
        scaled_wheel_delta(delta, reverse, settings.speed, remainder)
    }

    /// Forget carried fractions, e.g. when the runtime configuration changes
    /// dramatically or the engine is suspended.
    pub fn reset(&mut self) {
        self.vertical = 0.0;
        self.horizontal = 0.0;
    }
}

/// Scale and optionally reverse one wheel delta.
///
/// The engine-agnostic arithmetic lives here so the Win32 hook only has to
/// decode the event, call this function and write the result back.
pub fn scaled_wheel_delta(delta: i32, reverse: bool, speed: f32, remainder: &mut f32) -> i32 {
    let signed = if reverse { -delta } else { delta } as f32;
    let speed = if speed.is_finite() {
        speed.clamp(MIN_SCROLL_SPEED, MAX_SCROLL_SPEED)
    } else {
        1.0
    };
    let scaled = signed * speed + *remainder;
    let out = scaled.trunc();
    let next_remainder = scaled - out;
    *remainder = if next_remainder.abs() < 1.0e-5 {
        0.0
    } else {
        next_remainder
    };
    out.clamp(i16::MIN as f32, i16::MAX as f32) as i32
}

/// The last profile in configuration order that matches `foreground_exe`.
pub fn latest_profile_for_app<'a>(
    config: &'a Config,
    foreground_exe: Option<&str>,
) -> Option<&'a crate::AppProfile> {
    config.profile_for(foreground_exe)
}

/// Name of the matching profile, if any, for display in diagnostics.
pub fn latest_profile_name<'a>(
    config: &'a Config,
    foreground_exe: Option<&str>,
) -> Option<&'a str> {
    config
        .profile_for(foreground_exe)
        .map(|profile| profile.name.as_str())
}
