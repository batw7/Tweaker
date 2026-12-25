use crate::state::{Lang, SharedRun};
use crate::util::{ps, run_hidden};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Performance,
    Privacy,
    Interface,
    Services,
}

impl Category {
    pub fn title(&self, l: Lang) -> &'static str {
        match (self, l) {
            (Category::Performance, Lang::Tr) => "Performans / FPS",
            (Category::Performance, Lang::En) => "Performance / FPS",
            (Category::Privacy, Lang::Tr) => "Gizlilik",
            (Category::Privacy, Lang::En) => "Privacy",
            (Category::Interface, Lang::Tr) => "ArayÃ¼z",
            (Category::Interface, Lang::En) => "Interface",
            (Category::Services, Lang::Tr) => "Servisler",
            (Category::Services, Lang::En) => "Services",
        }
    }
}

#[derive(Clone)]
pub enum Op {
    Reg {
        key: &'static str,
        value: Option<&'static str>,
        dtype: &'static str,
        data: &'static str,
    },
    Service {
        name: &'static str,
        mode: &'static str,
    },
    Raw {
        program: &'static str,
        args: &'static [&'static str],
    },
}

#[derive(Clone)]
pub struct TweakDef {
    pub id: &'static str,
    pub category: Category,
    pub title_tr: &'static str,
    pub title_en: &'static str,
    pub desc_tr: &'static str,
    pub desc_en: &'static str,
    pub recommended: bool,
    pub ops: Vec<Op>,
}

impl TweakDef {
    pub fn title(&self, l: Lang) -> &'static str {
        if l == Lang::En { self.title_en } else { self.title_tr }
    }
    pub fn desc(&self, l: Lang) -> &'static str {
        if l == Lang::En { self.desc_en } else { self.desc_tr }
    }
    /// Best-effort "already applied?" probe based on the first op.
    pub fn applied(&self) -> Option<bool> {
        self.ops.first().and_then(op_applied)
    }
}

macro_rules! dw {
    ($k:expr, $v:expr, $d:expr) => {
        Op::Reg { key: $k, value: Some($v), dtype: "REG_DWORD", data: $d }
    };
}

macro_rules! sz {
    ($k:expr, $v:expr, $d:expr) => {
        Op::Reg { key: $k, value: Some($v), dtype: "REG_SZ", data: $d }
    };
}

macro_rules! svc {
    ($n:expr, $m:expr) => {
        Op::Service { name: $n, mode: $m }
    };
}

macro_rules! tweak {
    ($id:expr, $cat:expr, $ttr:expr, $ten:expr, $dtr:expr, $den:expr, $rec:expr, [$($op:expr),+ $(,)?]) => {
        TweakDef {
            id: $id,
            category: $cat,
            title_tr: $ttr,
            title_en: $ten,
            desc_tr: $dtr,
            desc_en: $den,
            recommended: $rec,
            ops: vec![$($op),+],
        }
    };
}

