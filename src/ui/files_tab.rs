use crate::models::{
    format_bytes, MAX_FILE_THRESHOLD_BYTES, SLIDER_MIN_FILE_THRESHOLD_BYTES,
};
use crate::scanner::files as file_scanner;
use crate::ui::{FileSort, HealthCheckApp, SizeUnit};
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    ui.heading("Quét ổ cứng & Tệp tin (Ngưỡng từ 1 KB đến 10 GB)");
    ui.add_space(6.0);

    // Configuration panel
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("Thư mục quét:");
            ui.text_edit_singleline(&mut app.scan_root);
            if ui.button("Chọn thư mục...").clicked() {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    app.scan_root = folder.to_string_lossy().to_string();
                }
            }
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Xem tệp có dung lượng >= :");

            let max_for_unit = match app.size_unit {
                SizeUnit::B => MAX_FILE_THRESHOLD_BYTES as f64,
                SizeUnit::KB => (MAX_FILE_THRESHOLD_BYTES / 1024) as f64,
                SizeUnit::MB => (MAX_FILE_THRESHOLD_BYTES / (1024 * 1024)) as f64,
                SizeUnit::GB => 10.0,
            };

            let drag_resp = ui.add(
                egui::DragValue::new(&mut app.size_input_val)
                    .range(0.0..=max_for_unit)
                    .speed(0.5),
            );

            let mut selected_unit = app.size_unit;
            egui::ComboBox::from_id_salt("size_unit_combo")
                .selected_text(match app.size_unit {
                    SizeUnit::B => "B",
                    SizeUnit::KB => "KB",
                    SizeUnit::MB => "MB",
                    SizeUnit::GB => "GB",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut selected_unit, SizeUnit::B, "B");
                    ui.selectable_value(&mut selected_unit, SizeUnit::KB, "KB");
                    ui.selectable_value(&mut selected_unit, SizeUnit::MB, "MB");
                    ui.selectable_value(&mut selected_unit, SizeUnit::GB, "GB");
                });
            if selected_unit != app.size_unit {
                // Convert the displayed number so the threshold in bytes does not jump.
                app.set_size_unit(selected_unit);
            }

            if drag_resp.changed() {
                app.sync_threshold_from_input();
            }

            // Logarithmic slider from 1 KB (2^10) to 10 GB (~10_737_418_240)
            let min_log = (SLIDER_MIN_FILE_THRESHOLD_BYTES as f64).log2();
            let max_log = (MAX_FILE_THRESHOLD_BYTES as f64).log2();
            let mut log_val = (app.min_size_bytes.max(SLIDER_MIN_FILE_THRESHOLD_BYTES) as f64).log2();
            if ui
                .add(
                    egui::Slider::new(&mut log_val, min_log..=max_log)
                        .show_value(false)
                        .text(format_bytes(app.min_size_bytes)),
                )
                .changed()
            {
                let bytes = (2.0_f64.powf(log_val))
                    .round()
                    .clamp(SLIDER_MIN_FILE_THRESHOLD_BYTES as f64, MAX_FILE_THRESHOLD_BYTES as f64)
                    as u64;
                app.set_threshold_bytes(bytes);
            }
        });

        ui.horizontal(|ui| {
            ui.label("Chọn nhanh:");
            let presets: &[(&str, u64)] = &[
                ("1 KB", SLIDER_MIN_FILE_THRESHOLD_BYTES),
                ("1 MB", 1024 * 1024),
                ("10 MB", 10 * 1024 * 1024),
                ("100 MB", 100 * 1024 * 1024),
                ("500 MB", 500 * 1024 * 1024),
                ("1 GB", 1024 * 1024 * 1024),
                ("5 GB", 5 * 1024 * 1024 * 1024),
                ("10 GB (Tối đa)", MAX_FILE_THRESHOLD_BYTES),
            ];
            for (label, val) in presets {
                if ui.button(*label).clicked() {
                    app.set_threshold_bytes(*val);
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("Đánh dấu 'lâu không dùng' nếu >= ");
            ui.add(egui::DragValue::new(&mut app.old_days_threshold).range(1..=3650));
            ui.label("ngày");
            ui.separator();
            if ui
                .add_enabled(!app.is_scanning, egui::Button::new("🔍 Quét lại ngay"))
                .clicked()
            {
                app.include_file_scan = true;
                app.trigger_full_scan();
            }
        });
    });

    ui.add_space(8.0);

    if let Some(fb) = &app.delete_feedback {
        ui.colored_label(egui::Color32::from_rgb(59, 130, 246), fb);
    }

    let Some(rep) = &app.current_report else {
        ui.label("Chưa có dữ liệu quét tệp. Chọn ngưỡng dung lượng (1 KB – 10 GB) rồi bấm 'Quét lại ngay'.");
        return;
    };
    let Some(files_res) = &rep.files else {
        ui.label("Lần quét gần nhất không bật quét tệp tin.");
        return;
    };

    // Filter & sort bar
    ui.horizontal(|ui| {
        ui.label("Tìm kiếm:");
        ui.text_edit_singleline(&mut app.file_search);
        ui.checkbox(&mut app.only_old_files, "Chỉ hiện tệp lâu không dùng");

        ui.separator();
        ui.label("Sắp xếp:");
        if ui.selectable_label(app.sort_col == FileSort::Size, "Dung lượng").clicked() {
            if app.sort_col == FileSort::Size {
                app.sort_desc = !app.sort_desc;
            } else {
                app.sort_col = FileSort::Size;
                app.sort_desc = true;
            }
        }
        if ui.selectable_label(app.sort_col == FileSort::DaysOld, "Số ngày chưa dùng").clicked() {
            if app.sort_col == FileSort::DaysOld {
                app.sort_desc = !app.sort_desc;
            } else {
                app.sort_col = FileSort::DaysOld;
                app.sort_desc = true;
            }
        }
        if ui.selectable_label(app.sort_col == FileSort::Name, "Tên").clicked() {
            if app.sort_col == FileSort::Name {
                app.sort_desc = !app.sort_desc;
            } else {
                app.sort_col = FileSort::Name;
                app.sort_desc = false;
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let sel_count = app.selected_files.len();
            if ui
                .add_enabled(
                    sel_count > 0,
                    egui::Button::new(format!("🗑 Xóa {} tệp đã chọn...", sel_count))
                        .fill(egui::Color32::from_rgb(220, 38, 38)),
                )
                .clicked()
            {
                app.show_delete_confirm = true;
            }
        });
    });

    ui.label(format!(
        "Đã duyệt {} tệp | Đạt ngưỡng >= {}: {} tệp (Tổng {})",
        files_res.total_files_scanned,
        format_bytes(files_res.min_size_bytes),
        files_res.matching_files.len(),
        format_bytes(files_res.total_matching_bytes)
    ));
    ui.separator();

    let search_lower = app.file_search.to_lowercase();
    let mut rows: Vec<_> = files_res
        .matching_files
        .iter()
        .filter(|f| {
            if app.only_old_files && !f.is_old {
                return false;
            }
            if !search_lower.is_empty()
                && !f.name.to_lowercase().contains(&search_lower)
                && !f.path.to_lowercase().contains(&search_lower)
            {
                return false;
            }
            true
        })
        .cloned()
        .collect();

    rows.sort_by(|a, b| {
        let ord = match app.sort_col {
            FileSort::Size => a.size_bytes.cmp(&b.size_bytes),
            FileSort::DaysOld => a.days_since_access.cmp(&b.days_since_access),
            FileSort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        };
        if app.sort_desc { ord.reverse() } else { ord }
    });

    egui::ScrollArea::both().show(ui, |ui| {
        egui::Grid::new("files_table_grid")
            .striped(true)
            .min_col_width(60.0)
            .show(ui, |ui| {
                ui.strong("Chọn");
                ui.strong("Tên tệp");
                ui.strong("Dung lượng");
                ui.strong("Truy cập cuối");
                ui.strong("Đường dẫn");
                ui.end_row();

                for f in rows.iter().take(500) {
                    let mut checked = app.selected_files.contains(&f.path);
                    if ui.checkbox(&mut checked, "").changed() {
                        if checked {
                            app.selected_files.insert(f.path.clone());
                        } else {
                            app.selected_files.remove(&f.path);
                        }
                    }
                    ui.label(&f.name);
                    ui.label(format_bytes(f.size_bytes));
                    if f.is_old {
                        ui.colored_label(
                            egui::Color32::from_rgb(234, 179, 8),
                            format!("{} ({} ngày)", f.last_accessed, f.days_since_access),
                        );
                    } else {
                        ui.label(format!("{} ({} ngày)", f.last_accessed, f.days_since_access));
                    }
                    ui.monospace(&f.path);
                    ui.end_row();
                }
            });
    });

    // Safe delete confirmation dialog
    if app.show_delete_confirm {
        let paths: Vec<String> = app.selected_files.iter().cloned().collect();
        egui::Window::new("Xác nhận xóa tệp tin")
            .collapsible(false)
            .resizable(true)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.colored_label(
                    egui::Color32::from_rgb(239, 68, 68),
                    format!("Bạn sắp xóa vĩnh viễn {} tệp tin sau:", paths.len()),
                );
                egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                    for p in &paths {
                        ui.monospace(p);
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Xác nhận XÓA").clicked() {
                        let results = file_scanner::delete_files_safely(&paths);
                        let ok_count = results.iter().filter(|(_, r)| r.is_ok()).count();
                        let err_count = results.len() - ok_count;
                        if let Some(rep) = &mut app.current_report {
                            if let Some(f_res) = &mut rep.files {
                                let deleted_set: std::collections::HashSet<String> = results
                                    .into_iter()
                                    .filter_map(|(p, r)| if r.is_ok() { Some(p) } else { None })
                                    .collect();
                                f_res.matching_files.retain(|f| !deleted_set.contains(&f.path));
                            }
                        }
                        app.selected_files.clear();
                        app.show_delete_confirm = false;
                        app.delete_feedback = Some(format!(
                            "Đã xóa {} tệp (thất bại: {}).",
                            ok_count, err_count
                        ));
                    }
                    if ui.button("Hủy").clicked() {
                        app.show_delete_confirm = false;
                    }
                });
            });
    }
}
