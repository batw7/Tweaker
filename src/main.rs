#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dashboard;
mod installer;
mod live;
mod splash;
mod state;
mod tweaks;
mod util;

use eframe::egui::ViewportBuilder;
use tweaks::Preset;

fn splash_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Neverours Splash")
            .with_inner_size([460.0, 280.0])
            .with_min_inner_size([460.0, 280.0])
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true),
        renderer: eframe::Renderer::Glow,
        vsync: true,
        ..Default::default()
    }
}

fn main_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Neverours Tweaker")
            .with_inner_size([1120.0, 740.0])
            .with_min_inner_size([900.0, 580.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    }
}

fn cli_preset(args: &[String]) -> Option<Preset> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--apply-preset" {
            return it.next().and_then(|v| match v.as_str() {
                "gamer" => Some(Preset::Gamer),
                "privacy" => Some(Preset::Privacy),
                "minimal" => Some(Preset::Minimal),
                _ => None,
            });
        }
    }
    None
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let is_cli = args.iter().any(|a| a == "--apply-preset");

    if is_cli {
        let _ = util::attach_parent_console();
    }

    // Administrator privileges are mandatory for every mode.
    if !util::is_elevated() {
        let relaunched = util::relaunch_as_admin();
        if !relaunched {
            let _ = util::run_hidden(
                "powershell",
                &[
                    "-NoProfile",
                    "-Command",
                    "Add-Type -AssemblyName PresentationFramework; [System.Windows.MessageBox]::Show('Neverours Tweaker yönetici yetkisiyle başlatılmalı.')",
                ],
            );
        }
        return Ok(());
    }

    if let Some(preset) = cli_preset(&args) {
        let code = tweaks::apply_preset_headless(preset);
        std::process::exit(code);
    }

    // 1) Borderless, centered, clickable splash (~1.6 s).
    eframe::run_native(
        "neverours_splash",
        splash_options(),
        Box::new(|_cc| Box::new(splash::SplashApp::new())),
    )?;

    // 2) Main window (dashboard, tweaks, installer, settings, bottom log).
    eframe::run_native(
        "neverours_tweaker",
        main_options(),
        Box::new(|cc| Box::new(app::TweakerApp::new(cc))),
    )
}
