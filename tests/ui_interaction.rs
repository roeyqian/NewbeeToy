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
    click(&ui, 40., 38.);
    assert_eq!(
      ui.get_page_index(),
      0,
      "back button must work on first click"
    );
    render(&ui);
  }

  click(&ui, 450., 168.);
  render(&ui);
  click(&ui, 118., 232.);
  assert_eq!(
    reads.get(),
    1,
    "primary/secondary buttons must not consume the first press"
  );

  click(&ui, 40., 38.);
  render(&ui);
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
  // Feature pages use both sides of the window and retain a working back button.
  for (width, height) in [(1040u32, 700u32), (1600, 900)] {
    ui.window()
      .set_size(slint::LogicalSize::new(width as f32, height as f32));
    for page in 1..=6 {
      ui.set_page_index(page);
      let pixels = render(&ui);
      save_review_image(&pixels, &format!("page-{page}"));
      let pixel = |x: u32, y: u32| pixels.as_slice()[(y * width + x) as usize];
      let canvas = pixel(4, 130);
      for x in [26, width - 27] {
        assert_ne!(
          pixel(x, 130), canvas,
          "page {page} must extend to the window margin at width {width}"
        );
      }
      if page <= 6 {
        let log_width = ((width - 48) as f32 * 0.28).max(280.);
        let divider_x = (width as f32 - 24. - log_width - 6.) as u32;
        let y = height - 50;
        assert_eq!(
          pixel(divider_x, y), canvas,
          "page {page} must separate preview and log into left and right columns"
        );
        for x in [26, width - 27] {
          assert_ne!(
            pixel(x, y), canvas,
            "both columns on page {page} must fill the available height"
          );
        }
      }
      click(&ui, 40., 38.);
      assert_eq!(ui.get_page_index(), 0, "page {page} must allow returning");
    }
    ui.set_page_index(7);
    let pixels = render(&ui);
    save_review_image(&pixels, "settings");
    let sidebar = if width < 1200 { 240 } else { 304 };
    let content_x = sidebar + ((width - sidebar).saturating_sub(1000) / 2).max(32);
    let pixel = |x: u32, y: u32| pixels.as_slice()[(y * width + x) as usize];
    assert_eq!(pixel(sidebar - 8, 200), pixel(4, 200));
    assert_ne!(pixel(content_x + 2, 200), pixel(4, 200));
    click(&ui, (content_x - 20) as f32, 86.);
    assert_eq!(ui.get_page_index(), 7, "settings must not have a back button beside its title");
    render(&ui);
    click(&ui, 80., 158.);
    assert_eq!(ui.get_page_index(), 0, "settings must retain sidebar navigation");
    assert_eq!(ui.get_category_index(), 1);
  }
  ui.hide().unwrap();
}