pub fn catalog() -> Vec<TweakDef> {
    use Category::{Interface, Performance, Privacy, Services};
    vec![
        tweak!("gamedvr", Performance, "Game DVR kapat", "Disable Game DVR",
            "Oyun kaydÄ± zinciri kapanÄ±r; girdi gecikmesi dÃ¼ÅŸer.", "Stops the background capture chain; lowers input lag.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "AppCaptureEnabled", "0"),
                dw!("HKCU\\Software\\Policies\\Microsoft\\Windows\\GameDVR", "AllowGameDVR", "0"),
            ]),
        tweak!("gamemode", Performance, "Oyun Modu aÃ§", "Enable Game Mode",
            "Oyun sÄ±rasÄ±nda kaynaklar oyuna yÃ¶nlendirilir.", "Directs resources to the game while playing.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\GameBar", "AllowAutoGameMode", "1"),
                dw!("HKCU\\Software\\Microsoft\\GameBar", "AutoGameModeEnabled", "1"),
            ]),
        tweak!("netthrottle", Performance, "AÄŸ kÄ±sÄ±tlamasÄ±nÄ± kaldÄ±r", "Remove network throttle",
            "MCMLS oyun yÃ¼kÃ¼nde aÄŸ paketlerini kÄ±sÄ±tlamaz.", "Stops MMCSS packet throttling under gaming load.",
            true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "NetworkThrottlingIndex", "4294967295"),
            ]),
        tweak!("sysresp", Performance, "Arka plan payÄ±nÄ± dÃ¼ÅŸÃ¼r", "Lower background share",
            "MCCLS arka plan payÄ±nÄ± %20'den %10'a indirir.", "Cuts MMCSS background share from 20% to 10%.",
            true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "SystemResponsiveness", "10"),
            ]),
        tweak!("prioritysep", Performance, "Ã–n plan Ã¶nceliÄŸi", "Boost foreground priority",
            "Ã–n plan uygulamalarÄ± kÄ±sa kuantumla Ã¶ne geÃ§er.", "Foreground apps get short-quantum priority boost.",
            true, [
                dw!("HKLM\\SYSTEM\\CurrentControlSet\\Control\\PriorityControl", "Win32PrioritySeparation", "38"),
            ]),
        tweak!("hags", Performance, "GPU zamanlamasÄ± (HAGS)", "GPU scheduling (HAGS)",
            "DonanÄ±m GPU zamanlamasÄ±; yeniden baÅŸlatma ister.", "Hardware-accelerated scheduling; requires restart.",
            false, [
                dw!("HKLM\\SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers", "HwSchMode", "2"),
            ]),
        tweak!("fse", Performance, "Tam ekran optimizasyonu kapat", "Disable FSO",
            "Tam ekran iyileÅŸtirmeleri kapatÄ±lÄ±r.", "Disables fullscreen optimizations.",
            false, [
                dw!("HKCU\\System\\GameConfigStore", "GameDVR_FSEBehaviorMode", "2"),
                dw!("HKCU\\System\\GameConfigStore", "GameDVR_HonorUserFSEBehavior", "1"),
            ]),
        tweak!("usbsuspend", Performance, "USB seÃ§ici askÄ± kapat", "Disable USB suspend",
            "Fare/kulaklÄ±k gecikmesinde payda azalma saÄŸlar.", "Reduces peripheral wake-up latency spikes.",
            false, [
                dw!("HKLM\\SYSTEM\\CurrentControlSet\\Control\\USB", "DisableSelectiveSuspend", "1"),
            ]),
        tweak!("powerplan", Performance, "YÃ¼ksek performans planÄ±", "High performance plan",
            "Saat hÄ±zlarÄ± kararlÄ±laÅŸÄ±r; pil Ã¶mrÃ¼nden feragat.", "Stable clocks; trades battery life.",
            false, [
                Op::Raw { program: "powercfg", args: &["/setactive", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"] },
            ]),
        tweak!("startupdelay", Performance, "BaÅŸlangÄ±Ã§ ertelemesi kaldÄ±r", "Remove startup delay",
            "BaÅŸlangÄ±Ã§ uygulamalarÄ±nÄ±n gecikmesi iptal olur.", "Cancels the startup app stagger delay.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Serialize", "StartupDelayInMSecs", "0"),
            ]),
        tweak!("menudelay", Performance, "MenÃ¼ gecikmesi sÄ±fÄ±rla", "Zero menu delay",
            "MenÃ¼ler 400 ms yerine anÄ±nda aÃ§Ä±lÄ±r.", "Menus open instantly instead of after 400 ms.",
            true, [
                sz!("HKCU\\Control Panel\\Desktop", "MenuShowDelay", "0"),
            ]),
        tweak!("hoverdelay", Performance, "Hover sÃ¼resini kÄ±salt", "Shorten hover delay",
            "AraÃ§ ipuÃ§larÄ± 400 ms yerine 10 ms'de Ã§Ä±kar.", "Tooltips appear in 10 ms instead of 400 ms.",
            false, [
                sz!("HKCU\\Control Panel\\Desktop", "MouseHoverTime", "10"),
            ]),
        tweak!("bgapps", Performance, "Arka plan uygulamalarÄ± kapat", "Block background apps",
            "UWP uygulamalarÄ± kapalÄ±yken Ã§alÄ±ÅŸamaz.", "UWP apps cannot run while closed.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\BackgroundAccessApplications", "GlobalUserDisabled", "1"),
            ]),
        tweak!("visualeffects", Performance, "AnimasyonlarÄ± azalt", "Reduce animations",
            "GÃ¶rsel efekt paketi performans moduna alÄ±nÄ±r.", "Switches visual effects pack to performance mode.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VisualEffects", "VisualFXSetting", "2"),
            ]),
        tweak!("minanimate", Performance, "Pencere animasyonlarÄ± kapat", "Disable window animations",
            "KÃ¼Ã§Ã¼lt/bÃ¼yÃ¼lt geÃ§iÅŸleri anÄ±nda tamamlanÄ±r.", "Minimize/restore transitions finish instantly.",
            false, [
                sz!("HKCU\\Control Panel\\Desktop\\WindowMetrics", "MinAnimate", "0"),
            ]),
        tweak!("taskbaranim", Interface, "GÃ¶rev Ã§ubuÄŸu animasyonu kapat", "Disable taskbar animation",
            "GÃ¶rev Ã§ubuÄŸu efektleri kapatÄ±lÄ±r.", "Removes taskbar slide effects.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarAnimations", "0"),
            ]),
        tweak!("mouseaccel", Performance, "Fare ivmesini kapat", "Disable mouse accel",
            "Ham fare hareketi; niÅŸan hassasiyeti artar.", "Raw pointer motion; improves aim precision.",
            true, [
                sz!("HKCU\\Control Panel\\Mouse", "MouseSpeed", "0"),
                sz!("HKCU\\Control Panel\\Mouse", "MouseThreshold1", "0"),
                sz!("HKCU\\Control Panel\\Mouse", "MouseThreshold2", "0"),
            ]),
        tweak!("firstlogon", Performance, "Ä°lk oturum animasyonu kapat", "Skip first-logon animation",
            "Yeni kurulum tanÄ±tÄ±m animasyonu atlanÄ±r.", "Skips the setup intro animation.",
            true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System", "EnableFirstLogonAnimation", "0"),
            ]),
        tweak!("gamestasks", Performance, "Oyun gorev onceligi (MCCLS)", "Game task priority (MCCLS)",
            "Oyunlara yuksek CPU/GPU zaman dilimi tahsis edilir.", "Gives games high CPU/GPU scheduling priority.",
            true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "GPU Priority", "8"),
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "Priority", "6"),
                sz!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "Scheduling Category", "High"),
                sz!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "SFIO Priority", "High"),
            ]),
        tweak!("fth", Performance, "Fault Tolerant Heap kapat", "Disable Fault Tolerant Heap",
            "Tekrar cosen programlari yavaslatican FTH katmani kapatilir.", "Turns off the FTH layer that slows repeat-crashing apps.",
            false, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Fth", "Enabled", "0"),
            ]),
        tweak!("ntfs", Performance, "NTFS erisim/8.3 yukunu kapat", "Reduce NTFS access/8.3 overhead",
            "fsutil ile last-access ve 8.3 kisa ad uretimi kapatilir.", "fsutil: disables last-access updates and 8.3 short names.",
            false, [
                Op::Raw { program: "fsutil", args: &["behavior", "set", "disablelastaccess", "1"] },
                Op::Raw { program: "fsutil", args: &["behavior", "set", "disable8dot3", "1"] },
            ]),        tweak!("telemetry", Privacy, "Telemetriyi kÄ±s", "Minimize telemetry",
            "TanÄ±lama toplama politikasÄ± en aza iner.", "Clamps diagnostics collection policy.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowTelemetry", "0"),
            ]),
        tweak!("telemetrysvc", Privacy, "Telemetri servisleri kapat", "Stop telemetry services",
            "DiagTrack ve WAP push servisleri durur.", "Stops DiagTrack and WAP push services.",
            true, [
                svc!("DiagTrack", "disabled"),
                svc!("dmwappushservice", "disabled"),
                svc!("diagnosticshub.standardcollector.service", "demand"),
            ]),
        tweak!("adid", Privacy, "Reklam kimliÄŸi kapat", "Disable ad ID",
            "KiÅŸiselleÅŸtirilmiÅŸ reklam takibi iptal olur.", "Opts out of personalized ad tracking.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "Enabled", "0"),
            ]),
        tweak!("activity", Privacy, "Etkinlik geÃ§miÅŸi kapat", "Disable activity feed",
            "Zaman Ã§izelgesi verisi toplanmaz.", "Timeline data is no longer collected.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "EnableActivityFeed", "0"),
            ]),
        tweak!("feedback", Privacy, "Anket istemleri kapat", "Silence feedback prompts",
            "'Deneyiminizi puanlayÄ±n' balonlarÄ± kapanÄ±r.", "Removes rating balloon prompts.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Siuf\\Rules", "NumberOfSIUFInPeriod", "0"),
            ]),
        tweak!("bing", Privacy, "Web aramasÄ±nÄ± kapat", "Disable web search",
            "BaÅŸlat aramasÄ± Bing'e Ã§Ä±kmaz.", "Start menu search stops querying Bing.",
            true, [
                dw!("HKCU\\Software\\Policies\\Microsoft\\Windows\\Explorer", "DisableSearchBoxSuggestions", "1"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search", "BingSearchEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search", "CortanaConsent", "0"),
            ]),
        tweak!("location", Privacy, "Konumu reddet", "Deny location",
            "Uygulama konum eriÅŸimi topluca kapanÄ±r.", "Revokes app location access globally.",
            false, [
                sz!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location", "Value", "Deny"),
            ]),
        tweak!("appconsent", Privacy, "Hesap/tanilama izinlerini reddet", "Deny account/diagnostics consent",
            "Hesap bilgisi ve uygulama tanilama izinleri Deny olur.", "Sets account info and app diagnostics consent to Deny.",
            true, [
                sz!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\userAccountInformation", "Value", "Deny"),
                sz!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\appDiagnostics", "Value", "Deny"),
            ]),
        tweak!("launchtrack", Privacy, "Uygulama baslatma takibini kapat", "Disable app launch tracking",
            "Baslat/arama siralamasi icin baslatma takibi durur.", "Stops ranking Start/search by app launch history.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Start_TrackProgs", "0"),
            ]),
        tweak!("tailored", Privacy, "Kisisellestirilmis deneyimi kapat", "Disable tailored experiences",
            "Tanilama verisiyle kisisellestirilmis oneriler kapanir.", "Disables diagnostic-data tailored tips.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", "0"),
            ]),
        tweak!("inputtele", Privacy, "Girdi telemetrisini kapat", "Disable input telemetry",
            "Yazma/murekkep verisi toplanmaz.", "Stops typing/inking data collection.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\InputPersonalization", "RestrictImplicitInkCollection", "1"),
                dw!("HKCU\\Software\\Microsoft\\InputPersonalization", "RestrictImplicitTextCollection", "1"),
                dw!("HKCU\\Software\\Microsoft\\InputPersonalization\\TrainedDataStore", "HarvestContacts", "0"),
            ]),
        tweak!("onlinespeech", Privacy, "Cevrimici konusma tanimayi kapat", "Disable online speech",
            "Ses verisi Microsoft servisine gonderilmez.", "Keeps voice data off Microsoft's speech service.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Speech_OneCore\\Settings\\OnlineSpeechPrivacy", "HasAccepted", "0"),
            ]),
        tweak!("findmydevice", Privacy, "Cihazimi Bul'u kapat", "Disable Find My Device",
            "Konum kapali olsa bile kapali kalan politika uygulanir.", "Documented policy keeps it off even with location back on.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\FindMyDevice", "AllowFindMyDevice", "0"),
            ]),
        tweak!("weblang", Privacy, "Dil listesi erisimini kapat", "Opt out of language list access",
            "Siteler Windows dil listesini okuyamaz.", "Sites can no longer read the Windows language list.",
            true, [
                dw!("HKCU\\Control Panel\\International\\User Profile", "HttpAcceptLanguageOptOut", "1"),
            ]),
        tweak!("werdisable", Privacy, "Hata Raporlama gonderimini kapat", "Disable error reporting uploads",
            "Cosme raporlari Microsoft'a gonderilmez.", "Crash reports are no longer uploaded.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\Windows Error Reporting", "Disabled", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\Windows Error Reporting", "DontShowUI", "1"),
            ]),
        tweak!("ceip", Privacy, "CEIP katilimini kapat", "Disable CEIP",
            "Musteri Deneyimi Programi verisi gonderilmez.", "Opts out of the Customer Experience Improvement Program.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\SQMClient\\Windows", "CEIPEnable", "0"),
            ]),
        tweak!("clipcloud", Privacy, "Pano bulut esitlemesini kapat", "Disable clipboard cloud sync",
            "Windows+V yerel pano gecmisi calismaya devam eder.", "Local Win+V clipboard history still works.",
            false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "AllowCrossDeviceClipboard", "0"),
            ]),
        tweak!("settingsync", Privacy, "Ayar esitlemesini kapat", "Disable settings sync",
            "Tema/parola/erisilebilirlik ayarlari hesaba yuklenmez.", "Windows settings stop syncing to the Microsoft account.",
            false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\SettingSync", "DisableSettingSync", "2"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\SettingSync", "DisableSettingSyncUserOverride", "1"),
            ]),
        tweak!("recallai", Privacy, "Recall/AI analizini kapat", "Disable Recall/AI analysis",
            "Ekran anlik goruntulerini ve AI analizini durdurur.", "Stops Recall snapshots and AI data analysis.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsAI", "DisableAIDataAnalysis", "1"),
            ]),
        tweak!("msaccounts", Privacy, "Yeni Microsoft hesabi eklemeyi engelle", "Block adding Microsoft accounts",
            "Yerel hesap kullanimini zorunlu kilar; uygulama oturumlari etkilenmez.", "Enforces local accounts; app sign-ins still work.",
            false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "NoConnectedUser", "3"),
            ]),
        tweak!("spotlight", Privacy, "Kilit ekrani Spotlight'u kapat", "Disable lock screen Spotlight",
            "Donen duvar kagidi ve istemleri kapanir.", "Stops rotating lock screen content and its prompts.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "RotatingLockScreenEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "RotatingLockScreenOverlayEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-353694Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-353696Enabled", "0"),
            ]),
        tweak!("cloudcontent", Privacy, "Bulut icerik/reklam politikalari", "Cloud content/ad policies",
            "Yumusak inis, Spotlight ozellikleri ve tuketici onerileri kapanir.", "Disables soft landing, spotlight features and consumer content.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableSoftLanding", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableWindowsSpotlightFeatures", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableConsumerFeatures", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableCloudOptimizedContent", "1"),
            ]),
        tweak!("storeauto", Privacy, "Magaza otomatik guncellemeyi kapat", "Disable Store auto-updates",
            "Uygulama guncellemeleri sen onaylayinca iner.", "Store apps update only when you allow.",
            false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\WindowsStore", "AutoDownload", "2"),
            ]),        tweak!("classicmenu", Interface, "Klasik saÄŸ tÄ±k menÃ¼", "Classic context menu",
            "Tam menÃ¼ tek adÄ±mda aÃ§Ä±lÄ±r.", "Full menu opens in one step.",
            false, [
                Op::Reg { key: "HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32", value: None, dtype: "REG_SZ", data: "" },
            ]),
        tweak!("widgets", Interface, "Widget'larÄ± kaldÄ±r", "Remove widgets",
            "Haber/hava dÃ¼ÄŸmesi gÃ¶rev Ã§ubuÄŸundan Ã§Ä±kar.", "Removes news/weather button from taskbar.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarDa", "0"),
            ]),
        tweak!("taskbarleft", Interface, "GÃ¶rev Ã§ubuÄŸu sola", "Taskbar to left",
            "Simgeler klasik konuma taÅŸÄ±nÄ±r.", "Moves icons to the classic corner.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarAl", "0"),
            ]),
        tweak!("searchboxicon", Interface, "Arama kutusunu simge yap", "Search box to icon",
            "GeniÅŸ kutu tek simgeye iner.", "Shrinks the wide box into an icon.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search", "SearchboxTaskbarMode", "1"),
            ]),
        tweak!("suggestions", Interface, "Ã–nerileri kapat", "Disable suggestions",
            "BaÅŸlat/Store reklam ve sessiz kurulumlar kapanÄ±r.", "Kills Start/Store ads and silent installs.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "ContentDeliveryAllowed", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SilentInstalledAppsEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SystemPaneSuggestionsEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338388Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338389Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338393Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338394Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-310093Enabled", "0"),
            ]),
        tweak!("stickykeys", Interface, "YapÄ±ÅŸkan tuÅŸ uyarÄ±sÄ± kapat", "Silence sticky keys",
            "Shift x5 istem penceresi Ã§Ä±kmaz.", "No more prompt after five Shift presses.",
            true, [
                sz!("HKCU\\Control Panel\\Accessibility\\StickyKeys", "Flags", "501"),
            ]),
        tweak!("edgebackground", Interface, "Edge arka planÄ± kapat", "Stop Edge background",
            "Edge kapalÄ±yken Ã§alÄ±ÅŸmaya devam etmez.", "Edge stops lingering after close.",
            true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge", "BackgroundModeEnabled", "0"),
            ]),
        tweak!("fileext", Interface, "Uzantilari ve gizli dosyalari goster", "Show extensions and hidden files",
            "Explorer tum uzantilari ve gizli dosyalari gosterir.", "Explorer reveals extensions and hidden files.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideFileExt", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Hidden", "1"),
            ]),
        tweak!("compactmode", Interface, "Explorer kompakt gorunum", "Explorer compact mode",
            "Liste satir aralari daralir.", "Tighter Explorer row spacing.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "UseCompactMode", "1"),
            ]),
        tweak!("openthispc", Interface, "Explorer Bu PC ile acilsin", "Explorer opens to This PC",
            "Acilis sayfasi Hizli Erisim yerine Bu PC olur.", "Replaces Quick Access with This PC as the start page.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "LaunchTo", "1"),
            ]),
        tweak!("taskviewhide", Interface, "Gorev Gorunumu dugmesini gizle", "Hide Task View button",
            "Windows+Tab kisayolu calismaya devam eder.", "Win+Tab keeps working.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "ShowTaskViewButton", "0"),
            ]),
        tweak!("chatbutton", Interface, "Sohbet dugmesini kaldir", "Remove Chat button",
            "Gorev cubugundaki Teams/Chat dugmesi kaybolur.", "Removes the taskbar Teams/Chat button.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarMn", "0"),
            ]),
        tweak!("endtaskmenu", Interface, "Sag tikta Gorevi sonlandir ekle", "Add End task to taskbar menu",
            "Uygulamaya sag tiklayip direkt sonlandirabilirsin.", "Right-click an app to end it instantly.",
            true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarEndTask", "1"),
            ]),
        tweak!("transparency", Interface, "Seffaflik efektlerini kapat", "Disable transparency effects",
            "Kaplamalar opaklasir; hafif GPU tasarrufu saglar.", "Opaque surfaces; small GPU saving.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "EnableTransparency", "0"),
            ]),
        tweak!("darktheme", Interface, "Sistem temasini karanlik yap", "Force dark system theme",
            "Uygulama ve sistem temasi karanliga sabitlenir.", "Pins apps and system to the dark theme.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "SystemUsesLightTheme", "0"),
            ]),
        tweak!("aeroshake", Interface, "Aero Shake'i kapat", "Disable Aero Shake",
            "Pencere sallayarak kucultme davranisi kapanir.", "Stops shake-to-minimize behavior.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "DisallowShaking", "1"),
            ]),
        tweak!("trackdocs", Interface, "Son dosya takibini kapat", "Disable recent docs tracking",
            "Baslat ve hizli erisim son ogeleti listelemez.", "Start/Quick Access stop listing recent items.",
            false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Start_TrackDocs", "0"),
            ]),        tweak!("svc-remote-registry", Services, "Uzak kayÄ±t defteri kapat", "Disable Remote Registry",
            "AÄŸdan kayÄ±t eriÅŸimi; masaÃ¼stÃ¼nde gereksiz.", "Remote registry access; unused on desktops.",
            true, [svc!("RemoteRegistry", "disabled")]),
        tweak!("svc-retail-demo", Services, "Demo modu kapat", "Disable retail demo",
            "MaÄŸaza demo servisi kaldÄ±rÄ±lÄ±r.", "Removes store demo service.",
            true, [svc!("RetailDemo", "disabled")]),
        tweak!("svc-fax", Services, "Faks kapat", "Disable fax",
            "Faks gÃ¶nderimi kullanÄ±lmÄ±yorsa kapalÄ± kalabilir.", "Safe unless you send faxes.",
            true, [svc!("Fax", "disabled")]),
        tweak!("svc-maps", Services, "Haritalar manuel", "Maps to manual",
            "Harita indirme servisi istenince baÅŸlar.", "Map download starts on demand.",
            true, [svc!("MapsBroker", "demand")]),
        tweak!("svc-wer", Services, "Hata raporlama manuel", "WER to manual",
            "Hata rapor servisi gerektiÄŸinde Ã§alÄ±ÅŸÄ±r.", "Error reporting runs only when needed.",
            true, [svc!("WerSvc", "demand")]),
        tweak!("svc-sysmain", Services, "SysMain manuel", "SysMain to manual",
            "Ã–n yÃ¼kleme kapanÄ±r; SSD'de gÃ¼venli.", "Disables prefetching; safe on SSDs.",
            false, [svc!("SysMain", "demand")]),
        tweak!("svc-printnotify", Services, "YazdÄ±rma kÃ¶prÃ¼sÃ¼ manuel", "Print bridge manual",
            "YazÄ±cÄ± yoksa uygula; zincir bozulmaz.", "Apply only without printers.",
            false, [svc!("PrintNotify", "demand")]),
        tweak!("svc-xbox", Services, "Xbox servisleri manuel", "Xbox services manual",
            "Xbox kimlik/kayÄ±t servisleri istenince baÅŸlar.", "Xbox identity/save services start on demand.",
            false, [
                svc!("XblAuthManager", "demand"),
                svc!("XblGameSave", "demand"),
                svc!("XboxGipSvc", "demand"),
                svc!("XboxNetApiSvc", "demand"),
            ]),
        tweak!("svc-bluetooth", Services, "Bluetooth manuel", "Bluetooth manual",
            "BT aygÄ±tÄ±n yoksa uygula.", "Apply when no BT peripherals are used.",
            false, [svc!("bthserv", "demand")]),
        tweak!("svc-wmp-network", Services, "Medya paylaÅŸÄ±mÄ± kapat", "Disable media sharing",
            "DLNA aÄŸ paylaÅŸÄ±m servisi devre dÄ±ÅŸÄ± kalÄ±r.", "Disables the DLNA network sharing service.",
            true, [svc!("WMPNetworkSvc", "disabled")]),
        tweak!("svc-wmi-perf", Services, "WMI adaptÃ¶rÃ¼ manuel", "WMI adapter manual",
            "Performans kÃ¶prÃ¼sÃ¼ yalnÄ±z sorguda baÅŸlar.", "Perf adapter starts only on queries.",
            true, [svc!("wmiApSrv", "demand")]),
        tweak!("svc-touch-keyboard", Services, "Dokunmatik klavye manuel", "Touch keyboard manual",
            "Tablet paneli; dokunmatik yoksa gereksiz.", "Tablet panel; useless without touch.",
            false, [svc!("TabletInputService", "demand")]),
        tweak!("svc-cdpsvc", Services, "Telefon BaÄŸlantÄ±sÄ± servisi manuel", "Phone Link service manual",
            "Telefon eÅŸitleme kullanmÄ±yorsan uygula.", "Apply unless you use Phone Link.",
            false, [svc!("CDPSvc", "demand")]),
        tweak!("svc-wsearch", Services, "Arama indekslemeyi manuele al", "Search indexing to manual",
            "BaÅŸlat aramasÄ± ilk kullanÄ±mda yavaÅŸlayabilir.", "Start-menu search may lag on first use.",
            false, [svc!("WSearch", "demand")]),
        tweak!("svc-spooler", Services, "YazdÄ±rma kuyruÄŸunu manuele al", "Print spooler manual",
            "YazÄ±cÄ± kullanmÄ±yorsan uygula.", "Apply when no printers are used.",
            false, [svc!("Spooler", "demand")]),
        tweak!("svc-netdisc", Services, "AÄŸ keÅŸfi servislerini manuele al", "Network discovery to manual",
            "Yerel aÄŸda cihaz/paylaÅŸÄ±m keÅŸfi ilk istekte baÅŸlar.", "LAN discovery starts on first request.",
            false, [
                svc!("SSDPSRV", "demand"),
                svc!("upnphost", "demand"),
            ]),
        tweak!("svc-wdi", Services, "TanÄ±lama servislerini manuele al", "Diagnostics services manual",
            "Wdi tanÄ±lama servisleri yalnÄ±zca istekte Ã§alÄ±ÅŸÄ±r.", "Wdi diagnostics run only on request.",
            false, [
                svc!("WdiServiceHost", "demand"),
                svc!("WdiSystemHost", "demand"),
            ]),
        tweak!("svc-wpn", Services, "Push bildirim servisini manuele al", "Push notifications manual",
            "Sistem ve uygulama bildirimleri gecikebilir.", "System/app notifications may be delayed.",
            false, [svc!("WpnService", "demand")]),
    ]
}

