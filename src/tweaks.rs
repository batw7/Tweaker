use crate::state::{Lang, RunKind, SharedRun};
use crate::util::{load_config_file, ps, run_hidden, save_config_file};
use std::sync::{Arc, Mutex};

const UNDO_FILE: &str = "undo.json";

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
            (Category::Interface, Lang::Tr) => "Arayüz",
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
    pub win11_only: bool,
    pub restart_pc: bool,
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
    ($id:expr, $cat:expr, $ttr:expr, $ten:expr, $dtr:expr, $den:expr, $rec:expr, $w11:expr, $rpc:expr, [$($op:expr),+ $(,)?]) => {
        TweakDef {
            id: $id,
            category: $cat,
            title_tr: $ttr,
            title_en: $ten,
            desc_tr: $dtr,
            desc_en: $den,
            recommended: $rec,
            win11_only: $w11,
            restart_pc: $rpc,
            ops: vec![$($op),+],
        }
    };
}

pub fn catalog() -> Vec<TweakDef> {
    use Category::{Interface, Performance, Privacy, Services};
    vec![
        // -------------------------------------------------------------------
        // Performance / FPS (20)
        // -------------------------------------------------------------------
        tweak!("gamedvr", Performance, "Game DVR kapat", "Disable Game DVR",
            "Oyun kaydı zinciri kapanır; girdi gecikmesi düşer.", "Stops the background capture chain; lowers input lag.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "AppCaptureEnabled", "0"),
                dw!("HKCU\\Software\\Policies\\Microsoft\\Windows\\GameDVR", "AllowGameDVR", "0"),
            ]),
        tweak!("gamemode", Performance, "Oyun Modu aç", "Enable Game Mode",
            "Oyun sırasında kaynaklar oyuna yönlendirilir.", "Directs resources to the game while playing.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\GameBar", "AllowAutoGameMode", "1"),
                dw!("HKCU\\Software\\Microsoft\\GameBar", "AutoGameModeEnabled", "1"),
            ]),
        tweak!("netthrottle", Performance, "Ağ kısıtlamasını kaldır", "Remove network throttle",
            "MMCSS oyun yükünde ağ paketlerini kısıtlamaz.", "Stops MMCSS packet throttling under gaming load.",
            true, false, true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "NetworkThrottlingIndex", "4294967295"),
            ]),
        tweak!("sysresp", Performance, "Arka plan payını düşür", "Lower background share",
            "MMCSS arka plan payını %20'den %10'a indirir.", "Cuts MMCSS background share from 20% to 10%.",
            true, false, true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "SystemResponsiveness", "10"),
            ]),
        tweak!("prioritysep", Performance, "Ön plan önceliği", "Boost foreground priority",
            "Ön plan uygulamaları kısa kuantumla öne geçer.", "Foreground apps get short-quantum priority boost.",
            true, false, true, [
                dw!("HKLM\\SYSTEM\\CurrentControlSet\\Control\\PriorityControl", "Win32PrioritySeparation", "38"),
            ]),
        tweak!("hags", Performance, "GPU zamanlaması (HAGS)", "GPU scheduling (HAGS)",
            "Donanım hızlandırmalı GPU zamanlaması; yeniden başlatma ister.", "Hardware-accelerated GPU scheduling; requires restart.",
            false, false, true, [
                dw!("HKLM\\SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers", "HwSchMode", "2"),
            ]),
        tweak!("fse", Performance, "Tam ekran optimizasyonu kapat", "Disable FSO",
            "Tam ekran iyileştirmeleri kapatılır.", "Disables fullscreen optimizations.",
            false, false, false, [
                dw!("HKCU\\System\\GameConfigStore", "GameDVR_FSEBehaviorMode", "2"),
                dw!("HKCU\\System\\GameConfigStore", "GameDVR_HonorUserFSEBehaviorMode", "1"),
            ]),
        tweak!("usbsuspend", Performance, "USB seçici askı kapat", "Disable USB suspend",
            "Fare/kulaklık gecikmesinde sıçramaları azaltır.", "Reduces peripheral wake-up latency spikes.",
            false, false, true, [
                dw!("HKLM\\SYSTEM\\CurrentControlSet\\Control\\USB", "DisableSelectiveSuspend", "1"),
            ]),
        tweak!("powerplan", Performance, "Yüksek performans planı", "High performance plan",
            "Saat hızları kararlılaşır; pil ömründen feragat eder.", "Stable clocks; trades battery life.",
            false, false, false, [
                Op::Raw { program: "powercfg", args: &["/setactive", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"] },
            ]),
        tweak!("startupdelay", Performance, "Başlangıç ertelemesini kaldır", "Remove startup delay",
            "Başlangıç uygulamalarının gecikmesi iptal olur.", "Cancels the startup app stagger delay.",
            true, false, true, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Serialize", "StartupDelayInMSecs", "0"),
            ]),
        tweak!("menudelay", Performance, "Menü gecikmesini sıfırla", "Zero menu delay",
            "Menüler 400 ms yerine anında açılır.", "Menus open instantly instead of after 400 ms.",
            true, false, false, [
                sz!("HKCU\\Control Panel\\Desktop", "MenuShowDelay", "0"),
            ]),
        tweak!("hoverdelay", Performance, "Hover süresini kısalt", "Shorten hover delay",
            "Araç ipuçları 400 ms yerine 10 ms'de çıkar.", "Tooltips appear in 10 ms instead of 400 ms.",
            false, false, false, [
                sz!("HKCU\\Control Panel\\Desktop", "MouseHoverTime", "10"),
            ]),
        tweak!("bgapps", Performance, "Arka plan uygulamaları kapat", "Block background apps",
            "UWP uygulamaları kapalıyken çalışamaz.", "UWP apps cannot run while closed.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\BackgroundAccessApplications", "GlobalUserDisabled", "1"),
            ]),
        tweak!("visualeffects", Performance, "Animasyonları azalt", "Reduce animations",
            "Görsel efekt paketi performans moduna alınır.", "Switches visual effects pack to performance mode.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VisualEffects", "VisualFXSetting", "2"),
            ]),
        tweak!("minanimate", Performance, "Pencere animasyonları kapat", "Disable window animations",
            "Küçült/büyült geçişleri anında tamamlanır.", "Minimize/restore transitions finish instantly.",
            false, false, false, [
                sz!("HKCU\\Control Panel\\Desktop\\WindowMetrics", "MinAnimate", "0"),
            ]),
        tweak!("mouseaccel", Performance, "Fare ivmesini kapat", "Disable mouse accel",
            "Ham fare hareketi; nişan hassasiyeti artar.", "Raw pointer motion; improves aim precision.",
            true, false, true, [
                sz!("HKCU\\Control Panel\\Mouse", "MouseSpeed", "0"),
                sz!("HKCU\\Control Panel\\Mouse", "MouseThreshold1", "0"),
                sz!("HKCU\\Control Panel\\Mouse", "MouseThreshold2", "0"),
            ]),
        tweak!("firstlogon", Performance, "İlk oturum animasyonu kapat", "Skip first-logon animation",
            "Yeni kurulum tanıtım animasyonu atlanır.", "Skips the setup intro animation.",
            true, false, false, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System", "EnableFirstLogonAnimation", "0"),
            ]),
        tweak!("gamestasks", Performance, "Oyun görev önceliği (MMCSS)", "Game task priority (MMCSS)",
            "Oyunlara yüksek CPU/GPU zaman dilimi tahsis edilir.", "Gives games high CPU/GPU scheduling priority.",
            true, false, true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "GPU Priority", "8"),
                dw!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "Priority", "6"),
                sz!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "Scheduling Category", "High"),
                sz!("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games", "SFIO Priority", "High"),
            ]),
        tweak!("fth", Performance, "Fault Tolerant Heap kapat", "Disable Fault Tolerant Heap",
            "Tekrar çöken programları yavaşlatan FTH katmanı kapatılır.", "Turns off the FTH layer that slows repeat-crashing apps.",
            false, false, true, [
                dw!("HKLM\\SOFTWARE\\Microsoft\\Fth", "Enabled", "0"),
            ]),

        // -------------------------------------------------------------------
        // Privacy (23)
        // -------------------------------------------------------------------
        tweak!("telemetry", Privacy, "Telemetriyi kıs", "Minimize telemetry",
            "Tanılama toplama politikası en aza iner. (Home/Pro'da 1 seviyesine çekilir.)", "Clamps diagnostics collection policy. (Home/Pro clamps to 1.)",
            true, false, true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowTelemetry", "0"),
            ]),
        tweak!("telemetrysvc", Privacy, "Telemetri servisleri kapat", "Stop telemetry services",
            "DiagTrack ve WAP push servisleri durur.", "Stops DiagTrack and WAP push services.",
            true, false, false, [
                svc!("DiagTrack", "disabled"),
                svc!("dmwappushservice", "disabled"),
                svc!("diagnosticshub.standardcollector.service", "demand"),
            ]),
        tweak!("adid", Privacy, "Reklam kimliği kapat", "Disable ad ID",
            "Kişiselleştirilmiş reklam takibi iptal olur.", "Opts out of personalized ad tracking.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "Enabled", "0"),
            ]),
        tweak!("activity", Privacy, "Etkinlik geçmişi kapat", "Disable activity feed",
            "Zaman çizelgesi verisi toplanmaz.", "Timeline data is no longer collected.",
            true, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "EnableActivityFeed", "0"),
            ]),
        tweak!("feedback", Privacy, "Anket istemleri kapat", "Silence feedback prompts",
            "'Deneyiminizi puanlayın' balonları kapanır.", "Removes rating balloon prompts.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Siuf\\Rules", "NumberOfSIUFInPeriod", "0"),
            ]),
        tweak!("bing", Privacy, "Web aramasını kapat", "Disable web search",
            "Başlat araması Bing'e çıkmaz.", "Start menu search stops querying Bing.",
            true, false, false, [
                dw!("HKCU\\Software\\Policies\\Microsoft\\Windows\\Explorer", "DisableSearchBoxSuggestions", "1"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search", "BingSearchEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search", "CortanaConsent", "0"),
            ]),
        tweak!("location", Privacy, "Konumu reddet", "Deny location",
            "Uygulama konum erişimi topluca kapanır.", "Revokes app location access globally.",
            false, false, false, [
                sz!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location", "Value", "Deny"),
            ]),
        tweak!("appconsent", Privacy, "Hesap/tanılama izinlerini reddet", "Deny account/diagnostics consent",
            "Hesap bilgisi ve uygulama tanılama izinleri Deny olur.", "Sets account info and app diagnostics consent to Deny.",
            true, false, false, [
                sz!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\userAccountInformation", "Value", "Deny"),
                sz!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\appDiagnostics", "Value", "Deny"),
            ]),
        tweak!("launchtrack", Privacy, "Uygulama başlatma takibini kapat", "Disable app launch tracking",
            "Başlat/arama sıralaması için başlatma takibi durur.", "Stops ranking Start/search by app launch history.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Start_TrackProgs", "0"),
            ]),
        tweak!("tailored", Privacy, "Kişiselleştirilmiş deneyimi kapat", "Disable tailored experiences",
            "Tanılama verisiyle kişiselleştirilmiş öneriler kapanır.", "Disables diagnostic-data tailored tips.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", "0"),
            ]),
        tweak!("inputtele", Privacy, "Girdi telemetrisini kapat", "Disable input telemetry",
            "Yazma/mürekkep verisi toplanmaz.", "Stops typing/inking data collection.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\InputPersonalization", "RestrictImplicitInkCollection", "1"),
                dw!("HKCU\\Software\\Microsoft\\InputPersonalization", "RestrictImplicitTextCollection", "1"),
                dw!("HKCU\\Software\\Microsoft\\InputPersonalization\\TrainedDataStore", "HarvestContacts", "0"),
            ]),
        tweak!("onlinespeech", Privacy, "Çevrimiçi konuşma tanımayı kapat", "Disable online speech",
            "Ses verisi Microsoft servisine gönderilmez.", "Keeps voice data off Microsoft's speech service.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Speech_OneCore\\Settings\\OnlineSpeechPrivacy", "HasAccepted", "0"),
            ]),
        tweak!("findmydevice", Privacy, "Cihazımı Bul'u kapat", "Disable Find My Device",
            "Konum kapalı olsa bile kapalı kalan politika uygulanır.", "Documented policy keeps it off even with location back on.",
            true, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\FindMyDevice", "AllowFindMyDevice", "0"),
            ]),
        tweak!("weblang", Privacy, "Dil listesi erişimini kapat", "Opt out of language list access",
            "Siteler Windows dil listesini okuyamaz.", "Sites can no longer read the Windows language list.",
            true, false, false, [
                dw!("HKCU\\Control Panel\\International\\User Profile", "HttpAcceptLanguageOptOut", "1"),
            ]),
        tweak!("werdisable", Privacy, "Hata Raporlama gönderimini kapat", "Disable error reporting uploads",
            "Çökme raporları Microsoft'a gönderilmez.", "Crash reports are no longer uploaded.",
            true, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\Windows Error Reporting", "Disabled", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\Windows Error Reporting", "DontShowUI", "1"),
            ]),
        tweak!("ceip", Privacy, "CEIP katılımını kapat", "Disable CEIP",
            "Müşteri Deneyimi Programı verisi gönderilmez.", "Opts out of the Customer Experience Improvement Program.",
            true, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\SQMClient\\Windows", "CEIPEnable", "0"),
            ]),
        tweak!("clipcloud", Privacy, "Pano bulut eşitlemesini kapat", "Disable clipboard cloud sync",
            "Windows+V yerel pano geçmişi çalışmaya devam eder.", "Local Win+V clipboard history still works.",
            false, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "AllowCrossDeviceClipboard", "0"),
            ]),
        tweak!("settingsync", Privacy, "Ayar eşitlemesini kapat", "Disable settings sync",
            "Tema/parola/erişilebilirlik ayarları hesaba yüklenmez.", "Windows settings stop syncing to the Microsoft account.",
            false, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\SettingSync", "DisableSettingSync", "2"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\SettingSync", "DisableSettingSyncUserOverride", "1"),
            ]),
        tweak!("recallai", Privacy, "Recall/AI analizini kapat", "Disable Recall/AI analysis",
            "Ekran anlık görüntülerini ve AI analizini durdurur (Win11).", "Stops Recall snapshots and AI data analysis (Win11).",
            true, true, true, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsAI", "DisableAIDataAnalysis", "1"),
            ]),
        tweak!("spotlight", Privacy, "Kilit ekranı Spotlight'u kapat", "Disable lock screen Spotlight",
            "Dönen duvar kağıdı ve istemleri kapanır.", "Stops rotating lock screen content and its prompts.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "RotatingLockScreenEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "RotatingLockScreenOverlayEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-353694Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-353696Enabled", "0"),
            ]),
        tweak!("cloudcontent", Privacy, "Bulut içerik/reklam politikaları", "Cloud content/ad policies",
            "Yumuşak iniş, Spotlight özellikleri ve tüketici önerileri kapanır.", "Disables soft landing, spotlight features and consumer content.",
            true, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableSoftLanding", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableWindowsSpotlightFeatures", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableConsumerFeatures", "1"),
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableCloudOptimizedContent", "1"),
            ]),
        tweak!("storeauto", Privacy, "Mağaza otomatik güncellemeyi kapat", "Disable Store auto-updates",
            "Uygulama güncellemeleri sen onaylayınca iner.", "Store apps update only when you allow.",
            false, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\WindowsStore", "AutoDownload", "2"),
            ]),

        // -------------------------------------------------------------------
        // Interface (18)
        // -------------------------------------------------------------------
        tweak!("taskbaranim", Interface, "Görev çubuğu animasyonu kapat", "Disable taskbar animation",
            "Görev çubuğu efektleri kapatılır.", "Removes taskbar slide effects.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarAnimations", "0"),
            ]),
        tweak!("classicmenu", Interface, "Klasik sağ tık menü", "Classic context menu",
            "Tam menü tek adımda açılır (Win11).", "Full menu opens in one step (Win11).",
            false, true, false, [
                Op::Reg {
                    key: "HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32",
                    value: None,
                    dtype: "REG_SZ",
                    data: "",
                },
            ]),
        tweak!("widgets", Interface, "Widget'ları kaldır", "Remove widgets",
            "Haber/hava düğmesi görev çubuğundan çıkar (Win11).", "Removes news/weather button from taskbar (Win11).",
            true, true, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarDa", "0"),
            ]),
        tweak!("taskbarleft", Interface, "Görev çubuğu sola", "Taskbar to left",
            "Simgeler klasik konuma taşınır (Win11).", "Moves icons to the classic corner (Win11).",
            false, true, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarAl", "0"),
            ]),
        tweak!("searchboxicon", Interface, "Arama kutusunu simge yap", "Search box to icon",
            "Geniş kutu tek simgeye iner.", "Shrinks the wide box into an icon.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search", "SearchboxTaskbarMode", "1"),
            ]),
        tweak!("suggestions", Interface, "Önerileri kapat", "Disable suggestions",
            "Başlat/Store reklam ve sessiz kurulumlar kapanır.", "Kills Start/Store ads and silent installs.",
            true, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "ContentDeliveryAllowed", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SilentInstalledAppsEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SystemPaneSuggestionsEnabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338388Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338389Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338393Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-338394Enabled", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "SubscribedContent-310093Enabled", "0"),
            ]),
        tweak!("stickykeys", Interface, "Yapışkan tuş uyarısı kapat", "Silence sticky keys",
            "Shift×5 istem penceresi çıkmaz (standart değer: 506).", "No more prompt after five Shift presses (value: 506).",
            true, false, false, [
                sz!("HKCU\\Control Panel\\Accessibility\\StickyKeys", "Flags", "506"),
            ]),
        tweak!("edgebackground", Interface, "Edge arka planı kapat", "Stop Edge background",
            "Edge kapalıyken çalışmaya devam etmez.", "Edge stops lingering after close.",
            true, false, false, [
                dw!("HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge", "BackgroundModeEnabled", "0"),
            ]),
        tweak!("fileext", Interface, "Uzantıları ve gizli dosyaları göster", "Show extensions and hidden files",
            "Explorer tüm uzantıları ve gizli dosyaları gösterir.", "Explorer reveals extensions and hidden files.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideFileExt", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Hidden", "1"),
            ]),
        tweak!("compactmode", Interface, "Explorer kompakt görünüm", "Explorer compact mode",
            "Liste satır araları daralır (Win11).", "Tighter Explorer row spacing (Win11).",
            false, true, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "UseCompactMode", "1"),
            ]),
        tweak!("openthispc", Interface, "Explorer Bu PC ile açılsın", "Explorer opens to This PC",
            "Açılış sayfası Hızlı Erişim yerine Bu PC olur.", "Replaces Quick Access with This PC as the start page.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "LaunchTo", "1"),
            ]),
        tweak!("taskviewhide", Interface, "Görev Görünümü düğmesini gizle", "Hide Task View button",
            "Windows+Tab kısayolu çalışmaya devam eder.", "Win+Tab keeps working.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "ShowTaskViewButton", "0"),
            ]),
        tweak!("chatbutton", Interface, "Sohbet düğmesini kaldır", "Remove Chat button",
            "Görev çubuğundaki Teams/Chat düğmesi kaybolur (Win11).", "Removes the taskbar Teams/Chat button (Win11).",
            true, true, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarMn", "0"),
            ]),
        tweak!("endtaskmenu", Interface, "Sağ tıkta Görevi sonlandır ekle", "Add End task to taskbar menu",
            "Uygulamaya sağ tıklayıp direkt sonlandırabilirsin (Win11).", "Right-click an app to end it instantly (Win11).",
            true, true, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarEndTask", "1"),
            ]),
        tweak!("transparency", Interface, "Şeffaflık efektlerini kapat", "Disable transparency effects",
            "Kaplamalar opaklaşır; hafif GPU tasarrufu sağlar.", "Opaque surfaces; small GPU saving.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "EnableTransparency", "0"),
            ]),
        tweak!("darktheme", Interface, "Sistem temasını karanlık yap", "Force dark system theme",
            "Uygulama ve sistem teması karanlığa sabitlenir.", "Pins apps and system to the dark theme.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme", "0"),
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "SystemUsesLightTheme", "0"),
            ]),
        tweak!("aeroshake", Interface, "Aero Shake'i kapat", "Disable Aero Shake",
            "Pencere sallayarak küçültme davranışı kapanır.", "Stops shake-to-minimize behavior.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "DisallowShaking", "1"),
            ]),
        tweak!("trackdocs", Interface, "Son dosya takibini kapat", "Disable recent docs tracking",
            "Başlat ve hızlı erişim son öğeleri listelemez.", "Start/Quick Access stop listing recent items.",
            false, false, false, [
                dw!("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Start_TrackDocs", "0"),
            ]),

        // -------------------------------------------------------------------
        // Services (18)
        // -------------------------------------------------------------------
        tweak!("svc-remote-registry", Services, "Uzak kayıt defteri kapat", "Disable Remote Registry",
            "Ağdan kayıt erişimi; masaüstünde gereksiz.", "Remote registry access; unused on desktops.",
            true, false, false, [svc!("RemoteRegistry", "disabled")]),
        tweak!("svc-retail-demo", Services, "Demo modu kapat", "Disable retail demo",
            "Mağaza demo servisi devre dışı bırakılır.", "Disables the store demo service.",
            true, false, false, [svc!("RetailDemo", "disabled")]),
        tweak!("svc-fax", Services, "Faks kapat", "Disable fax",
            "Faks gönderimi kullanılmıyorsa kapalı kalabilir.", "Safe unless you send faxes.",
            true, false, false, [svc!("Fax", "disabled")]),
        tweak!("svc-maps", Services, "Haritalar manuel", "Maps to manual",
            "Harita indirme servisi istenince başlar.", "Map download starts on demand.",
            true, false, false, [svc!("MapsBroker", "demand")]),
        tweak!("svc-wer", Services, "Hata raporlama manuel", "WER to manual",
            "Hata rapor servisi gerektiğinde çalışır.", "Error reporting runs only when needed.",
            true, false, false, [svc!("WerSvc", "demand")]),
        tweak!("svc-sysmain", Services, "SysMain manuel", "SysMain to manual",
            "Ön yükleme kapanır; SSD'de güvenli.", "Disables prefetching; safe on SSDs.",
            false, false, false, [svc!("SysMain", "demand")]),
        tweak!("svc-printnotify", Services, "Yazdırma köprüsü manuel", "Print bridge manual",
            "Yazıcı yoksa uygula; yazdırma zinciri bozulmaz.", "Apply only without printers.",
            false, false, false, [svc!("PrintNotify", "demand")]),
        tweak!("svc-xbox", Services, "Xbox servisleri manuel", "Xbox services manual",
            "Xbox kimlik/kayıt servisleri istenince başlar.", "Xbox identity/save services start on demand.",
            false, false, false, [
                svc!("XblAuthManager", "demand"),
                svc!("XblGameSave", "demand"),
                svc!("XboxGipSvc", "demand"),
                svc!("XboxNetApiSvc", "demand"),
            ]),
        tweak!("svc-bluetooth", Services, "Bluetooth manuel", "Bluetooth manual",
            "BT aygıtın yoksa uygula.", "Apply when no BT peripherals are used.",
            false, false, false, [svc!("bthserv", "demand")]),
        tweak!("svc-wmp-network", Services, "Medya paylaşımı kapat", "Disable media sharing",
            "DLNA ağ paylaşım servisi devre dışı kalır.", "Disables the DLNA network sharing service.",
            true, false, false, [svc!("WMPNetworkSvc", "disabled")]),
        tweak!("svc-wmi-perf", Services, "WMI adaptörü manuel", "WMI adapter manual",
            "Performans köprüsü yalnız sorguda başlar.", "Perf adapter starts only on queries.",
            true, false, false, [svc!("wmiApSrv", "demand")]),
        tweak!("svc-touch-keyboard", Services, "Dokunmatik klavye manuel", "Touch keyboard manual",
            "Tablet paneli; dokunmatik yoksa gereksiz (Win10/11 21H2).", "Tablet panel; useless without touch (Win10/11 21H2).",
            false, false, false, [svc!("TabletInputService", "demand")]),
        tweak!("svc-cdpsvc", Services, "Telefon Bağlantısı servisi manuel", "Phone Link service manual",
            "Telefon eşitleme kullanmıyorsan uygula.", "Apply unless you use Phone Link.",
            false, false, false, [svc!("CDPSvc", "demand")]),
        tweak!("svc-wsearch", Services, "Arama indekslemeyi manuele al", "Search indexing to manual",
            "Başlat araması ilk kullanımda yavaşlayabilir.", "Start-menu search may lag on first use.",
            false, false, false, [svc!("WSearch", "demand")]),
        tweak!("svc-spooler", Services, "Yazdırma kuyruğunu manuele al", "Print spooler manual",
            "Yazıcı kullanmıyorsan uygula.", "Apply when no printers are used.",
            false, false, false, [svc!("Spooler", "demand")]),
        tweak!("svc-netdisc", Services, "Ağ keşfi servislerini manuele al", "Network discovery to manual",
            "Yerel ağda cihaz/paylaşım keşfi ilk istekte başlar.", "LAN discovery starts on first request.",
            false, false, false, [
                svc!("SSDPSRV", "demand"),
                svc!("upnphost", "demand"),
            ]),
        tweak!("svc-wdi", Services, "Tanılama servislerini manuele al", "Diagnostics services manual",
            "WDI tanılama servisleri yalnızca istekte çalışır.", "WDI diagnostics run only on request.",
            false, false, false, [
                svc!("WdiServiceHost", "demand"),
                svc!("WdiSystemHost", "demand"),
            ]),
        tweak!("svc-wpn", Services, "Push bildirim servisini manuele al", "Push notifications manual",
            "Sistem ve uygulama bildirimleri gecikebilir.", "System/app notifications may be delayed.",
            false, false, false, [svc!("WpnService", "demand")]),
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
        notes.push("SSD algılandı: SysMain eklendi".into());
    }
    if !has_battery {
        ids.push("powerplan");
        notes.push("Masaüstü sistem algılandı: güç planı eklendi".into());
    }
    let g = gpu.to_ascii_uppercase();
    if g.contains("NVIDIA") || g.contains("AMD") || g.contains("RADEON") {
        ids.push("hags");
        notes.push("Ayrık GPU algılandı: HAGS eklendi".into());
    }
    (ids, notes)
}

