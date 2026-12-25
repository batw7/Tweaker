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

fn nz(s: String) -> String {
    if s.trim().is_empty() { "?".into() } else { s.trim().to_string() }
}

/// Collect extended system information through PowerShell CIM queries.
/// Runs on a background thread; the UI shows a spinner until it completes.
pub fn collect() -> SysInfo {
    let mut i = SysInfo {
        pc_name: env("COMPUTERNAME"),
        user: env("USERNAME"),
        ..Default::default()
    };

    i.cpu = nz(ps("(Get-CimInstance Win32_Processor).Name"));
    i.cores = nz(ps("(Get-CimInstance Win32_Processor).NumberOfCores"));
    i.threads = nz(ps("(Get-CimInstance Win32_Processor).NumberOfLogicalProcessors"));
    i.gpu = nz(ps("((Get-CimInstance Win32_VideoController | ForEach-Object Name) -join '; ')"));
    i.gpu_vram_gb = nz(ps("[math]::Round(((Get-CimInstance Win32_VideoController | Measure-Object -Maximum AdapterRAM).Maximum)/1GB,1)"));
    i.ram_total_gb = nz(ps("[math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory/1GB,1)"));
    i.ram_free_gb = nz(ps("[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB,1)"));
    i.ram_speed_mhz = nz(ps("(Get-CimInstance Win32_PhysicalMemory | Measure-Object -Average ConfiguredClockSpeed).Average"));
    i.os = nz(ps(
        "(Get-CimInstance Win32_OperatingSystem).Caption + ' (build ' + (Get-CimInstance Win32_OperatingSystem).BuildNumber + ')'",
    ));
    i.board = nz(ps(
        "(Get-CimInstance Win32_BaseBoard).Manufacturer + ' ' + (Get-CimInstance Win32_BaseBoard).Product",
    ));
    i.bios = nz(ps(
        "(Get-CimInstance Win32_BIOS).Manufacturer + ' ' + (Get-CimInstance Win32_BIOS).SMBIOSBIOSVersion",
    ));
    i.uptime_hours = nz(ps(
        "[math]::Round(((Get-Date) - (Get-CimInstance Win32_OperatingSystem).LastBootUpTime).TotalHours,1)",
    ));
    i.disk_total_gb = nz(ps("[math]::Round((Get-Volume -DriveLetter C).Size/1GB,0)"));
    i.disk_free_gb = nz(ps("[math]::Round((Get-Volume -DriveLetter C).SizeRemaining/1GB,0)"));
    i.monitor_count = nz(ps("@(Get-CimInstance Win32_DesktopMonitor).Count"));
    i.refresh_hz = nz(ps("(Get-CimInstance Win32_VideoController | Measure-Object -Maximum CurrentRefreshRate).Maximum"));

    // Hardware profile signals for the recommended set.
    i.ssd = ps(
        "@(Get-PhysicalDisk | Where-Object { $_.MediaType -eq 'SSD' }).Count -gt 0",
    )
    .trim()
    .eq_ignore_ascii_case("true");
    i.has_battery = ps("(Get-CimInstance Win32_Battery).Count")
        .trim()
        .parse::<i32>()
        .map(|n| n > 0)
        .unwrap_or(false);

    i
}