// ---------------------------------------------------------------------------
// Presets
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Gamer,
    Privacy,
    Minimal,
}

impl Preset {
    pub fn ids(&self) -> &'static [&'static str] {
        match self {
            Preset::Gamer => &[
                "gamedvr", "gamemode", "netthrottle", "sysresp", "prioritysep",
                "mouseaccel", "fse", "menudelay", "bgapps",
            ],
            Preset::Privacy => &[
                "telemetry", "telemetrysvc", "adid", "activity", "feedback",
                "bing", "location", "suggestions",
            ],
            Preset::Minimal => &[
                "gamedvr", "menudelay", "startupdelay", "telemetry",
            ],
        }
    }
}

pub fn recommended_ids() -> Vec<&'static str> {
    catalog()
        .iter()
        .filter(|t| t.recommended)
        .map(|t| t.id)
        .collect()
}

/// Hardware-aware recommended set: base recommendations plus conditional
/// tweaks chosen from SSD / battery / GPU vendor signals.
pub fn recommended_ids_hw(ssd: bool, has_battery: bool, gpu: &str) -> (Vec<&'static str>, Vec<String>) {
    let mut ids = recommended_ids();
    let mut notes = Vec::new();
    if ssd {
        ids.push("svc-sysmain");
        notes.push("SSD algilandi: SysMain eklendi".into());
    }
    if !has_battery {
        ids.push("powerplan");
        notes.push("Masaustu sistem algilandi: guc plani eklendi".into());
    }
    let g = gpu.to_ascii_uppercase();
    if g.contains("NVIDIA") || g.contains("AMD") || g.contains("RADEON") {
        ids.push("hags");
        notes.push("Ayri GPU algilandi: HAGS eklendi".into());
    }
    (ids, notes)
}

