use crate::hw_extra::BatteryInfo;
use crate::models::{format_bytes, HealthLevel};
use crate::ui::{theme, HealthCheckApp, Tab};
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CheckState {
    Good,
    Warning,
    Critical,
    Unknown,
}

struct CheckRow {
    label: String,
    value: String,
    state: CheckState,
}

struct Metric {
    glyph: &'static str,
    title: &'static str,
    value: String,
    unit: &'static str,
    subtitle: String,
    fraction: f32,
    accent: egui::Color32,
    status: String,
    status_color: egui::Color32,
    footer: String,
    tab: Tab,
}

struct DashData {
    score: u8,
    level: HealthLevel,
    last_scan: String,
    cpu_percent: f32,
    cpu_temp: Option<f32>,
    ram_percent: f32,
    ram_used: u64,
    ram_total: u64,
    battery: Option<BatteryInfo>,
    disk_name: Option<String>,
    disk_file_system: Option<String>,
    disk_total: u64,
    disk_free: u64,
    smart: Option<HealthLevel>,
    fan_rpm: Option<u32>,
    battery_health: Option<f32>,
    checks: Vec<CheckRow>,
    recommendation: String,
}

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    let data = collect(app);
    let mut nav_to: Option<Tab> = None;

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Status banner
            theme::glass().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                    let color = HealthCheckApp::health_color(data.level);
                    for i in (1..=3).rev() {
                        ui.painter().circle_filled(
                            dot.center(),
                            5.0 + i as f32 * 2.0,
                            theme::a(color, 16),
                        );
                    }
                    ui.painter().circle_filled(dot.center(), 5.5, color);
                    ui.add_space(4.0);

                    ui.vertical(|ui| {
                        theme::section_label(ui, "System Status");
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(status_text(data.level))
                                    .size(18.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            );
                            ui.label(
                                egui::RichText::new(format!("({}%)", data.score))
                                    .size(15.0)
                                    .strong()
                                    .color(color),
                            );
                            ui.label(
                                egui::RichText::new(english_status(data.level))
                                    .size(10.5)
                                    .color(theme::a(color, 210)),
                            );
                        });
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        theme::section_label(ui, "Lần quét gần nhất");
                        ui.label(
                            egui::RichText::new(&data.last_scan)
                                .size(13.0)
                                .color(theme::TEXT),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = if app.is_scanning {
                            "Đang quét..."
                        } else {
                            "⚡  Quét ngay"
                        };
                        let button = egui::Button::new(
                            egui::RichText::new(label)
                                .size(14.0)
                                .strong()
                                .color(theme::BG_DEEP),
                        )
                        .fill(if app.is_scanning {
                            theme::a(theme::CYAN, 90)
                        } else {
                            theme::CYAN
                        })
                        .stroke(egui::Stroke::new(1.0_f32, theme::CYAN_BRIGHT))
                        .rounding(egui::Rounding::same(12.0))
                        .min_size(egui::vec2(156.0, 40.0));
                        if ui.add_enabled(!app.is_scanning, button).clicked() {
                            app.trigger_full_scan();
                        }
                    });
                });

                if app.is_scanning || app.progress > 0.0 {
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        theme::progress(
                            ui,
                            app.progress,
                            if app.is_scanning {
                                theme::CYAN
                            } else {
                                theme::GREEN
                            },
                            7.0,
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(&app.progress_label)
                                .size(11.0)
                                .color(theme::MUTED),
                        );
                    });
                }
            });

            ui.add_space(14.0);

            // Hero gauge + ECG
            theme::glass().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let gauge_size = if ui.available_width() > 860.0 {
                        190.0
                    } else {
                        158.0
                    };
                    ui.allocate_ui_with_layout(
                        egui::vec2(gauge_size + 24.0, 196.0),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            theme::gauge(
                                ui,
                                data.score as f32 / 100.0,
                                &format!("{}%", data.score),
                                "HEALTH SCORE",
                                theme::CYAN,
                                gauge_size,
                            );
                        },
                    );
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            theme::section_label(ui, "System Vitals");
                            ui.add_space(6.0);
                            let (dot, _) =
                                ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(dot.center(), 3.0, theme::GREEN);
                            ui.label(
                                egui::RichText::new("LIVE")
                                    .size(9.5)
                                    .strong()
                                    .color(theme::GREEN),
                            );
                        });
                        ui.label(
                            egui::RichText::new(headline(data.level, data.score))
                                .size(21.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.label(
                            egui::RichText::new(headline_en(data.level))
                                .size(11.5)
                                .color(theme::MUTED),
                        );
                        ui.add_space(10.0);
                        theme::ecg(ui, 92.0, theme::CYAN);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            theme::pill(
                                ui,
                                &format!("CPU {:.0}%", data.cpu_percent),
                                theme::CYAN_BRIGHT,
                            );
                            theme::pill(
                                ui,
                                &format!("RAM {:.0}%", data.ram_percent),
                                theme::CYAN,
                            );
                            theme::pill(
                                ui,
                                &match data.cpu_temp {
                                    Some(t) => format!("TEMP {:.0}°C", t),
                                    None => "TEMP --".to_string(),
                                },
                                theme::BLUE,
                            );
                            if let Some(rpm) = data.fan_rpm {
                                theme::pill(
                                    ui,
                                    &format!("FAN {} RPM", thousands(rpm)),
                                    theme::MUTED,
                                );
                            }
                        });
                    });
                });
            });

            ui.add_space(14.0);

            // Four metric cards
            let metrics = build_metrics(&data);
            let wide = ui.available_width() > 930.0;
            if wide {
                ui.columns(4, |cols| {
                    for (i, metric) in metrics.iter().enumerate() {
                        if metric_card(&mut cols[i], metric).clicked() {
                            nav_to = Some(metric.tab);
                        }
                    }
                });
            } else {
                ui.columns(2, |cols| {
                    if metric_card(&mut cols[0], &metrics[0]).clicked() {
                        nav_to = Some(metrics[0].tab);
                    }
                    if metric_card(&mut cols[1], &metrics[1]).clicked() {
                        nav_to = Some(metrics[1].tab);
                    }
                });
                ui.add_space(14.0);
                ui.columns(2, |cols| {
                    if metric_card(&mut cols[0], &metrics[2]).clicked() {
                        nav_to = Some(metrics[2].tab);
                    }
                    if metric_card(&mut cols[1], &metrics[3]).clicked() {
                        nav_to = Some(metrics[3].tab);
                    }
                });
            }

            ui.add_space(14.0);

            // Bottom summary panels
            ui.columns(2, |cols| {
                theme::glass().show(&mut cols[0], |ui| {
                    ui.set_min_height(196.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Chẩn đoán tổng hợp")
                                .size(15.0)
                                .strong()
                                .color(theme::TEXT),
                        );
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("Chi tiết →")
                                                .size(11.0)
                                                .color(theme::CYAN),
                                        )
                                        .frame(false),
                                    )
                                    .clicked()
                                {
                                    nav_to = Some(Tab::Diagnostics);
                                }
                            },
                        );
                    });
                    ui.add_space(8.0);
                    for row in &data.checks {
                        check_row(ui, row);
                        ui.add_space(7.0);
                    }
                });

                theme::glass().show(&mut cols[1], |ui| {
                    ui.set_min_height(196.0);
                    ui.horizontal(|ui| {
                        theme::icon_chip(ui, "✦", theme::AMBER);
                        ui.add_space(2.0);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Đề xuất tối ưu")
                                    .size(15.0)
                                    .strong()
                                    .color(theme::TEXT),
                            );
                            theme::section_label(ui, "Recommended Action");
                        });
                    });
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(&data.recommendation)
                            .size(13.0)
                            .color(theme::TEXT),
                    );
                    ui.add_space(12.0);
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("Mở chẩn đoán & quét  →")
                                    .size(12.0)
                                    .color(theme::BG_DEEP)
                                    .strong(),
                            )
                            .fill(theme::a(theme::CYAN, 210))
                            .stroke(egui::Stroke::new(1.0_f32, theme::CYAN_BRIGHT))
                            .rounding(egui::Rounding::same(10.0)),
                        )
                        .clicked()
                    {
                        nav_to = Some(Tab::Diagnostics);
                    }
                });
            });

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(
                    "Dữ liệu được cập nhật mỗi giây từ cảm biến của máy. Không gửi ra ngoài.",
                )
                .size(10.5)
                .color(theme::FAINT),
            );
        });

    if let Some(tab) = nav_to {
        app.active_tab = tab;
    }
}

