use crate::dashboard::{self, SysInfo};
use crate::installer::{self, AppCategory, AppItem};
use crate::live::{self, LiveStats};
use crate::state::{Lang, RunKind, RunState};
use crate::tweaks::{self, Category, Preset, TweakDef};
use crate::util;
use eframe::egui;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const APP_VERSION: &str = "1.1";
const SETTINGS_FILE: &str = "settings.ini";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    Tweaks,
    Installer,
    Settings,
    Run,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FinishKind {
    Tweaks,
    Install,
    Undo,
}

struct FinishState {
    kind: FinishKind,
    applied: usize,
    total: usize,
    restart_required: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Icon {
    Grid,
    Boost,
    Download,
    Bars,
}

const ACCENTS: [egui::Color32; 5] = [
    egui::Color32::from_rgb(0x25, 0x63, 0xeb), // mavi
    egui::Color32::from_rgb(0x1d, 0x3f, 0x8f), // lacivert
    egui::Color32::from_rgb(0xdc, 0x26, 0x26), // kırmızı
    egui::Color32::from_rgb(0xf5, 0x9e, 0x0b), // turuncu
    egui::Color32::from_rgb(0x16, 0xa3, 0x4a), // yeşil
];

/// Explicit theme palette: every text/background pair stays readable.
struct Pal {
    fg: egui::Color32,
    fg_dim: egui::Color32,
    panel: egui::Color32,
    nav: egui::Color32,
    top: egui::Color32,
    log_bg: egui::Color32,
    card: egui::Color32,
    idle: egui::Color32,
    on_accent: egui::Color32,
}

fn palette(dark: bool) -> Pal {
    if dark {
        Pal {
            fg: egui::Color32::from_gray(235),
            fg_dim: egui::Color32::from_gray(170),
            panel: egui::Color32::from_rgb(17, 17, 24),
            nav: egui::Color32::from_rgb(20, 20, 29),
            top: egui::Color32::from_rgb(20, 20, 29),
            log_bg: egui::Color32::from_rgb(13, 13, 19),
            card: egui::Color32::from_rgb(26, 26, 38),
            idle: egui::Color32::from_rgb(28, 28, 40),
            on_accent: egui::Color32::WHITE,
        }
    } else {
        Pal {
            fg: egui::Color32::from_gray(20),
            fg_dim: egui::Color32::from_gray(90),
            panel: egui::Color32::from_rgb(250, 250, 252),
            nav: egui::Color32::from_gray(214),
            top: egui::Color32::from_gray(214),
            log_bg: egui::Color32::from_gray(230),
            card: egui::Color32::from_rgb(255, 255, 255),
            idle: egui::Color32::from_gray(205),
            on_accent: egui::Color32::WHITE,
        }
    }
}

struct S {
    nav_dashboard: &'static str,
    nav_tweaks: &'static str,
    nav_installer: &'static str,
    nav_settings: &'static str,
    title_dashboard: &'static str,
    title_tweaks: &'static str,
    title_installer: &'static str,
    title_settings: &'static str,
    selected: &'static str,
    running: &'static str,
    run_title: &'static str,
    refresh: &'static str,
    start_tweak: &'static str,
    start: &'static str,
    log_title: &'static str,
    close_panel: &'static str,
    copy_log: &'static str,
    ready: &'static str,
    rec_set: &'static str,
    gamer_set: &'static str,
    privacy_set: &'static str,
    minimal_set: &'static str,
    all: &'static str,
    clear: &'static str,
    undo: &'static str,
    recommended: &'static str,
    applied_badge: &'static str,
    installed_badge: &'static str,
    collecting: &'static str,
    live_cpu: &'static str,
    live_ram: &'static str,
    dash: [(&'static str, &'static str); 8],
    extra_dash: [(&'static str, &'static str); 5],
    tweak_done: &'static str,
    install_done: &'static str,
    undo_done: &'static str,
    restart_body: &'static str,
    no_restart_body: &'static str,
    install_body: &'static str,
    undo_body: &'static str,
    yes_restart: &'static str,
    later: &'static str,
    close: &'static str,
    countdown: &'static str,
    cancel: &'static str,
    set_theme: &'static str,
    theme_dark: &'static str,
    theme_light: &'static str,
    set_accent: &'static str,
    set_lang: &'static str,
    session_note: &'static str,
}

fn strings(l: Lang) -> S {
    match l {
        Lang::Tr => S {
            nav_dashboard: "Genel Bakış",
            nav_tweaks: "Tweakler",
            nav_installer: "Kurulum",
            nav_settings: "Ayarlar",
            title_dashboard: "Sistem Bilgileri",
            title_tweaks: "Tweak Seçenekleri",
            title_installer: "Otomatik Kurulum",
            title_settings: "Ayarlar",
            selected: "seçili",
            running: "çalışıyor...",
            run_title: "İşlem Sürüyor",
            refresh: "Yenile",
            start_tweak: "▶  Start Tweak",
            start: "▶  Start",
            log_title: "İşlem Günlüğü",
            close_panel: "Paneli kapat",
            copy_log: "Panoya kopyala",
            ready: "hazır",
            rec_set: "Önerilen (donanıma göre)",
            gamer_set: "Oyuncu seti",
            privacy_set: "Gizlilik seti",
            minimal_set: "Minimal set",
            all: "Tümü",
            clear: "Temizle",
            undo: "↩ Geri al",
            recommended: "önerilen",
            applied_badge: "uygulandı",
            installed_badge: "kurulu",
            collecting: "Sistem bilgileri toplanıyor...",
            live_cpu: "CPU kullanımı",
            live_ram: "RAM kullanımı",
            dash: [
                ("Bilgisayar", "kullanıcı"),
                ("İşlemci (CPU)", "çekirdek / iş parçacığı"),
                ("Ekran kartı (GPU)", ""),
                ("Bellek (RAM)", "GB"),
                ("İşletim sistemi", ""),
                ("Anakart", ""),
                ("Çalışma süresi", "saat"),
                ("Disk (C:)", "GB"),
            ],
            extra_dash: [
                ("BIOS", ""),
                ("RAM hızı", "MHz"),
                ("GPU belleği", "GB"),
                ("Monitör", "adet"),
                ("Tazeleme", "Hz"),
            ],
            tweak_done: "Tweak tamamlandı",
            install_done: "Kurulum tamamlandı",
            undo_done: "Geri alma tamamlandı",
            restart_body: "Değişikliklerin tam geçerli olması için bilgisayarın yeniden başlatılması önerilir. Şimdi yeniden başlatılsın mı?",
            no_restart_body: "Seçili işlemler tamamlandı. Bilgisayarı yeniden başlatmak gerekmiyor.",
            install_body: "Seçili kurulumlar tamamlandı. Yeniden başlatma gerekmiyor.",
            undo_body: "Geri alma işlemleri tamamlandı. Değişikliklerin tam yansıması için yeniden başlatma önerilir.",
            yes_restart: "Evet, yeniden başlat",
            later: "Daha sonra",
            close: "Kapat",
            countdown: "Bilgisayar {} içinde yeniden başlatılacak...",
            cancel: "İptal et",
            set_theme: "Tema",
            theme_dark: "Karanlık",
            theme_light: "Açık",
            set_accent: "Vurgu rengi",
            set_lang: "Dil / Language",
            session_note: "Ayarlar ve geri alma (Undo) kaydı %APPDATA%\\NeveroursTweaker altında saklanır.",
        },
        Lang::En => S {
            nav_dashboard: "Dashboard",
            nav_tweaks: "Tweaks",
            nav_installer: "Installer",
            nav_settings: "Settings",
            title_dashboard: "System Information",
            title_tweaks: "Tweak Options",
            title_installer: "Automatic Install",
            title_settings: "Settings",
            selected: "selected",
            running: "running...",
            run_title: "Operation in Progress",
            refresh: "Refresh",
            start_tweak: "▶  Start Tweak",
            start: "▶  Start",
            log_title: "Operation Log",
            close_panel: "Close panel",
            copy_log: "Copy to clipboard",
            ready: "ready",
            rec_set: "Recommended (hardware-aware)",
            gamer_set: "Gamer set",
            privacy_set: "Privacy set",
            minimal_set: "Minimal set",
            all: "All",
            clear: "Clear",
            undo: "↩ Undo",
            recommended: "recommended",
            applied_badge: "applied",
            installed_badge: "installed",
            collecting: "Collecting system information...",
            live_cpu: "CPU usage",
            live_ram: "RAM usage",
            dash: [
                ("Computer", "user"),
                ("Processor (CPU)", "cores / threads"),
                ("Graphics (GPU)", ""),
                ("Memory (RAM)", "GB"),
                ("Operating system", ""),
                ("Motherboard", ""),
                ("Uptime", "hours"),
                ("Disk (C:)", "GB"),
            ],
            extra_dash: [
                ("BIOS", ""),
                ("RAM speed", "MHz"),
                ("GPU memory", "GB"),
                ("Monitors", "count"),
                ("Refresh", "Hz"),
            ],
            tweak_done: "Tweaks finished",
            install_done: "Installs finished",
            undo_done: "Undo finished",
            restart_body: "A restart is recommended for all changes to take effect. Restart now?",
            no_restart_body: "Selected operations completed. No PC restart required.",
            install_body: "Selected installs finished. No restart required.",
            undo_body: "Undo operations completed. A restart is recommended for all changes to revert cleanly.",
            yes_restart: "Yes, restart",
            later: "Later",
            close: "Close",
            countdown: "The computer will restart in {}...",
            cancel: "Cancel",
            set_theme: "Theme",
            theme_dark: "Dark",
            theme_light: "Light",
            set_accent: "Accent color",
            set_lang: "Language / Dil",
            session_note: "Settings and persistent Undo history are saved under %APPDATA%\\NeveroursTweaker.",
        },
    }
}

fn load_settings() -> (bool, usize, Lang) {
    let mut dark = true;
    let mut accent = 0usize;
    let mut lang = Lang::Tr;
    if let Some(txt) = util::load_config_file(SETTINGS_FILE) {
        for line in txt.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "dark" => dark = v.trim() != "0",
                    "accent" => accent = v.trim().parse().unwrap_or(0).min(ACCENTS.len() - 1),
                    "lang" => lang = if v.trim() == "en" { Lang::En } else { Lang::Tr },
                    _ => {}
                }
            }
        }
    }
    (dark, accent, lang)
}

