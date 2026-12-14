// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::models::{format_bytes, HealthLevel, TelemetryPoint};
use crate::ui::{theme, HealthCheckApp};
use eframe::egui;
use std::collections::VecDeque;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    let cpu = app.tel_sys.global_cpu_usage();
    let total_ram = app.tel_sys.total_memory().max(1);
    let ram_pct = app.tel_sys.used_memory() as f32 / total_ram as f32 * 100.0;
    let temp = app.last_max_temp_c;

    ui.horizontal_wrapped(|ui| {
        theme::stat_tile(ui, "Tải CPU", &format!("{:.0}%", cpu), theme::CYAN);
        theme::stat_tile(
            ui,
            "RAM đang dùng",
            &format!("{:.0}%", ram_pct),
            theme::CYAN_BRIGHT,
        );
        theme::stat_tile(
            ui,
            "Nhiệt độ cao nhất",
            &temp
                .map(|t| format!("{:.0} °C", t))
                .unwrap_or_else(|| "—".to_string()),
            if temp.is_some_and(|t| t >= 80.0) {
                theme::AMBER
            } else {
                theme::GREEN
            },
        );
        theme::stat_tile(
            ui,
            "Nhân / Luồng",
            &format!(
                "{} / {}",
                app.tel_sys.physical_core_count().unwrap_or(0),
                app.tel_sys.cpus().len()
            ),
            theme::BLUE,
        );
    });
    ui.add_space(12.0);

    {
        // Real-time chart
        theme::glass().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Biểu đồ CPU & RAM")
                        .size(15.0)
                        .strong()
                        .color(theme::TEXT),
                );
                ui.label(
                    egui::RichText::new("60 giây gần nhất")
                        .size(10.5)
                        .color(theme::MUTED),
                );
            });
            if let Some(last) = app.telemetry.back() {
                let temp_str = last
                    .max_temp_c
                    .map(|t| format!(" | Nhiệt độ cao nhất: {:.1} °C", t))
                    .unwrap_or_else(|| " | Nhiệt độ: Cảm biến không khả dụng".to_string());
                ui.label(
                    egui::RichText::new(format!(
                        "Hiện tại ({}) — CPU: {:.1}% | RAM: {:.1}%{}",
                        last.timestamp_label, last.cpu_percent, last.ram_percent, temp_str
                    ))
                    .size(11.0)
                    .color(theme::MUTED),
                );
            }
            draw_telemetry_chart(ui, &app.telemetry);
        });

        ui.add_space(10.0);

        if let Some(rep) = &app.current_report {
            let hw = &rep.hardware;
            theme::glass().show(ui, |ui| {
                ui.strong("Chi tiết phần cứng (từ lần quét gần nhất)");
                ui.separator();
                ui.label(format!("Hệ điều hành: {} — {}", hw.os_name, hw.os_version));
                ui.label(format!("CPU: {}", hw.cpu_brand));
                ui.label(format!(
                    "Nhân vật lý: {} | Luồng xử lý: {}",
                    hw.physical_cores, hw.logical_cores
                ));
                ui.label(format!(
                    "RAM: Tổng {} | Đang dùng {} | Còn trống {}",
                    format_bytes(hw.total_ram_bytes),
                    format_bytes(hw.used_ram_bytes),
                    format_bytes(hw.available_ram_bytes)
                ));
                if !hw.temperatures_c.is_empty() {
                    ui.add_space(4.0);
                    ui.strong("Cảm biến nhiệt độ:");
                    for (name, temp) in &hw.temperatures_c {
                        let lvl = if *temp >= 85.0 {
                            HealthLevel::Critical
                        } else if *temp >= 70.0 {
                            HealthLevel::Warning
                        } else {
                            HealthLevel::Good
                        };
                        ui.horizontal(|ui| {
                            ui.colored_label(HealthCheckApp::health_color(lvl), "●");
                            ui.label(format!("{}: {:.1} °C", name, temp));
                        });
                    }
                }
            });

            ui.add_space(10.0);

            theme::glass().show(ui, |ui| {
                ui.strong("Phân vùng ổ đĩa");
                ui.separator();
                egui::Grid::new("disk_partitions_grid")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong("Điểm gắn");
                        ui.strong("Tên");
                        ui.strong("Định dạng");
                        ui.strong("Tổng");
                        ui.strong("Còn trống");
                        ui.end_row();
                        for d in &hw.disks {
                            ui.label(&d.mount_point);
                            ui.label(&d.name);
                            ui.label(&d.file_system);
                            ui.label(format_bytes(d.total_bytes));
                            ui.label(format_bytes(d.available_bytes));
                            ui.end_row();
                        }
                    });
            });
        } else {
            ui.label("Bấm \"Bắt đầu quét toàn bộ\" ở tab Tổng quan để lấy thông tin chi tiết phân vùng và SMART.");
        }
    }
}

fn draw_telemetry_chart(ui: &mut egui::Ui, points: &VecDeque<TelemetryPoint>) {
    let desired_size = egui::vec2(ui.available_width().max(300.0), 140.0);
    let (rect, _resp) = ui.allocate_exact_size(desired_size, egui::Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(
        rect,
        4.0,
        egui::Color32::from_rgba_unmultiplied(15, 23, 42, 40),
    );
    painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.0_f32, egui::Color32::GRAY));

    // Horizontal grid lines (25%, 50%, 75%)
    for pct in [0.25_f32, 0.5, 0.75] {
        let y = rect.bottom() - rect.height() * pct;
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(0.5_f32, egui::Color32::from_gray(120)),
        );
    }

    if points.len() < 2 {
        return;
    }

    let n = points.len().max(2) as f32 - 1.0;
    let to_pos = |idx: usize, val: f32| -> egui::Pos2 {
        let x = rect.left() + (idx as f32 / n) * rect.width();
        let y = rect.bottom() - (val.clamp(0.0, 100.0) / 100.0) * rect.height();
        egui::pos2(x, y)
    };

    let cpu_pts: Vec<egui::Pos2> = points
        .iter()
        .enumerate()
        .map(|(i, p)| to_pos(i, p.cpu_percent))
        .collect();
    let ram_pts: Vec<egui::Pos2> = points
        .iter()
        .enumerate()
        .map(|(i, p)| to_pos(i, p.ram_percent))
        .collect();

    painter.add(egui::Shape::line(
        cpu_pts,
        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(59, 130, 246)),
    ));
    painter.add(egui::Shape::line(
        ram_pts,
        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(34, 197, 94)),
    ));

    ui.horizontal(|ui| {
        ui.colored_label(egui::Color32::from_rgb(59, 130, 246), "■ CPU %");
        ui.colored_label(egui::Color32::from_rgb(34, 197, 94), "■ RAM %");
    });
}
