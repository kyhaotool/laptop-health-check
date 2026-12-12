use crate::models::Language;
use crate::storage;
use crate::ui::HealthCheckApp;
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
        ui.strong("Nguyên tắc Bảo mật & Minh bạch");
        ui.separator();
        ui.label("1. Không chạy ngầm: Mọi tác vụ chỉ chạy khi bạn bấm nút và dừng hoàn toàn khi đóng cửa sổ.");
        ui.label("2. Không thu thập dữ liệu: Không có kết nối mạng ra ngoài, không telemetry, không gửi báo cáo tự động.");
        ui.label("3. Dữ liệu lưu hoàn toàn cục bộ tại:");
        ui.monospace(storage::default_db_path().to_string_lossy().to_string());
        ui.label("4. Quyền Administrator tối thiểu: Chỉ yêu cầu UAC 1 lần duy nhất khi bạn chọn chạy chkdsk / SFC / DISM.");
        ui.label("5. Không tự động xóa tệp hay sửa hệ thống: Mọi hành động xóa tệp đều yêu cầu hộp thoại xác nhận.");
    });
}
