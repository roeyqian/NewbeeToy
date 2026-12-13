use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::core::util::append_log_line;
use crate::data::assets::lang::{sanitize_ui_text, t, tf};
use crate::{MainWindow, UnlockPreviewRow};

#[derive(Clone)]
struct LockerInfo {
  process_name: String,
  pid: u32,
  is_system_process: bool,
  is_system_file: bool,
  note: String,
  identity: Option<ProcessIdentity>,
}

#[derive(Clone)]
struct UnlockState {
  target_key: String,
  lockers: Vec<LockerInfo>,
  excluded_indices: HashSet<usize>,
}

impl UnlockState {
  fn visible_indices(&self) -> Vec<usize> {
    self
      .lockers
      .iter()
      .enumerate()
      .filter_map(|(idx, _)| (!self.excluded_indices.contains(&idx)).then_some(idx))
      .collect()
  }

  fn filtered_lockers(&self) -> Vec<LockerInfo> {
    self
      .visible_indices()
      .into_iter()
      .map(|idx| self.lockers[idx].clone())
      .collect()
  }

  fn exclude_visible_row(&mut self, visible_row_index: usize) -> Option<String> {
    let visible_indices = self.visible_indices();
    let removed_idx = *visible_indices.get(visible_row_index)?;
    let removed_name = self.lockers[removed_idx].process_name.clone();
    self.excluded_indices.insert(removed_idx);
    Some(removed_name)
  }

  fn exclude_all_rows(&mut self) {
    self.excluded_indices = (0..self.lockers.len()).collect();
  }
}

#[derive(Clone, Copy)]
enum ScanError {
  Start(u32),
  Register(u32),
  GetList(u32),
}

static WINDOWS_DIR_PREFIX: OnceLock<String> = OnceLock::new();

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProcessIdentity {
  path: String,
  created: (u32, u32),
}

#[link(name = "ntdll")]
unsafe extern "system" {
  fn NtQueryInformationFile(
    file_handle: *mut std::ffi::c_void,
    io_status_block: *mut std::ffi::c_void,
    file_information: *mut std::ffi::c_void,
    length: u32,
    file_information_class: i32,
  ) -> i32;
}

const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004u32 as i32;

fn normalize_windows_path(path: &Path) -> String {
  normalize_windows_path_text(&path.to_string_lossy())
}

fn normalize_windows_path_text(path: &str) -> String {
  let path = path.replace('/', "\\");
  let path = path
    .strip_prefix("\\\\?\\UNC\\")
    .map(|rest| format!("\\\\{}", rest))
    .or_else(|| path.strip_prefix("\\\\?\\").map(str::to_string))
    .unwrap_or(path);
  trim_windows_path_tail(path.to_lowercase())
}

fn trim_windows_path_tail(path: String) -> String {
  let mut text = path;
  while text.len() > 3 && text.ends_with('\\') {
    text.pop();
  }
  text
}

fn detect_windows_dir_prefix() -> String {
  for key in ["SystemRoot", "WINDIR"] {
    if let Ok(value) = std::env::var(key) {
      let trimmed = value.trim();
      if !trimmed.is_empty() {
        return normalize_windows_path(Path::new(trimmed));
      }
    }
  }

  "c:\\windows".to_string()
}

fn is_windows_system_path(path: &Path) -> bool {
  let target = normalize_windows_path(path);
  let base = WINDOWS_DIR_PREFIX.get_or_init(detect_windows_dir_prefix);
  target == *base || target.starts_with(&(base.to_string() + "\\"))
}

fn append_unlock_status_log(ui: &MainWindow, _level: &str, message: &str) {
  ui.set_unlock_status_text(append_log_line(ui.get_unlock_status_text().as_ref(), message).into());
}