fn save_settings(dark: bool, accent: usize, lang: Lang) {
    let body = format!(
        "dark={}\naccent={}\nlang={}\n",
        if dark { "1" } else { "0" },
        accent,
        if lang == Lang::En { "en" } else { "tr" }
    );
    let _ = util::save_config_file(SETTINGS_FILE, &body);
}

pub struct TweakerApp {
    tab: Tab,
    tweaks: Vec<TweakDef>,
    apps: Vec<AppItem>,
    selected_tweaks: BTreeSet<&'static str>,
    selected_apps: BTreeSet<&'static str>,
    sys_info: Arc<Mutex<Option<SysInfo>>>,
    live: Arc<Mutex<LiveStats>>,
    run: Arc<RunState>,
    undo: tweaks::UndoLog,
    statuses: Arc<Mutex<HashMap<&'static str, bool>>>,
    statuses_scanned: bool,
    installed: Arc<Mutex<BTreeSet<&'static str>>>,
    installed_scanned: bool,
    finish: Option<FinishState>,
    countdown_start: Option<Instant>,
    prev_tab: Tab,
    dark: bool,
    accent_idx: usize,
    lang: Lang,
    applied_style: Option<(bool, usize)>,
}

impl TweakerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let sys_info: Arc<Mutex<Option<SysInfo>>> = Arc::new(Mutex::new(None));
        {
            let sys_info = Arc::clone(&sys_info);
            std::thread::spawn(move || {
                let info = dashboard::collect();
                if let Ok(mut g) = sys_info.lock() {
                    *g = Some(info);
                }
            });
        }
        let live_shared: Arc<Mutex<LiveStats>> = Arc::new(Mutex::new(LiveStats::default()));
        live::spawn_sampler(Arc::clone(&live_shared));

        let (dark, accent_idx, lang) = load_settings();
        let saved_undo = tweaks::load_undo_log();

        TweakerApp {
            tab: Tab::Dashboard,
            tweaks: tweaks::catalog(),
            apps: installer::catalog(),
            selected_tweaks: BTreeSet::new(),
            selected_apps: BTreeSet::new(),
            sys_info,
            live: live_shared,
            run: Arc::new(RunState::new()),
            undo: Arc::new(Mutex::new(saved_undo)),
            statuses: Arc::new(Mutex::new(HashMap::new())),
            statuses_scanned: false,
            installed: Arc::new(Mutex::new(BTreeSet::new())),
            installed_scanned: false,
            finish: None,
            countdown_start: None,
            prev_tab: Tab::Dashboard,
            dark,
            accent_idx,
            lang,
            applied_style: None,
        }
    }

    fn accent(&self) -> egui::Color32 {
        ACCENTS[self.accent_idx.min(ACCENTS.len() - 1)]
    }

    fn selected_tweak_defs(&self) -> Vec<TweakDef> {
        self.tweaks
            .iter()
            .filter(|t| self.selected_tweaks.contains(t.id))
            .cloned()
            .collect()
    }

    fn selected_app_items(&self) -> Vec<AppItem> {
        self.apps
            .iter()
            .filter(|a| self.selected_apps.contains(a.id))
            .cloned()
            .collect()
    }

    fn spawn_status_scan(&self) {
        let tweaks = self.tweaks.clone();
        let statuses = Arc::clone(&self.statuses);
        std::thread::spawn(move || {
            for t in tweaks {
                if let Some(applied) = t.applied() {
                    if let Ok(mut g) = statuses.lock() {
                        g.insert(t.id, applied);
                    }
                }
            }
        });
    }

    fn spawn_installed_scan(&self) {
        let apps = self.apps.clone();
        let installed = Arc::clone(&self.installed);
        std::thread::spawn(move || {
            let found = installer::scan_installed(&apps);
            if let Ok(mut g) = installed.lock() {
                *g = found;
            }
        });
    }

    fn start_current(&mut self) {
        if self.run.is_running() {
            return;
        }
        match self.tab {
            Tab::Tweaks => {
                let defs = self.selected_tweak_defs();
                if defs.is_empty() {
                    return;
                }
                tweaks::run_tweaks(Arc::clone(&self.run), defs, self.lang, Arc::clone(&self.undo));
            }
            Tab::Installer => {
                let items = self.selected_app_items();
                if items.is_empty() {
                    return;
                }
                installer::run_installs(Arc::clone(&self.run), items, self.lang);
            }
            _ => {}
        }
    }

    fn run_undo(&mut self) {
        if self.run.is_running() {
            return;
        }
        tweaks::run_undo(Arc::clone(&self.run), Arc::clone(&self.undo), self.lang);
    }
}

