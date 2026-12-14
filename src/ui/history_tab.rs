// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::storage;
use crate::ui::{theme, HealthCheckApp};
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        theme::section_label(ui, "Scan History");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("🔄 Tải lại").clicked() {
                app.history = storage::load_history().unwrap_or_default();
            }
        });
    });
    ui.label(
        egui::RichText::new(format!("{} lần quét đã lưu trên máy", app.history.len()))
            .size(11.5)
            .color(theme::MUTED),
    );
    ui.add_space(6.0);

    if app.history.is_empty() {
        ui.label("Chưa có lịch sử quét nào được lưu.");
        return;
    }

    // Side-by-side comparison if two records selected
    if let (Some(ia), Some(ib)) = (app.compare_a, app.compare_b) {
        if let (Some(a), Some(b)) = (app.history.get(ia), app.history.get(ib)) {
            theme::glass().show(ui, |ui| {
                ui.strong("So sánh 2 lần quét đã chọn");
                egui::Grid::new("compare_grid")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong("Chỉ số");
                        ui.strong(format!("Lần A (#{} - {})", a.id, a.timestamp));
                        ui.strong(format!("Lần B (#{} - {})", b.id, b.timestamp));
                        ui.end_row();

                        ui.label("RAM trống (GB)");
                        ui.label(format!("{:.2} / {:.2}", a.ram_free_gb, a.ram_total_gb));
                        ui.label(format!("{:.2} / {:.2}", b.ram_free_gb, b.ram_total_gb));
                        ui.end_row();

                        ui.label("CPU (%)");
                        ui.label(format!("{:.1}%", a.cpu_usage));
                        ui.label(format!("{:.1}%", b.cpu_usage));
                        ui.end_row();

                        ui.label("Số tệp đạt ngưỡng");
                        ui.label(format!("{}", a.matching_files_count));
                        ui.label(format!("{}", b.matching_files_count));
                        ui.end_row();

                        ui.label("Sự kiện lỗi");
                        ui.label(format!("{}", a.error_events_count));
                        ui.label(format!("{}", b.error_events_count));
                        ui.end_row();
                    });
            });
            ui.add_space(8.0);
        }
    }

    {
        egui::Grid::new("history_grid")
            .striped(true)
            .min_col_width(70.0)
            .show(ui, |ui| {
                ui.strong("ID");
                ui.strong("Thời gian");
                ui.strong("Máy");
                ui.strong("RAM trống");
                ui.strong("Tệp đạt ngưỡng");
                ui.strong("Lỗi");
                ui.strong("So sánh / Xóa");
                ui.end_row();

                let mut to_delete: Option<i64> = None;
                for (idx, rec) in app.history.iter().enumerate() {
                    ui.label(format!("#{}", rec.id));
                    ui.label(&rec.timestamp);
                    ui.label(&rec.hostname);
                    ui.label(format!("{:.2} GB", rec.ram_free_gb));
                    ui.label(format!(
                        "{} ({} cũ)",
                        rec.matching_files_count, rec.old_files_count
                    ));
                    ui.label(format!("{}", rec.error_events_count));
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(app.compare_a == Some(idx), "A")
                            .clicked()
                        {
                            app.compare_a = Some(idx);
                        }
                        if ui
                            .selectable_label(app.compare_b == Some(idx), "B")
                            .clicked()
                        {
                            app.compare_b = Some(idx);
                        }
                        if ui.button("Xóa").clicked() {
                            to_delete = Some(rec.id);
                        }
                    });
                    ui.end_row();
                }

                if let Some(id) = to_delete {
                    let _ = storage::delete_history_record(id);
                    app.history = storage::load_history().unwrap_or_default();
                    app.compare_a = None;
                    app.compare_b = None;
                }
            });
    }
}
