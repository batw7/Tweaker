use eframe::egui;

const SPLASH_SECONDS: f32 = 5.0;
const SPLASH_SIZE: egui::Vec2 = egui::Vec2::new(460.0, 300.0);

pub struct SplashApp {
    start: std::time::Instant,
    pc_name: String,
    centered: bool,
}

impl SplashApp {
    pub fn new() -> Self {
        SplashApp {
            start: std::time::Instant::now(),
            pc_name: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into()),
            centered: false,
        }
    }
}

impl eframe::App for SplashApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        // Center the borderless window once the monitor size is known.
        if !self.centered {
            let monitor = ctx.input(|i| i.viewport().monitor_size);
            if let Some(m) = monitor {
                let pos = egui::Pos2::new(
                    (m.x - SPLASH_SIZE.x) * 0.5,
                    (m.y - SPLASH_SIZE.y) * 0.5,
                );
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                self.centered = true;
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter_at(rect);

                // Rounded card on a transparent window => soft, borderless look.
                let card = egui::Rect::from_min_max(
                    rect.left_top() + egui::vec2(8.0, 8.0),
                    rect.right_bottom() - egui::vec2(8.0, 8.0),
                );
                let bg = egui::Color32::from_rgb(16, 16, 24);
                let accent = egui::Color32::from_rgb(0x8b, 0x5c, 0xf6);
                painter.rect(
                    card,
                    egui::Rounding::same(20.0),
                    bg,
                    egui::Stroke::new(1.5_f32, accent),
                );

                // The whole card acts as a drag handle for the borderless window.
                let drag = ui.allocate_rect(card, egui::Sense::drag());
                if drag.dragged() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

                let center = card.center();

                // Rotating spinner: dots orbiting a circle.
                let t = self.start.elapsed().as_secs_f32();
                let orbit = center + egui::vec2(0.0, -46.0);
                for k in 0..10 {
                    let a = t * 5.0 - (k as f32) * 0.55;
                    let pos = orbit + egui::vec2(a.cos() * 30.0, a.sin() * 30.0);
                    let alpha = (1.0 - (k as f32 / 10.0)).clamp(0.08, 1.0);
                    let mut c = accent;
                    c[3] = (alpha * 255.0) as u8;
                    painter.circle_filled(pos, 5.0, c);
                }

                let name = format!("Welcome, {}", self.pc_name);
                painter.text(
                    center + egui::vec2(0.0, 22.0),
                    egui::Align2::CENTER_CENTER,
                    name,
                    egui::FontId::proportional(24.0),
                    egui::Color32::from_rgb(240, 240, 245),
                );
                painter.text(
                    center + egui::vec2(0.0, 52.0),
                    egui::Align2::CENTER_CENTER,
                    "Neverours Tweaker  v1.0",
                    egui::FontId::proportional(15.0),
                    accent,
                );
                let remain = ((SPLASH_SECONDS - t).max(0.0) * 10.0).round() / 10.0;
                painter.text(
                    center + egui::vec2(0.0, 86.0),
                    egui::Align2::CENTER_CENTER,
                    format!("Hazırlanıyor... {:.1} sn", remain),
                    egui::FontId::proportional(12.0),
                    egui::Color32::from_gray(150),
                );
            });

        if self.start.elapsed().as_secs_f32() >= SPLASH_SECONDS {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
