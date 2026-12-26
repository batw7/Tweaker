use crate::state::{Lang, RunKind, SharedRun};
use crate::util::run_hidden;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppCategory {
    Browsers,
    Essentials,
    Media,
    Tools,
}

impl AppCategory {
    pub fn title(&self, l: Lang) -> &'static str {
        match (self, l) {
            (AppCategory::Browsers, Lang::Tr) => "Tarayıcılar",
            (AppCategory::Browsers, Lang::En) => "Browsers",
            (AppCategory::Essentials, Lang::Tr) => "Temel Araçlar (hafif)",
            (AppCategory::Essentials, Lang::En) => "Essentials (lightweight)",
            (AppCategory::Media, Lang::Tr) => "Medya & Kayıt",
            (AppCategory::Media, Lang::En) => "Media & Recording",
            (AppCategory::Tools, Lang::Tr) => "Geliştirici",
            (AppCategory::Tools, Lang::En) => "Developer",
        }
    }
}

#[derive(Clone)]
pub struct AppItem {
    pub id: &'static str,
    pub category: AppCategory,
    pub title: &'static str,
    pub desc_tr: &'static str,
    pub desc_en: &'static str,
    pub winget_id: &'static str,
}

impl AppItem {
    pub fn desc(&self, l: Lang) -> &'static str {
        if l == Lang::En { self.desc_en } else { self.desc_tr }
    }
}

macro_rules! app {
    ($id:expr, $cat:expr, $title:expr, $dtr:expr, $den:expr, $wg:expr) => {
        AppItem {
            id: $id,
            category: $cat,
            title: $title,
            desc_tr: $dtr,
            desc_en: $den,
            winget_id: $wg,
        }
    };
}

/// Installer catalog, biased toward low-RAM, lightweight essentials.
pub fn catalog() -> Vec<AppItem> {
    use AppCategory::{Browsers, Essentials, Media, Tools};
    vec![
        app!("chrome", Browsers, "Google Chrome",
            "En yaygın tarayıcı; bellek kullanımı yüksek.", "Most common browser; higher RAM use.",
            "Google.Chrome"),
        app!("brave", Browsers, "Brave",
            "Reklam engelleyici içeren Chromium tabanlı.", "Chromium-based with built-in blocker.",
            "Brave.Brave"),
        app!("firefox", Browsers, "Mozilla Firefox",
            "Bağımsız motorlu, bellek yönetimi dengeli.", "Independent engine, balanced memory use.",
            "Mozilla.Firefox"),
        app!("opera", Browsers, "Opera",
            "VPN ve yerleşik araçlar içerir.", "Includes VPN and bundled tools.",
            "Opera.Opera"),
        app!("vivaldi", Browsers, "Vivaldi",
            "Özelleştirmeye yatkın, sekmeleri uyutur.", "Highly customizable; sleeps tabs.",
            "Vivaldi.Vivaldi"),
        app!("7zip", Essentials, "7-Zip",
            "En hafif arşivleyici; RAM baskısı yok.", "Lightest archiver; negligible RAM.",
            "7zip.7zip"),
        app!("everything", Essentials, "Everything",
            "Anlık dosya arama; ~10 MB RAM.", "Instant file search; ~10 MB RAM.",
            "voidtools.Everything"),
        app!("sumatrapdf", Essentials, "SumatraPDF",
            "Çok hafif PDF okuyucu.", "Very light PDF reader.",
            "SumatraPDF.SumatraPDF"),
        app!("npp", Essentials, "Notepad++",
            "Hafif metin/kod editörü.", "Lightweight text/code editor.",
            "Notepad++.Notepad++"),
        app!("irfanview", Essentials, "IrfanView",
            "Çok hızlı ve küçük görüntüleyici.", "Fast, tiny image viewer.",
            "IrfanSkiljan.IrfanView"),
        app!("screentogif", Media, "ScreenToGif",
            "Kayıt/GIF aracı; RAM baskısı düşük.", "Recorder/GIF tool with low RAM use.",
            "NickeManarin.ScreenToGif"),
        app!("sharex", Media, "ShareX",
            "Ekran görüntüsü/kayıt; isteğe bağlı RAM.", "Screenshot/recording; on-demand RAM.",
            "ShareX.ShareX"),
        app!("vlc", Media, "VLC Media Player",
            "Her formatı açan hafif oynatıcı.", "Plays everything; light.",
            "VideoLAN.VLC"),
        app!("git", Tools, "Git",
            "Sürüm kontrol; boşta RAM harcamaz.", "Version control; idle RAM-free.",
            "Git.Git"),
        app!("vscode", Tools, "VS Code",
            "Kod editörü; açıkken bellek kullanır.", "Code editor; uses RAM while open.",
            "Microsoft.VisualStudioCode"),
        app!("dotnet8", Tools, ".NET Desktop Runtime 8",
            "Birçok masaüstü uygulamasının çalışma zamanı.", "Runtime for many desktop apps.",
            "Microsoft.DotNet.DesktopRuntime.8"),
        app!("powertoys", Tools, "PowerToys",
            "Üretkenlik paketi; ~100 MB RAM tutar.", "Productivity suite; holds ~100 MB RAM.",
            "Microsoft.PowerToys"),
    ]
}