fn collect(app: &HealthCheckApp) -> DashData {
    let report = app.current_report.as_ref();

    let cpu_percent = app.tel_sys.global_cpu_usage();
    let ram_total = app.tel_sys.total_memory();
    let ram_used = app.tel_sys.used_memory();
    let ram_percent = if ram_total > 0 {
        ram_used as f32 / ram_total as f32 * 100.0
    } else {
        0.0
    };
    let cpu_temp = app
        .last_max_temp_c
        .or_else(|| app.telemetry.back().and_then(|p| p.max_temp_c));

    let battery = app.hw_extra.battery.clone();
    let battery_health = battery.as_ref().and_then(|b| b.health_percent);

    let disks: Vec<&crate::models::DiskInfo> = if app.live_disks.is_empty() {
        report
            .map(|r| r.hardware.disks.iter().collect())
            .unwrap_or_default()
    } else {
        app.live_disks.iter().collect()
    };
    let disk = disks
        .iter()
        .copied()
        .filter(|d| !d.is_removable && d.total_bytes > 0)
        .max_by_key(|d| d.total_bytes)
        .or_else(|| disks.iter().copied().find(|d| d.total_bytes > 0));

    let disk_total = disk.map(|d| d.total_bytes).unwrap_or(0);
    let disk_free = disk.map(|d| d.available_bytes).unwrap_or(0);
    let free_ratio = if disk_total > 0 {
        disk_free as f32 / disk_total as f32
    } else {
        0.0
    };

    let smart = report
        .and_then(|r| {
            r.hardware
                .smart_disks
                .iter()
                .map(|d| d.level)
                .max_by_key(|l| level_rank(*l))
        });

    let system_level = report.and_then(|r| r.system.as_ref()).map(|sys| {
        [sys.chkdsk_level, sys.sfc_level, sys.dism_level]
            .into_iter()
            .max_by_key(|l| level_rank(*l))
            .unwrap_or(HealthLevel::Unknown)
    });

    let (score, level) = app.health_score();

    let last_scan = match report {
        Some(r) => {
            let mins = chrono::Local::now()
                .signed_duration_since(r.timestamp)
                .num_seconds()
                .max(0)
                / 60;
            if mins < 1 {
                "Vừa xong".to_string()
            } else if mins < 60 {
                format!("{} phút trước", mins)
            } else if mins < 24 * 60 {
                format!("{} giờ trước", mins / 60)
            } else {
                format!("{} ngày trước • {}", mins / (24 * 60), r.timestamp.format("%d/%m %H:%M"))
            }
        }
        None => "Chưa quét lần nào".to_string(),
    };

    let battery_check = battery_check_row(&battery);
    let storage_check = storage_check_row(disk_free, disk_total, smart, report.is_some());
    let thermal_check = thermal_check_row(cpu_temp);
    let ram_check = ram_check_row(ram_percent);
    let system_check = system_check_row(system_level);

    let recommendation = recommendation(
        app.is_scanning,
        report.is_some(),
        battery_health,
        cpu_temp,
        ram_percent,
        free_ratio,
        system_level,
    );

    DashData {
        score,
        level,
        last_scan,
        cpu_percent,
        cpu_temp,
        ram_percent,
        ram_used,
        ram_total,
        battery,
        disk_name: disk.map(|d| d.name.clone()),
        disk_file_system: disk.map(|d| d.file_system.clone()),
        disk_total,
        disk_free,
        smart,
        fan_rpm: app.hw_extra.fan_rpm,
        battery_health,
        checks: vec![
            battery_check,
            storage_check,
            thermal_check,
            ram_check,
            system_check,
        ],
        recommendation,
    }
}

