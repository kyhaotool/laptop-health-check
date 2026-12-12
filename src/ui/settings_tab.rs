use crate::models::Language;
use crate::storage;
use crate::ui::HealthCheckApp;
use crate::updater;
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    ui.heading("Cài đặt & Cam kết Minh bạch");
    ui.add_space(8.0);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.strong("Giao diện & Ngôn ngữ");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Ngôn ngữ:");
            ui.radio_value(&mut app.lang, Language::Vi, "Tiếng Việt");
            ui.radio_value(&mut app.lang, Language::En, "English");
        });
        ui.checkbox(&mut app.dark_mode, "Chế độ tối (Dark Mode)");
    });

    ui.add_space(10.0);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.strong("Chế độ chạy ngầm (tùy chọn, minh bạch)");
        ui.separator();
        ui.label("Mặc định TẮT. Chỉ bật khi bạn cần giám sát máy test.");
        let bg_before = app.background_mode_enabled;
        let auto_before = app.auto_scan_enabled;
        let interval_before = app.auto_scan_interval_minutes;

        ui.checkbox(&mut app.background_mode_enabled, "Bật chạy ngầm khi đóng cửa sổ (thu nhỏ xuống taskbar, app vẫn chạy)");
        ui.checkbox(&mut app.start_minimized, "Khởi động ẩn/minimized (phù hợp chạy cùng Windows)");
        ui.checkbox(&mut app.auto_scan_enabled, "Bật tự quét định kỳ khi đang chạy ngầm");
        ui.horizontal(|ui| {
            ui.label("Chu kỳ tự quét (phút):");
            ui.add(egui::DragValue::new(&mut app.auto_scan_interval_minutes).range(1..=1440));
        });

        if !app.background_mode_enabled {
            app.auto_scan_enabled = false;
        }

        let changed = bg_before != app.background_mode_enabled
            || auto_before != app.auto_scan_enabled
            || interval_before != app.auto_scan_interval_minutes;
        if changed {
            app.sync_auto_scan_schedule();
            app.persist_runtime_status();
        }

        ui.horizontal(|ui| {
            if ui.button("💾 Lưu cài đặt").clicked() {
                app.save_settings();
            }
            let status = if app.background_mode_enabled { "ĐANG BẬT" } else { "ĐANG TẮT" };
            let color = if app.background_mode_enabled {
                egui::Color32::from_rgb(34, 197, 94)
            } else {
                egui::Color32::from_rgb(148, 163, 184)
            };
            ui.colored_label(color, format!("Trạng thái: {}", status));
        });

        ui.add_space(4.0);
        ui.label("Admin/máy test có thể kiểm tra trạng thái tại:");
        ui.monospace(storage::default_status_path().to_string_lossy().to_string());
        ui.monospace(storage::default_settings_path().to_string_lossy().to_string());
        if app.is_admin {
            ui.colored_label(egui::Color32::from_rgb(34, 197, 94), "Bạn đang ở quyền Admin: có thể bật/tắt trực tiếp cho máy test.");
        } else {
            ui.colored_label(egui::Color32::from_rgb(234, 179, 8), "Bạn đang ở quyền thường: vẫn có thể bật/tắt, nhưng một số tác vụ quét sâu cần Admin.");
        }
    });

    ui.add_space(10.0);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.strong("Cập nhật ứng dụng");
        ui.separator();
        ui.label(format!("Phiên bản hiện tại: v{}", updater::CURRENT_VERSION));
        ui.horizontal(|ui| {
            if ui.button("🔎 Kiểm tra cập nhật").clicked() {
                app.start_update_check();
            }
            if app.update_checking {
                ui.spinner();
            }
        });
        if let Some(status) = &app.update_status {
            ui.label(status);
        }
        if let Some(info) = app.update_available.clone() {
            ui.horizontal(|ui| {
                let btn = egui::Button::new(egui::RichText::new("⚡ Cập nhật 1 bấm (tự tải & cài)").strong());
                if ui.add(btn).clicked() {
                    app.start_self_update();
                }
                if ui.button("⬇ Chỉ tải file").clicked() {
                    let url = info.download_url.clone().unwrap_or(info.url.clone());
                    if let Err(e) = updater::open_url(&url) {
                        app.status_toast = Some(e);
                    }
                }
                if ui.button("Mở trang Release").clicked() {
                    if let Err(e) = updater::open_url(&info.url) {
                        app.status_toast = Some(e);
                    }
                }
            });
            ui.small("Cập nhật 1 bấm sẽ tải bản mới, tự thay file hiện tại và mở lại app. (Nếu cài trong Program Files có thể cần quyền Admin.)");
        }
    });

    ui.add_space(10.0);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.strong("Nguyên tắc Bảo mật & Minh bạch");
        ui.separator();
        ui.label("1. Mặc định KHÔNG chạy ngầm. Chỉ chạy ngầm khi bạn tự bật công tắc ở trên.");
        ui.label("2. Không thu thập dữ liệu: Không có kết nối mạng ra ngoài, không telemetry, không gửi báo cáo tự động.");
        ui.label("3. Dữ liệu lưu hoàn toàn cục bộ tại:");
        ui.monospace(storage::default_db_path().to_string_lossy().to_string());
        ui.label("4. Quyền Administrator tối thiểu: Chỉ yêu cầu UAC 1 lần duy nhất khi bạn chọn chạy chkdsk / SFC / DISM.");
        ui.label("5. Không tự động xóa tệp hay sửa hệ thống: Mọi hành động xóa tệp đều yêu cầu hộp thoại xác nhận.");
    });
}
