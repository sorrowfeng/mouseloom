use mouseloom_core::{
    AppProfile, ButtonAction, ButtonSource, Config, MouseSettings, ScrollAccumulator, ScrollAxis,
    latest_profile_name, scaled_wheel_delta,
};

#[test]
fn default_scroll_math_is_an_identity() {
    let mut remainder = 0.0;
    assert_eq!(scaled_wheel_delta(120, false, 1.0, &mut remainder), 120);
    assert_eq!(remainder, 0.0);
    assert_eq!(scaled_wheel_delta(-120, false, 1.0, &mut remainder), -120);
    assert_eq!(scaled_wheel_delta(0, false, 1.0, &mut remainder), 0);
}

#[test]
fn speed_multiplier_scales_deltas_in_both_directions() {
    let mut remainder = 0.0;
    assert_eq!(scaled_wheel_delta(120, false, 1.5, &mut remainder), 180);
    assert_eq!(scaled_wheel_delta(-120, false, 1.5, &mut remainder), -180);
    assert_eq!(remainder, 0.0);
}

#[test]
fn reverse_flips_the_axis_without_touching_other_axes() {
    let mut accumulator = ScrollAccumulator::default();
    let settings = mouseloom_core::Scrolling {
        reverse_vertical: true,
        reverse_horizontal: false,
        speed: 1.0,
    };
    assert_eq!(
        accumulator.apply(ScrollAxis::Vertical, 120, &settings),
        -120
    );
    assert_eq!(
        accumulator.apply(ScrollAxis::Horizontal, 120, &settings),
        120
    );
    assert_eq!(
        accumulator.apply(ScrollAxis::Vertical, -120, &settings),
        120
    );
}

#[test]
fn fractional_speed_carries_the_remainder() {
    let mut remainder = 0.0;
    let results: Vec<_> = (0..4)
        .map(|_| scaled_wheel_delta(15, false, 0.75, &mut remainder))
        .collect();
    assert_eq!(results, vec![11, 11, 11, 12]);
    assert_eq!(results.iter().sum::<i32>(), 45);
    assert_eq!(remainder, 0.0);
}

#[test]
fn axes_keep_independent_remainders() {
    let mut accumulator = ScrollAccumulator::default();
    let settings = mouseloom_core::Scrolling {
        reverse_vertical: false,
        reverse_horizontal: true,
        speed: 0.5,
    };
    assert_eq!(accumulator.apply(ScrollAxis::Vertical, 15, &settings), 7);
    assert_eq!(accumulator.apply(ScrollAxis::Horizontal, 15, &settings), -7);
    assert_eq!(accumulator.apply(ScrollAxis::Vertical, 15, &settings), 8);
    assert_eq!(accumulator.apply(ScrollAxis::Horizontal, 15, &settings), -8);
}

#[test]
fn speed_is_clamped_and_non_finite_values_fall_back_to_one() {
    let mut remainder = 0.0;
    assert_eq!(scaled_wheel_delta(120, false, 99.0, &mut remainder), 360);
    assert_eq!(scaled_wheel_delta(120, false, 0.0, &mut remainder), 30);
    assert_eq!(
        scaled_wheel_delta(120, false, f32::NAN, &mut remainder),
        120
    );
    assert_eq!(
        scaled_wheel_delta(120, false, f32::INFINITY, &mut remainder),
        120
    );
}

#[test]
fn reset_forgets_carried_fractions() {
    let mut accumulator = ScrollAccumulator::default();
    let settings = mouseloom_core::Scrolling {
        reverse_vertical: false,
        reverse_horizontal: false,
        speed: 0.5,
    };
    assert_eq!(accumulator.apply(ScrollAxis::Vertical, 15, &settings), 7);
    accumulator.reset();
    assert_eq!(accumulator.apply(ScrollAxis::Vertical, 15, &settings), 7);
}

#[test]
fn app_matching_uses_the_executable_basename_case_insensitively() {
    let mut config = Config::default();
    config.profiles.push(AppProfile::new(
        "浏览器",
        ["chrome.exe"],
        MouseSettings::default(),
    ));

    assert!(config.profile_for(Some("CHROME.EXE")).is_some());
    assert!(
        config
            .profile_for(Some(r"C:\Program Files\Google\Chrome\chrome.exe"))
            .is_some()
    );
    assert!(config.profile_for(Some("code.exe")).is_none());
    assert!(config.profile_for(Some("chrome_helper.exe")).is_none());
    assert!(config.profile_for(None).is_none());
}

#[test]
fn the_last_matching_profile_wins() {
    let mut config = Config::default();
    let mut work = MouseSettings::default();
    work.scrolling.reverse_vertical = true;
    let mut personal = MouseSettings::default();
    personal.scrolling.speed = 1.5;

    config
        .profiles
        .push(AppProfile::new("工作 Chrome", ["chrome.exe"], work));
    config.profiles.push(AppProfile::new(
        "个人 Chrome",
        ["chrome.exe"],
        personal.clone(),
    ));
    config.profiles.push(AppProfile::new(
        "终端",
        ["wezterm-gui.exe"],
        MouseSettings::default(),
    ));

    assert_eq!(
        latest_profile_name(&config, Some("chrome.exe")),
        Some("个人 Chrome")
    );
    assert_eq!(config.settings_for(Some("chrome.exe")), &personal);
    assert_eq!(config.settings_for(Some("explorer.exe")), &config.settings);
}

#[test]
fn button_mappings_round_trip_through_each_source() {
    let mut settings = MouseSettings::default();
    assert_eq!(settings.remapped_button_count(), 0);

    settings
        .buttons
        .set(ButtonSource::Middle, ButtonAction::Paste);
    settings.buttons.set(ButtonSource::Back, ButtonAction::Copy);
    settings
        .buttons
        .set(ButtonSource::Forward, ButtonAction::Disabled);

    assert_eq!(
        settings.buttons.get(ButtonSource::Middle),
        ButtonAction::Paste
    );
    assert_eq!(settings.buttons.get(ButtonSource::Back), ButtonAction::Copy);
    assert_eq!(
        settings.buttons.get(ButtonSource::Forward),
        ButtonAction::Disabled
    );
    assert_eq!(settings.remapped_button_count(), 3);

    let json = serde_json::to_string(&settings.buttons).unwrap();
    let decoded: mouseloom_core::ButtonMappings = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, settings.buttons);
    assert!(json.contains("paste"));
}

#[test]
fn action_catalog_has_no_duplicates_and_covers_every_category() {
    use std::collections::HashSet;

    let unique: HashSet<_> = ButtonAction::ALL.iter().copied().collect();
    assert_eq!(unique.len(), ButtonAction::ALL.len());
    for action in ButtonAction::ALL {
        assert!(!action.label().is_empty());
        assert!(!action.hint().is_empty());
        assert!(!action.category().label().is_empty());
    }
}