fn build_metrics(d: &DashData) -> Vec<Metric> {
    let bat_charge = d.battery.as_ref().and_then(|b| b.percent).unwrap_or(0.0);
    let bat_level = d
        .battery
        .as_ref()
        .map(|b| b.health_level())
        .unwrap_or(HealthLevel::Unknown);
    let bat_status = status_text(bat_level).to_string();
    let bat_footer = match (&d.battery, d.battery_health) {
        (Some(b), Some(h)) => format!(
            "Sức khỏe {:.0}% • {} chu kỳ{}",
            h,
            b.cycle_count
                .map(|c| c.to_string())
                .unwrap_or_else(|| "—".to_string()),
            b.temp_c
                .map(|t| format!(" • {:.0}°C", t))
                .unwrap_or_default()
        ),
        (Some(b), None) => format!("Trạng thái: {}", b.status_text()),
        _ => "Không phát hiện pin trên máy này".to_string(),
    };
    let bat_sub = match &d.battery {
        Some(b) => format!("Pin lithium • {}", b.status_text()),
        None => "Máy bàn hoặc không có cảm biến pin".to_string(),
    };

    let cpu_status = match d.cpu_temp {
        Some(t) if t >= 85.0 => "Quá nhiệt",
        Some(t) if t >= 75.0 => "Hơi nóng",
        Some(_) => "Ổn định",
        None => "Chưa rõ",
    };
    let cpu_level = match d.cpu_temp {
        Some(t) if t >= 85.0 => HealthLevel::Critical,
        Some(t) if t >= 75.0 => HealthLevel::Warning,
        Some(_) => HealthLevel::Good,
        None => HealthLevel::Unknown,
    };
    let ram_gb = d.ram_used as f64 / 1024.0 / 1024.0 / 1024.0;
    let ram_total_gb = d.ram_total as f64 / 1024.0 / 1024.0 / 1024.0;

    let smart_level = d.smart.unwrap_or(HealthLevel::Unknown);
    let storage_status = if d.disk_total > 0 && d.disk_free as f32 / d.disk_total as f32 <= 0.08 {
        "Sắp đầy".to_string()
    } else {
        status_text(smart_level).to_string()
    };
    let storage_level = if d.disk_total > 0 && d.disk_free as f32 / d.disk_total as f32 <= 0.08 {
        HealthLevel::Warning
    } else {
        smart_level
    };

    let fan_status = match d.cpu_temp {
        Some(t) if t >= 85.0 => "Cần kiểm tra",
        Some(t) if t >= 75.0 => "Tản nhiệt yếu",
        _ if d.fan_rpm.is_some() => "Tối ưu",
        _ => "Chưa rõ",
    };
    let fan_level = match d.cpu_temp {
        Some(t) if t >= 85.0 => HealthLevel::Critical,
        Some(t) if t >= 75.0 => HealthLevel::Warning,
        _ if d.fan_rpm.is_some() => HealthLevel::Good,
        _ => HealthLevel::Unknown,
    };

    let used = d.disk_total.saturating_sub(d.disk_free);
    vec![
        Metric {
            glyph: "▰",
            title: "Battery Health",
            value: if d.battery.is_some() {
                format!("{:.0}", bat_charge)
            } else {
                "N/A".to_string()
            },
            unit: if d.battery.is_some() { "%" } else { "" },
            subtitle: bat_sub,
            fraction: bat_charge / 100.0,
            accent: if bat_level == HealthLevel::Good {
                theme::GREEN
            } else {
                theme::AMBER
            },
            status: bat_status,
            status_color: HealthCheckApp::health_color(bat_level),
            footer: bat_footer,
            tab: Tab::Battery,
        },
        Metric {
            glyph: "▣",
            title: "CPU & RAM",
            value: match d.cpu_temp {
                Some(t) => format!("{:.0}", t),
                None => "N/A".to_string(),
            },
            unit: if d.cpu_temp.is_some() { "°C" } else { "" },
            subtitle: format!(
                "Tải CPU {:.0}% • RAM {:.0}%",
                d.cpu_percent, d.ram_percent
            ),
            fraction: d.cpu_percent.max(d.ram_percent) / 100.0,
            accent: theme::CYAN,
            status: cpu_status.to_string(),
            status_color: HealthCheckApp::health_color(cpu_level),
            footer: format!("{:.1} / {:.1} GB RAM đang dùng", ram_gb, ram_total_gb),
            tab: Tab::Cpu,
        },
        Metric {
            glyph: "▤",
            title: "Storage & SSD",
            value: format_bytes(d.disk_free),
            unit: "",
            subtitle: format!(
                "Đã dùng {} / {}",
                format_bytes(used),
                format_bytes(d.disk_total)
            ),
            fraction: if d.disk_total > 0 {
                used as f32 / d.disk_total as f32
            } else {
                0.0
            },
            accent: theme::BLUE,
            status: storage_status,
            status_color: HealthCheckApp::health_color(storage_level),
            footer: format!(
                "{} • SMART: {}",
                d.disk_file_system
                    .clone()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| d
                        .disk_name
                        .clone()
                        .unwrap_or_else(|| "Ổ cứng".to_string())),
                status_text(smart_level)
            ),
            tab: Tab::Storage,
        },
        Metric {
            glyph: "♨",
            title: "Cooling & Fan",
            value: match d.fan_rpm {
                Some(rpm) => thousands(rpm),
                None => "N/A".to_string(),
            },
            unit: if d.fan_rpm.is_some() { "RPM" } else { "" },
            subtitle: match d.cpu_temp {
                Some(t) => format!("Nhiệt độ cao nhất {:.0}°C", t),
                None => "Không có cảm biến nhiệt".to_string(),
            },
            fraction: d.cpu_temp.map(|t| (t / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0),
            accent: theme::CYAN_BRIGHT,
            status: fan_status.to_string(),
            status_color: HealthCheckApp::health_color(fan_level),
            footer: match (d.fan_rpm, d.cpu_temp) {
                (_, Some(t)) if t >= 75.0 => {
                    "Nhiệt độ cao • nên vệ sinh tản nhiệt".to_string()
                }
                (Some(_), _) => "Luồng gió ổn định • Tản nhiệt tốt".to_string(),
                (None, _) => "Không đọc được tốc độ quạt".to_string(),
            },
            tab: Tab::Thermal,
        },
    ]
}

