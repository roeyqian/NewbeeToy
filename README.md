<p align="center">
  <img src="assets/icon.png" width="128" height="128" alt="Newbee Toy icon">
</p>

<h1 align="center">Newbee Toy</h1>

<p align="center">
  <b>Newbee Toy is a lightweight Windows desktop toolbox built with Rust and Slint.</b><br>
  Rename files, extract icons, inspect file locks, and manage environment variables.<br>
  Customize folder styles and export Markdown documents from a single desktop app.
</p>

<p align="center">
  <img alt="Rust Edition 2024" src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat-square&logo=rust">
  <img alt="Slint 1.16.0" src="https://img.shields.io/badge/Slint-1.16.0-2379f4?style=flat-square">
  <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows-0078d0?style=flat-square&logo=windows11&logoColor=white"><br>
  <img alt="Languages" src="https://img.shields.io/badge/Docs-4%20Languages-2ea44f?style=flat-square&logo=readthedocs&logoColor=white">
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-Apache_2.0-orange?style=flat-square"></a>
  <img alt="Version 1.4.0" src="https://img.shields.io/badge/Version-1.4.0-6366f1?style=flat-square">
  <a href="https://github.com/roeyqian/NewbeeToy/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/roeyqian/NewbeeToy?style=flat-square&color=6366f1"></a>
</p>

## Documentation

See `docs/` for project documentation organized by language, including feature descriptions, runtime files, usage workflows, and precautions.

| ![EN](https://flagcdn.com/16x12/us.png) [English](docs/English/General.md) | ![CS](https://flagcdn.com/16x12/cn.png) [简体中文](docs/ChineseS/General.md) | ![JA](https://flagcdn.com/16x12/jp.png) [日本語](docs/Japanese/General.md) | ![ES](https://flagcdn.com/16x12/es.png) [Español](docs/Spanish/General.md) |
| --- | --- | --- | --- |

## Project Structure

| Path | Function |
| --- | --- |
| `assets/` | Application icons, runtime fonts, and language tables |
| `gui/` | Slint interface, shared components, themes, and interface icons |
| `src/main.rs` | Application startup, window management, navigation, and feature initialization |
| `src/core/general/` | Batch renaming, file lock detection and release, and folder style editing |
| `src/core/produce/` | Icon extraction and Markdown export |
| `src/core/system/` | System and user environment variable management |
| `src/data/` | Configuration schemas, TOML persistence, fonts, and localization |
| `tests/` | Headless Slint interface interaction tests |
| `build.rs` | Slint compilation and Windows icon embedding |
| `docs/` | Multilingual documentation |

`gui/` defines the interface, `src/core/` implements the tools, and `src/data/` handles configuration and resources. `src/main.rs` connects the interface to the feature handlers.

> Feature and configuration unit tests live alongside their Rust modules; interface interaction tests live in `tests/`.

Unlock queries only the selected target and its entries, without enabling debug privileges or enumerating other processes' handles. Directory scans use a 4-second budget and may be incomplete. Termination is limited to verified regular processes in the current user session; system, critical, protected and unverifiable processes are blocked. Executable path and creation time are checked again before termination.

## Getting Started

#### Build and Run

Use Windows with the Rust toolchain and `cargo` installed. The core tools depend on Windows APIs.

```powershell
cargo run --release
```

To build the release executable:

```powershell
cargo build --release
```

The executable is written to `target/release/NewbeeToy.exe`. The build script only compiles the interface and embeds application icons; it does not copy runtime resources or generate configuration files.

Place `assets/fonts/` and `assets/lang/` beside the executable yourself. Resources are read only from that location, with no fallback to the source tree. On first launch, the application creates `base.toml`, `general.toml`, and `system.toml` in `%LOCALAPPDATA%\RoeyQian\NewbeeToy` (normally `%USERPROFILE%\AppData\Local\RoeyQian\NewbeeToy`). Settings and presets are read and written there, independently of the executable location. Existing files are preserved. See the language guides for runtime file details.

#### Checks

```powershell
cargo fmt --all -- --check
cargo check --locked
cargo test --locked
```

To run the interface interaction tests separately:

```powershell
cargo test --test ui_interaction --locked
```

These tests exercise the Slint interface without opening desktop windows.

## License

Newbee Toy is licensed under the Apache License 2.0. See [LICENSE](LICENSE) for licensing information.
