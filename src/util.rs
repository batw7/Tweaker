use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ---------------------------------------------------------------------------
// Minimal Win32 FFI (zero external crates)
// ---------------------------------------------------------------------------

#[repr(C)]
struct FileTime {
    dw_low_date_time: u32,
    dw_high_date_time: u32,
}

impl FileTime {
    fn to_u64(&self) -> u64 {
        ((self.dw_high_date_time as u64) << 32) | (self.dw_low_date_time as u64)
    }
}

#[repr(C)]
struct MemoryStatusEx {
    dw_length: u32,
    dw_memory_load: u32,
    ull_total_phys: u64,
    ull_avail_phys: u64,
    ull_total_page_file: u64,
    ull_avail_page_file: u64,
    ull_total_virtual: u64,
    ull_avail_virtual: u64,
    ull_avail_extended_virtual: u64,
}

#[repr(C)]
struct SystemTimeWin {
    w_year: u16,
    w_month: u16,
    w_day_of_week: u16,
    w_day: u16,
    w_hour: u16,
    w_minute: u16,
    w_second: u16,
    w_milliseconds: u16,
}

#[repr(C)]
struct TokenElevation {
    token_is_elevated: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemTimes(
        lp_idle_time: *mut FileTime,
        lp_kernel_time: *mut FileTime,
        lp_user_time: *mut FileTime,
    ) -> i32;
    fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
    fn GetCurrentProcess() -> isize;
    fn CloseHandle(h_object: isize) -> i32;
    fn AttachConsole(dw_process_id: u32) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(
        process_handle: isize,
        desired_access: u32,
        token_handle: *mut isize,
    ) -> i32;
    fn GetTokenInformation(
        token_handle: isize,
        token_information_class: u32,
        token_information: *mut core::ffi::c_void,
        token_information_length: u32,
        return_length: *mut u32,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// Attach to parent console so CLI `--apply-preset` output is visible in release builds.
pub fn attach_parent_console() -> bool {
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 }
}

/// Local wall-clock timestamp HH:MM:SS.
pub fn local_hms() -> String {
    let mut st = SystemTimeWin {
        w_year: 0,
        w_month: 0,
        w_day_of_week: 0,
        w_day: 0,
        w_hour: 0,
        w_minute: 0,
        w_second: 0,
        w_milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    format!("{:02}:{:02}:{:02}", st.w_hour, st.w_minute, st.w_second)
}

/// Read raw CPU time counters: (idle, kernel, user).
pub fn cpu_times() -> Option<(u64, u64, u64)> {
    let mut idle = FileTime { dw_low_date_time: 0, dw_high_date_time: 0 };
    let mut kernel = FileTime { dw_low_date_time: 0, dw_high_date_time: 0 };
    let mut user = FileTime { dw_low_date_time: 0, dw_high_date_time: 0 };
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    if ok != 0 {
        Some((idle.to_u64(), kernel.to_u64(), user.to_u64()))
    } else {
        None
    }
}

/// Read RAM usage in GB: (used_gb, total_gb).
pub fn memory_gb() -> Option<(f32, f32)> {
    let mut ms = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        dw_memory_load: 0,
        ull_total_phys: 0,
        ull_avail_phys: 0,
        ull_total_page_file: 0,
        ull_avail_page_file: 0,
        ull_total_virtual: 0,
        ull_avail_virtual: 0,
        ull_avail_extended_virtual: 0,
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut ms) };
    if ok != 0 {
        let total = ms.ull_total_phys as f64 / (1024.0 * 1024.0 * 1024.0);
        let avail = ms.ull_avail_phys as f64 / (1024.0 * 1024.0 * 1024.0);
        Some(((total - avail).max(0.0) as f32, total as f32))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Process helpers
// ---------------------------------------------------------------------------

/// Run an external command without popping a console window, capture output.
pub fn run_hidden(program: &str, args: &[&str]) -> std::io::Result<Output> {
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
}

/// Run a PowerShell command (no profile) and return trimmed stdout.
pub fn ps(cmd: &str) -> String {
    run_hidden(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", cmd],
    )
    .ok()
    .and_then(|o| {
        if o.status.success() {
            Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
        } else {
            None
        }
    })
    .unwrap_or_default()
}

/// Is the current process elevated (Administrator)? Uses Win32 token query.
pub fn is_elevated() -> bool {
    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_ELEVATION_CLASS: u32 = 20;
    let mut token: isize = 0;
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elev = TokenElevation { token_is_elevated: 0 };
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION_CLASS,
            &mut elev as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<TokenElevation>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elev.token_is_elevated != 0
    }
}

/// Relaunch the current executable with a UAC administrator prompt via ShellExecuteW.
pub fn relaunch_as_admin() -> bool {
    let exe = match std::env::current_exe() {
        Ok(p) => p.to_string_lossy().to_string(),
        Err(_) => return false,
    };
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let params = raw_args
        .iter()
        .map(|a| {
            if a.contains(' ') {
                format!("\"{}\"", a.replace('"', "\\\""))
            } else {
                a.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");

    let verb_w = to_wide("runas");
    let file_w = to_wide(&exe);
    let params_w = if params.is_empty() {
        None
    } else {
        Some(to_wide(&params))
    };
    let params_ptr = params_w
        .as_ref()
        .map(|v| v.as_ptr())
        .unwrap_or(core::ptr::null());

    // ShellExecuteW returns > 32 on success.
    let res = unsafe { ShellExecuteW(0, verb_w.as_ptr(), file_w.as_ptr(), params_ptr, core::ptr::null(), 1) };
    res > 32
}

/// Schedule a system restart in `secs` seconds.
pub fn schedule_restart(secs: u32) -> bool {
    run_hidden("shutdown", &["/r", "/t", &secs.to_string()])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// App config directory (for persistent settings & undo backup)
// ---------------------------------------------------------------------------

pub fn config_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("NeveroursTweaker"))
}

pub fn save_config_file(name: &str, content: &str) -> std::io::Result<PathBuf> {
    let dir = config_dir().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "APPDATA not set")
    })?;
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(name);
    std::fs::write(&path, content)?;
    Ok(path)
}

pub fn load_config_file(name: &str) -> Option<String> {
    let path = config_dir()?.join(name);
    std::fs::read_to_string(path).ok()
}
