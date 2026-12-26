use crate::util::local_hms;
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Arc, Mutex};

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
    pub applied_count: usize,
    pub total_count: usize,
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

    /// Append a line with local wall-clock timestamp to the in-memory log.
    pub fn log(&self, msg: &str) {
        let line = format!("[{}] {}", local_hms(), msg);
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

    pub fn finish(
        &self,
        kind: RunKind,
        applied_count: usize,
        total_count: usize,
        restart_required: bool,
    ) {
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut f) = self.finished.lock() {
            *f = Some(FinishInfo {
                kind,
                applied_count,
                total_count,
                restart_required,
            });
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