fn set_preview_rows(ui: &MainWindow, rows: Vec<LockerInfo>) {
  let mapped = rows
    .into_iter()
    .map(|row| UnlockPreviewRow {
      process_name: sanitize_ui_text(&row.process_name).into(),
      process_id: row.pid.to_string().into(),
      process_kind: if row.is_system_process {
        t(ui.get_language_index(), "unlock.process.system").into()
      } else {
        t(ui.get_language_index(), "unlock.process.general").into()
      },
      file_kind: if row.is_system_file {
        t(ui.get_language_index(), "unlock.file.system").into()
      } else {
        t(ui.get_language_index(), "unlock.file.general").into()
      },
      note: sanitize_ui_text(&row.note).into(),
      has_warning: row.is_system_process || row.is_system_file,
    })
    .collect::<Vec<_>>();

  ui.set_unlock_preview_rows(ModelRc::new(VecModel::from(mapped)));
}

fn apply_unlock_exclusions(ui: &MainWindow, state: &UnlockState) {
  set_preview_rows(ui, state.filtered_lockers());
}

fn utf16_to_string(raw: &[u16]) -> String {
  let end = raw.iter().position(|x| *x == 0).unwrap_or(raw.len());
  sanitize_ui_text(&String::from_utf16_lossy(&raw[..end]))
}

fn query_process_path(pid: u32) -> Option<String> {
  use windows_sys::Win32::Foundation::CloseHandle;
  use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
  };

  let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
  if handle.is_null() {
    return None;
  }

  let mut buffer = vec![0u16; 32768];
  let mut size = buffer.len() as u32;
  let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size) };
  unsafe {
    CloseHandle(handle);
  }

  if ok == 0 || size == 0 {
    None
  } else {
    Some(sanitize_ui_text(&String::from_utf16_lossy(
      &buffer[..size as usize],
    )))
  }
}

fn is_system_process(pid: u32, app_name: &str) -> bool {
  if pid == 0 || pid == 4 {
    return true;
  }

  let lower_name = app_name.to_lowercase();
  if lower_name == "system" || lower_name == "registry" {
    return true;
  }

  query_process_path(pid)
    .map(|path| is_windows_system_path(Path::new(&path)))
    .unwrap_or(true)
}

fn format_scan_error(language_index: i32, error: ScanError) -> String {
  match error {
    ScanError::Start(code) => tf(
      language_index,
      "unlock.msg.scan_failed_with_code",
      &[("code", &code.to_string())],
    ),
    ScanError::Register(code) => tf(
      language_index,
      "unlock.msg.register_failed_with_code",
      &[("code", &code.to_string())],
    ),
    ScanError::GetList(code) => tf(
      language_index,
      "unlock.msg.get_list_failed_with_code",
      &[("code", &code.to_string())],
    ),
  }
}

fn merge_lockers(merged: &mut HashMap<u32, LockerInfo>, row: LockerInfo) {
  if let Some(existing) = merged.get_mut(&row.pid) {
    existing.is_system_file |= row.is_system_file;
    existing.is_system_process |= row.is_system_process;
    return;
  }

  merged.insert(row.pid, row);
}

fn scan_target_lockers(path: &Path, language_index: i32) -> Result<Vec<LockerInfo>, String> {
  let mut merged = HashMap::<u32, LockerInfo>::new();

  // Query only the chosen target and its entries; never enumerate or duplicate
  // handles belonging to unrelated processes, and never enable debug privileges.
  for locker in scan_file_user_lockers(path, language_index, std::time::Duration::from_secs(4)) {
    merge_lockers(&mut merged, locker);
  }

  if path.is_file() {
    for locker in scan_lockers(&[path.to_path_buf()], language_index)
      .map_err(|err| format_scan_error(language_index, err))?
    {
      merge_lockers(&mut merged, locker);
    }
    return Ok(sorted_lockers(merged));
  }

  Ok(sorted_lockers(merged))
}

fn sorted_lockers(merged: HashMap<u32, LockerInfo>) -> Vec<LockerInfo> {
  let mut lockers = merged.into_values().collect::<Vec<_>>();
  for locker in &mut lockers {
    locker.identity = query_process_identity(locker.pid);
    locker.is_system_process |= locker.identity.is_none();
  }
  lockers.sort_by(|a, b| {
    b.is_system_process
      .cmp(&a.is_system_process)
      .then_with(|| a.pid.cmp(&b.pid))
  });
  lockers
}

