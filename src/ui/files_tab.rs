// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::models::{format_bytes, MAX_FILE_THRESHOLD_BYTES, SLIDER_MIN_FILE_THRESHOLD_BYTES};
use crate::scanner::files as file_scanner;
use crate::ui::{theme, FileSort, HealthCheckApp, SizeUnit};
use eframe::egui;

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    // Storage overview (live, no scan required)
    let disks = app.live_disks.clone();
    theme::glass().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Tổng quan ổ cứng")
                    .size(15.0)
                    .strong()
                    .color(theme::TEXT),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let smart = app
                    .current_report
                    .as_ref()
                    .and_then(|r| r.hardware.smart_disks.first());
                match smart {
                    Some(d) => {
                        let color = HealthCheckApp::health_color(d.level);
                        theme::pill(ui, &format!("SMART: {}", d.health_status), color);
                    }
                    None => {
                        theme::pill(ui, "SMART: chưa quét", theme::MUTED);
                    }
                }
            });
        });
        ui.add_space(6.0);
        if disks.is_empty() {
            ui.label(
                egui::RichText::new("Đang đọc danh sách ổ đĩa...")
                    .size(11.5)
                    .color(theme::MUTED),
            );
        } else {
            for disk in &disks {
                if disk.total_bytes == 0 {
                    continue;
                }
                let used = disk.total_bytes.saturating_sub(disk.available_bytes);
                let pct = used as f32 / disk.total_bytes as f32;
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{} ({})", disk.mount_point, disk.file_system))
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{} / {}",
                            format_bytes(used),
                            format_bytes(disk.total_bytes)
                        ))
                        .size(10.5)
                        .color(theme::MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", pct * 100.0))
                                .size(10.5)
                                .color(if pct > 0.9 { theme::AMBER } else { theme::CYAN }),
                        );
                    });
                });
                theme::progress(
                    ui,
                    pct,
                    if pct > 0.9 { theme::AMBER } else { theme::CYAN },
                    5.0,
                );
                ui.add_space(6.0);
            }
        }
    });

    ui.add_space(12.0);

    folder_usage(app, ui);
    let ctx = ui.ctx().clone();
    delete_confirm_dialog(app, &ctx);

    ui.add_space(12.0);

    ui.horizontal(|ui| {
        theme::section_label(ui, "File Scanner");
        ui.label(
            egui::RichText::new("Ngưỡng 1 KB – 10 GB")
                .size(10.5)
                .color(theme::MUTED),
        );
    });
    ui.add_space(4.0);

    // Configuration panel
    theme::glass().show(ui, |ui| {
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
            let mut log_val =
                (app.min_size_bytes.max(SLIDER_MIN_FILE_THRESHOLD_BYTES) as f64).log2();
            if ui
                .add(
                    egui::Slider::new(&mut log_val, min_log..=max_log)
                        .show_value(false)
                        .text(format_bytes(app.min_size_bytes)),
                )
                .changed()
            {
                let bytes = (2.0_f64.powf(log_val)).round().clamp(
                    SLIDER_MIN_FILE_THRESHOLD_BYTES as f64,
                    MAX_FILE_THRESHOLD_BYTES as f64,
                ) as u64;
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
        if ui
            .selectable_label(app.sort_col == FileSort::Size, "Dung lượng")
            .clicked()
        {
            if app.sort_col == FileSort::Size {
                app.sort_desc = !app.sort_desc;
            } else {
                app.sort_col = FileSort::Size;
                app.sort_desc = true;
            }
        }
        if ui
            .selectable_label(app.sort_col == FileSort::DaysOld, "Số ngày chưa dùng")
            .clicked()
        {
            if app.sort_col == FileSort::DaysOld {
                app.sort_desc = !app.sort_desc;
            } else {
                app.sort_col = FileSort::DaysOld;
                app.sort_desc = true;
            }
        }
        if ui
            .selectable_label(app.sort_col == FileSort::Name, "Tên")
            .clicked()
        {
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

    let shown = files_res.matching_files.len();
    let matching = files_res.matching_count.max(shown);
    ui.label(format!(
        "Đã duyệt {} tệp | Đạt ngưỡng >= {}: {} tệp (Tổng {}){}",
        files_res.total_files_scanned,
        format_bytes(files_res.min_size_bytes),
        matching,
        format_bytes(files_res.total_matching_bytes),
        if matching > shown {
            format!(" • bảng hiển thị {} tệp lớn nhất", shown)
        } else {
            String::new()
        }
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
        if app.sort_desc {
            ord.reverse()
        } else {
            ord
        }
    });

    // File table: horizontal scroll only, so wide columns stay reachable while the
    // page itself keeps a single vertical scroll.
    egui::ScrollArea::horizontal()
        .id_salt("files_table_hscroll")
        .show(ui, |ui| {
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
                            ui.label(format!(
                                "{} ({} ngày)",
                                f.last_accessed, f.days_since_access
                            ));
                        }
                        ui.monospace(&f.path);
                        ui.end_row();
                    }
                });
        });
}