// ---------------------------------------------------------------------------
// Registry / Service parsing & status probes
// ---------------------------------------------------------------------------

/// Parse a `reg query` line into `(dtype, data)`, preserving spaces in REG_SZ.
fn reg_query_parsed(op_key: &str, value: Option<&str>) -> Option<(String, String)> {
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
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let types = [
        "REG_DWORD",
        "REG_QWORD",
        "REG_EXPAND_SZ",
        "REG_MULTI_SZ",
        "REG_BINARY",
        "REG_SZ",
    ];
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("HKEY_") || trimmed.starts_with("HK") {
            continue;
        }
        for t in types {
            if let Some(idx) = trimmed.find(t) {
                let after = trimmed[idx + t.len()..].trim();
                return Some((t.to_string(), after.to_string()));
            }
        }
    }
    None
}

fn parse_dword_u64(s: &str) -> Option<u64> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()
    } else {
        t.parse::<u64>().ok()
    }
}

fn svc_info(name: &str) -> Option<(String, bool)> {
    let out = run_hidden("sc", &["qc", name]).ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut start = None;
    for line in text.lines() {
        let up = line.to_ascii_uppercase();
        if up.contains("START_TYPE") {
            if up.contains("AUTO_START") {
                start = Some("auto".into());
            } else if up.contains("DEMAND_START") {
                start = Some("demand".into());
            } else if up.contains("DISABLED") {
                start = Some("disabled".into());
            }
        }
    }
    let mode = start?;
    let running = run_hidden("sc", &["query", name])
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_ascii_uppercase().contains("RUNNING"))
        .unwrap_or(false);
    Some((mode, running))
}

