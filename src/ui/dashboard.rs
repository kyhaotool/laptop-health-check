use crate::i18n::t;
use crate::models::{format_bytes, format_duration, HealthLevel};
use crate::ui::HealthCheckApp;
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    let tx = t(app.lang);

    ui.heading(tx.tab_dashboard);
    ui.add_space(6.0);

    // Action Bar
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal(|ui| {
            let btn_text = if app.is_scanning {
                tx.btn_scanning
            } else {
                tx.btn_full_scan
            };
            let scan_btn = egui::Button::new(
                egui::RichText::new(btn_text)
                    .size(16.0)
                    .strong()
                    .color(egui::Color32::WHITE),
            )
            .fill(if app.is_scanning {
                egui::Color32::from_rgb(100, 116, 139)
            } else {
                egui::Color32::from_rgb(37, 99, 235)
            })
            .min_size(egui::vec2(210.0, 38.0));

            if ui.add_enabled(!app.is_scanning, scan_btn).clicked() {
                app.trigger_full_scan();
            }

            ui.vertical(|ui| {
                ui.checkbox(&mut app.include_file_scan, format!(
                    "Quét ổ cứng & tệp tin (ngưỡng >= {})",
                    format_bytes(app.min_size_bytes)
                ));
                ui.checkbox(
                    &mut app.include_system_repairs,
                    "Chạy chkdsk / SFC / DISM (cần quyền Admin 1 lần)",
                );
            });
        });

        if app.is_scanning || app.progress > 0.0 {
            ui.add_space(6.0);
            ui.add(
                egui::ProgressBar::new(app.progress)
                    .text(&app.progress_label)
                    .animate(app.is_scanning),
            );
        }
    });

    ui.add_space(10.0);

    let Some(report) = app.current_report.clone() else {
        ui.label("Chưa có kết quả quét trong phiên này. Hãy bấm \"Bắt đầu quét toàn bộ\" để kiểm tra máy.");
        return;
    };

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.columns(3, |cols| {
            // Card 1: CPU & System
            egui::Frame::group(cols[0].style()).show(&mut cols[0], |ui| {
                ui.strong("🖥 Máy tính & CPU");
                ui.separator();
                ui.label(format!("Tên máy: {}", report.hardware.hostname));
                ui.label(format!("CPU: {}", report.hardware.cpu_brand));
                ui.label(format!(
                    "Nhân/Luồng: {}/{} | Tải: {:.1}%",
                    report.hardware.physical_cores,
                    report.hardware.logical_cores,
                    report.hardware.cpu_usage_percent
                ));
                ui.label(format!(
                    "Thời gian bật máy: {}",
                    format_duration(report.hardware.uptime_seconds)
                ));
            });

            // Card 2: RAM
            let ram_pct = if report.hardware.total_ram_bytes > 0 {
                (report.hardware.used_ram_bytes as f64 / report.hardware.total_ram_bytes as f64)
                    * 100.0
            } else {
                0.0
            };
            let ram_level = if ram_pct > 90.0 {
                HealthLevel::Critical
            } else if ram_pct > 75.0 {
                HealthLevel::Warning
            } else {
                HealthLevel::Good
            };
            egui::Frame::group(cols[1].style()).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.strong("🧠 Bộ nhớ RAM");
                    ui.colored_label(
                        HealthCheckApp::health_color(ram_level),
                        format!("● {}", app.health_label(ram_level)),
                    );
                });
                ui.separator();
                ui.label(format!(
                    "Tổng RAM: {}",
                    format_bytes(report.hardware.total_ram_bytes)
                ));
                ui.label(format!(
                    "Đang dùng: {} ({:.1}%)",
                    format_bytes(report.hardware.used_ram_bytes),
                    ram_pct
                ));
                ui.label(format!(
                    "Còn trống: {}",
                    format_bytes(report.hardware.available_ram_bytes)
                ));
            });

            // Card 3: Disk SMART
            let worst_disk = report
                .hardware
                .smart_disks
                .iter()
                .map(|d| d.level)
                .max_by_key(|l| match l {
                    HealthLevel::Critical => 3,
                    HealthLevel::Warning => 2,
                    HealthLevel::Good => 1,
                    HealthLevel::Unknown => 0,
                })
                .unwrap_or(HealthLevel::Unknown);

            egui::Frame::group(cols[2].style()).show(&mut cols[2], |ui| {
                ui.horizontal(|ui| {
                    ui.strong("💾 Tình trạng ổ cứng");
                    ui.colored_label(
                        HealthCheckApp::health_color(worst_disk),
                        format!("● {}", app.health_label(worst_disk)),
                    );
                });
                ui.separator();
                for d in &report.hardware.smart_disks {
                    ui.horizontal(|ui| {
                        ui.colored_label(HealthCheckApp::health_color(d.level), "●");
                        ui.label(format!("{}: {}", d.friendly_name, d.health_status));
                    });
                }
            });
        });

        ui.add_space(10.0);

        ui.columns(2, |cols| {
            // System Health summary
            egui::Frame::group(cols[0].style()).show(&mut cols[0], |ui| {
                ui.strong("🛡 Kiểm tra hệ thống & Lỗi");
                ui.separator();
                if let Some(sys) = &report.system {
                    ui.horizontal(|ui| {
                        ui.colored_label(HealthCheckApp::health_color(sys.chkdsk_level), "●");
                        ui.label(format!("chkdsk: {}", sys.chkdsk_summary));
                    });
                    ui.horizontal(|ui| {
                        ui.colored_label(HealthCheckApp::health_color(sys.sfc_level), "●");
                        ui.label(format!("SFC: {}", sys.sfc_summary));
                    });
                    ui.horizontal(|ui| {
                        ui.colored_label(HealthCheckApp::health_color(sys.dism_level), "●");
                        ui.label(format!("DISM: {}", sys.dism_summary));
                    });
                    ui.label(format!("Sự kiện lỗi/cảnh báo đọc được: {}", sys.events.len()));
                } else {
                    ui.label("Đang chờ kết quả...");
                }
            });

            // File scan summary
            egui::Frame::group(cols[1].style()).show(&mut cols[1], |ui| {
                ui.strong("📂 Quét ổ cứng & Tệp tin");
                ui.separator();
                if let Some(files) = &report.files {
                    ui.label(format!("Thư mục: {}", files.root_path));
                    ui.label(format!(
                        "Ngưỡng dung lượng: >= {} | Đã duyệt: {} tệp",
                        format_bytes(files.min_size_bytes),
                        files.total_files_scanned
                    ));
                    ui.label(format!(
                        "Tìm thấy: {} tệp đạt ngưỡng (Tổng: {})",
                        files.matching_files.len(),
                        format_bytes(files.total_matching_bytes)
                    ));
                    ui.label(format!(
                        "Tệp lâu không dùng (>= {} ngày): {}",
                        files.old_days_threshold, files.old_files_count
                    ));
                } else {
                    ui.label("Không bật quét tệp tin trong lần chạy này.");
                }
            });
        });
    });
}
