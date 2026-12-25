use std::os::windows::process::CommandExt;
use std::process::{Command, Output, Stdio};

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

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

/// Is the current process elevated (Administrator)?
pub fn is_elevated() -> bool {
    run_hidden("net", &["session"]).map(|o| o.status.success()).unwrap_or(false)
}

/// Relaunch the current executable with an administrator prompt.
pub fn relaunch_as_admin() -> bool {
    let exe = match std::env::current_exe() {
        Ok(p) => p.to_string_lossy().to_string(),
        Err(_) => return false,
    };
    let cmd = format!("Start-Process -FilePath '{}' -Verb RunAs", exe);
    run_hidden("powershell", &["-NoProfile", "-Command", &cmd])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Schedule a system restart in `secs` seconds.
pub fn schedule_restart(secs: u32) -> bool {
    run_hidden("shutdown", &["/r", "/t", &secs.to_string()])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