// ---------------------------------------------------------------------------
// Status probes / undo bookkeeping
// ---------------------------------------------------------------------------

fn last_token(s: &str) -> String {
    s.split_whitespace().last().unwrap_or("").to_string()
}

fn reg_query(op_key: &str, value: Option<&str>) -> Option<String> {
    let mut args = vec!["query".to_string(), op_key.to_string()];
    match value {
        Some(v) => {
            args.push("/v".into());
            args.push(v.to_string());
        }
        None => args.push("/ve".into()),
    }
    let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let out = run_hidden("reg", &refs).ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

fn svc_start(name: &str) -> Option<String> {
    let out = run_hidden("sc", &["qc", name]).ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    for line in text.lines() {
        if line.to_ascii_uppercase().contains("START_TYPE") {
            let up = line.to_ascii_uppercase();
            if up.contains("AUTO_START") { return Some("auto".into()); }
            if up.contains("DEMAND_START") { return Some("demand".into()); }
            if up.contains("DISABLED") { return Some("disabled".into()); }
        }
    }
    None
}

fn op_applied(op: &Op) -> Option<bool> {
    match op {
        Op::Reg { key, value, data, .. } => {
            let q = reg_query(key, *value)?;
            let cur = last_token(&q);
            Some(cur.eq_ignore_ascii_case(data.trim()))
        }
        Op::Service { name, mode } => {
            let cur = svc_start(name)?;
            Some(cur.eq_ignore_ascii_case(mode))
        }
        Op::Raw { program, args } => {
            if *program != "powercfg" { return None; }
            let out = run_hidden("powercfg", &["/getactivescheme"]).ok()?;
            let text = String::from_utf8_lossy(&out.stdout).to_string();
            Some(text.contains(args.get(1).copied().unwrap_or("")))
        }
    }
}

#[derive(Clone)]
pub enum UndoOp {
    Reg {
        key: &'static str,
        value: Option<&'static str>,
        existed: bool,
        orig: String,
    },
    Service {
        name: &'static str,
        orig_start: String,
    },
}

pub type UndoLog = Arc<Mutex<Vec<UndoOp>>>;

fn capture_undo(op: &Op) -> Option<UndoOp> {
    match op {
        Op::Reg { key, value, .. } => match reg_query(key, *value) {
            Some(q) => Some(UndoOp::Reg {
                key: *key,
                value: *value,
                existed: true,
                orig: last_token(&q),
            }),
            None => Some(UndoOp::Reg {
                key: *key,
                value: *value,
                existed: false,
                orig: String::new(),
            }),
        },
        Op::Service { name, .. } => {
            let orig = svc_start(name).unwrap_or_else(|| "demand".into());
            Some(UndoOp::Service { name: *name, orig_start: orig })
        }
        Op::Raw { .. } => None,
    }
}

fn reg_args(op: &Op) -> Option<Vec<String>> {
    if let Op::Reg { key, value, dtype, data } = op {
        let mut args = vec!["add".to_string(), key.to_string()];
        match value {
            Some(v) => {
                args.push("/v".into());
                args.push(v.to_string());
            }
            None => args.push("/ve".into()),
        }
        args.push("/t".into());
        args.push(dtype.to_string());
        args.push("/d".into());
        args.push(data.to_string());
        args.push("/f".into());
        Some(args)
    } else {
        None
    }
}

fn describe(op: &Op) -> String {
    match op {
        Op::Reg { key, value, dtype, data } => format!(
            "reg add {} [/{}] ({}) = {}",
            key,
            value.unwrap_or("default"),
            dtype,
            data
        ),
        Op::Service { name, mode } => format!("sc config {} start= {}", name, mode),
        Op::Raw { program, args } => format!("{} {}", program, args.join(" ")),
    }
}

fn run_op(run: &SharedRun, op: &Op, undo: &UndoLog) -> bool {
    let undo_entry = capture_undo(op);
    let (program, args): (String, Vec<String>) = match op {
        Op::Reg { .. } => ("reg".to_string(), reg_args(op).unwrap()),
        Op::Service { name, mode } => {
            let _ = run_hidden("sc", &["stop", name]);
            let mode = mode.to_string();
            (
                "sc".to_string(),
                vec!["config".into(), name.to_string(), format!("start= {}", mode)],
            )
        }
        Op::Raw { program, args } => (
            program.to_string(),
            args.iter().map(|s| s.to_string()).collect(),
        ),
    };

    let argrefs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    run.log(&format!("> {}", describe(op)));
    match run_hidden(&program, &argrefs) {
        Ok(out) => {
            if out.status.success() {
                run.log("[OK] applied");
                if let Some(u) = undo_entry {
                    if let Ok(mut g) = undo.lock() {
                        g.push(u);
                    }
                }
                true
            } else {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                run.log(&format!(
                    "[UYARI] failed: {}",
                    if err.is_empty() { "unknown error" } else { &err }
                ));
                false
            }
        }
        Err(e) => {
            run.log(&format!("[HATA] could not run: {}", e));
            false
        }
    }
}

fn apply_undo(run: &SharedRun, u: &UndoOp) -> bool {
    match u {
        UndoOp::Reg { key, value, existed, orig } => {
            if *existed {
                let dtype = if orig.parse::<i64>().is_ok() { "REG_DWORD" } else { "REG_SZ" };
                let mut args = vec!["add".to_string(), key.to_string()];
                match value {
                    Some(v) => {
                        args.push("/v".into());
                        args.push(v.to_string());
                    }
                    None => args.push("/ve".into()),
                }
                args.push("/t".into());
                args.push(dtype.into());
                args.push("/d".into());
                args.push(orig.clone());
                args.push("/f".into());
                let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
                run.log(&format!("> undo reg add {} = {}", key, orig));
                run_hidden("reg", &refs)
                    .map(|o| o.status.success())
                    .unwrap_or(false)
            } else {
                let mut args = vec!["delete".to_string(), key.to_string()];
                match value {
                    Some(v) => {
                        args.push("/v".into());
                        args.push(v.to_string());
                    }
                    None => args.push("/ve".into()),
                }
                args.push("/f".into());
                let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
                run.log(&format!("> undo reg delete {} (value did not exist)", key));
                run_hidden("reg", &refs)
                    .map(|o| o.status.success())
                    .unwrap_or(false)
            }
        }
        UndoOp::Service { name, orig_start } => {
            let start = orig_start.to_string();
            run.log(&format!("> undo sc config {} start= {}", name, start));
            run_hidden(
                "sc",
                &["config", name, &format!("start= {}", start)],
            )
            .map(|o| o.status.success())
            .unwrap_or(false)
        }
    }
}

fn create_restore_point(run: &SharedRun) {
    run.log("Checkpoint-Computer (restore point)...");
    match crate::util::run_hidden(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "Checkpoint-Computer -Description 'Neverours Tweaker' -RestorePointType MODIFY_SETTINGS",
        ],
    ) {
        Ok(o) if o.status.success() => run.log("[OK] restore point created"),
        _ => run.log("[UYARI] restore point unavailable (24h limit); tweaks remain individually reversible."),
    }
}

