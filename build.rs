fn main() {
  emit_rerun_instructions();

  if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
      && std::env::var("PROFILE").as_deref() == Ok("release")
    {
      println!("cargo:rustc-link-arg-bin=NewbeeToy=/DEBUG:NONE");
    }
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.compile().unwrap();
  }
  slint_build::compile_with_config(
    "gui/main.slint",
    slint_build::CompilerConfiguration::new().with_style("fluent".into()),
  )
  .unwrap();
}

fn emit_rerun_instructions() {
  println!("cargo:rerun-if-changed=build.rs");
  println!("cargo:rerun-if-changed=Cargo.toml");
  println!("cargo:rerun-if-changed=assets/icon.ico");
}
