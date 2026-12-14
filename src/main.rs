// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hw_extra;
mod i18n;
mod models;
mod report;
mod scanner;
mod storage;
mod sunshine;
mod ui;
mod updater;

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
            fonts
                .font_data
                .insert("system_vi".to_owned(), egui::FontData::from_owned(bytes));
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
    let args: Vec<String> = std::env::args().collect();
    let arg_minimized = args.iter().any(|a| a == "--minimized" || a == "--hidden");
    let settings = storage::load_settings();
    let start_minimized = arg_minimized || settings.start_minimized;

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([980.0, 620.0]);
    if start_minimized {
        viewport = viewport.with_visible(false).with_taskbar(false);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        concat!("Laptop Health Check Tool — v", env!("CARGO_PKG_VERSION")),
        native_options,
        Box::new(move |cc| {
            configure_fonts(&cc.egui_ctx);
            let mut app = HealthCheckApp::default();
            if start_minimized {
                app.show_window = false;
                app.notify("Đang chạy ở chế độ ẩn (--minimized).".to_string());
            }
            Ok(Box::new(app))
        }),
    )
}
