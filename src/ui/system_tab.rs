use crate::models::format_bytes;
use crate::ui::{theme, HealthCheckApp};
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    theme::glass().show(ui, |ui| {
        ui.horizontal(|ui| {
            theme::icon_chip(ui, "✚", theme::CYAN);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("Quét & chẩn đoán")
                        .size(15.0)
                        .strong()
                        .color(theme::TEXT),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "Ngưỡng tệp: {} • Thư mục: {}",
                        format_bytes(app.min_size_bytes),
                        app.scan_root
                    ))
                    .size(10.5)
                    .color(theme::MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if app.is_scanning {
                    "Đang quét..."
                } else {
                    "⚡ Quét ngay"
                };
                let btn = egui::Button::new(
                    egui::RichText::new(label)
                        .size(13.0)
                        .strong()
                        .color(theme::BG_DEEP),
                )
                .fill(theme::CYAN)
                .stroke(egui::Stroke::new(1.0_f32, theme::CYAN_BRIGHT))
                .rounding(egui::Rounding::same(10.0))
                .min_size(egui::vec2(138.0, 36.0));
                if ui.add_enabled(!app.is_scanning, btn).clicked() {
                    app.trigger_full_scan();
                }
            });
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(
                &mut app.include_file_scan,
                "Quét ổ cứng & tệp tin (ngưỡng đã chọn)",
            );
            ui.checkbox(
                &mut app.include_system_repairs,
                "Kiểm tra sửa lỗi hệ thống (chkdsk / SFC / DISM)",
            );
            if ui
                .button("⚙ Tuỳ chọn tệp")
                .on_hover_text("Mở mục Storage & SSD để chỉnh ngưỡng 1 KB – 10 GB")
                .clicked()
            {
                app.active_tab = crate::ui::Tab::Storage;
            }
        });
        if app.is_scanning || app.progress > 0.0 {
            ui.add_space(8.0);
            theme::progress(ui, app.progress, theme::CYAN, 6.0);
            ui.label(
                egui::RichText::new(&app.progress_label)
                    .size(10.5)
                    .color(theme::MUTED),
            );
        }
    });

    ui.add_space(14.0);

    let Some(rep) = &app.current_report else {
        ui.label(
            egui::RichText::new(
                "Chưa có dữ liệu kiểm tra hệ thống. Bấm “Quét ngay” để bắt đầu.",
            )
            .size(12.0)
            .color(theme::MUTED),
        );
        return;
    };
    let Some(sys) = &rep.system else {
        ui.label(
            egui::RichText::new("Đang chờ kết quả kiểm tra hệ thống...")
                .size(12.0)
                .color(theme::MUTED),
        );
        return;
    };

    egui::ScrollArea::vertical().show(ui, |ui| {
        theme::glass().show(ui, |ui| {
            theme::section_label(ui, "System Integrity");
            ui.label(
                egui::RichText::new("Công cụ kiểm tra tính toàn vẹn hệ thống")
                    .size(15.0)
                    .strong()
                    .color(theme::TEXT),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.colored_label(HealthCheckApp::health_color(sys.chkdsk_level), "●");
                ui.label(format!("chkdsk /scan: {}", sys.chkdsk_summary));
            });
            ui.horizontal(|ui| {
                ui.colored_label(HealthCheckApp::health_color(sys.sfc_level), "●");
                ui.label(format!("SFC /scannow: {}", sys.sfc_summary));
            });
            ui.horizontal(|ui| {
                ui.colored_label(HealthCheckApp::health_color(sys.dism_level), "●");
                ui.label(format!("DISM RestoreHealth: {}", sys.dism_summary));
            });
        });

        ui.add_space(10.0);

        theme::glass().show(ui, |ui| {
            theme::section_label(ui, "Recent Events");
            ui.label(
                egui::RichText::new(format!(
                    "Nhật ký lỗi gần đây ({} sự kiện)",
                    sys.events.len()
                ))
                .size(15.0)
                .strong()
                .color(theme::TEXT),
            );
            ui.add_space(6.0);
            if sys.events.is_empty() {
                ui.label("Không ghi nhận lỗi/cảnh báo nào gần đây.");
            } else {
                for ev in &sys.events {
                    egui::Frame::none()
                        .fill(theme::a(egui::Color32::WHITE, 5))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    HealthCheckApp::health_color(ev.severity),
                                    "●",
                                );
                                ui.strong(format!(
                                    "[{}] {} (ID: {})",
                                    ev.log_name, ev.provider, ev.event_id
                                ));
                                ui.label(
                                    egui::RichText::new(&ev.time_created)
                                        .size(10.5)
                                        .color(theme::MUTED),
                                );
                            });
                            ui.label(egui::RichText::new(&ev.message).size(12.0));
                            ui.colored_label(
                                theme::CYAN,
                                format!("💡 Gợi ý: {}", ev.hint),
                            );
                        });
                    ui.add_space(4.0);
                }
            }
        });
    });
}
