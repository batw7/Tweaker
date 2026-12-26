use crate::util::ps;

#[derive(Clone, Default)]
pub struct SysInfo {
    pub pc_name: String,
    pub user: String,
    pub cpu: String,
    pub cores: String,
    pub threads: String,
    pub gpu: String,
    pub gpu_vram_gb: String,
    pub ram_total_gb: String,
    pub ram_free_gb: String,
    pub ram_speed_mhz: String,
    pub os: String,
    pub board: String,
    pub bios: String,
    pub uptime_hours: String,
    pub disk_total_gb: String,
    pub disk_free_gb: String,
    pub monitor_count: String,
    pub refresh_hz: String,
    pub ssd: bool,
    pub has_battery: bool,
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

fn nz(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() { "?".into() } else { t.to_string() }
}

/// Collect extended system information in a single PowerShell CIM batch (~10x faster).
/// Runs on a background thread; the UI shows a spinner until it completes.
pub fn collect() -> SysInfo {
    let mut i = SysInfo {
        pc_name: env("COMPUTERNAME"),
        user: env("USERNAME"),
        ..Default::default()
    };

    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$inv = [System.Globalization.CultureInfo]::InvariantCulture
$proc = Get-CimInstance Win32_Processor | Select-Object -First 1
$gpus = @(Get-CimInstance Win32_VideoController)
$cs = Get-CimInstance Win32_ComputerSystem
$os = Get-CimInstance Win32_OperatingSystem
$board = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$bios = Get-CimInstance Win32_BIOS | Select-Object -First 1
$vol = Get-Volume -DriveLetter C
$ramAvg = (Get-CimInstance Win32_PhysicalMemory | Measure-Object -Average ConfiguredClockSpeed).Average
$gpuVram = ($gpus | Measure-Object -Maximum AdapterRAM).Maximum
$gpuName = ($gpus | ForEach-Object Name) -join '; '
$refresh = ($gpus | Measure-Object -Maximum CurrentRefreshRate).Maximum
$mons = @(Get-CimInstance Win32_DesktopMonitor).Count
$ssd = @(Get-PhysicalDisk | Where-Object { $_.MediaType -eq 'SSD' }).Count -gt 0
$bat = @(Get-CimInstance Win32_Battery).Count -gt 0
$uptime = if ($os.LastBootUpTime) { [math]::Round(((Get-Date) - $os.LastBootUpTime).TotalHours, 1).ToString($inv) } else { '' }
$ramTot = if ($cs.TotalPhysicalMemory) { [math]::Round($cs.TotalPhysicalMemory / 1GB, 1).ToString($inv) } else { '' }
$ramFree = if ($os.FreePhysicalMemory) { [math]::Round($os.FreePhysicalMemory / 1MB, 1).ToString($inv) } else { '' }
$vram = if ($gpuVram) { [math]::Round($gpuVram / 1GB, 1).ToString($inv) } else { '' }
$dTot = if ($vol.Size) { [math]::Round($vol.Size / 1GB, 0).ToString($inv) } else { '' }
$dFree = if ($vol.SizeRemaining) { [math]::Round($vol.SizeRemaining / 1GB, 0).ToString($inv) } else { '' }
$lines = @(
  "cpu=$($proc.Name)"
  "cores=$($proc.NumberOfCores)"
  "threads=$($proc.NumberOfLogicalProcessors)"
  "gpu=$gpuName"
  "vram=$vram"
  "ram_total=$ramTot"
  "ram_free=$ramFree"
  "ram_speed=$ramAvg"
  "os=$($os.Caption) (build $($os.BuildNumber))"
  "board=$($board.Manufacturer) $($board.Product)"
  "bios=$($bios.Manufacturer) $($bios.SMBIOSBIOSVersion)"
  "uptime=$uptime"
  "disk_total=$dTot"
  "disk_free=$dFree"
  "monitors=$mons"
  "refresh=$refresh"
  "ssd=$ssd"
  "battery=$bat"
)
$lines -join "`n"
"#;

    let out = ps(script);
    for line in out.lines() {
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "cpu" => i.cpu = nz(v),
                "cores" => i.cores = nz(v),
                "threads" => i.threads = nz(v),
                "gpu" => i.gpu = nz(v),
                "vram" => i.gpu_vram_gb = nz(v),
                "ram_total" => i.ram_total_gb = nz(v),
                "ram_free" => i.ram_free_gb = nz(v),
                "ram_speed" => i.ram_speed_mhz = nz(v),
                "os" => i.os = nz(v),
                "board" => i.board = nz(v),
                "bios" => i.bios = nz(v),
                "uptime" => i.uptime_hours = nz(v),
                "disk_total" => i.disk_total_gb = nz(v),
                "disk_free" => i.disk_free_gb = nz(v),
                "monitors" => i.monitor_count = nz(v),
                "refresh" => i.refresh_hz = nz(v),
                "ssd" => i.ssd = v.trim().eq_ignore_ascii_case("true"),
                "battery" => i.has_battery = v.trim().eq_ignore_ascii_case("true"),
                _ => {}
            }
        }
    }

    i
}
