use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::{CONFIG_VERSION, Config};

/// Errors produced while loading or atomically saving a configuration file.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("无法读取配置文件 {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("配置文件 {path} 不是有效的 Mouseloom JSON: {source}")]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("配置文件 {path} 的版本为 {found}，此版本仅支持到 {supported}")]
    UnsupportedVersion {
        path: PathBuf,
        found: u32,
        supported: u32,
    },
    #[error("无法写入配置文件 {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
    #[error("无法序列化配置: {0}")]
    Serialize(#[from] serde_json::Error),
}

/// Load a configuration file, apply defaults and validate it.
pub fn load_config(path: &Path) -> Result<Config, ConfigError> {
    let text = fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let mut config: Config = serde_json::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })?;
    if config.version > CONFIG_VERSION {
        return Err(ConfigError::UnsupportedVersion {
            path: path.to_path_buf(),
            found: config.version,
            supported: CONFIG_VERSION,
        });
    }
    config.sanitize();
    Ok(config)
}

/// Load an existing file or create a default config on first launch.
pub fn load_or_init(path: &Path) -> Result<Config, ConfigError> {
    if path.exists() {
        load_config(path)
    } else {
        let config = Config::default();
        save_config(path, &config)?;
        Ok(config)
    }
}

/// Validate a copy, serialize it as pretty JSON and atomically replace `path`.
///
/// Writing a sibling temporary file first means a crash or power loss can
/// leave either the previous valid file or the new valid file, never a torn
/// JSON document.
pub fn save_config(path: &Path, config: &Config) -> Result<(), ConfigError> {
    let mut clean = config.clone();
    clean.sanitize();
    let mut json = serde_json::to_string_pretty(&clean)?;
    json.push('\n');

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|source| ConfigError::Write {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config.json".to_owned());
    let tmp_path = path.with_file_name(format!("{file_name}.tmp"));

    fs::write(&tmp_path, json.as_bytes()).map_err(|source| ConfigError::Write {
        path: tmp_path.clone(),
        source,
    })?;
    fs::rename(&tmp_path, path).map_err(|source| ConfigError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(())
}
