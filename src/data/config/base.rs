use std::path::{Path, PathBuf};

const BASE_FILE_NAME: &str = "base.toml";
pub use crate::data::schema::AppConfig;

pub fn load_or_create_config(config_dir: &Path) -> AppConfig {
  load_or_create_config_with_save_error(config_dir).0
}

pub fn load_or_create_config_with_save_error(
  config_dir: &Path,
) -> (AppConfig, Option<std::io::Error>) {
  let layout_error = ensure_base_config_layout(config_dir).err();
  let config_path = base_toml_path(config_dir);

  if let Ok(config) = read_config_path(&config_path)
    && config.validate()
  {
    return (config, layout_error);
  }

  let config = AppConfig::default();
  let save_error = save_config(config_dir, &config).err().or(layout_error);
  (config, save_error)
}

pub fn save_config(config_dir: &Path, config: &AppConfig) -> std::io::Result<()> {
  std::fs::create_dir_all(config_dir)?;
  let config_path = base_toml_path(config_dir);
  let content = toml::to_string_pretty(config).map_err(std::io::Error::other)?;
  std::fs::write(config_path, content)
}

pub fn ensure_base_config_layout(config_dir: &Path) -> std::io::Result<()> {
  std::fs::create_dir_all(config_dir)?;

  let base_path = base_toml_path(config_dir);
  if !base_path.exists() {
    save_config(config_dir, &AppConfig::default())?;
  }

  let general_path = super::general_toml_path(config_dir);
  if !general_path.exists() {
    super::general::write_general_toml_path(
      &general_path,
      &super::general::default_general_config(),
    )
    .map_err(std::io::Error::other)?;
  }
  let system_path = super::system_toml_path(config_dir);
  if !system_path.exists() {
    super::system::write_system_toml_path(&system_path, &super::system::SystemConfig::default())
      .map_err(std::io::Error::other)?;
  }

  Ok(())
}

pub fn base_toml_path(config_dir: &Path) -> PathBuf {
  config_dir.join(BASE_FILE_NAME)
}

fn read_config_path(path: &Path) -> Result<AppConfig, String> {
  let raw = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
  toml::from_str::<AppConfig>(&raw).map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn first_launch_creates_and_reloads_base_config() {
    let unique = std::time::SystemTime::now()
      .duration_since(std::time::UNIX_EPOCH)
      .unwrap()
      .as_nanos();
    let dir =
      std::env::temp_dir().join(format!("newbeetoy-config-{}-{unique}", std::process::id()));
    let (mut config, error) = load_or_create_config_with_save_error(&dir);
    assert!(error.is_none());
    assert!(base_toml_path(&dir).is_file());
    let general_path = super::super::general_toml_path(&dir);
    let system_path = super::super::system_toml_path(&dir);
    assert!(general_path.is_file());
    assert!(system_path.is_file());
    let general = std::fs::read_to_string(&general_path).unwrap();
    let system = std::fs::read_to_string(&system_path).unwrap();
    assert!(super::super::general::read_general_toml_path(&general_path).is_ok());
    assert!(super::super::system::read_system_toml_path(&system_path).is_ok());
    config.window.width = 1100;
    save_config(&dir, &config).unwrap();
    let (loaded, error) = load_or_create_config_with_save_error(&dir);
    assert!(error.is_none());
    assert_eq!(loaded.window.width, 1100);
    assert_eq!(std::fs::read_to_string(&general_path).unwrap(), general);
    assert_eq!(std::fs::read_to_string(&system_path).unwrap(), system);
    assert!(!dir.join("config").exists());
    std::fs::remove_dir_all(&dir).unwrap();
  }
}
