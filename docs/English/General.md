# English

| <span style="font-size: 16px;">[Introduction](#introduction)</span>  | <span style="font-size: 16px;">[Features](#features)</span> | <span style="font-size: 16px;">[Build & Run](#build--run)</span> | <span style="font-size: 16px;">[Runtime Files](#runtime-files)</span> | <span style="font-size: 16px;">[Usage](#usage)</span> | <span style="font-size: 16px;">[License](#license)</span> |
|:--------------------------------------------------------------------:|:-----------------------------------------------------------:|:----------------------------------------------------------------:|:---------------------------------------------------------------------:|:-----------------------------------------------------:|:---------------------------------------------------------:|

---

## Introduction

`Newbee Toy` is a lightweight desktop toolbox for Windows, built with Rust + Slint. It is not a general cross-platform tool — the core features rely on Windows APIs, focusing on file processing and system utility operations.

## Features

| Module                      | Description                                                                                                                                                                                                            |
|-----------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Newbee Rename               | Batch rename files and folders in a directory. Supports plain replace, regex replace, case control, counter syntax, preview, removing preview rows, and undo last rename.                                              |
| Newbee Icon                 | Scan `.exe`, `.dll`, `.icl`, `.ico` for extractable icon resources and export as `.ico`. Supports single file or directory scanning; auto-appends sequence numbers on name conflicts.                                  |
| Newbee Unlock               | Query processes using the target file or directory, with Windows Restart Manager for files. Directory queries use a 4-second budget. Can terminate verified regular processes in the current user session. |
| Newbee System Environment   | Read, edit, save, load, and apply Windows system environment variable snapshots. Supports a dedicated variable-value editor and two-step confirmation before applying.                                                 |

## Build & Run

### Requirements

- Windows
- Rust toolchain with `cargo`

### Development Run

```powershell
cargo run --release
```

### Build Release

```powershell
cargo build --release
```

The output is typically located at:

```text
target/release/NewbeeToy.exe
```

## Runtime Files

The program treats the executable's directory as the application directory and uses the following files:

| Path                   | Purpose                                                                                                                            |
|------------------------|------------------------------------------------------------------------------------------------------------------------------------|
| `%LOCALAPPDATA%/RoeyQian/NewbeeToy/base.toml`     | Text TOML main configuration — stores window state, language, recent paths, etc.                                                    |
| `%LOCALAPPDATA%/RoeyQian/NewbeeToy/general.toml` | Text TOML configuration — stores folder-style group path lists.                                                                      |
| `%LOCALAPPDATA%/RoeyQian/NewbeeToy/system.toml`  | Text TOML configuration — stores system environment variable preset snapshots.                                                       |
| `assets/lang/*.toml`   | Runtime language tables. The app only reads the matching TOML files and does not generate or write translation files.               |
| `assets/fonts/*.otf`   | Runtime font resources. `icon.ico` and `icon.png` are bundled directly into the exe.                                                |

All application configuration is editable TOML. On first launch, the application creates missing `base.toml`, `general.toml`, and `system.toml` files in `%LOCALAPPDATA%\RoeyQian\NewbeeToy` (normally `%USERPROFILE%\AppData\Local\RoeyQian\NewbeeToy`) and reads and writes settings there.

The build does not copy resources or generate configuration. Place `assets/fonts` and `assets/lang` beside `NewbeeToy.exe` yourself; resources are only read from that location, with no source-tree fallback.

## Usage

### Newbee Rename

Basic workflow:

1. Select the target directory.
2. Enter `Find` and `Replace with`.
3. Optionally enable `Case Sensitive`, `Enable Regex`, `Enable Counter Syntax`.
4. Click `Read Directory`.
5. Click `Apply Changes` to generate the rename preview.
6. Review the preview table and log; remove rows you do not want to process.
7. Click `Execute Rename`.
8. Click `Undo Last Rename` if you need to revert.

Limitations:

- Only direct children of the selected directory are processed — no recursion.
- Both files and folders appear in the preview.
- Empty find text produces no rename action.
- The target name must not contain Windows illegal characters `\ / : * ? " < > |`, and must not end with a space or dot.
- Errors or name conflicts in the preview will block execution.
- Undo only records the last successful rename plan.

Counter syntax:

```text
<IncNr[:start[:step[:pad]]]>
```

Examples:

```text
<IncNr:01>           -> 01, 02, 03, ...
<IncNr:10:-1:2>      -> 10, 09, 08, ...
File_<IncNr:1:1:3>   -> File_001, File_002, ...
```

### Newbee Icon

Basic workflow:

1. Select an input file or input directory.
2. Click `Scan Extractable Items`.
3. Review the preview; remove rows you don't want to export.
4. Select an output directory.
5. Click `Start Extraction`.

Implementation details:

- Supports `.exe`, `.dll`, `.icl`, `.ico`.
- When the input is a directory, only direct files are scanned — no recursion.
- `.ico` input files are copied directly.
- For `.exe`, `.dll`, `.icl` files, the first available icon group is read and written as `.ico`.
- On output filename conflicts, suffixes like `_2`, `_3` are automatically generated to avoid overwriting.

### Newbee Unlock

Basic workflow:

1. Select the target file or directory.
2. Click `Detect Locks`.
3. Review the locking process list; remove rows you don't want to handle.
4. Click `Remove Locks` to attempt to terminate regular processes. System, protected or unverifiable processes are skipped with a reason in the log.

Safety boundaries:

- The target can be a file or directory.
- Scanning queries only the target and its entries without global handle enumeration, handle duplication or debug privileges. Directory queries are breadth-first with a 4-second budget; large directories or inaccessible files may be incomplete, and individual OS calls may exceed the budget.
- Targets under Windows system directories are blocked from being released.
- System, critical, protected, other-user and other-session processes cannot be terminated. Before termination, the executable path and creation time are checked on the same process handle to prevent PID reuse mistakes. Failed checks block termination.
- "Remove Locks" essentially terminates processes — use it only on known application processes from identifiable sources.

### Newbee System Environment

This module edits system or user environment variables. System variables correspond to:

```text
HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment
```

User variables correspond to `HKCU\Environment`.

Administrator privileges are usually required.

Recommended workflow:

1. After entering the module, click `Load System` or `Load User` first to load the target variables into the preview table.
2. To add a new variable, fill in `Variable Value Path` and `Variable Name`, then click `Add Variable`.
3. To edit an existing variable, click `Edit` in the table row and adjust entries in the pop-up value editor.
4. To delete a variable, click `Remove` in the table row.
5. You can click `Save Preset` to save the current preview snapshot, or use `Load Preset` to merge preset variables into the current preview.
6. The first click of `Apply System` or `Apply User` only shows the counts of additions, updates, and deletions.
7. Click the same button again to write to the corresponding environment variables.

Important notes:

- The preview table is treated as the final snapshot for the selected target.
- When applying, variables that exist in the target but not in the preview table will be deleted.
- Therefore, before modifying environment variables, load the corresponding target first, then make additions, edits, and deletions.
- Variable values containing `%NAME%`-style references are written as `REG_EXPAND_SZ`; otherwise they are typically written as `REG_SZ`.
- After writing, the program broadcasts `WM_SETTINGCHANGE`, but some running applications may still need to be restarted to pick up the new environment variables.

### Cautions

- Batch renaming, terminating processes, and modifying system environment variables can all cause irreversible effects.
- Before operating on production data, test your rules in a test directory first.
- The Sys Env module requires extra care: if you apply a small set of preview variables without loading the system variables first, system variables not present in the preview may be deleted.

## License

This project is licensed under the Apache License 2.0. See [LICENSE](../../LICENSE).