fn metric_card(ui: &mut egui::Ui, m: &Metric) -> egui::Response {
    let response = theme::glass().show(ui, |ui| {
        ui.set_min_height(176.0);
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::icon_chip(ui, m.glyph, m.accent);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(m.title)
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT),
                );
                ui.label(
                    egui::RichText::new(&m.status)
                        .size(10.5)
                        .color(m.status_color),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("›").size(18.0).color(theme::FAINT));
            });
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(&m.value)
                    .size(27.0)
                    .strong()
                    .color(egui::Color32::WHITE),
            );
            if !m.unit.is_empty() {
                ui.label(
                    egui::RichText::new(m.unit)
                        .size(11.5)
                        .color(theme::MUTED),
                );
            }
        });
        ui.label(
            egui::RichText::new(&m.subtitle)
                .size(11.0)
                .color(theme::MUTED),
        );
        ui.add_space(9.0);
        theme::progress(ui, m.fraction, m.accent, 7.0);
        ui.add_space(7.0);
        ui.label(
            egui::RichText::new(&m.footer)
                .size(9.5)
                .color(theme::FAINT),
        );
    });
    response
        .response
        .interact(egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn check_row(ui: &mut egui::Ui, row: &CheckRow) {
    let color = check_color(row.state);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 7.0, theme::a(color, 26));
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            check_icon(row.state),
            egui::FontId::proportional(9.0),
            color,
        );
        ui.label(
            egui::RichText::new(&row.label)
                .size(12.0)
                .color(theme::TEXT),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(&row.value).size(11.0).color(color));
        });
    });
}