fn style_setup(ctx: &egui::Context, dark: bool, accent: egui::Color32) {
    let mut style = (*ctx.style()).clone();
    if dark {
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = egui::Color32::from_rgb(17, 17, 24);
        style.visuals.window_fill = egui::Color32::from_rgb(26, 26, 38);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(13, 13, 19);
    } else {
        style.visuals = egui::Visuals::light();
        style.visuals.panel_fill = egui::Color32::from_rgb(250, 250, 252);
        style.visuals.window_fill = egui::Color32::from_rgb(255, 255, 255);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(235, 235, 240);
    }
    style.visuals.hyperlink_color = accent;
    style.visuals.selection.bg_fill = accent;
    style.visuals.widgets.active.bg_fill = accent;
    let r = egui::Rounding::same(8.0);
    style.visuals.widgets.inactive.rounding = r;
    style.visuals.widgets.hovered.rounding = r;
    style.visuals.widgets.active.rounding = r;
    style.visuals.window_rounding = egui::Rounding::same(10.0);
    style.spacing.item_spacing = egui::vec2(8.0, 5.0);
    style.spacing.button_padding = egui::vec2(12.0, 4.0);
    ctx.set_style(style);
}

fn paint_icon(p: &egui::Painter, c: egui::Pos2, icon: Icon, color: egui::Color32) {
    match icon {
        Icon::Grid => {
            let s = 5.0;
            let g = 3.0;
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let cx = c + egui::vec2(dx as f32 * (s + g / 2.0), dy as f32 * (s + g / 2.0));
                p.rect_filled(
                    egui::Rect::from_center_size(cx, egui::vec2(s, s)),
                    egui::Rounding::same(1.5),
                    color,
                );
            }
        }
        Icon::Boost => {
            let pts = vec![
                c + egui::vec2(0.0, -9.0),
                c + egui::vec2(9.0, 7.0),
                c + egui::vec2(0.0, 3.0),
                c + egui::vec2(-9.0, 7.0),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
        }
        Icon::Download => {
            let pts = vec![
                c + egui::vec2(-6.0, -9.0),
                c + egui::vec2(6.0, -9.0),
                c + egui::vec2(0.0, -1.0),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
            p.line_segment(
                [c + egui::vec2(0.0, -1.0), c + egui::vec2(0.0, 6.0)],
                egui::Stroke::new(2.0_f32, color),
            );
            p.line_segment(
                [c + egui::vec2(-8.0, 9.0), c + egui::vec2(8.0, 9.0)],
                egui::Stroke::new(2.5_f32, color),
            );
        }
        Icon::Bars => {
            for dy in [-6.0, 0.0, 6.0] {
                p.line_segment(
                    [c + egui::vec2(-8.0, dy), c + egui::vec2(8.0, dy)],
                    egui::Stroke::new(2.5_f32, color),
                );
            }
        }
    }
}

impl eframe::App for TweakerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let style_key = (self.dark, self.accent_idx);
        if self.applied_style != Some(style_key) {
            style_setup(ctx, self.dark, self.accent());
            self.applied_style = Some(style_key);
        }

        if self.run.is_running() || self.countdown_start.is_some() {
            ctx.request_repaint();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));

        if let Some(info) = self.run.take_finished() {
            let kind = match info.kind {
                RunKind::Tweaks => FinishKind::Tweaks,
                RunKind::Install => FinishKind::Install,
                RunKind::Undo => FinishKind::Undo,
            };
            self.finish = Some(FinishState {
                kind,
                applied: info.applied_count,
                total: info.total_count,
                restart_required: info.restart_required,
            });
            self.tab = self.prev_tab;
            self.statuses_scanned = false;
            self.installed_scanned = false;
        }

        let lang = self.lang;
        let s = strings(lang);
        let accent = self.accent();
        let pal = palette(self.dark);

        let (phase, done, total, running, logs) = {
            let done = self.run.done.load(std::sync::atomic::Ordering::SeqCst);
            let total = self.run.total.load(std::sync::atomic::Ordering::SeqCst);
            let running = self.run.is_running();
            let phase = self.run.phase.lock().map(|p| p.clone()).unwrap_or_default();
            let logs = self.run.logs.lock().map(|l| l.clone()).unwrap_or_default();
            (phase, done, total, running, logs)
        };

        let show_log_panel = !matches!(self.tab, Tab::Run) && (running || !logs.is_empty());
        if show_log_panel {
            let log_bg = pal.log_bg;
            egui::TopBottomPanel::bottom("log_panel")
                .resizable(true)
                .default_height(190.0)
                .frame(
                    egui::Frame::default()
                        .fill(log_bg)
                        .inner_margin(egui::Margin::symmetric(10.0, 6.0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(s.log_title)
                                .strong()
                                .size(13.0)
                                .color(pal.fg),
                        );
                        if !phase.is_empty() && running {
                            ui.separator();
                            ui.label(egui::RichText::new(&phase).color(accent).small());
                        }
                        let frac = if total > 0 {
                            done as f32 / total as f32
                        } else {
                            0.0
                        };
                        let text = if total > 0 {
                            format!("{} / {}", done, total)
                        } else {
                            s.ready.to_string()
                        };
                        let bar = egui::ProgressBar::new(frac)
                            .show_percentage()
                            .text(text)
                            .desired_width(200.0);
                        ui.add(bar);
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui
                                    .button(
                                        egui::RichText::new(s.copy_log).small().color(pal.fg_dim),
                                    )
                                    .clicked()
                                {
                                    ui.output_mut(|o| o.copied_text = logs.join("\n"));
                                }
                                if ui
                                    .button(
                                        egui::RichText::new(s.close_panel)
                                            .small()
                                            .color(pal.fg_dim),
                                    )
                                    .clicked()
                                {
                                    if let Ok(mut l) = self.run.logs.lock() {
                                        l.clear();
                                    }
                                }
                            },
                        );
                    });
                    ui.add_space(3.0);
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in logs.iter() {
                                let color = if line.contains("[OK]") {
                                    egui::Color32::from_rgb(0x2f, 0x9e, 0x63)
                                } else if line.contains("[UYARI]") {
                                    egui::Color32::from_rgb(0xb0, 0x7a, 0x1e)
                                } else if line.contains("[HATA]") {
                                    egui::Color32::from_rgb(0xb0, 0x4a, 0x4a)
                                } else {
                                    pal.fg
                                };
                                ui.label(
                                    egui::RichText::new(line)
                                        .monospace()
                                        .size(11.5)
                                        .color(color),
                                );
                            }
                        });
                });
        }

        // ---------- left navigation with painted icons ----------
        let mut tab = self.tab;
        let nav_fill = pal.nav;
        let top_fill = pal.top;
        let fg = pal.fg;
        let fg_dim = pal.fg_dim;
        egui::SidePanel::left("nav")
            .resizable(false)
            .exact_width(180.0)
            .frame(
                egui::Frame::default()
                    .fill(nav_fill)
                    .inner_margin(egui::Margin::symmetric(12.0, 14.0)),
            )
            .show(ctx, |ui| {
                ui.set_min_height(ui.available_height());

                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("NEVEROURS")
                            .strong()
                            .size(20.0)
                            .color(accent),
                    );
                    ui.label(
                        egui::RichText::new(format!("Tweaker v{}", APP_VERSION))
                            .small()
                            .color(fg_dim),
                    );
                });
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                let items: [(Tab, Icon, &str); 4] = [
                    (Tab::Dashboard, Icon::Grid, s.nav_dashboard),
                    (Tab::Tweaks, Icon::Boost, s.nav_tweaks),
                    (Tab::Installer, Icon::Download, s.nav_installer),
                    (Tab::Settings, Icon::Bars, s.nav_settings),
                ];
                for (want, icon, label) in items {
                    let selected = tab == want;
                    let size = egui::vec2(ui.available_width(), 46.0);
                    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
                    let painter = ui.painter_at(rect);
                    painter.rect(
                        rect.shrink(1.0),
                        egui::Rounding::same(9.0),
                        if selected { accent } else { pal.idle },
                        egui::Stroke::NONE,
                    );
                    paint_icon(
                        &painter,
                        rect.left_center() + egui::vec2(20.0, 0.0),
                        icon,
                        if selected { pal.on_accent } else { fg },
                    );
                    let label_color = if selected { pal.on_accent } else { fg };
                    let label_rect = egui::Rect::from_min_max(
                        rect.left_top() + egui::vec2(42.0, 0.0),
                        rect.right_bottom(),
                    );
                    painter.text(
                        label_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        label,
                        egui::FontId::proportional(15.0),
                        label_color,
                    );
                    if resp.clicked() {
                        tab = want;
                    }
                    ui.add_space(6.0);
                }
            });
        self.tab = tab;

        // ---------- top bar ----------
        let mut start_action: Option<Tab> = None;
        let mut refresh = false;
        let sel_count_tweaks = self.selected_tweak_defs().len();
        let sel_count_apps = self.selected_app_items().len();

        egui::TopBottomPanel::top("topbar")
            .frame(
                egui::Frame::default()
                    .fill(top_fill)
                    .inner_margin(egui::Margin::symmetric(14.0, 7.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let title = match self.tab {
                        Tab::Dashboard => s.title_dashboard,
                        Tab::Tweaks => s.title_tweaks,
                        Tab::Installer => s.title_installer,
                        Tab::Settings => s.title_settings,
                        Tab::Run => s.run_title,
                    };
                    ui.label(egui::RichText::new(title).strong().size(15.0).color(fg));
                    ui.separator();
                    match self.tab {
                        Tab::Tweaks => {
                            ui.label(
                                egui::RichText::new(format!("{} {}", sel_count_tweaks, s.selected))
                                    .small()
                                    .color(fg_dim),
                            );
                        }
                        Tab::Installer => {
                            ui.label(
                                egui::RichText::new(format!("{} {}", sel_count_apps, s.selected))
                                    .small()
                                    .color(fg_dim),
                            );
                        }
                        _ => {}
                    }
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if running {
                                ui.label(egui::RichText::new(s.running).color(accent).small());
                            }
                            match self.tab {
                                Tab::Dashboard => {
                                    if ui.button(egui::RichText::new(s.refresh).small()).clicked()
                                    {
                                        refresh = true;
                                    }
                                }
                                Tab::Tweaks => {
                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!(
                                            "{} ({})",
                                            s.start_tweak, sel_count_tweaks
                                        ))
                                        .strong()
                                        .color(pal.on_accent),
                                    )
                                    .fill(accent);
                                    if ui
                                        .add_enabled(!running && sel_count_tweaks > 0, btn)
                                        .clicked()
                                    {
                                        start_action = Some(Tab::Tweaks);
                                    }
                                }
                                Tab::Installer => {
                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!(
                                            "{} ({})",
                                            s.start, sel_count_apps
                                        ))
                                        .strong()
                                        .color(pal.on_accent),
                                    )
                                    .fill(accent);
                                    if ui
                                        .add_enabled(!running && sel_count_apps > 0, btn)
                                        .clicked()
                                    {
                                        start_action = Some(Tab::Installer);
                                    }
                                }
                                Tab::Settings | Tab::Run => {}
                            }
                        },
                    );
                });
            });

        if refresh {
            let sys_info = Arc::clone(&self.sys_info);
            std::thread::spawn(move || {
                let info = dashboard::collect();
                if let Ok(mut g) = sys_info.lock() {
                    *g = Some(info);
                }
            });
        }
        if let Some(tab) = start_action {
            self.prev_tab = tab;
            self.start_current();
            self.tab = Tab::Run;
        }

        // ---------- central content ----------
        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(pal.panel)
                    .inner_margin(egui::Margin::same(14.0)),
            )
            .show(ctx, |ui| match self.tab {
                Tab::Dashboard => self.ui_dashboard(ui, &s, &pal),
                Tab::Tweaks => self.ui_tweaks(ui, &s, &pal),
                Tab::Installer => self.ui_installer(ui, &s, &pal),
                Tab::Settings => self.ui_settings(ui, &s, &pal),
                Tab::Run => self.ui_run(ui, &s, &pal),
            });

        // ---------- completion modal ----------
        let mut confirm_restart = false;
        let mut dismiss = false;
        if let Some(ref f) = self.finish {
            if self.countdown_start.is_none() {
                let (title, body) = match f.kind {
                    FinishKind::Tweaks => {
                        let b = if f.restart_required {
                            s.restart_body
                        } else {
                            s.no_restart_body
                        };
                        (s.tweak_done, format!("({}/{}) {}", f.applied, f.total, b))
                    }
                    FinishKind::Install => {
                        (s.install_done, format!("({}/{}) {}", f.applied, f.total, s.install_body))
                    }
                    FinishKind::Undo => {
                        (s.undo_done, format!("({}/{}) {}", f.applied, f.total, s.undo_body))
                    }
                };
                egui::Window::new(title)
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                    .show(ctx, |ui| {
                        ui.set_width(440.0);
                        ui.label(egui::RichText::new(body).color(fg));
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if f.restart_required {
                                if ui
                                    .button(egui::RichText::new(s.yes_restart).strong())
                                    .clicked()
                                {
                                    confirm_restart = true;
                                }
                            } else if ui.button(s.close).clicked() {
                                dismiss = true;
                            }
                            if f.restart_required && ui.button(s.later).clicked() {
                                dismiss = true;
                            }
                        });
                    });
            }
        }
        if confirm_restart {
            self.countdown_start = Some(Instant::now());
            self.finish = None;
        } else if dismiss {
            self.finish = None;
        }

        // ---------- restart countdown overlay ----------
        if let Some(t0) = self.countdown_start {
            let elapsed = t0.elapsed().as_secs_f32();
            let remain = (5.0 - elapsed).max(0.0);
            let msg = s.countdown.replace("{}", &remain.ceil().to_string());
            egui::Area::new(egui::Id::new("restart_countdown_overlay"))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -40.0))
                .show(ctx, |ui| {
                    let panel = egui::Frame::default()
                        .fill(egui::Color32::from_black_alpha(215))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::symmetric(22.0, 14.0));
                    panel.show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(msg)
                                .size(18.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        if ui.button(s.cancel).clicked() {
                            self.countdown_start = None;
                        }
                    });
                });
            if remain <= 0.0
                && !self
                    .run
                    .shutdown_sent
                    .swap(true, std::sync::atomic::Ordering::SeqCst)
            {
                self.run.log("Restart scheduled (shutdown /r /t 5).");
                let _ = util::schedule_restart(5);
            }
        }
    }
}

