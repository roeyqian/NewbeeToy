use std::path::PathBuf;

pub mod base;
pub mod general;
pub mod system;

pub use base::{
  AppConfig, base_toml_path, load_or_create_config, load_or_create_config_with_save_error,
  save_config,
};
pub use general::general_toml_path;
pub use system::system_toml_path;

/// Resolve per-user configuration independently of the executable location.
pub fn resolve_config_dir() -> std::io::Result<PathBuf> {
  let local_app_data = std::env::var_os("LOCALAPPDATA")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .or_else(|| {
      std::env::var_os("USERPROFILE")
        .filter(|value| !value.is_empty())
        .map(|profile| PathBuf::from(profile).join("AppData").join("Local"))
    })
    .ok_or_else(|| {
      std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "Neither LOCALAPPDATA nor USERPROFILE is available",
      )
    })?;
  Ok(local_app_data.join("RoeyQian").join("NewbeeToy"))
}