fn check_color(state: CheckState) -> egui::Color32 {
    match state {
        CheckState::Good => theme::GREEN,
        CheckState::Warning => theme::AMBER,
        CheckState::Critical => theme::RED,
        CheckState::Unknown => theme::MUTED,
    }
}

fn check_icon(state: CheckState) -> &'static str {
    match state {
        CheckState::Good => "✔",
        CheckState::Warning => "!",
        CheckState::Critical => "✕",
        CheckState::Unknown => "•",
    }
}

fn english_status(level: HealthLevel) -> &'static str {
    match level {
        HealthLevel::Good => "Healthy",
        HealthLevel::Warning => "Needs attention",
        HealthLevel::Critical => "Critical",
        HealthLevel::Unknown => "Checking",
    }
}

fn headline_en(level: HealthLevel) -> &'static str {
    match level {
        HealthLevel::Good => "Your laptop is in great shape",
        HealthLevel::Warning => "A few items need your attention",
        HealthLevel::Critical => "Action needed right away",
        HealthLevel::Unknown => "Collecting health data",
    }
}

fn status_text(level: HealthLevel) -> &'static str {
    match level {
        HealthLevel::Good => "Tốt",
        HealthLevel::Warning => "Cảnh báo",
        HealthLevel::Critical => "Nguy hiểm",
        HealthLevel::Unknown => "Chưa rõ",
    }
}

