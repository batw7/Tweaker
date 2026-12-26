use crate::util::{cpu_times, memory_gb};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone)]
pub struct Snapshot {
    pub cpu_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
}

#[derive(Clone, Default)]
pub struct LiveStats {
    pub latest: Option<Snapshot>,
    pub cpu_hist: VecDeque<f32>,
    pub ram_hist: VecDeque<f32>,
}

impl LiveStats {
    fn push(&mut self, s: Snapshot) {
        self.latest = Some(s.clone());
        self.cpu_hist.push_back(s.cpu_pct);
        self.ram_hist
            .push_back(s.ram_used_gb / s.ram_total_gb.max(0.001) * 100.0);
        if self.cpu_hist.len() > 90 {
            self.cpu_hist.pop_front();
        }
        if self.ram_hist.len() > 90 {
            self.ram_hist.pop_front();
        }
    }
}

/// Zero-overhead background sampler using native Win32 APIs (no PowerShell spawning).
pub fn spawn_sampler(shared: Arc<Mutex<LiveStats>>) {
    std::thread::spawn(move || {
        let mut prev = cpu_times();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let cur = cpu_times();
            let cpu_pct = match (prev, cur) {
                (Some((pi, pk, pu)), Some((ci, ck, cu))) => {
                    let idle = ci.saturating_sub(pi) as f64;
                    let kernel = ck.saturating_sub(pk) as f64;
                    let user = cu.saturating_sub(pu) as f64;
                    // On Windows, kernel time includes idle time.
                    let total = kernel + user;
                    if total > 0.0 {
                        (((total - idle) / total) * 100.0).clamp(0.0, 100.0) as f32
                    } else {
                        0.0
                    }
                }
                _ => 0.0,
            };
            prev = cur;

            if let Some((used, total)) = memory_gb() {
                if let Ok(mut g) = shared.lock() {
                    g.push(Snapshot {
                        cpu_pct,
                        ram_used_gb: used,
                        ram_total_gb: total,
                    });
                }
            }
        }
    });
}