fn scan_lockers(paths: &[PathBuf], language_index: i32) -> Result<Vec<LockerInfo>, ScanError> {
  use windows_sys::Win32::Foundation::ERROR_MORE_DATA;
  use windows_sys::Win32::System::RestartManager::{
    CCH_RM_SESSION_KEY, RM_PROCESS_INFO, RmEndSession, RmGetList, RmRegisterResources,
    RmStartSession,
  };

  let is_system_file = paths.iter().any(|path| is_windows_system_path(path));
  let wide_paths = paths
    .iter()
    .map(|path| {
      path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect::<Vec<u16>>()
    })
    .collect::<Vec<_>>();
  let file_ptrs = wide_paths
    .iter()
    .map(|path| path.as_ptr())
    .collect::<Vec<_>>();

  let mut session_handle: u32 = 0;
  let mut session_key = [0u16; (CCH_RM_SESSION_KEY + 1) as usize];
  let start_ret = unsafe { RmStartSession(&mut session_handle, 0, session_key.as_mut_ptr()) };
  if start_ret != 0 {
    return Err(ScanError::Start(start_ret));
  }

  let result = (|| {
    let register_ret = unsafe {
      RmRegisterResources(
        session_handle,
        file_ptrs.len() as u32,
        file_ptrs.as_ptr(),
        0,
        std::ptr::null(),
        0,
        std::ptr::null(),
      )
    };
    if register_ret != 0 {
      return Err(ScanError::Register(register_ret));
    }

    let mut proc_info_needed = 0u32;
    let mut proc_info_count = 0u32;
    let mut reboot_reasons = 0u32;

    let mut get_ret = unsafe {
      RmGetList(
        session_handle,
        &mut proc_info_needed,
        &mut proc_info_count,
        std::ptr::null_mut(),
        &mut reboot_reasons,
      )
    };

    if get_ret != 0 && get_ret != ERROR_MORE_DATA {
      return Err(ScanError::GetList(get_ret));
    }

    if proc_info_needed == 0 {
      return Ok(Vec::new());
    }

    // The process list can grow between calls (ERROR_MORE_DATA); retry with a larger buffer.
    let mut proc_info = Vec::new();
    for _ in 0..5 {
      proc_info = vec![unsafe { std::mem::zeroed::<RM_PROCESS_INFO>() }; proc_info_needed as usize];
      proc_info_count = proc_info_needed;
      get_ret = unsafe {
        RmGetList(
          session_handle,
          &mut proc_info_needed,
          &mut proc_info_count,
          proc_info.as_mut_ptr(),
          &mut reboot_reasons,
        )
      };
      if get_ret != ERROR_MORE_DATA {
        break;
      }
      proc_info_needed = proc_info_needed.saturating_add(8);
    }

    if get_ret != 0 {
      return Err(ScanError::GetList(get_ret));
    }

    let mut lockers = Vec::with_capacity(proc_info_count as usize);
    for item in proc_info.into_iter().take(proc_info_count as usize) {
      let pid = item.Process.dwProcessId;
      let app_name = utf16_to_string(&item.strAppName);
      let process_name = if app_name.trim().is_empty() {
        format!("PID {}", pid)
      } else {
        app_name
      };
      let system_process = is_system_process(pid, &process_name);
      lockers.push(LockerInfo {
        process_name,
        pid,
        identity: None,
        is_system_process: system_process,
        is_system_file,
        note: t(language_index, "unlock.note.locking"),
      });
    }

    lockers.sort_by(|a, b| {
      b.is_system_process
        .cmp(&a.is_system_process)
        .then_with(|| a.pid.cmp(&b.pid))
    });

    Ok(lockers)
  })();

  unsafe {
    RmEndSession(session_handle);
  }

  result
}