fn delete_confirm_dialog(app: &mut HealthCheckApp, ctx: &egui::Context) {
    if !app.show_delete_confirm {
        return;
    }
    let paths: Vec<String> = app.selected_files.iter().cloned().collect();
    egui::Window::new("Xác nhận xóa tệp tin")
        .collapsible(false)
        .resizable(true)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.colored_label(
                egui::Color32::from_rgb(239, 68, 68),
                format!("Bạn sắp xóa vĩnh viễn {} tệp tin sau:", paths.len()),
            );
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .show(ui, |ui| {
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
                            f_res
                                .matching_files
                                .retain(|f| !deleted_set.contains(&f.path));
                        }
                    }
                    app.selected_files.clear();
                    app.show_delete_confirm = false;
                    app.delete_feedback = Some(format!(
                        "Đã xóa {} tệp (thất bại: {}).",
                        ok_count, err_count
                    ));
                    // Refresh the folder browser after deletions.
                    app.du_cache.clear();
                    app.start_dir_usage_scan();
                }
                if ui.button("Hủy").clicked() {
                    app.show_delete_confirm = false;
                }
            });
        });
}

/// Disk-usage style folder browser: aggregate per subfolder, drill down to
/// find big files that can be deleted.
fn folder_usage(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    if app.du_usage.is_none() && !app.du_scanning() {
        app.start_dir_usage_scan();
    }

    ui.horizontal(|ui| {
        theme::section_label(ui, "Dung lượng theo thư mục");
        ui.label(
            egui::RichText::new("Mở từng thư mục để tìm tệp có thể xoá")
                .size(10.5)
                .color(theme::MUTED),
        );
    });
    ui.add_space(4.0);

    theme::glass().show(ui, |ui| {
        // Breadcrumb + actions
        let mut go: Option<std::path::PathBuf> = None;
        ui.horizontal(|ui| {
            let home = std::path::PathBuf::from(file_scanner::default_scan_root());
            if ui.small_button("🏠").on_hover_text("Thư mục gốc").clicked() {
                go = Some(home.clone());
            }
            if let Ok(rel) = app.du_path.strip_prefix(&home) {
                let mut acc = home.clone();
                for comp in rel.components() {
                    acc.push(comp);
                    ui.label(egui::RichText::new("›").color(theme::FAINT));
                    let name = comp.as_os_str().to_string_lossy().to_string();
                    if ui.selectable_label(false, name).clicked() {
                        go = Some(acc.clone());
                    }
                }
            } else {
                ui.label(
                    egui::RichText::new(app.du_path.to_string_lossy())
                        .size(11.0)
                        .color(theme::MUTED),
                );
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🔄 Quét lại").clicked() {
                    app.du_cache.remove(&app.du_path);
                    app.start_dir_usage_scan();
                }
            });
        });
        if let Some(p) = go {
            app.navigate_du(p);
        }

        ui.add_space(4.0);
        if app.du_scanning() {
            let scanned = app.du_progress.load(std::sync::atomic::Ordering::Relaxed);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    egui::RichText::new(format!("Đang quét… {} mục", thousands(scanned)))
                        .size(11.0)
                        .color(theme::MUTED),
                );
            });
            ui.add_space(4.0);
        }

        let usage = app.du_usage.clone();
        let Some(usage) = usage else {
            return;
        };

        ui.label(
            egui::RichText::new(format!(
                "Tổng: {} • {} tệp • {} mục (gồm thư mục)",
                format_bytes(usage.total_size),
                thousands(usage.total_files),
                thousands(usage.total_items)
            ))
            .size(11.5)
            .color(theme::MUTED),
        );
        ui.add_space(6.0);

        if usage.entries.is_empty() {
            ui.label(
                egui::RichText::new("Thư mục trống hoặc không có quyền truy cập.")
                    .size(11.5)
                    .color(theme::MUTED),
            );
        } else {
            const MAX_ROWS: usize = 400;
            let mut pending_nav: Option<std::path::PathBuf> = None;
            let total = usage.total_size.max(1) as f32;

            egui::Grid::new("du_grid")
                .striped(true)
                .min_col_width(56.0)
                .show(ui, |ui| {
                    ui.strong("Tên");
                    ui.strong("%");
                    ui.strong("Dung lượng");
                    ui.strong("Số mục");
                    ui.strong("Cập nhật");
                    ui.strong("");
                    ui.end_row();

                    for e in usage.entries.iter().take(MAX_ROWS) {
                        let pct = e.size as f32 / total;
                        let color = if e.is_dir { theme::CYAN } else { theme::BLUE };
                        let icon = if e.is_dir { "📁" } else { "📄" };

                        let name = ui.selectable_label(false, format!("{icon} {}", e.name));
                        if name.clicked() && e.is_dir {
                            pending_nav = Some(e.path.clone());
                        }

                        ui.horizontal(|ui| {
                            pct_bar(ui, pct, color, 64.0);
                            ui.label(
                                egui::RichText::new(format!("{:.1}%", pct * 100.0))
                                    .size(10.5)
                                    .color(theme::MUTED),
                            );
                        });
                        ui.label(format_bytes(e.size));
                        ui.label(thousands(e.items));
                        ui.label(e.modified.map(ago).unwrap_or_else(|| "-".to_string()));

                        if e.is_dir {
                            if ui.small_button("Mở ›").clicked() {
                                pending_nav = Some(e.path.clone());
                            }
                        } else {
                            let key = e.path.to_string_lossy().to_string();
                            let mut checked = app.selected_files.contains(&key);
                            if ui.checkbox(&mut checked, "").changed() {
                                if checked {
                                    app.selected_files.insert(key);
                                } else {
                                    app.selected_files.remove(&key);
                                }
                            }
                        }
                        ui.end_row();
                    }
                });

            if usage.entries.len() > MAX_ROWS {
                ui.label(
                    egui::RichText::new(format!(
                        "Hiển thị {} mục lớn nhất / tổng {} mục.",
                        MAX_ROWS,
                        usage.entries.len()
                    ))
                    .size(10.5)
                    .color(theme::FAINT),
                );
            }
            if let Some(p) = pending_nav {
                app.navigate_du(p);
            }

            let sel = app.selected_files.len();
            if sel > 0 {
                ui.add_space(4.0);
                if ui
                    .add(
                        egui::Button::new(format!("🗑 Xoá {} tệp đã chọn...", sel))
                            .fill(egui::Color32::from_rgb(220, 38, 38)),
                    )
                    .clicked()
                {
                    app.show_delete_confirm = true;
                }
            }
        }
    });
}

fn pct_bar(ui: &mut egui::Ui, pct: f32, color: egui::Color32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 4.0, theme::a(theme::CYAN, 26));
    if pct > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * pct.clamp(0.0, 1.0)).max(2.0));
        ui.painter().rect_filled(fill, 4.0, color);
    }
}

fn ago(t: std::time::SystemTime) -> String {
    let dt: chrono::DateTime<chrono::Local> = t.into();
    let days = (chrono::Local::now() - dt).num_days();
    if days <= 0 {
        "Hôm nay".to_string()
    } else if days == 1 {
        "1 ngày".to_string()
    } else {
        format!("{} ngày", days)
    }
}

fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
