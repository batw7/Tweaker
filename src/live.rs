use crate::util::ps;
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
        self.ram_hist.push_back(s.ram_used_gb / s.ram_total_gb.max(0.001) * 100.0);
        if self.cpu_hist.len() > 90 {
            self.cpu_hist.pop_front();
        }
        if self.ram_hist.len() > 90 {
            self.ram_hist.pop_front();
        }
    }
}

fn read_snapshot() -> Option<Snapshot> {
    // Locale-safe: PowerShell may emit decimal commas (tr-TR), normalize to '.'.
    let norm = |v: String| v.trim().replace(',', ".");
    let cpu_probe = norm(ps("(Get-CimInstance Win32_Processor).LoadPercentage"));
    let cpu: f32 = match cpu_probe.parse() {
        Ok(v) => v,
        Err(_) => norm(ps(
            "(Get-CimInstance Win32_Processor | Measure-Object -Average LoadPercentage).Average",
        ))
        .parse()
        .unwrap_or(0.0),
    };
    let total: f32 = norm(ps("[math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory/1GB,1)")).parse().ok()?;
    let free: f32 = norm(ps("[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB,1)")).parse().ok()?;
    Some(Snapshot {
        cpu_pct: cpu,
        ram_used_gb: (total - free).max(0.0),
        ram_total_gb: total,
    })
}

/// Background sampler: one PowerShell probe per second, forever.
pub fn spawn_sampler(shared: Arc<Mutex<LiveStats>>) {
    std::thread::spawn(move || loop {
        if let Some(s) = read_snapshot() {
            if let Ok(mut g) = shared.lock() {
                g.push(s);
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    });
}