/// Query file users without opening other processes for handle duplication.
/// Directory walks are breadth-first and stop at the time budget.
fn scan_file_user_lockers(
  path: &Path,
  language_index: i32,
  budget: std::time::Duration,
) -> Vec<LockerInfo> {
  let deadline = std::time::Instant::now() + budget;
  let is_system_file = is_windows_system_path(path);
  let own_pid = std::process::id();
  let mut merged = HashMap::<u32, LockerInfo>::new();
  let mut buffer = vec![0usize; 1024];

  let mut visit = |entry: &Path| {
    for pid in query_pids_using_file(entry, &mut buffer) {
      if pid == own_pid || merged.contains_key(&pid) {
        continue;
      }
      let process_name = if pid == 4 {
        "System".to_string()
      } else {
        query_process_path(pid)
          .and_then(|process_path| {
            Path::new(&process_path)
              .file_name()
              .map(|name| name.to_string_lossy().to_string())
          })
          .unwrap_or_else(|| format!("PID {}", pid))
      };
      merge_lockers(
        &mut merged,
        LockerInfo {
          identity: None,
          is_system_process: is_system_process(pid, &process_name),
          process_name,
          pid,
          is_system_file,
          note: t(language_index, "unlock.note.locking"),
        },
      );
    }
  };

  visit(path);
  if path.is_dir() {
    let mut queue = std::collections::VecDeque::from([path.to_path_buf()]);
    while let Some(dir) = queue.pop_front() {
      if std::time::Instant::now() >= deadline {
        break;
      }
      let Ok(entries) = std::fs::read_dir(&dir) else {
        continue;
      };
      for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
          continue;
        };
        // Junctions/symlinks may point outside the target or loop; do not follow them.
        if file_type.is_symlink() {
          continue;
        }
        if std::time::Instant::now() >= deadline {
          break;
        }
        let child = entry.path();
        visit(&child);
        if file_type.is_dir() {
          queue.push_back(child);
        }
      }
    }
  }

  sorted_lockers(merged)
}