impl TweakerApp {
    fn sparkline(
        ui: &mut egui::Ui,
        pal: &Pal,
        accent: egui::Color32,
        title: &str,
        hist: &std::collections::VecDeque<f32>,
        value_text: String,
    ) {
        let size = egui::vec2(ui.available_width() / 2.0 - 6.0, 74.0);
        let (rect, _resp) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect(rect, egui::Rounding::same(9.0), pal.card, egui::Stroke::NONE);
        painter.text(
            rect.left_top() + egui::vec2(10.0, 10.0),
            egui::Align2::LEFT_TOP,
            title,
            egui::FontId::proportional(12.0),
            pal.fg_dim,
        );
        painter.text(
            rect.right_top() + egui::vec2(-10.0, 10.0),
            egui::Align2::RIGHT_TOP,
            value_text,
            egui::FontId::proportional(14.0),
            accent,
        );
        if hist.len() >= 2 {
            let inner = rect.shrink2(egui::vec2(10.0, 24.0));
            let n = hist.len() as f32;
            let step = inner.width() / (n - 1.0).max(1.0);
            let mut pts: Vec<egui::Pos2> = Vec::with_capacity(hist.len());
            for (i, v) in hist.iter().enumerate() {
                let y = inner.bottom() - (v.clamp(0.0, 100.0) / 100.0) * inner.height();
                pts.push(egui::pos2(inner.left() + i as f32 * step, y));
            }
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], egui::Stroke::new(2.0_f32, accent));
            }
        }
    }

    fn ui_dashboard(&mut self, ui: &mut egui::Ui, s: &S, pal: &Pal) {
        let accent = self.accent();
        let info = self.sys_info.lock().map(|g| g.clone()).unwrap_or(None);
        match info {
            None => {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.35);
                    ui.add(egui::Spinner::new().size(40.0));
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(s.collecting).color(pal.fg));
                });
            }
            Some(i) => {
                let d = &s.dash;
                let x = &s.extra_dash;
                let rows: Vec<(&str, String)> = vec![
                    (d[0].0, format!("{} · {}: {}", i.pc_name, d[0].1, i.user)),
                    (d[1].0, format!("{} · {} / {}", i.cpu, i.cores, i.threads)),
                    (d[2].0, i.gpu.clone()),
                    (
                        d[3].0,
                        format!("{} / {} {}", i.ram_total_gb, i.ram_free_gb, d[3].1),
                    ),
                    (d[4].0, i.os.clone()),
                    (d[5].0, i.board.clone()),
                    (d[6].0, format!("{} {}", i.uptime_hours, d[6].1)),
                    (
                        d[7].0,
                        format!("{} / {} {}", i.disk_free_gb, i.disk_total_gb, d[7].1),
                    ),
                    (x[0].0, i.bios.clone()),
                    (x[1].0, format!("{} {}", i.ram_speed_mhz, x[1].1)),
                    (x[2].0, format!("{} {}", i.gpu_vram_gb, x[2].1)),
                    (x[3].0, format!("{} {}", i.monitor_count, x[3].1)),
                    (x[4].0, format!("{} {}", i.refresh_hz, x[4].1)),
                ];
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    egui::Grid::new("sysgrid")
                        .num_columns(2)
                        .spacing(egui::vec2(16.0, 9.0))
                        .min_col_width(150.0)
                        .show(ui, |ui| {
                            for (label, value) in &rows {
                                ui.label(egui::RichText::new(*label).small().color(accent));
                                ui.label(
                                    egui::RichText::new(value.clone())
                                        .strong()
                                        .color(pal.fg),
                                );
                                ui.end_row();
                            }
                        });
                    ui.add_space(10.0);
                    let live = self.live.lock().map(|g| g.clone()).unwrap_or_default();
                    ui.horizontal(|ui| {
                        let (cpu_txt, ram_txt) = match &live.latest {
                            Some(sn) => (
                                format!("{:.0}%", sn.cpu_pct),
                                format!("{:.1} / {:.1} GB", sn.ram_used_gb, sn.ram_total_gb),
                            ),
                            None => ("-".into(), "-".into()),
                        };
                        Self::sparkline(ui, pal, accent, s.live_cpu, &live.cpu_hist, cpu_txt);
                        Self::sparkline(ui, pal, accent, s.live_ram, &live.ram_hist, ram_txt);
                    });
                });
            }
        }
    }

    fn ui_tweaks(&mut self, ui: &mut egui::Ui, s: &S, pal: &Pal) {
        let accent = self.accent();
        if !self.statuses_scanned {
            self.statuses_scanned = true;
            self.spawn_status_scan();
        }

        let sys = self.sys_info.lock().map(|g| g.clone()).unwrap_or(None);
        let mut apply_hw_recommended = false;
        let mut apply_preset: Option<Preset> = None;
        let mut do_undo = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button(egui::RichText::new(s.rec_set).small()).clicked() {
                apply_hw_recommended = true;
            }
            if ui.button(egui::RichText::new(s.gamer_set).small()).clicked() {
                apply_preset = Some(Preset::Gamer);
            }
            if ui.button(egui::RichText::new(s.privacy_set).small()).clicked() {
                apply_preset = Some(Preset::Privacy);
            }
            if ui.button(egui::RichText::new(s.minimal_set).small()).clicked() {
                apply_preset = Some(Preset::Minimal);
            }
            if ui.button(egui::RichText::new(s.all).small()).clicked() {
                self.selected_tweaks = self.tweaks.iter().map(|t| t.id).collect();
            }
            if ui.button(egui::RichText::new(s.clear).small()).clicked() {
                self.selected_tweaks.clear();
            }
            let undo_count = self.undo.lock().map(|g| g.len()).unwrap_or(0);
            let running = self.run.is_running();
            let btn = egui::Button::new(
                egui::RichText::new(format!("{} ({})", s.undo, undo_count))
                    .strong()
                    .color(pal.on_accent),
            )
            .fill(self.accent());
            if ui.add_enabled(!running && undo_count > 0, btn).clicked() {
                do_undo = true;
            }
        });
        if do_undo {
            self.prev_tab = Tab::Tweaks;
            self.run_undo();
            self.tab = Tab::Run;
        }
        if apply_hw_recommended {
            let (ssd, battery, gpu) = match sys {
                Some(ref i) => (i.ssd, i.has_battery, i.gpu.clone()),
                None => (false, false, String::new()),
            };
            let (ids, notes) = tweaks::recommended_ids_hw(ssd, battery, &gpu);
            self.selected_tweaks = ids.into_iter().collect();
            for n in notes {
                self.run.log(&format!("[BILGI] {}", n));
            }
        }
        if let Some(p) = apply_preset {
            self.selected_tweaks = p.ids().iter().copied().collect();
        }

        ui.add_space(4.0);

        let lang = self.lang;
        let statuses = self.statuses.lock().map(|g| g.clone()).unwrap_or_default();

        struct Row {
            id: &'static str,
            title: &'static str,
            desc: &'static str,
            recommended: bool,
            win11_only: bool,
        }
        let mut by_cat: Vec<(Category, Vec<Row>)> = Vec::new();
        for cat in [
            Category::Performance,
            Category::Privacy,
            Category::Interface,
            Category::Services,
        ] {
            let rows: Vec<Row> = self
                .tweaks
                .iter()
                .filter(|t| t.category == cat)
                .map(|t| Row {
                    id: t.id,
                    title: t.title(lang),
                    desc: t.desc(lang),
                    recommended: t.recommended,
                    win11_only: t.win11_only,
                })
                .collect();
            if !rows.is_empty() {
                by_cat.push((cat, rows));
            }
        }
        let mut sel: BTreeSet<&'static str> = self.selected_tweaks.clone();

        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 3.0);
            for (cat, rows) in &by_cat {
                let count = rows.iter().filter(|r| sel.contains(r.id)).count();
                let header = egui::RichText::new(format!("{}  ({})", cat.title(lang), count))
                    .small()
                    .strong()
                    .color(self.accent());
                egui::CollapsingHeader::new(header)
                    .default_open(true)
                    .show(ui, |ui| {
                        for r in rows {
                            let mut checked = sel.contains(r.id);
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut checked, "").changed() {
                                    if checked {
                                        sel.insert(r.id);
                                    } else {
                                        sel.remove(r.id);
                                    }
                                }
                                let label = egui::Label::new(
                                    egui::RichText::new(r.title)
                                        .strong()
                                        .size(13.5)
                                        .color(pal.fg),
                                )
                                .sense(egui::Sense::click());
                                let resp = ui.add(label).on_hover_text(r.desc);
                                if resp.clicked() {
                                    if checked {
                                        sel.remove(r.id);
                                    } else {
                                        sel.insert(r.id);
                                    }
                                }
                                if r.win11_only {
                                    ui.label(
                                        egui::RichText::new("Win11")
                                            .small()
                                            .color(pal.fg_dim),
                                    );
                                }
                                if r.recommended {
                                    ui.label(
                                        egui::RichText::new(s.recommended)
                                            .small()
                                            .color(egui::Color32::from_rgb(0x2f, 0x9e, 0x63)),
                                    );
                                }
                                if statuses.get(r.id).copied().unwrap_or(false) {
                                    let mut pill = accent;
                                    pill[3] = 70;
                                    ui.label(
                                        egui::RichText::new(s.applied_badge)
                                            .small()
                                            .background_color(pill)
                                            .color(pal.fg),
                                    );
                                }
                            });
                        }
                    });
                ui.add_space(6.0);
            }
        });

        self.selected_tweaks = sel;
    }

    fn ui_installer(&mut self, ui: &mut egui::Ui, s: &S, pal: &Pal) {
        let accent = self.accent();
        if !self.installed_scanned {
            self.installed_scanned = true;
            self.spawn_installed_scan();
        }

        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new(s.all).small()).clicked() {
                self.selected_apps = self.apps.iter().map(|a| a.id).collect();
            }
            if ui.button(egui::RichText::new(s.clear).small()).clicked() {
                self.selected_apps.clear();
            }
        });
        ui.add_space(4.0);

        let lang = self.lang;
        let installed = self.installed.lock().map(|g| g.clone()).unwrap_or_default();

        struct Row {
            id: &'static str,
            title: &'static str,
            desc: &'static str,
            winget_id: &'static str,
        }
        let mut by_cat: Vec<(AppCategory, Vec<Row>)> = Vec::new();
        for cat in [
            AppCategory::Browsers,
            AppCategory::Essentials,
            AppCategory::Media,
            AppCategory::Tools,
        ] {
            let rows: Vec<Row> = self
                .apps
                .iter()
                .filter(|a| a.category == cat)
                .map(|a| Row {
                    id: a.id,
                    title: a.title,
                    desc: a.desc(lang),
                    winget_id: a.winget_id,
                })
                .collect();
            by_cat.push((cat, rows));
        }
        let mut sel: BTreeSet<&'static str> = self.selected_apps.clone();

        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 3.0);
            for (cat, rows) in &by_cat {
                let header = egui::RichText::new(cat.title(lang))
                    .small()
                    .strong()
                    .color(self.accent());
                egui::CollapsingHeader::new(header)
                    .default_open(true)
                    .show(ui, |ui| {
                        for r in rows {
                            let mut checked = sel.contains(r.id);
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut checked, "").changed() {
                                    if checked {
                                        sel.insert(r.id);
                                    } else {
                                        sel.remove(r.id);
                                    }
                                }
                                let label = egui::Label::new(
                                    egui::RichText::new(r.title)
                                        .strong()
                                        .size(13.5)
                                        .color(pal.fg),
                                )
                                .sense(egui::Sense::click());
                                let resp = ui.add(label).on_hover_text(r.desc);
                                if resp.clicked() {
                                    if checked {
                                        sel.remove(r.id);
                                    } else {
                                        sel.insert(r.id);
                                    }
                                }
                                if installed.contains(r.id) {
                                    let mut pill = accent;
                                    pill[3] = 70;
                                    ui.label(
                                        egui::RichText::new(s.installed_badge)
                                            .small()
                                            .background_color(pill)
                                            .color(pal.fg),
                                    );
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(r.winget_id)
                                                .monospace()
                                                .small()
                                                .color(pal.fg_dim),
                                        );
                                    },
                                );
                            });
                        }
                    });
                ui.add_space(6.0);
            }
        });

        self.selected_apps = sel;
    }

    fn ui_run(&mut self, ui: &mut egui::Ui, s: &S, pal: &Pal) {
        let accent = self.accent();
        let phase = self.run.phase.lock().map(|p| p.clone()).unwrap_or_default();
        let done = self.run.done.load(std::sync::atomic::Ordering::SeqCst);
        let total = self.run.total.load(std::sync::atomic::Ordering::SeqCst);
        let running = self.run.is_running();
        let logs = self.run.logs.lock().map(|l| l.clone()).unwrap_or_default();

        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(if running { s.running } else { s.ready })
                    .size(16.0)
                    .color(accent),
            );
            if !phase.is_empty() {
                ui.label(egui::RichText::new(&phase).small().color(pal.fg_dim));
            }
            ui.add_space(8.0);
        });
        let frac = if total > 0 {
            done as f32 / total as f32
        } else {
            0.0
        };
        ui.add(
            egui::ProgressBar::new(frac)
                .desired_width(ui.available_width())
                .show_percentage()
                .text(format!("{} / {}", done, total)),
        );
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 2.0);
                for line in logs.iter() {
                    let color = if line.contains("[OK]") {
                        egui::Color32::from_rgb(0x2f, 0x9e, 0x63)
                    } else if line.contains("[UYARI]") {
                        egui::Color32::from_rgb(0xb0, 0x7a, 0x1e)
                    } else if line.contains("[HATA]") {
                        egui::Color32::from_rgb(0xb0, 0x4a, 0x4a)
                    } else {
                        pal.fg
                    };
                    ui.label(
                        egui::RichText::new(line)
                            .monospace()
                            .size(12.0)
                            .color(color),
                    );
                }
            });
    }

    fn ui_settings(&mut self, ui: &mut egui::Ui, s: &S, pal: &Pal) {
        let accent = self.accent();
        let prev = (self.dark, self.accent_idx, self.lang);

        egui::Grid::new("settings_grid")
            .num_columns(2)
            .spacing(egui::vec2(16.0, 12.0))
            .min_col_width(160.0)
            .show(ui, |ui| {
                ui.label(egui::RichText::new(s.set_theme).strong().color(pal.fg));
                ui.horizontal(|ui| {
                    seg_bool(ui, accent, s.theme_dark, self.dark, &mut self.dark, true);
                    seg_bool(ui, accent, s.theme_light, !self.dark, &mut self.dark, false);
                });
                ui.end_row();

                ui.label(egui::RichText::new(s.set_accent).strong().color(pal.fg));
                ui.horizontal(|ui| {
                    for (idx, c) in ACCENTS.iter().enumerate() {
                        let selected = self.accent_idx == idx;
                        let size = egui::vec2(30.0, 26.0);
                        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
                        let painter = ui.painter_at(rect);
                        painter.circle_filled(rect.center(), 9.0, *c);
                        if selected {
                            painter.circle_stroke(
                                rect.center(),
                                12.0,
                                egui::Stroke::new(2.0_f32, pal.fg),
                            );
                        }
                        if resp.clicked() {
                            self.accent_idx = idx;
                        }
                        ui.add_space(8.0);
                    }
                });
                ui.end_row();

                ui.label(egui::RichText::new(s.set_lang).strong().color(pal.fg));
                ui.horizontal(|ui| {
                    seg_lang(ui, accent, "Türkçe", self.lang == Lang::Tr, &mut self.lang, Lang::Tr);
                    seg_lang(ui, accent, "English", self.lang == Lang::En, &mut self.lang, Lang::En);
                });
                ui.end_row();
            });

        if (self.dark, self.accent_idx, self.lang) != prev {
            save_settings(self.dark, self.accent_idx, self.lang);
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(egui::RichText::new(s.session_note).small().color(pal.fg_dim));
    }
}

fn seg_bool(
    ui: &mut egui::Ui,
    accent: egui::Color32,
    label: &str,
    selected: bool,
    target: &mut bool,
    value: bool,
) {
    let text = if selected {
        egui::RichText::new(label).strong()
    } else {
        egui::RichText::new(label)
    };
    let btn = egui::Button::new(text).fill(if selected {
        accent
    } else {
        egui::Color32::TRANSPARENT
    });
    if ui.add(btn).clicked() {
        *target = value;
    }
}

fn seg_lang(
    ui: &mut egui::Ui,
    accent: egui::Color32,
    label: &str,
    selected: bool,
    target: &mut Lang,
    value: Lang,
) {
    let text = if selected {
        egui::RichText::new(label).strong()
    } else {
        egui::RichText::new(label)
    };
    let btn = egui::Button::new(text).fill(if selected {
        accent
    } else {
        egui::Color32::TRANSPARENT
    });
    if ui.add(btn).clicked() {
        *target = value;
    }
}