pub fn run_tweaks(run: SharedRun, selected: Vec<TweakDef>, lang: Lang, undo: UndoLog) {
    let total = selected.len();
    std::thread::spawn(move || {
        run.reset_for(crate::state::RunKind::Tweaks, total);
        let banner = if lang == Lang::En {
            "=== Neverours Tweaker v1.0 - tweak run started ==="
        } else {
            "=== Neverours Tweaker v1.0 - tweak turu basladi ==="
        };
        run.log(banner);
        create_restore_point(&run);

        let mut applied = 0usize;
        for (i, t) in selected.iter().enumerate() {
            run.set_phase(&format!("({}/{}) {}", i + 1, total, t.title(lang)));
            run.log(&format!("--- {} ---", t.title(lang)));
            let ok = t
                .ops
                .iter()
                .map(|op| run_op(&run, op, &undo))
                .filter(|b| *b)
                .count();
            if ok == t.ops.len() {
                applied += 1;
            }
            run.done.store(i + 1, std::sync::atomic::Ordering::SeqCst);
        }

        run.log(&format!(
            "=== Done: {}/{} tweak(s) applied ===",
            applied, total
        ));
        run.finish(crate::state::RunKind::Tweaks, true);
    });
}

pub fn run_undo(run: SharedRun, undo: UndoLog, lang: Lang) {
    let entries: Vec<UndoOp> = undo.lock().map(|g| g.clone()).unwrap_or_default();
    let total = entries.len();
    std::thread::spawn(move || {
        run.reset_for(crate::state::RunKind::Undo, total.max(1));
        run.log(if lang == Lang::En {
            "=== Neverours Tweaker v1.0 - undo run started ==="
        } else {
            "=== Neverours Tweaker v1.0 - geri alma turu basladi ==="
        });
        let mut ok = 0usize;
        for (i, u) in entries.iter().enumerate() {
            run.set_phase(&format!("({}/{}) geri aliniyor", i + 1, total));
            if apply_undo(&run, u) {
                ok += 1;
            }
            run.done.store(i + 1, std::sync::atomic::Ordering::SeqCst);
        }
        if let Ok(mut g) = undo.lock() {
            g.clear();
        }
        run.log(&format!("=== Done: {}/{} undo(s) ===", ok, total));
        run.finish(crate::state::RunKind::Undo, true);
    });
}