fn query_pids_using_file(path: &Path, buffer: &mut Vec<usize>) -> Vec<u32> {
  use std::os::windows::fs::OpenOptionsExt;
  use std::os::windows::io::AsRawHandle;

  const FILE_READ_ATTRIBUTES: u32 = 0x80;
  const FILE_SHARE_ALL: u32 = 0x7;
  const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
  const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
  const FILE_PROCESS_IDS_USING_FILE_INFORMATION: i32 = 47;

  let Ok(file) = std::fs::OpenOptions::new()
    .access_mode(FILE_READ_ATTRIBUTES)
    .share_mode(FILE_SHARE_ALL)
    .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
    .open(path)
  else {
    return Vec::new();
  };

  loop {
    let mut io_status = [0usize; 2];
    let status = unsafe {
      NtQueryInformationFile(
        file.as_raw_handle(),
        io_status.as_mut_ptr().cast(),
        buffer.as_mut_ptr().cast(),
        (buffer.len() * std::mem::size_of::<usize>()) as u32,
        FILE_PROCESS_IDS_USING_FILE_INFORMATION,
      )
    };
    if status == STATUS_INFO_LENGTH_MISMATCH && buffer.len() < (1 << 22) {
      let new_len = buffer.len() * 2;
      buffer.resize(new_len, 0);
      continue;
    }
    if status < 0 {
      return Vec::new();
    }
    // Layout: u32 count (padded to usize), then `count` usize process ids.
    let count = (buffer[0] as u32 as usize).min(buffer.len() - 1);
    return buffer[1..=count].iter().map(|&pid| pid as u32).collect();
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::process::{Child, Command};
  use std::time::Duration;

  struct TestChild(Child);

  impl Drop for TestChild {
    fn drop(&mut self) {
      let _ = self.0.kill();
      let _ = self.0.wait();
    }
  }

  fn spawn_child(dir: &Path) -> TestChild {
    TestChild(
      Command::new(std::env::current_exe().unwrap())
        .args([
          "--ignored",
          "--exact",
          "core::general::nb_unlock::tests::unlock_test_child",
        ])
        .env("NEWBEE_UNLOCK_TEST_CHILD", "1")
        .current_dir(dir)
        .spawn()
        .expect("start disposable test process"),
    )
  }

  fn child_locker(child: &TestChild) -> LockerInfo {
    LockerInfo {
      process_name: "test child".into(),
      pid: child.0.id(),
      is_system_process: false,
      is_system_file: false,
      note: String::new(),
      identity: query_process_identity(child.0.id()),
    }
  }

  #[test]
  #[ignore = "disposable subprocess used by unlock tests"]
  fn unlock_test_child() {
    if std::env::var("NEWBEE_UNLOCK_TEST_CHILD").as_deref() == Ok("1") {
      std::thread::sleep(Duration::from_secs(30));
    }
  }

  #[test]
  fn detects_a_process_holding_the_target_directory() {
    let dir = std::env::temp_dir().join(format!("newbee-unlock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temporary directory");
    let child = spawn_child(&dir);
    let lockers = scan_target_lockers(&dir, 0).expect("scan directory without debug privileges");
    let found = lockers.iter().any(|locker| locker.pid == child.0.id());
    drop(child);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
      found,
      "the child process's directory handle was not detected"
    );
  }

  #[test]
  fn detects_a_process_using_the_target_file() {
    let child = spawn_child(&std::env::current_dir().unwrap());
    let lockers = scan_target_lockers(&std::env::current_exe().unwrap(), 0)
      .expect("scan an executable mapped by the child");
    assert!(lockers.iter().any(|locker| locker.pid == child.0.id()));
  }

  #[test]
  fn terminates_a_verified_regular_child() {
    let mut child = spawn_child(&std::env::current_dir().unwrap());
    let locker = child_locker(&child);
    assert!(locker.identity.is_some());
    assert_eq!(terminate_process(&locker), Ok(()));
    assert_eq!(child.0.wait().unwrap().code(), Some(1));
  }

  #[test]
  fn rejects_stale_unknown_and_system_processes_without_terminating() {
    let mut child = spawn_child(&std::env::current_dir().unwrap());
    let original = child_locker(&child);
    let mut stale = original.clone();
    stale.identity.as_mut().unwrap().created.0 ^= 1;
    assert_eq!(
      terminate_process(&stale),
      Err("unlock.msg.identity_changed")
    );
    let mut unknown = original.clone();
    unknown.identity = None;
    assert_eq!(
      terminate_process(&unknown),
      Err("unlock.msg.identity_changed")
    );
    let mut system = original.clone();
    system.is_system_process = true;
    assert_eq!(
      terminate_process(&system),
      Err("unlock.msg.process_blocked")
    );
    let mut windows = original;
    windows.identity.as_mut().unwrap().path = detect_windows_dir_prefix() + "\\test.exe";
    assert_eq!(
      terminate_process(&windows),
      Err("unlock.msg.process_blocked")
    );
    assert!(
      child.0.try_wait().unwrap().is_none(),
      "rejected operations must leave the child alive"
    );
  }
}

// A process handle pins the identity even if Windows later reuses the PID.
struct ProcessHandle(windows_sys::Win32::Foundation::HANDLE);

impl Drop for ProcessHandle {
  fn drop(&mut self) {
    unsafe {
      windows_sys::Win32::Foundation::CloseHandle(self.0);
    }
  }
}

fn identity_from_handle(handle: windows_sys::Win32::Foundation::HANDLE) -> Option<ProcessIdentity> {
  use windows_sys::Win32::Foundation::FILETIME;
  use windows_sys::Win32::System::Threading::{GetProcessTimes, QueryFullProcessImageNameW};
  let mut path = vec![0u16; 32768];
  let mut length = path.len() as u32;
  let mut created = FILETIME::default();
  let mut exit = FILETIME::default();
  let mut kernel = FILETIME::default();
  let mut user = FILETIME::default();
  unsafe {
    if QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut length) == 0
      || GetProcessTimes(handle, &mut created, &mut exit, &mut kernel, &mut user) == 0
    {
      return None;
    }
  }
  Some(ProcessIdentity {
    path: normalize_windows_path_text(&String::from_utf16_lossy(&path[..length as usize])),
    created: (created.dwHighDateTime, created.dwLowDateTime),
  })
}

fn query_process_identity(pid: u32) -> Option<ProcessIdentity> {
  use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
  let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
  if handle.is_null() {
    return None;
  }
  identity_from_handle(ProcessHandle(handle).0)
}

