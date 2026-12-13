use std::path::{Path, PathBuf};

const ASSETS_DIR_NAME: &str = "assets";
const FONT_DIR: &[&str] = &["fonts"];
const FONT_FILES: &[&str] = &["notosans-sc-medium.otf", "notosans-sc-bold.otf"];
const EMBEDDED_ICON_ASSETS: &[&str] = &["icon.ico", "icon.png"];

pub fn load_external_fonts(app_dir: &Path) {
  let font_paths = existing_font_paths(app_dir);
  if font_paths.is_empty() {
    return;
  }

  let mut collection = slint::fontique_08::shared_collection();
  collection.load_fonts_from_paths(font_paths);
}

fn is_embedded_icon_asset(segments: &[&str]) -> bool {
  matches!(segments, [file_name] if EMBEDDED_ICON_ASSETS.contains(file_name))
}

fn asset_dir_path(app_dir: &Path, segments: &[&str]) -> Option<PathBuf> {
  if segments.is_empty() || is_embedded_icon_asset(segments) {
    return None;
  }

  let path = segments
    .iter()
    .fold(app_dir.join(ASSETS_DIR_NAME), |path, segment| {
      path.join(segment)
    });
  path.is_dir().then_some(path)
}

fn existing_font_paths(app_dir: &Path) -> Vec<PathBuf> {
  let Some(font_dir) = asset_dir_path(app_dir, FONT_DIR) else {
    return Vec::new();
  };

  FONT_FILES
    .iter()
    .map(|file_name| font_dir.join(file_name))
    .filter(|path| path.is_file())
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn fonts_only_load_from_the_given_application_directory() {
    let project_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(existing_font_paths(project_dir).len(), FONT_FILES.len());
    assert!(existing_font_paths(&project_dir.join("target/no-runtime-assets")).is_empty());
  }
}
