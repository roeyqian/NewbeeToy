//! Exercise the actual UI without opening or automating desktop windows.
#[path = "../src/data/assets/lang.rs"]
#[allow(dead_code)]
mod lang;

use slint::ComponentHandle;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{PointerEventButton, WindowEvent};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

slint::include_modules!();

struct Platform(Instant);
impl slint::platform::Platform for Platform {
  fn create_window_adapter(
    &self,
  ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
    Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
  }
  fn duration_since_start(&self) -> Duration {
    self.0.elapsed()
  }
}

fn click(ui: &MainWindow, x: f32, y: f32) {
  let position = slint::LogicalPosition::new(x, y);
  ui.window()
    .dispatch_event(WindowEvent::PointerMoved { position });
  ui.window().dispatch_event(WindowEvent::PointerPressed {
    position,
    button: PointerEventButton::Left,
  });
  ui.window().dispatch_event(WindowEvent::PointerReleased {
    position,
    button: PointerEventButton::Left,
  });
}

fn render(ui: &MainWindow) -> slint::SharedPixelBuffer<slint::Rgba8Pixel> {
  slint::platform::update_timers_and_animations();
  std::thread::sleep(Duration::from_millis(120));
  slint::platform::update_timers_and_animations();
  ui.window().take_snapshot().unwrap()
}

fn save_review_image(pixels: &slint::SharedPixelBuffer<slint::Rgba8Pixel>, name: &str) {
  if let Some(directory) = std::env::var_os("NEWBEETOY_UI_SNAPSHOT_DIR") {
    let directory = std::path::PathBuf::from(directory);
    std::fs::create_dir_all(&directory).unwrap();
    let name = format!("{name}-{}x{}.rgba", pixels.width(), pixels.height());
    std::fs::write(directory.join(name), pixels.as_bytes()).unwrap();
  }
}

#[test]
fn single_click_activates_controls_and_only_keyboard_focus_has_a_ring() {
  slint::platform::set_platform(Box::new(Platform(Instant::now()))).unwrap();
  lang::init_i18n(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
  let ui = MainWindow::new().unwrap();
  ui.on_tr(|key, language| lang::t(language, key.as_str()).into());
  ui.set_theme_index(1);
  assert_eq!(ui.get_category_index(), 0, "startup must show general tools");
  let opened = Rc::new(Cell::new(0));
  ui.on_open_feature_request({
    let opened = opened.clone();
    let weak = ui.as_weak();
    move |page| {
      opened.set(opened.get() + 1);
      weak.upgrade().unwrap().set_page_index(page);
    }
  });
  let reads = Rc::new(Cell::new(0));
  ui.on_read_directory_request({
    let reads = reads.clone();
    move |_| reads.set(reads.get() + 1)
  });
  ui.show().unwrap();
  ui.window().set_size(slint::LogicalSize::new(1280., 800.));
  render(&ui);

  // Card background, title, icon and trailing chevron all activate on one click.
  for (x, y) in [(900., 168.), (450., 160.), (367., 168.), (1222., 168.)] {
    let before = opened.get();
    click(&ui, x, y);
    assert_eq!(ui.get_page_index(), 1, "first card click at ({x}, {y})");
    assert_eq!(opened.get(), before + 1);
    render(&ui);
    click(&ui, 318., 86.);
    assert_eq!(
      ui.get_page_index(),
      0,
      "back button must work on first click"
    );
    render(&ui);
  }

  click(&ui, 450., 168.);
  render(&ui);
  click(&ui, 430., 280.);
  assert_eq!(
    reads.get(),
    1,
    "primary/secondary buttons must not consume the first press"
  );

  click(&ui, 80., 158.);
  assert_eq!(
    ui.get_category_index(),
    1,
    "navigation must activate on first click"
  );
  assert_eq!(ui.get_page_index(), 0);
  let pixels = render(&ui);
  save_review_image(&pixels, "mouse-focus");
  let mouse_edge = pixels.as_slice()[142 * 1280 + 150];
  assert!(
    mouse_edge.r < 100 && mouse_edge.g < 100 && mouse_edge.b < 100,
    "mouse focus must not paint a white frame"
  );

  ui.window().dispatch_event(WindowEvent::KeyPressed {
    text: slint::platform::Key::Tab.into(),
  });
  ui.window().dispatch_event(WindowEvent::KeyReleased {
    text: slint::platform::Key::Tab.into(),
  });
  let pixels = render(&ui);
  save_review_image(&pixels, "keyboard-focus");
  let keyboard_edge = pixels.as_slice()[182 * 1280 + 150];
  assert!(
    keyboard_edge.r > 220 && keyboard_edge.g > 220 && keyboard_edge.b > 220,
    "Tab navigation must retain a visible focus ring"
  );
  ui.window()
    .dispatch_event(WindowEvent::KeyPressed { text: " ".into() });
  ui.window()
    .dispatch_event(WindowEvent::KeyReleased { text: " ".into() });
  assert_eq!(
    ui.get_category_index(),
    2,
    "Space must activate the focused navigation item"
  );
  ui.hide().unwrap();
}
