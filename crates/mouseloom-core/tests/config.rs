use mouseloom_core::{
    AppProfile, ButtonAction, Config, ConfigError, MouseSettings, load_config, load_or_init,
    save_config,
};

#[test]
fn an_empty_object_decodes_to_the_safe_defaults() {
    let config: Config = serde_json::from_str("{}").unwrap();
    assert_eq!(config, Config::default());
    assert!(config.enabled);
    assert_eq!(config.settings.scrolling.speed, 1.0);
    assert_eq!(config.settings.buttons.middle, ButtonAction::Default);
    assert!(config.profiles.is_empty());
}

#[test]
fn nested_omitted_fields_inherit_defaults() {
    let config: Config = serde_json::from_str(
        r#"{
            "settings": {
                "scrolling": { "reverse_vertical": true },
                "buttons": { "back": "copy" }
            }
        }"#,
    )
    .unwrap();

    assert!(config.settings.scrolling.reverse_vertical);
    assert!(!config.settings.scrolling.reverse_horizontal);
    assert_eq!(config.settings.scrolling.speed, 1.0);
    assert_eq!(config.settings.buttons.back, ButtonAction::Copy);
    assert_eq!(config.settings.buttons.forward, ButtonAction::Default);
    assert!(config.enabled);
}

#[test]
fn sanitize_repairs_profile_input_and_is_idempotent() {
    let mut config = Config {
        version: 0,
        enabled: true,
        settings: MouseSettings::default(),
        profiles: vec![
            AppProfile {
                id: " same ".into(),
                name: "  ".into(),
                apps: vec![
                    r"C:\Program Files\Example\Example.exe".into(),
                    "example.exe".into(),
                    "  ".into(),
                ],
                settings: MouseSettings::default(),
            },
            AppProfile {
                id: "same".into(),
                name: "副本".into(),
                apps: vec!["other.exe".into()],
                settings: MouseSettings::default(),
            },
            AppProfile {
                id: "empty".into(),
                name: "无目标".into(),
                apps: vec![" ".into()],
                settings: MouseSettings::default(),
            },
        ],
    };
    config.settings.scrolling.speed = 42.0;
    config.profiles[0].settings.scrolling.speed = -1.0;
    config.profiles[1].settings.scrolling.speed = f32::NAN;

    config.sanitize();
    let once = config.clone();
    config.sanitize();
    assert_eq!(once, config);

    assert_eq!(config.version, 1);
    assert_eq!(config.settings.scrolling.speed, 3.0);
    assert_eq!(config.profiles.len(), 2);
    assert_eq!(config.profiles[0].apps, vec!["example.exe"]);
    assert_eq!(config.profiles[0].name, "example.exe");
    assert_eq!(config.profiles[0].settings.scrolling.speed, 0.25);
    assert_eq!(config.profiles[1].settings.scrolling.speed, 1.0);
    assert_ne!(config.profiles[0].id, config.profiles[1].id);
    assert!(!config.profiles[0].id.is_empty());
    assert!(!config.profiles[1].id.is_empty());
}

#[test]
fn new_profile_snapshots_settings_and_normalizes_apps() {
    let settings = MouseSettings {
        scrolling: mouseloom_core::Scrolling {
            reverse_vertical: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let profile = AppProfile::new(
        "  浏览器  ",
        [r"D:\Apps\Chrome.EXE", "chrome.exe", "  "],
        settings.clone(),
    );

    assert_eq!(profile.name, "浏览器");
    assert_eq!(profile.apps, vec!["chrome.exe"]);
    assert_eq!(profile.settings, settings);
    assert!(!profile.id.is_empty());
}

#[test]
fn load_or_init_creates_the_file_and_save_is_atomic_and_repeatable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("config.json");

    let first = load_or_init(&path).unwrap();
    assert_eq!(first, Config::default());
    assert!(path.exists());

    let mut config = first;
    config.settings.scrolling.speed = 1.25;
    config.settings.buttons.middle = ButtonAction::Paste;
    config
        .profiles
        .push(AppProfile::new("浏览器", ["chrome.exe"], {
            let mut settings = MouseSettings::default();
            settings.scrolling.reverse_vertical = true;
            settings
        }));
    save_config(&path, &config).unwrap();
    // A second save must also replace the existing destination on Windows.
    config.settings.scrolling.speed = 1.5;
    save_config(&path, &config).unwrap();

    let loaded = load_config(&path).unwrap();
    assert_eq!(loaded, config);
    assert!(!path.with_file_name("config.json.tmp").exists());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.ends_with('\n'));
    assert!(text.contains("浏览器"));
    assert!(text.contains("\"speed\": 1.5"));
}

#[test]
fn invalid_json_and_newer_versions_are_reported_without_panicking() {
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{ nope").unwrap();
    assert!(matches!(
        load_config(&broken),
        Err(ConfigError::Parse { .. })
    ));

    let future = dir.path().join("future.json");
    std::fs::write(&future, r#"{"version": 999, "enabled": true}"#).unwrap();
    assert!(matches!(
        load_config(&future),
        Err(ConfigError::UnsupportedVersion { found: 999, .. })
    ));
}
