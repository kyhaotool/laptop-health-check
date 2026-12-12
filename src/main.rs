mod i18n;
mod models;
mod remote;
mod report;
mod scanner;
mod storage;
mod ui;

use eframe::egui;
use ui::HealthCheckApp;

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Load a system font with full Vietnamese Unicode coverage if available
    let candidates: &[&str] = &[
        #[cfg(target_os = "windows")]
        "C:\\Windows\\Fonts\\segoeui.ttf",
        #[cfg(target_os = "windows")]
        "C:\\Windows\\Fonts\\arial.ttf",
        #[cfg(target_os = "windows")]
        "C:\\Windows\\Fonts\\tahoma.ttf",
        #[cfg(not(target_os = "windows"))]
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        #[cfg(not(target_os = "windows"))]
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        #[cfg(not(target_os = "windows"))]
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        #[cfg(not(target_os = "windows"))]
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    ];

    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "system_vi".to_owned(),
                egui::FontData::from_owned(bytes),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "system_vi".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("system_vi".to_owned());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 740.0])
            .with_min_inner_size([860.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Laptop Health Check Tool",
        native_options,
        Box::new(|cc| {
            configure_fonts(&cc.egui_ctx);
            Ok(Box::new(HealthCheckApp::default()))
        }),
    )
}