fn token_information(
  process: windows_sys::Win32::Foundation::HANDLE,
  class: windows_sys::Win32::Security::TOKEN_INFORMATION_CLASS,
) -> Option<Vec<usize>> {
  use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY};
  use windows_sys::Win32::System::Threading::OpenProcessToken;
  let mut token = std::ptr::null_mut();
  if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
    return None;
  }
  let token = ProcessHandle(token);
  let mut required = 0;
  unsafe {
    GetTokenInformation(token.0, class, std::ptr::null_mut(), 0, &mut required);
  }
  if required == 0 || required > 65536 {
    return None;
  }
  // usize alignment is required for TOKEN_USER, which contains a SID pointer.
  let mut buffer = vec![0usize; (required as usize).div_ceil(std::mem::size_of::<usize>())];
  if unsafe {
    GetTokenInformation(
      token.0,
      class,
      buffer.as_mut_ptr().cast(),
      required,
      &mut required,
    )
  } == 0
  {
    return None;
  }
  Some(buffer)
}

fn is_current_user_session(process: windows_sys::Win32::Foundation::HANDLE) -> bool {
  use windows_sys::Win32::Security::{EqualSid, TOKEN_USER, TokenSessionId, TokenUser};
  use windows_sys::Win32::System::Threading::GetCurrentProcess;
  let own = unsafe { GetCurrentProcess() };
  let (Some(user), Some(own_user), Some(session), Some(own_session)) = (
    token_information(process, TokenUser),
    token_information(own, TokenUser),
    token_information(process, TokenSessionId),
    token_information(own, TokenSessionId),
  ) else {
    return false;
  };
  unsafe {
    let session = *(session.as_ptr().cast::<u32>());
    let own_session = *(own_session.as_ptr().cast::<u32>());
    let user = &*user.as_ptr().cast::<TOKEN_USER>();
    let own_user = &*own_user.as_ptr().cast::<TOKEN_USER>();
    session != 0 && session == own_session && EqualSid(user.User.Sid, own_user.User.Sid) != 0
  }
}

fn terminate_process(locker: &LockerInfo) -> Result<(), &'static str> {
  use windows_sys::Win32::System::Threading::{
    GetProcessInformation, IsProcessCritical, OpenProcess, PROCESS_PROTECTION_LEVEL_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, PROTECTION_LEVEL_NONE,
    ProcessProtectionLevelInfo, TerminateProcess,
  };
  if locker.pid <= 4 || locker.pid == std::process::id() || locker.is_system_process {
    return Err("unlock.msg.process_blocked");
  }
  let expected = locker
    .identity
    .as_ref()
    .ok_or("unlock.msg.identity_changed")?;
  if is_windows_system_path(Path::new(&expected.path)) {
    return Err("unlock.msg.process_blocked");
  }
  let raw = unsafe {
    OpenProcess(
      PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
      0,
      locker.pid,
    )
  };
  if raw.is_null() {
    return Err("unlock.msg.process_access_denied");
  }
  let handle = ProcessHandle(raw);
  if identity_from_handle(handle.0).as_ref() != Some(expected) {
    return Err("unlock.msg.identity_changed");
  }
  let mut critical = 0;
  let mut protection = PROCESS_PROTECTION_LEVEL_INFORMATION::default();
  unsafe {
    if IsProcessCritical(handle.0, &mut critical) == 0
      || critical != 0
      || GetProcessInformation(
        handle.0,
        ProcessProtectionLevelInfo,
        (&mut protection as *mut PROCESS_PROTECTION_LEVEL_INFORMATION).cast(),
        std::mem::size_of_val(&protection) as u32,
      ) == 0
      || protection.ProtectionLevel != PROTECTION_LEVEL_NONE
    {
      return Err("unlock.msg.process_blocked");
    }
  }
  if !is_current_user_session(handle.0) {
    return Err("unlock.msg.process_blocked");
  }
  if unsafe { TerminateProcess(handle.0, 1) } == 0 {
    Err("unlock.msg.process_access_denied")
  } else {
    Ok(())
  }
}