fn active_power_scheme_guid() -> Option<String> {
    let out = run_hidden("powercfg", &["/getactivescheme"]).ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    // Format: "Power Scheme GUID: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx  (...)"
    text.split_whitespace()
        .find(|tok| tok.len() == 36 && tok.chars().filter(|c| *c == '-').count() == 4)
        .map(|s| s.to_string())
}

fn op_applied(op: &Op) -> Option<bool> {
    match op {
        Op::Reg { key, value, dtype, data } => {
            let (cur_type, cur_val) = reg_query_parsed(key, *value)?;
            if *dtype == "REG_DWORD" || cur_type == "REG_DWORD" {
                let a = parse_dword_u64(&cur_val)?;
                let b = parse_dword_u64(data)?;
                Some(a == b)
            } else {
                Some(cur_val.trim().eq_ignore_ascii_case(data.trim()))
            }
        }
        Op::Service { name, mode } => {
            let (cur, _running) = svc_info(name)?;
            Some(cur.eq_ignore_ascii_case(mode))
        }
        Op::Raw { program, args } => {
            if *program == "powercfg" {
                let guid = active_power_scheme_guid()?;
                return Some(guid.eq_ignore_ascii_case(args.get(1).copied().unwrap_or("")));
            }
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Reversible Undo Log (in-memory + persistent JSON in %APPDATA%)
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub enum UndoOp {
    Reg {
        key: String,
        value: Option<String>,
        existed: bool,
        dtype: String,
        orig: String,
    },
    Service {
        name: String,
        orig_start: String,
        orig_running: bool,
    },
    Raw {
        program: String,
        args: Vec<String>,
    },
}

pub type UndoLog = Arc<Mutex<Vec<UndoOp>>>;

fn capture_undo(op: &Op) -> Option<UndoOp> {
    match op {
        Op::Reg { key, value, .. } => match reg_query_parsed(key, *value) {
            Some((dtype, orig)) => Some(UndoOp::Reg {
                key: (*key).to_string(),
                value: value.map(|s| s.to_string()),
                existed: true,
                dtype,
                orig,
            }),
            None => Some(UndoOp::Reg {
                key: (*key).to_string(),
                value: value.map(|s| s.to_string()),
                existed: false,
                dtype: String::new(),
                orig: String::new(),
            }),
        },
        Op::Service { name, .. } => {
            let (orig_start, orig_running) = svc_info(name)?;
            Some(UndoOp::Service {
                name: (*name).to_string(),
                orig_start,
                orig_running,
            })
        }
        Op::Raw { program, args } => {
            if *program == "powercfg" {
                let prev = active_power_scheme_guid()?;
                return Some(UndoOp::Raw {
                    program: "powercfg".into(),
                    args: vec!["/setactive".into(), prev],
                });
            }
            None
        }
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
            "reg add {} [{}] ({}) = {}",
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
    // Check if service exists on this Windows build before attempting changes.
    if let Op::Service { name, .. } = op {
        if svc_info(name).is_none() {
            run.log(&format!(
                "[UYARI] service '{}' not found on this Windows version - skipped",
                name
            ));
            return false;
        }
    }

    let undo_entry = capture_undo(op);
    let (program, args): (String, Vec<String>) = match op {
        Op::Reg { .. } => ("reg".to_string(), reg_args(op).unwrap()),
        Op::Service { name, mode } => {
            let _ = run_hidden("sc", &["stop", name]);
            (
                "sc".to_string(),
                // CRITICAL FIX: "start=" and mode MUST be separate arguments for sc.exe!
                vec!["config".into(), name.to_string(), "start=".into(), mode.to_string()],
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
        Ok(out) if out.status.success() => {
            run.log("[OK] applied");
            if let Some(u) = undo_entry {
                if let Ok(mut g) = undo.lock() {
                    g.push(u);
                }
            }
            true
        }
        Ok(out) => {
            // Modern Standby fallback for powercfg High Performance plan.
            if let Op::Raw { program: "powercfg", args: raw_args } = op {
                if raw_args.len() == 2 && raw_args[0] == "/setactive" {
                    let _ = run_hidden("powercfg", &["-duplicatescheme", raw_args[1]]);
                    if let Ok(retry) = run_hidden("powercfg", &["/setactive", raw_args[1]]) {
                        if retry.status.success() {
                            run.log("[OK] applied (after duplicating power scheme)");
                            if let Some(u) = undo_entry {
                                if let Ok(mut g) = undo.lock() {
                                    g.push(u);
                                }
                            }
                            return true;
                        }
                    }
                }
            }
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let outp = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let detail = if !err.is_empty() {
                err
            } else if !outp.is_empty() {
                outp
            } else {
                "unknown error".into()
            };
            run.log(&format!("[UYARI] failed: {}", detail));
            false
        }
        Err(e) => {
            run.log(&format!("[HATA] could not run: {}", e));
            false
        }
    }
}

fn apply_undo(run: &SharedRun, u: &UndoOp) -> bool {
    match u {
        UndoOp::Reg { key, value, existed, dtype, orig } => {
            if *existed {
                let effective_type = if dtype.is_empty() { "REG_SZ" } else { dtype.as_str() };
                // Normalize hex REG_DWORD string cleanly for reg add.
                let effective_val = if effective_type == "REG_DWORD" {
                    parse_dword_u64(orig)
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| orig.clone())
                } else {
                    orig.clone()
                };
                let mut args = vec!["add".to_string(), key.clone()];
                match value {
                    Some(v) => {
                        args.push("/v".into());
                        args.push(v.clone());
                    }
                    None => args.push("/ve".into()),
                }
                args.push("/t".into());
                args.push(effective_type.into());
                args.push("/d".into());
                args.push(effective_val.clone());
                args.push("/f".into());
                let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
                run.log(&format!("> undo reg add {} ({}) = {}", key, effective_type, effective_val));
                run_hidden("reg", &refs)
                    .map(|o| o.status.success())
                    .unwrap_or(false)
            } else {
                // Special case: classic context menu CLSID key cleanup.
                if value.is_none() && key.contains("{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}") {
                    let parent = "HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
                    run.log(&format!("> undo reg delete {} /f", parent));
                    return run_hidden("reg", &["delete", parent, "/f"])
                        .map(|o| o.status.success())
                        .unwrap_or(false);
                }
                let mut args = vec!["delete".to_string(), key.clone()];
                match value {
                    Some(v) => {
                        args.push("/v".into());
                        args.push(v.clone());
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
        UndoOp::Service { name, orig_start, orig_running } => {
            run.log(&format!("> undo sc config {} start= {}", name, orig_start));
            // CRITICAL FIX: separate "start=" and mode arguments!
            let ok = run_hidden("sc", &["config", name, "start=", orig_start])
                .map(|o| o.status.success())
                .unwrap_or(false);
            if ok && *orig_running {
                run.log(&format!("> undo sc start {}", name));
                let _ = run_hidden("sc", &["start", name]);
            }
            ok
        }
        UndoOp::Raw { program, args } => {
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            run.log(&format!("> undo {} {}", program, args.join(" ")));
            run_hidden(program, &refs)
                .map(|o| o.status.success())
                .unwrap_or(false)
        }
    }
}

// ---------------------------------------------------------------------------
// Minimal line-escaped persistent undo storage (zero external crates)
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn save_undo_log(undo: &UndoLog) {
    let entries = match undo.lock() {
        Ok(g) => g.clone(),
        Err(_) => return,
    };
    let mut lines = Vec::with_capacity(entries.len());
    for e in entries {
        match e {
            UndoOp::Reg { key, value, existed, dtype, orig } => {
                let has_val = if value.is_some() { "1" } else { "0" };
                let val_str = value.unwrap_or_default();
                let ex_str = if existed { "1" } else { "0" };
                lines.push(format!(
                    "REG\t{}\t{}\t{}\t{}\t{}\t{}",
                    esc(&key),
                    has_val,
                    esc(&val_str),
                    ex_str,
                    esc(&dtype),
                    esc(&orig)
                ));
            }
            UndoOp::Service { name, orig_start, orig_running } => {
                let r = if orig_running { "1" } else { "0" };
                lines.push(format!(
                    "SVC\t{}\t{}\t{}",
                    esc(&name),
                    esc(&orig_start),
                    r
                ));
            }
            UndoOp::Raw { program, args } => {
                let joined = args.iter().map(|a| esc(a)).collect::<Vec<_>>().join("\x1f");
                lines.push(format!("RAW\t{}\t{}", esc(&program), joined));
            }
        }
    }
    let _ = save_config_file(UNDO_FILE, &lines.join("\n"));
}

pub fn load_undo_log() -> Vec<UndoOp> {
    let content = match load_config_file(UNDO_FILE) {
        Some(c) => c,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in content.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        match parts.first().copied() {
            Some("REG") if parts.len() >= 7 => {
                let value = if parts[2] == "1" {
                    Some(unesc(parts[3]))
                } else {
                    None
                };
                out.push(UndoOp::Reg {
                    key: unesc(parts[1]),
                    value,
                    existed: parts[4] == "1",
                    dtype: unesc(parts[5]),
                    orig: unesc(parts[6]),
                });
            }
            Some("SVC") if parts.len() >= 4 => {
                out.push(UndoOp::Service {
                    name: unesc(parts[1]),
                    orig_start: unesc(parts[2]),
                    orig_running: parts[3] == "1",
                });
            }
            Some("RAW") if parts.len() >= 3 => {
                let args = if parts[2].is_empty() {
                    Vec::new()
                } else {
                    parts[2].split('\x1f').map(unesc).collect()
                };
                out.push(UndoOp::Raw {
                    program: unesc(parts[1]),
                    args,
                });
            }
            _ => {}
        }
    }
    out
}

fn create_restore_point(run: &SharedRun) {
    run.log("Checkpoint-Computer (restore point)...");
    match run_hidden(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "Checkpoint-Computer -Description 'Neverours Tweaker' -RestorePointType MODIFY_SETTINGS",
        ],
    ) {
        Ok(o) if o.status.success() => run.log("[OK] restore point created"),
        _ => run.log("[UYARI] restore point unavailable (24h limit or disabled); tweaks remain individually reversible."),
    }
}

pub fn run_tweaks(run: SharedRun, selected: Vec<TweakDef>, lang: Lang, undo: UndoLog) {
    let total = selected.len();
    std::thread::spawn(move || {
        run.reset_for(RunKind::Tweaks, total);
        let banner = if lang == Lang::En {
            "=== Neverours Tweaker v1.1 - tweak run started ==="
        } else {
            "=== Neverours Tweaker v1.1 - tweak turu başladı ==="
        };
        run.log(banner);
        create_restore_point(&run);

        let mut applied = 0usize;
        let mut need_pc_restart = false;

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
                if t.restart_pc {
                    need_pc_restart = true;
                }
            }
            run.done.store(i + 1, std::sync::atomic::Ordering::SeqCst);
        }

        save_undo_log(&undo);
        run.log(&format!(
            "=== Done: {}/{} tweak(s) applied ===",
            applied, total
        ));
        run.finish(RunKind::Tweaks, applied, total, need_pc_restart && applied > 0);
    });
}

pub fn run_undo(run: SharedRun, undo: UndoLog, lang: Lang) {
    let entries: Vec<UndoOp> = undo.lock().map(|g| g.clone()).unwrap_or_default();
    let total = entries.len();
    std::thread::spawn(move || {
        run.reset_for(RunKind::Undo, total.max(1));
        run.log(if lang == Lang::En {
            "=== Neverours Tweaker v1.1 - undo run started ==="
        } else {
            "=== Neverours Tweaker v1.1 - geri alma turu başladı ==="
        });
        let mut ok = 0usize;
        // CRITICAL FIX: undo in reverse order (LIFO)!
        for (i, u) in entries.iter().rev().enumerate() {
            run.set_phase(&format!("({}/{}) geri alınıyor", i + 1, total));
            if apply_undo(&run, u) {
                ok += 1;
            }
            run.done.store(i + 1, std::sync::atomic::Ordering::SeqCst);
        }
        if let Ok(mut g) = undo.lock() {
            g.clear();
        }
        save_undo_log(&undo);
        run.log(&format!("=== Done: {}/{} undo(s) ===", ok, total));
        run.finish(RunKind::Undo, ok, total, ok > 0);
    });
}

/// Headless preset apply for silent CLI mode (--apply-preset gamer|privacy|minimal).
pub fn apply_preset_headless(preset: Preset) -> i32 {
    let ids = preset.ids();
    let defs: Vec<TweakDef> = catalog()
        .into_iter()
        .filter(|t| ids.contains(&t.id))
        .collect();
    let undo: UndoLog = Arc::new(Mutex::new(load_undo_log()));
    let mut applied = 0usize;
    println!(
        "Neverours Tweaker v1.1 headless preset ({}) - {} tweaks",
        match preset {
            Preset::Gamer => "gamer",
            Preset::Privacy => "privacy",
            Preset::Minimal => "minimal",
        },
        defs.len()
    );
    let dummy_run = Arc::new(crate::state::RunState::new());
    for t in &defs {
        println!("--- {} ---", t.title(Lang::Tr));
        let mut all_ok = true;
        for op in &t.ops {
            if !run_op(&dummy_run, op, &undo) {
                all_ok = false;
                println!("[FAIL] {}", describe(op));
            } else {
                println!("[OK] {}", describe(op));
            }
        }
        if all_ok {
            applied += 1;
        }
    }
    save_undo_log(&undo);
    println!(
        "Done: {}/{} applied. Undo entries saved to %APPDATA%\\NeveroursTweaker\\undo.json.",
        applied,
        defs.len()
    );
    if applied == 0 && !defs.is_empty() { 1 } else { 0 }
}

/// Simple helper for external modules needing PowerShell output.
#[allow(dead_code)]
pub fn probe(cmd: &str) -> String {
    ps(cmd)
}
