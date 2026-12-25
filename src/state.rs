use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Tr,
    En,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunKind {
    Tweaks,
    Install,
    Undo,
}

pub struct RunState {
    pub running: AtomicBool,
    pub kind: Mutex<Option<RunKind>>,
    pub done: AtomicUsize,
    pub total: AtomicUsize,
    pub phase: Mutex<String>,
    pub logs: Mutex<Vec<String>>,
    pub finished: Mutex<Option<FinishInfo>>,
    pub shutdown_sent: AtomicBool,
}

pub struct FinishInfo {
    pub kind: RunKind,
    pub restart_required: bool,
}

impl RunState {
    pub fn new() -> Self {
        RunState {
            running: AtomicBool::new(false),
            kind: Mutex::new(None),
            done: AtomicUsize::new(0),
            total: AtomicUsize::new(0),
            phase: Mutex::new(String::new()),
            logs: Mutex::new(Vec::new()),
            finished: Mutex::new(None),
            shutdown_sent: AtomicBool::new(false),
        }
    }

    fn timestamp() -> String {
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let (h, m, s) = (secs / 3600 % 24, secs / 60 % 60, secs % 60);
        format!("{:02}:{:02}:{:02}", h, m, s)
    }

    /// Append a line to the in-memory log only. No files are written.
    pub fn log(&self, msg: &str) {
        let line = format!("[{}] {}", Self::timestamp(), msg);
        if let Ok(mut logs) = self.logs.lock() {
            logs.push(line);
            let len = logs.len();
            if len > 2000 {
                let drain = len - 2000;
                logs.drain(0..drain);
            }
        }
    }

    pub fn set_phase(&self, p: &str) {
        if let Ok(mut phase) = self.phase.lock() {
            *phase = p.to_string();
        }
    }

    pub fn reset_for(&self, kind: RunKind, total: usize) {
        self.running.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut k) = self.kind.lock() {
            *k = Some(kind);
        }
        self.done.store(0, std::sync::atomic::Ordering::SeqCst);
        self.total.store(total, std::sync::atomic::Ordering::SeqCst);
        self.shutdown_sent.store(false, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut f) = self.finished.lock() {
            *f = None;
        }
    }

    pub fn finish(&self, kind: RunKind, restart_required: bool) {
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut f) = self.finished.lock() {
            *f = Some(FinishInfo { kind, restart_required });
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn take_finished(&self) -> Option<FinishInfo> {
        self.finished.lock().ok().and_then(|mut g| g.take())
    }
}

pub type SharedRun = Arc<RunState>;
