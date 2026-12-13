use crate::ui::HealthCheckApp;
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    ui.heading("Kiểm tra Hệ thống & Event Viewer");
    ui.add_space(6.0);

    let Some(rep) = &app.current_report else {
        ui.label("Chưa có dữ liệu kiểm tra hệ thống. Hãy bấm \"Bắt đầu quét toàn bộ\" ở tab Tổng quan.");
        return;
    };
    let Some(sys) = &rep.system else {
        ui.label("Đang chờ kết quả kiểm tra hệ thống...");
        return;
    };

    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong("Công cụ kiểm tra tính toàn vẹn hệ thống");
            ui.separator();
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

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong(format!(
                "Nhật ký lỗi gần đây ({} sự kiện) & Gợi ý nguyên nhân",
                sys.events.len()
            ));
            ui.separator();
            if sys.events.is_empty() {
                ui.label("Không ghi nhận lỗi/cảnh báo nào gần đây.");
            } else {
                for ev in &sys.events {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(HealthCheckApp::health_color(ev.severity), "●");
                            ui.strong(format!("[{}] {} (ID: {})", ev.log_name, ev.provider, ev.event_id));
                            ui.label(&ev.time_created);
                        });
                        ui.label(&ev.message);
                        ui.colored_label(
                            egui::Color32::from_rgb(59, 130, 246),
                            format!("💡 Gợi ý: {}", ev.hint),
                        );
                    });
                    ui.add_space(4.0);
                }
            }
        });
    });
}