fn level_rank(level: HealthLevel) -> u8 {
    match level {
        HealthLevel::Unknown => 0,
        HealthLevel::Good => 1,
        HealthLevel::Warning => 2,
        HealthLevel::Critical => 3,
    }
}

fn headline(level: HealthLevel, score: u8) -> &'static str {
    match level {
        HealthLevel::Good if score >= 92 => "Máy của bạn đang ở trạng thái tuyệt vời",
        HealthLevel::Good => "Máy hoạt động khỏe mạnh",
        HealthLevel::Warning => "Máy cần được chú ý vài mục",
        HealthLevel::Critical => "Cần xử lý ngay để tránh hỏng hóc",
        HealthLevel::Unknown => "Đang thu thập dữ liệu sức khỏe",
    }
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

fn battery_check_row(battery: &Option<BatteryInfo>) -> CheckRow {
    match battery {
        Some(b) => {
            let level = b.health_level();
            let state = match level {
                HealthLevel::Good => CheckState::Good,
                HealthLevel::Warning => CheckState::Warning,
                HealthLevel::Critical => CheckState::Critical,
                HealthLevel::Unknown => CheckState::Unknown,
            };
            let value = match b.health_percent {
                Some(h) => format!("{} • {:.0}% dung lượng", status_text(level), h),
                None => "Chưa đọc được dung lượng".to_string(),
            };
            CheckRow {
                label: "Sức khỏe pin".to_string(),
                value,
                state,
            }
        }
        None => CheckRow {
            label: "Sức khỏe pin".to_string(),
            value: "Không phát hiện pin".to_string(),
            state: CheckState::Unknown,
        },
    }
}

fn storage_check_row(
    free: u64,
    total: u64,
    smart: Option<HealthLevel>,
    scanned: bool,
) -> CheckRow {
    let free_ratio = if total > 0 {
        free as f32 / total as f32
    } else {
        0.0
    };
    let (state, value) = if total > 0 && free_ratio <= 0.05 {
        (CheckState::Critical, "Sắp đầy • dọn dẹp ngay".to_string())
    } else if total > 0 && free_ratio <= 0.12 {
        (CheckState::Warning, "Dung lượng thấp".to_string())
    } else {
        match smart {
            Some(HealthLevel::Good) => (CheckState::Good, "Xuất sắc • SMART tốt".to_string()),
            Some(HealthLevel::Warning) => (CheckState::Warning, "SMART cảnh báo".to_string()),
            Some(HealthLevel::Critical) => (CheckState::Critical, "SMART nguy hiểm".to_string()),
            _ if scanned => (CheckState::Unknown, "Chưa đọc được SMART".to_string()),
            _ => (CheckState::Unknown, "Chưa quét ổ cứng".to_string()),
        }
    };
    CheckRow {
        label: "Ổ cứng & SSD".to_string(),
        value,
        state,
    }
}