/// Detect installed apps in a single `winget list` call (~10x faster than per-app probes).
pub fn scan_installed(apps: &[AppItem]) -> BTreeSet<&'static str> {
    let mut found = BTreeSet::new();
    let out = match run_hidden("winget", &["list", "--accept-source-agreements"]) {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_ascii_lowercase(),
        _ => return found,
    };
    for a in apps {
        let needle = a.winget_id.to_ascii_lowercase();
        if out.contains(&needle) {
            found.insert(a.id);
        }
    }
    found
}

/// Install selected apps sequentially with winget on a worker thread.
pub fn run_installs(run: SharedRun, selected: Vec<AppItem>, _lang: Lang) {
    let total = selected.len();
    std::thread::spawn(move || {
        run.reset_for(RunKind::Install, total);
        run.log("=== Neverours Tweaker v1.1 - install run started ===");
        run.log("winget (silent mode)");

        let already = scan_installed(&selected);
        let mut ok_count = 0usize;
        for (i, item) in selected.iter().enumerate() {
            run.set_phase(&format!("({}/{}) {}", i + 1, total, item.title));
            if already.contains(item.id) {
                ok_count += 1;
                run.log(&format!("[OK] {} already installed - skipped", item.title));
                run.done.store(i + 1, std::sync::atomic::Ordering::SeqCst);
                continue;
            }
            run.log(&format!("> winget install --id {} -e --silent", item.winget_id));
            match run_hidden(
                "winget",
                &[
                    "install",
                    "--id", item.winget_id,
                    "-e",
                    "--silent",
                    "--accept-source-agreements",
                    "--accept-package-agreements",
                    "--disable-interactivity",
                ],
            ) {
                Ok(out) => {
                    if out.status.success() {
                        ok_count += 1;
                        run.log(&format!("[OK] {} installed", item.title));
                    } else {
                        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        let outp = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        let detail = if !outp.is_empty() { outp } else { err };
                        let tail: String = detail
                            .chars()
                            .rev()
                            .take(400)
                            .collect::<String>()
                            .chars()
                            .rev()
                            .collect();
                        run.log(&format!("[UYARI] {} failed: {}", item.title, tail));
                    }
                }
                Err(e) => run.log(&format!("[HATA] winget error: {}", e)),
            }
            run.done.store(i + 1, std::sync::atomic::Ordering::SeqCst);
        }

        run.log(&format!(
            "=== Done: {}/{} install(s) successful ===",
            ok_count, total
        ));
        run.finish(RunKind::Install, ok_count, total, false);
    });
}
