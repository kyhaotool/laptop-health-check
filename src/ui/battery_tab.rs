use crate::hw_extra::BatteryInfo;
use crate::models::HealthLevel;
use crate::ui::{theme, HealthCheckApp};
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let battery = app.hw_extra.battery.clone();
            match battery {
                Some(b) => show_battery(ui, &b),
                None => empty_state(ui),
            }

            ui.add_space(14.0);
            tips(ui);
        });
}

fn show_battery(ui: &mut egui::Ui, b: &BatteryInfo) {
    let level = b.health_level();
    let accent = HealthCheckApp::health_color(level);
    let charge = b.percent.unwrap_or(0.0) / 100.0;

    theme::glass().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(300.0, 160.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    theme::battery_art(ui, charge, accent, egui::vec2(270.0, 132.0));
                },
            );

            ui.add_space(14.0);
            ui.vertical(|ui| {
                theme::section_label(ui, "Battery Status");
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(match b.percent {
                            Some(p) => format!("{:.0}%", p),
                            None => "--".to_string(),
                        })
                        .size(46.0)
                        .strong()
                        .color(egui::Color32::WHITE),
                    );
                    ui.add_space(4.0);
                    theme::pill(ui, b.status_text(), accent);
                    theme::pill(ui, &format!("Pin: {}", status_text(level)), accent);
                });
                ui.label(
                    egui::RichText::new(match b.percent {
                        Some(p) if p >= 95.0 => "Pin đang gần đầy",
                        Some(p) if p >= 30.0 => "Mức pin an toàn để làm việc",
                        Some(_) => "Pin yếu — nên cắm sạc",
                        None => "Đang đọc dữ liệu pin",
                    })
                    .size(12.5)
                    .color(theme::MUTED),
                );
                ui.add_space(12.0);
                theme::progress(ui, charge, accent, 9.0);
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!(
                        "Dung lượng hiện tại: {}",
                        b.full_wh
                            .map(|wh| format!("{:.1} Wh", wh))
                            .unwrap_or_else(|| "—".to_string())
                    ))
                    .size(11.0)
                    .color(theme::MUTED),
                );
            });
        });
    });

    ui.add_space(14.0);

    ui.columns(2, |cols| {
        theme::glass().show(&mut cols[0], |ui| {
            theme::section_label(ui, "Battery Health");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(match b.health_percent {
                        Some(h) => format!("{:.0}%", h),
                        None => "--".to_string(),
                    })
                    .size(32.0)
                    .strong()
                    .color(accent),
                );
                ui.label(
                    egui::RichText::new("dung lượng thiết kế còn lại")
                        .size(11.5)
                        .color(theme::MUTED),
                );
            });
            ui.add_space(8.0);
            theme::progress(
                ui,
                b.health_percent.unwrap_or(0.0) / 100.0,
                accent,
                8.0,
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(match b.health_percent {
                    Some(h) if h >= 80.0 => {
                        "Pin còn tốt. Tiếp tục dùng bình thường và tránh để máy quá nóng."
                    }
                    Some(h) if h >= 60.0 => {
                        "Pin đã chai nhẹ. Nên dùng sạc đúng hãng và hạn chế cắm sạc 100% liên tục."
                    }
                    Some(_) => {
                        "Pin đã chai nhiều. Cân nhắc thay pin để giữ thời lượng và tránh tụt nguồn."
                    }
                    None => "Chưa đọc được dung lượng thiết kế của pin.",
                })
                .size(12.0)
                .color(theme::TEXT),
            );
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                theme::stat_tile(ui, "Thiết kế", &wh(b.design_wh), accent);
                theme::stat_tile(ui, "Hiện tại", &wh(b.full_wh), accent);
            });
        });

        theme::glass().show(&mut cols[1], |ui| {
            theme::section_label(ui, "Battery Details");
            ui.add_space(8.0);
            egui::Grid::new("battery_details")
                .num_columns(2)
                .spacing([18.0, 12.0])
                .show(ui, |ui| {
                    detail(ui, "Trạng thái", b.status_text());
                    detail(
                        ui,
                        "Nhiệt độ",
                        &b.temp_c
                            .map(|t| format!("{:.1} °C", t))
                            .unwrap_or_else(|| "Không có cảm biến".to_string()),
                    );
                    detail(
                        ui,
                        "Số chu kỳ sạc",
                        &b.cycle_count
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "Không đọc được".to_string()),
                    );
                    detail(ui, "Dung lượng thiết kế", &wh(b.design_wh));
                    detail(ui, "Dung lượng tối đa", &wh(b.full_wh));
                    detail(
                        ui,
                        "Tình trạng",
                        &format!("{} ({})", status_text(level), health_hint(level)),
                    );
                });
        });
    });
}

fn empty_state(ui: &mut egui::Ui) {
    theme::glass().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            theme::icon_chip(ui, "▰", theme::CYAN);
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new("Không phát hiện pin")
                    .size(20.0)
                    .strong()
                    .color(theme::TEXT),
            );
            ui.label(
                egui::RichText::new(
                    "Máy bàn hoặc thiết bị không cung cấp cảm biến pin qua hệ điều hành. Các mục khác vẫn hoạt động bình thường.",
                )
                .size(12.0)
                .color(theme::MUTED),
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new("Dữ liệu được đọc lại tự động mỗi 30 giây.")
                    .size(10.5)
                    .color(theme::FAINT),
            );
            ui.add_space(20.0);
        });
    });
}

fn tips(ui: &mut egui::Ui) {
    theme::glass().show(ui, |ui| {
        theme::section_label(ui, "Battery Care");
        ui.label(
            egui::RichText::new("Cách kéo dài tuổi thọ pin")
                .size(15.0)
                .strong()
                .color(theme::TEXT),
        );
        ui.add_space(8.0);
        for tip in [
            "Giữ pin trong khoảng 20–80% khi có thể; tránh sạc đầy 100% liên tục.",
            "Không dùng máy trên giường/đệm — nhiệt độ cao làm pin chai nhanh.",
            "Dùng sạc và cáp đúng công suất của hãng.",
            "Nếu máy thường xuyên tắt nguồn đột ngột, hãy kiểm tra pin và nguồn.",
        ] {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("✔").size(11.0).color(theme::GREEN));
                ui.label(egui::RichText::new(tip).size(12.0).color(theme::MUTED));
            });
            ui.add_space(4.0);
        }
    });
}

fn detail(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.label(egui::RichText::new(label).size(11.5).color(theme::MUTED));
    ui.label(egui::RichText::new(value).size(12.5).color(theme::TEXT));
    ui.end_row();
}

fn wh(value: Option<f32>) -> String {
    value
        .map(|v| format!("{:.1} Wh", v))
        .unwrap_or_else(|| "—".to_string())
}

fn status_text(level: HealthLevel) -> &'static str {
    match level {
        HealthLevel::Good => "Tốt",
        HealthLevel::Warning => "Chai nhẹ",
        HealthLevel::Critical => "Chai nhiều",
        HealthLevel::Unknown => "Chưa rõ",
    }
}

fn health_hint(level: HealthLevel) -> &'static str {
    match level {
        HealthLevel::Good => "ổn định",
        HealthLevel::Warning => "theo dõi",
        HealthLevel::Critical => "nên thay",
        HealthLevel::Unknown => "chưa đủ dữ liệu",
    }
}
