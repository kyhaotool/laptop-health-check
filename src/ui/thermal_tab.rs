use crate::models::HealthLevel;
use crate::ui::{theme, HealthCheckApp};
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let temp = app
                .last_max_temp_c
                .or_else(|| app.telemetry.back().and_then(|p| p.max_temp_c));
            let fan = app.hw_extra.fan_rpm;
            let level = match temp {
                Some(t) if t >= 85.0 => HealthLevel::Critical,
                Some(t) if t >= 75.0 => HealthLevel::Warning,
                Some(_) => HealthLevel::Good,
                None => HealthLevel::Unknown,
            };
            let accent = HealthCheckApp::health_color(level);

            theme::glass().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(220.0, 196.0),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            theme::gauge(
                                ui,
                                temp.unwrap_or(0.0) / 100.0,
                                &match temp {
                                    Some(t) => format!("{:.0}°C", t),
                                    None => "--".to_string(),
                                },
                                "MAX TEMPERATURE",
                                accent,
                                184.0,
                            );
                        },
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        theme::section_label(ui, "Thermal Status");
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(match level {
                                    HealthLevel::Good => "Nhiệt độ ổn định",
                                    HealthLevel::Warning => "Máy hơi nóng",
                                    HealthLevel::Critical => "Máy quá nhiệt",
                                    HealthLevel::Unknown => "Chưa có cảm biến",
                                })
                                .size(21.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                            );
                            theme::pill(ui, status_text(level), accent);
                        });
                        ui.label(
                            egui::RichText::new(
                                "Nhiệt độ được đọc mỗi giây từ cảm biến hệ thống. Trên 85°C là mức cần xử lý.",
                            )
                            .size(11.5)
                            .color(theme::MUTED),
                        );
                        ui.add_space(14.0);
                        ui.horizontal_wrapped(|ui| {
                            theme::stat_tile(
                                ui,
                                "Quạt tản nhiệt",
                                &fan
                                    .map(|r| format!("{} RPM", thousands(r)))
                                    .unwrap_or_else(|| "—".to_string()),
                                theme::CYAN,
                            );
                            theme::stat_tile(
                                ui,
                                "Ngưỡng an toàn",
                                "< 85 °C",
                                theme::GREEN,
                            );
                            theme::stat_tile(
                                ui,
                                "Trạng thái quạt",
                                if fan.is_some() { "Đang quay" } else { "Không đọc được" },
                                if fan.is_some() { theme::GREEN } else { theme::MUTED },
                            );
                        });
                        ui.add_space(12.0);
                        theme::progress(
                            ui,
                            temp.map(|t| (t / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0),
                            accent,
                            8.0,
                        );
                    });
                });
            });

            ui.add_space(14.0);

            let sensors: Vec<(String, f32)> = app
                .current_report
                .as_ref()
                .map(|r| r.hardware.temperatures_c.clone())
                .unwrap_or_default();

            ui.columns(2, |cols| {
                theme::glass().show(&mut cols[0], |ui| {
                    theme::section_label(ui, "Sensors");
                    ui.label(
                        egui::RichText::new("Cảm biến nhiệt độ")
                            .size(15.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.add_space(8.0);
                    if sensors.is_empty() {
                        if let Some(t) = temp {
                            sensor_row(ui, "Cảm biến hệ thống (live)", t);
                            ui.add_space(6.0);
                        }
                        ui.label(
                            egui::RichText::new(
                                "Chưa quét phần cứng — một số cảm biến chỉ hiện sau khi chạy Quét ngay.",
                            )
                            .size(11.5)
                            .color(theme::MUTED),
                        );
                    } else {
                        for (name, value) in &sensors {
                            sensor_row(ui, name, *value);
                            ui.add_space(6.0);
                        }
                    }
                });

                theme::glass().show(&mut cols[1], |ui| {
                    theme::section_label(ui, "Cooling");
                    ui.label(
                        egui::RichText::new("Luồng gió & tản nhiệt")
                            .size(15.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.add_space(8.0);
                    cooling_line(ui, "Quạt", fan.is_some());
                    cooling_line(ui, "Cảm biến nhiệt", temp.is_some());
                    cooling_line(ui, "Nhiệt độ dưới 75°C", temp.map_or(false, |t| t < 75.0));
                    cooling_line(ui, "Khe tản nhiệt thông thoáng", true);
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(
                            "Nếu quạt chạy liên tục ở tốc độ cao hoặc máy nóng khi rảnh, hãy vệ sinh tản nhiệt và kiểm tra keo tản nhiệt.",
                        )
                        .size(11.5)
                        .color(theme::MUTED),
                    );
                });
            });

            ui.add_space(14.0);
            theme::glass().show(ui, |ui| {
                theme::section_label(ui, "Thermal Tips");
                for tip in [
                    "Đặt máy trên mặt phẳng cứng, tránh chặn khe gió dưới đáy.",
                    "Không dùng máy trên giường, gối hoặc đệm trong thời gian dài.",
                    "Vệ sinh quạt và tản nhiệt 6–12 tháng một lần tuỳ môi trường.",
                    "Dùng đế tản nhiệt nếu thường xuyên chạy tác vụ nặng.",
                ] {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("✔").size(11.0).color(theme::GREEN));
                        ui.label(egui::RichText::new(tip).size(12.0).color(theme::MUTED));
                    });
                    ui.add_space(4.0);
                }
            });
        });
}

fn sensor_row(ui: &mut egui::Ui, name: &str, temp: f32) {
    let level = if temp >= 85.0 {
        HealthLevel::Critical
    } else if temp >= 75.0 {
        HealthLevel::Warning
    } else {
        HealthLevel::Good
    };
    let color = HealthCheckApp::health_color(level);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(name).size(12.0).color(theme::TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{:.1} °C", temp))
                    .size(12.0)
                    .strong()
                    .color(color),
            );
        });
    });
    theme::progress(ui, (temp / 100.0).clamp(0.0, 1.0), color, 5.0);
}

fn cooling_line(ui: &mut egui::Ui, label: &str, ok: bool) {
    let (color, mark) = if ok {
        (theme::GREEN, "✔")
    } else {
        (theme::AMBER, "!")
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(mark).size(11.0).color(color));
        ui.label(egui::RichText::new(label).size(12.0).color(theme::TEXT));
    });
    ui.add_space(3.0);
}

fn thousands(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn status_text(level: HealthLevel) -> &'static str {
    match level {
        HealthLevel::Good => "Ổn định",
        HealthLevel::Warning => "Cần chú ý",
        HealthLevel::Critical => "Quá nhiệt",
        HealthLevel::Unknown => "Chưa rõ",
    }
}