fn validate_target_path(target: &str, language_index: i32) -> Result<PathBuf, String> {
  let path = PathBuf::from(target.trim());
  if path.as_os_str().is_empty() {
    return Err(t(language_index, "unlock.msg.input_required"));
  }
  if !path.exists() {
    return Err(t(language_index, "unlock.msg.path_not_exists"));
  }
  if !path.is_file() && !path.is_dir() {
    return Err(t(language_index, "unlock.msg.path_type_unsupported"));
  }

  Ok(path)
}

fn apply_scan_result(
  ui: &MainWindow,
  target_key: String,
  path: PathBuf,
  result: Result<Vec<LockerInfo>, String>,
  unlock_state: &std::sync::Arc<std::sync::Mutex<Option<UnlockState>>>,
) {
  let language_index = ui.get_language_index();
  match result {
    Ok(lockers) => {
      ui.set_unlock_preview_text("".into());
      let Ok(mut state) = unlock_state.lock() else {
        return;
      };
      *state = Some(UnlockState {
        target_key,
        lockers: lockers.clone(),
        excluded_indices: HashSet::new(),
      });
      if let Some(state) = state.as_ref() {
        apply_unlock_exclusions(ui, state);
      }
      drop(state);

      if lockers.is_empty() {
        append_unlock_status_log(ui, "INFO", &t(language_index, "unlock.msg.no_lockers"));
      } else {
        let count = lockers.len().to_string();
        append_unlock_status_log(
          ui,
          "INFO",
          &tf(
            language_index,
            "unlock.msg.scan_success",
            &[("count", &count)],
          ),
        );
      }

      if is_windows_system_path(&path) {
        append_unlock_status_log(
          ui,
          "ERROR",
          &t(language_index, "unlock.msg.system_file_blocked"),
        );
      } else if lockers.iter().any(|x| x.is_system_process) {
        append_unlock_status_log(
          ui,
          "WARN",
          &t(language_index, "unlock.msg.system_process_warning"),
        );
      }
    }
    Err(err) => {
      ui.set_unlock_preview_rows(ModelRc::new(VecModel::from(Vec::<UnlockPreviewRow>::new())));
      if let Ok(mut state) = unlock_state.lock() {
        *state = None;
      }
      append_unlock_status_log(ui, "ERROR", &err);
    }
  }
}

fn start_scan(
  ui: &MainWindow,
  target: &str,
  unlock_state: &std::sync::Arc<std::sync::Mutex<Option<UnlockState>>>,
) {
  let language_index = ui.get_language_index();
  let path = match validate_target_path(target, language_index) {
    Ok(path) => path,
    Err(err) => {
      ui.set_unlock_preview_rows(ModelRc::new(VecModel::from(Vec::<UnlockPreviewRow>::new())));
      if let Ok(mut state) = unlock_state.lock() {
        *state = None;
      }
      append_unlock_status_log(ui, "ERROR", &err);
      return;
    }
  };

  let target_key = target.trim().to_string();
  if let Ok(mut state) = unlock_state.lock() {
    *state = None;
  }
  ui.set_unlock_preview_text("".into());
  ui.set_unlock_preview_rows(ModelRc::new(VecModel::from(Vec::<UnlockPreviewRow>::new())));
  ui.set_unlock_scanning(true);
  append_unlock_status_log(ui, "INFO", &t(language_index, "unlock.msg.scanning"));

  let ui_handle = ui.as_weak();
  let unlock_state = std::sync::Arc::clone(unlock_state);
  std::thread::spawn(move || {
    let result = scan_target_lockers(&path, language_index);
    let _ = ui_handle.upgrade_in_event_loop(move |ui| {
      ui.set_unlock_scanning(false);
      apply_scan_result(&ui, target_key, path, result, &unlock_state);
    });
  });
}