/// Headless preset apply for silent CLI mode (--apply-preset gamer|privacy|minimal).
pub fn apply_preset_headless(preset: Preset) -> i32 {
    let ids = preset.ids();
    let defs: Vec<TweakDef> = catalog()
        .into_iter()
        .filter(|t| ids.contains(&t.id))
        .collect();
    let mut undo: Vec<UndoOp> = Vec::new();
    let mut applied = 0usize;
    println!(
        "Neverours Tweaker v1.0 headless preset ({}) - {} tweaks",
        match preset {
            Preset::Gamer => "gamer",
            Preset::Privacy => "privacy",
            Preset::Minimal => "minimal",
        },
        defs.len()
    );
    for t in &defs {
        println!("--- {} ---", t.title(Lang::Tr));
        let mut all_ok = true;
        for op in &t.ops {
            if let Some(u) = capture_undo(op) {
                undo.push(u);
            }
            let (program, args): (String, Vec<String>) = match op {
                Op::Reg { .. } => ("reg".to_string(), reg_args(op).unwrap()),
                Op::Service { name, mode } => {
                    let _ = run_hidden("sc", &["stop", name]);
                    let mode = mode.to_string();
                    (
                        "sc".to_string(),
                        vec!["config".into(), name.to_string(), format!("start= {}", mode)],
                    )
                }
                Op::Raw { program, args } => (
                    program.to_string(),
                    args.iter().map(|s| s.to_string()).collect(),
                ),
            };
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            println!("> {}", describe(op));
            match run_hidden(&program, &refs) {
                Ok(o) if o.status.success() => println!("[OK]"),
                _ => {
                    println!("[FAIL]");
                    all_ok = false;
                }
            }
        }
        if all_ok {
            applied += 1;
        }
    }
    println!("Done: {}/{} applied. Undo entries kept in-session only.", applied, defs.len());
    0
}

/// Simple helper for external modules needing PowerShell output.
#[allow(dead_code)]
pub fn probe(cmd: &str) -> String {
    ps(cmd)
}