fn thermal_check_row(temp: Option<f32>) -> CheckRow {
    match temp {
        Some(t) if t >= 85.0 => CheckRow {
            label: "Nhiệt độ CPU".to_string(),
            value: format!("Quá nhiệt • {:.0}°C", t),
            state: CheckState::Critical,
        },
        Some(t) if t >= 75.0 => CheckRow {
            label: "Nhiệt độ CPU".to_string(),
            value: format!("Hơi nóng • {:.0}°C", t),
            state: CheckState::Warning,
        },
        Some(t) => CheckRow {
            label: "Nhiệt độ CPU".to_string(),
            value: format!("Bình thường • {:.0}°C", t),
            state: CheckState::Good,
        },
        None => CheckRow {
            label: "Nhiệt độ CPU".to_string(),
            value: "Không có cảm biến".to_string(),
            state: CheckState::Unknown,
        },
    }
}

fn ram_check_row(percent: f32) -> CheckRow {
    if percent >= 92.0 {
        CheckRow {
            label: "Bộ nhớ RAM".to_string(),
            value: format!("Quá tải • {:.0}%", percent),
            state: CheckState::Critical,
        }
    } else if percent >= 80.0 {
        CheckRow {
            label: "Bộ nhớ RAM".to_string(),
            value: format!("Cao • {:.0}%", percent),
            state: CheckState::Warning,
        }
    } else {
        CheckRow {
            label: "Bộ nhớ RAM".to_string(),
            value: format!("Ổn định • {:.0}%", percent),
            state: CheckState::Good,
        }
    }
}

fn system_check_row(level: Option<HealthLevel>) -> CheckRow {
    match level {
        Some(HealthLevel::Good) => CheckRow {
            label: "Toàn vẹn hệ điều hành".to_string(),
            value: "An toàn".to_string(),
            state: CheckState::Good,
        },
        Some(HealthLevel::Warning) => CheckRow {
            label: "Toàn vẹn hệ điều hành".to_string(),
            value: "Có cảnh báo".to_string(),
            state: CheckState::Warning,
        },
        Some(HealthLevel::Critical) => CheckRow {
            label: "Toàn vẹn hệ điều hành".to_string(),
            value: "Cần sửa lỗi".to_string(),
            state: CheckState::Critical,
        },
        _ => CheckRow {
            label: "Toàn vẹn hệ điều hành".to_string(),
            value: "Chưa kiểm tra".to_string(),
            state: CheckState::Unknown,
        },
    }
}

fn recommendation(
    scanning: bool,
    has_report: bool,
    battery_health: Option<f32>,
    temp: Option<f32>,
    ram: f32,
    free_ratio: f32,
    system: Option<HealthLevel>,
) -> String {
    if scanning {
        return "Đang quét toàn bộ hệ thống. Bạn có thể tiếp tục dùng máy, kết quả sẽ hiện ngay khi xong.".to_string();
    }
    if !has_report {
        return "Bấm “Quét ngay” để kiểm tra pin, ổ cứng, nhiệt độ và hệ điều hành. Kết quả đầy đủ sẽ giúp đề xuất chính xác hơn.".to_string();
    }
    if let Some(b) = battery_health {
        if b < 60.0 {
            return format!(
                "Pin chỉ còn {:.0}% dung lượng thiết kế. Nên thay pin để tránh tụt nguồn và hỏng dữ liệu khi mất điện.",
                b
            );
        }
    }
    if let Some(t) = temp {
        if t >= 80.0 {
            return "Nhiệt độ CPU đang cao. Hãy kiểm tra quạt, vệ sinh tản nhiệt và tránh dùng máy trên giường/đệm.".to_string();
        }
    }
    if free_ratio > 0.0 && free_ratio < 0.12 {
        return "Ổ cứng sắp đầy. Mở mục Storage & SSD để xoá tệp lớn hoặc tệp lâu không dùng, giúp máy chạy nhanh hơn.".to_string();
    }
    if ram >= 80.0 {
        return "RAM đang dùng nhiều. Đóng bớt trình duyệt/ứng dụng nền để giảm tải và hạn chế treo máy.".to_string();
    }
    if matches!(system, Some(HealthLevel::Warning | HealthLevel::Critical)) {
        return "Phát hiện dấu hiệu lỗi hệ thống. Mở Diagnostics & Scan để xem chi tiết và chạy công cụ sửa lỗi.".to_string();
    }
    "Tắt bớt ứng dụng khởi động không cần thiết để máy khởi động nhanh hơn và tiết kiệm pin.".to_string()
}