pub fn setup_unlock_handlers(ui: &MainWindow) {
  let latest_unlock_state = std::sync::Arc::new(std::sync::Mutex::new(None));

  ui.set_unlock_status_text("".into());
  ui.set_unlock_preview_text("".into());
  ui.set_unlock_scanning(false);
  ui.set_unlock_preview_rows(ModelRc::new(VecModel::from(Vec::<UnlockPreviewRow>::new())));
  append_unlock_status_log(ui, "INFO", &t(ui.get_language_index(), "unlock.msg.ready"));
  append_unlock_status_log(
    ui,
    "INFO",
    &t(ui.get_language_index(), "unlock.msg.scan_scope"),
  );

  {
    let ui_handle = ui.as_weak();
    let unlock_state = std::sync::Arc::clone(&latest_unlock_state);
    ui.on_unlock_scan_request(move |target| {
      let Some(ui) = ui_handle.upgrade() else {
        return;
      };

      start_scan(&ui, target.as_str(), &unlock_state);
    });
  }

  {
    let ui_handle = ui.as_weak();
    let unlock_state = std::sync::Arc::clone(&latest_unlock_state);
    ui.on_unlock_remove_row_request(move |index| {
      let Some(ui) = ui_handle.upgrade() else {
        return;
      };

      let Ok(mut borrowed) = unlock_state.lock() else {
        return;
      };
      let Some(state) = borrowed.as_mut() else {
        return;
      };

      let Some(removed_name) = state.exclude_visible_row(index as usize) else {
        return;
      };
      apply_unlock_exclusions(&ui, state);
      append_unlock_status_log(
        &ui,
        "INFO",
        &tf(
          ui.get_language_index(),
          "unlock.msg.row_removed",
          &[("name", &removed_name)],
        ),
      );
    });
  }

  {
    let ui_handle = ui.as_weak();
    let unlock_state = std::sync::Arc::clone(&latest_unlock_state);
    ui.on_unlock_release_request(move || {
      let Some(ui) = ui_handle.upgrade() else {
        return;
      };

      let language_index = ui.get_language_index();
      let (target_key, lockers) = {
        let Ok(mut borrowed) = unlock_state.lock() else {
          return;
        };
        let Some(state) = borrowed.as_mut() else {
          append_unlock_status_log(&ui, "ERROR", &t(language_index, "unlock.msg.scan_first"));
          return;
        };

        let lockers = state.filtered_lockers();
        (state.target_key.clone(), lockers)
      };

      let path = match validate_target_path(&target_key, language_index) {
        Ok(path) => path,
        Err(err) => {
          append_unlock_status_log(&ui, "ERROR", &err);
          return;
        }
      };

      if is_windows_system_path(&path) {
        append_unlock_status_log(
          &ui,
          "ERROR",
          &t(language_index, "unlock.msg.system_file_blocked"),
        );
        return;
      }

      if lockers.is_empty() {
        append_unlock_status_log(&ui, "INFO", &t(language_index, "unlock.msg.no_lockers"));
        return;
      }

      let mut ok_count = 0usize;
      let mut fail_count = 0usize;
      for locker in lockers {
        match terminate_process(&locker) {
          Ok(()) => ok_count += 1,
          Err(err) => {
            fail_count += 1;
            append_unlock_status_log(
              &ui,
              "ERROR",
              &tf(
                language_index,
                "unlock.msg.release_item_failed",
                &[
                  ("pid", &locker.pid.to_string()),
                  ("error", &t(language_index, err)),
                ],
              ),
            );
          }
        }
      }

      append_unlock_status_log(
        &ui,
        "INFO",
        &tf(
          language_index,
          "unlock.msg.release_result",
          &[
            ("ok", &ok_count.to_string()),
            ("failed", &fail_count.to_string()),
          ],
        ),
      );

      start_scan(&ui, &target_key, &unlock_state);
    });
  }

  {
    let ui_handle = ui.as_weak();
    let unlock_state = std::sync::Arc::clone(&latest_unlock_state);
    ui.on_unlock_clear_request(move || {
      let Some(ui) = ui_handle.upgrade() else {
        return;
      };

      let Ok(mut borrowed) = unlock_state.lock() else {
        return;
      };
      if let Some(state) = borrowed.as_mut() {
        state.exclude_all_rows();
        apply_unlock_exclusions(&ui, state);
      } else {
        ui.set_unlock_preview_rows(ModelRc::new(VecModel::from(Vec::<UnlockPreviewRow>::new())));
      }
      ui.set_unlock_preview_text("".into());
      append_unlock_status_log(
        &ui,
        "INFO",
        &t(ui.get_language_index(), "unlock.msg.cleared"),
      );
    });
  }
}
