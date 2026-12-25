use crate::state::{Lang, RunKind, SharedRun};
use crate::util::run_hidden;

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
            (AppCategory::Browsers, Lang::Tr) => "TarayÄ±cÄ±lar",
            (AppCategory::Browsers, Lang::En) => "Browsers",
            (AppCategory::Essentials, Lang::Tr) => "Temel AraÃ§lar (hafif)",
            (AppCategory::Essentials, Lang::En) => "Essentials (lightweight)",
            (AppCategory::Media, Lang::Tr) => "Medya & KayÄ±t",
            (AppCategory::Media, Lang::En) => "Media & Recording",
            (AppCategory::Tools, Lang::Tr) => "GeliÅŸtirici",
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
            "En yaygÄ±n tarayÄ±cÄ±; bellek kullanÄ±mÄ± yÃ¼ksek.", "Most common browser; higher RAM use.",
            "Google.Chrome"),
        app!("brave", Browsers, "Brave",
            "Reklam engelleyici iÃ§eren Chromium tabanlÄ±.", "Chromium-based with built-in blocker.",
            "Brave.Brave"),
        app!("firefox", Browsers, "Mozilla Firefox",
            "BaÄŸÄ±msÄ±z motorlu, bellek yÃ¶netimi dengeli.", "Independent engine, balanced memory use.",
            "Mozilla.Firefox"),
        app!("opera", Browsers, "Opera",
            "VPN ve yerleÅŸik araÃ§lar iÃ§erir.", "Includes VPN and bundled tools.",
            "Opera.Opera"),
        app!("vivaldi", Browsers, "Vivaldi",
            "Ã–zelleÅŸtirmeye yatkÄ±n, sekmeleri uyutur.", "Highly customizable; sleeps tabs.",
            "Vivaldi.Vivaldi"),
        app!("7zip", Essentials, "7-Zip",
            "En hafif arÅŸivleyici; RAM baskÄ±sÄ± yok.", "Lightest archiver; negligible RAM.",
            "7zip.7zip"),
        app!("everything", Essentials, "Everything",
            "AnlÄ±k dosya arama; ~10 MB RAM.", "Instant file search; ~10 MB RAM.",
            "voidtools.Everything"),
        app!("sumatrapdf", Essentials, "SumatraPDF",
            "Ã‡ok hafif PDF okuyucu.", "Very light PDF reader.",
            "SumatraPDF.SumatraPDF"),
        app!("npp", Essentials, "Notepad++",
            "Hafif metin/kod editÃ¶rÃ¼.", "Lightweight text/code editor.",
            "Notepad++.Notepad++"),
        app!("irfanview", Essentials, "IrfanView",
            "Ã‡ok hÄ±zlÄ± ve kÃ¼Ã§Ã¼k gÃ¶rÃ¼ntÃ¼leyici.", "Fast, tiny image viewer.",
            "IrfanSkiljan.IrfanView"),
        app!("screentogif", Media, "ScreenToGif",
            "KayÄ±t/GIF aracÄ±; RAM baskÄ±sÄ± dÃ¼ÅŸÃ¼k.", "Recorder/GIF tool with low RAM use.",
            "NickeManarin.ScreenToGif"),
        app!("sharex", Media, "ShareX",
            "Ekran gÃ¶rÃ¼ntÃ¼sÃ¼/kayÄ±t; isteÄŸe baÄŸlÄ± RAM.", "Screenshot/recording; on-demand RAM.",
            "ShareX.ShareX"),
        app!("vlc", Media, "VLC Media Player",
            "Her formatÄ± aÃ§an hafif oynatÄ±cÄ±.", "Plays everything; light.",
            "VideoLAN.VLC"),
        app!("git", Tools, "Git",
            "SÃ¼rÃ¼m kontrol; boÅŸta RAM harcamaz.", "Version control; idle RAM-free.",
            "Git.Git"),
        app!("vscode", Tools, "VS Code",
            "Kod editÃ¶rÃ¼; aÃ§Ä±kken bellek kullanÄ±r.", "Code editor; uses RAM while open.",
            "Microsoft.VisualStudioCode"),
        app!("dotnet8", Tools, ".NET Desktop Runtime 8",
            "BirÃ§ok masaÃ¼stÃ¼ uygulamasÄ±nÄ±n Ã§alÄ±ÅŸma zamanÄ±.", "Runtime for many desktop apps.",
            "Microsoft.DotNet.DesktopRuntime.8"),
        app!("powertoys", Tools, "PowerToys",
            "Ãœretkenlik paketi; ~100 MB RAM tutar.", "Productivity suite; holds ~100 MB RAM.",
            "Microsoft.PowerToys"),
    ]
}

/// Install selected apps sequentially with winget on a worker thread.
pub fn run_installs(run: SharedRun, selected: Vec<AppItem>, _lang: Lang) {
    let total = selected.len();
    std::thread::spawn(move || {
        run.reset_for(RunKind::Install, total);
        run.log("=== Neverours Tweaker v1.0 - install run started ===");
        run.log("winget (silent mode)");

        let mut ok_count = 0usize;
        for (i, item) in selected.iter().enumerate() {
            run.set_phase(&format!("({}/{}) {}", i + 1, total, item.title));
            // Installed detection: winget list probes before installing.
            let listed = run_hidden(
                "winget",
                &["list", "--id", item.winget_id, "-e", "--accept-source-agreements"],
            )
            .map(|o| o.status.success())
            .unwrap_or(false);
            if listed {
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
                        let tail: String = detail.chars().rev().take(400).collect::<String>().chars().rev().collect();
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
        run.finish(RunKind::Install, false);
    });
}
