use crate::models::format_bytes;
use crate::remote::{self, OutgoingMsg, DEFAULT_REMOTE_PORT};
use crate::ui::HealthCheckApp;
use eframe::egui;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    ui.heading("Hỗ trợ từ xa qua Wi-Fi (Mã mời & Xem màn hình)");
    ui.label(
        egui::RichText::new(
            "Minh bạch: Chỉ hoạt động khi bạn bấm mở phiên. Tự động ngắt khi đóng ứng dụng. Mặc định chế độ Chỉ xem (View-Only).",
        )
        .small()
        .weak(),
    );
    ui.add_space(8.0);

    // Active connection banner
    if let Some(peer) = app.remote_peer.clone() {
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgba_unmultiplied(34, 197, 94, 30))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        egui::Color32::from_rgb(34, 197, 94),
                        format!("● Đang kết nối với: {}", peer),
                    );
                    if ui
                        .button(
                            egui::RichText::new("⛔ Ngắt kết nối ngay")
                                .color(egui::Color32::WHITE),
                        )
                        .clicked()
                    {
                        app.stop_remote_session();
                    }
                });
            });
        ui.add_space(6.0);
    }

    if !app.remote_status.is_empty() {
        ui.colored_label(egui::Color32::from_rgb(59, 130, 246), &app.remote_status);
        ui.add_space(4.0);
    }

    ui.columns(2, |cols| {
        // Left: Host (Share via Wi-Fi)
        egui::Frame::group(cols[0].style()).show(&mut cols[0], |ui| {
            ui.strong("📡 Máy cần hỗ trợ (Tạo mã mời Wi-Fi)");
            ui.separator();
            ui.label(format!("IP Wi-Fi của máy này: {}", app.local_ip));
            ui.horizontal(|ui| {
                ui.label("Cổng (Port):");
                ui.add(egui::DragValue::new(&mut app.remote_port).range(1024..=65535));
            });
            ui.horizontal(|ui| {
                ui.label("Mã mời (giữ nguyên khi mở lại):");
                ui.strong(
                    egui::RichText::new(&app.host_invite_code)
                        .size(18.0)
                        .monospace(),
                );
                if ui
                    .add_enabled(app.remote_handle.is_none(), egui::Button::new("🔄 Đổi mã"))
                    .clicked()
                {
                    app.host_invite_code = remote::generate_invite_code();
                    app.save_settings();
                }
            });

            if ui
                .checkbox(
                    &mut app.share_screen_enabled,
                    "Cho phép xem màn hình (streaming)",
                )
                .changed()
            {
                app.share_screen_atomic
                    .store(app.share_screen_enabled, Ordering::SeqCst);
            }
            if ui
                .checkbox(
                    &mut app.allow_remote_control,
                    "Cho phép kỹ thuật viên điều khiển chuột/phím (cần sự đồng ý)",
                )
                .changed()
            {
                app.allow_remote_control_atomic
                    .store(app.allow_remote_control, Ordering::SeqCst);
            }

            ui.add_space(6.0);
            if app.remote_handle.is_none() {
                if ui.button("▶ Mở phiên hỗ trợ Wi-Fi").clicked() {
                    app.save_settings();
                    app.share_screen_atomic
                        .store(app.share_screen_enabled, Ordering::SeqCst);
                    let shared_rep = Arc::new(Mutex::new(app.current_report.clone()));
                    let handle = remote::start_host_session(
                        app.remote_port,
                        app.host_invite_code.clone(),
                        app.share_screen_atomic.clone(),
                        app.allow_remote_control_atomic.clone(),
                        shared_rep,
                    );
                    app.remote_handle = Some(handle);
                    app.remote_is_host = true;
                }
            } else if app.remote_is_host {
                if ui.button("⏹ Đóng phiên hỗ trợ").clicked() {
                    app.stop_remote_session();
                }
            }
        });

        // Right: Viewer (Connect via Invite Code)
        egui::Frame::group(cols[1].style()).show(&mut cols[1], |ui| {
            ui.strong("🖥 Máy kỹ thuật viên (Nhập mã mời)");
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("IP máy cần hỗ trợ:");
                ui.text_edit_singleline(&mut app.connect_ip);
            });
            ui.horizontal(|ui| {
                ui.label("Cổng:");
                ui.add(egui::DragValue::new(&mut app.connect_port).range(1024..=65535));
            });
            ui.horizontal(|ui| {
                ui.label("Mã mời:");
                ui.text_edit_singleline(&mut app.connect_invite_code);
            });

            ui.add_space(6.0);
            if app.remote_handle.is_none() {
                if ui.button("🔗 Kết nối / Kết nối lại").clicked() {
                    // Reset any leftover screen/state from a previous session.
                    app.remote_peer = None;
                    app.remote_screen_tex = None;
                    app.remote_last_frame = None;
                    app.remote_last_frame_at = None;
                    app.remote_host_state = None;
                    app.remote_received_report = None;
                    app.remote_status = "Đang kết nối...".to_string();
                    let handle = remote::start_viewer_session(
                        app.connect_ip.clone(),
                        app.connect_port,
                        app.connect_invite_code.clone(),
                    );
                    app.remote_handle = Some(handle);
                    app.remote_is_host = false;
                    app.save_settings();
                }
            } else if !app.remote_is_host {
                if ui.button("⏹ Ngắt kết nối").clicked() {
                    app.stop_remote_session();
                }
            }
            if ui.button("Đặt lại mặc định").clicked() {
                app.connect_port = DEFAULT_REMOTE_PORT;
            }
        });
    });

    ui.add_space(10.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        // Remote Screen Display (streaming + optional control)
        if let Some(tex) = &app.remote_screen_tex {
            let mut control_click: Option<(f32, f32, bool)> = None;
            let mut control_move: Option<(f32, f32)> = None;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("📺 Màn hình từ xa (streaming)");
                    match &app.remote_host_state {
                        Some(state) if state.control => {
                            ui.colored_label(
                                egui::Color32::from_rgb(34, 197, 94),
                                "• Máy kia đã cho phép điều khiển",
                            );
                        }
                        Some(_) => {
                            ui.colored_label(
                                egui::Color32::from_rgb(234, 179, 8),
                                "• Chế độ xem (máy kia chưa cho phép điều khiển)",
                            );
                        }
                        None => {
                            ui.label(egui::RichText::new("• Chế độ xem").weak());
                        }
                    }
                });
                let avail_w = ui.available_width().max(320.0);
                let size = tex.size_vec2();
                let scale = (avail_w / size.x.max(1.0)).min(1.0);
                let draw_size = size * scale;
                let resp = ui.add(egui::Image::new((tex.id(), draw_size)).sense(egui::Sense::click_and_drag()));
                if !app.remote_is_host && app.remote_handle.is_some() {
                    if resp.clicked() || resp.double_clicked() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let local = pos - resp.rect.min;
                            let rx = (local.x / scale).clamp(0.0, size.x);
                            let ry = (local.y / scale).clamp(0.0, size.y);
                            control_click = Some((rx, ry, resp.double_clicked()));
                        }
                    }
                    if resp.dragged() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let local = pos - resp.rect.min;
                            let rx = (local.x / scale).clamp(0.0, size.x);
                            let ry = (local.y / scale).clamp(0.0, size.y);
                            control_move = Some((rx, ry));
                        }
                    }
                }
                ui.small("Kỹ thuật viên: click/đúp trên màn hình để điều khiển (máy bên kia phải bật cho phép).");
                ui.horizontal(|ui| {
                    if ui.button("📸 Lưu ảnh màn hình").clicked() {
                        if let Some((w,h,rgba)) = &app.remote_last_frame {
                            let img = image::RgbaImage::from_raw(*w as u32, *h as u32, rgba.clone());
                            if let Some(img) = img {
                                let name = format!("remote_screenshot_{}.png", chrono::Local::now().format("%Y%m%d_%H%M%S"));
                                let path = std::env::temp_dir().join(&name);
                                match img.save(&path) {
                                    Ok(_) => { app.status_toast = Some(format!("Đã lưu ảnh: {}", path.display())); }
                                    Err(e) => { app.status_toast = Some(format!("Lỗi lưu ảnh: {}", e)); }
                                }
                            }
                        } else {
                            app.status_toast = Some("Chưa có frame màn hình để lưu.".to_string());
                        }
                    }
                    if ui.button("📁 Mở thư mục ảnh").clicked() {
                        let dir = std::env::temp_dir();
                        #[cfg(target_os = "windows")]
                        { let _ = std::process::Command::new("explorer").arg(&dir).spawn(); }
                        #[cfg(not(target_os = "windows"))]
                        { let _ = std::process::Command::new("xdg-open").arg(&dir).spawn(); }
                    }
                });
            });

            if let Some((x, y, dbl)) = control_click {
                if let Some(h) = &app.remote_handle {
                    let ev = if dbl {
                        remote::ControlEvent::MouseDoubleClick { x, y, button: "left".into() }
                    } else {
                        remote::ControlEvent::MouseClick { x, y, button: "left".into() }
                    };
                    let _ = h.tx.send(OutgoingMsg::Control(ev));
                }
            }
            if let Some((x, y)) = control_move {
                if let Some(h) = &app.remote_handle {
                    let _ = h.tx.send(OutgoingMsg::Control(remote::ControlEvent::MouseMove { x, y }));
                }
            }
            ui.add_space(8.0);
        } else if !app.remote_is_host && app.remote_handle.is_some() {
            // Connected but no frame yet: explain what is happening instead of
            // showing an empty area (this is the most common "không thấy màn hình" case).
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgba_unmultiplied(234, 179, 8, 22))
                .show(ui, |ui| {
                    ui.strong("📺 Chưa nhận được hình ảnh từ máy kia");
                    if app.remote_peer.is_some() {
                        if let Some(state) = &app.remote_host_state {
                            ui.label(format!(
                                "Máy kia báo: chia sẻ màn hình {} • điều khiển {}",
                                if state.sharing { "BẬT" } else { "TẮT" },
                                if state.control { "BẬT" } else { "TẮT" }
                            ));
                            if !state.sharing {
                                ui.colored_label(
                                    egui::Color32::from_rgb(234, 179, 8),
                                    "Máy bên kia đang TẮT chia sẻ màn hình. Nhờ họ bật ô 'Cho phép xem màn hình (streaming)'.",
                                );
                            }
                        }
                        ui.label(
                            "Kiểm tra máy bên kia đã bật 'Cho phép xem màn hình (streaming)' và không bị khoá màn hình.",
                        );
                        if let Some(t) = app.remote_last_frame_at {
                            ui.small(format!(
                                "Lần cuối nhận hình: {} giây trước.",
                                t.elapsed().as_secs()
                            ));
                        }
                        ui.small(
                            "Nếu máy kia vừa mở lại phiên với mã mời mới: bấm Ngắt kết nối rồi Kết nối lại.",
                        );
                        if ui.button("⏹ Ngắt để kết nối lại").clicked() {
                            app.stop_remote_session();
                        }
                    } else {
                        ui.label("Đang kết nối/xác thực mã mời với máy kia...");
                        ui.small(
                            "Nếu quá 10 giây vẫn ở trạng thái này, kiểm tra IP/cổng/mã mời và đảm bảo máy kia đã bấm 'Mở phiên hỗ trợ Wi-Fi'.",
                        );
                    }
                });
            ui.add_space(8.0);
        }

        // Remote Health Report Summary
        if let Some(rep) = &app.remote_received_report {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong(format!(
                    "📋 Báo cáo sức khỏe từ máy {} ({})",
                    rep.hardware.hostname, rep.hardware.os_name
                ));
                ui.label(format!(
                    "CPU: {} ({:.1}%) | RAM trống: {} / {}",
                    rep.hardware.cpu_brand,
                    rep.hardware.cpu_usage_percent,
                    format_bytes(rep.hardware.available_ram_bytes),
                    format_bytes(rep.hardware.total_ram_bytes)
                ));
                if let Some(sys) = &rep.system {
                    ui.label(format!("Sự kiện lỗi: {} | SFC: {}", sys.events.len(), sys.sfc_summary));
                }
            });
            ui.add_space(8.0);
        }

        // Incoming file offer (accept required)
        if let Some(offer) = app.pending_file_offer.clone() {
            egui::Frame::group(ui.style()).fill(egui::Color32::from_rgba_unmultiplied(234,179,8,30)).show(ui, |ui| {
                ui.strong("📎 Đối tác muốn gửi file");
                ui.label(format!("{} ({} bytes)", offer.name, offer.size));
                ui.horizontal(|ui| {
                    if ui.button("✅ Chấp nhận nhận file").clicked() {
                        if let Some(h) = &app.remote_handle {
                            let _ = h.tx.send(OutgoingMsg::FileAccept(offer.id.clone()));
                        }
                        app.pending_file_offer = None;
                        app.status_toast = Some("Đã chấp nhận, đang nhận file...".to_string());
                    }
                    if ui.button("❌ Từ chối").clicked() {
                        if let Some(h) = &app.remote_handle {
                            let _ = h.tx.send(OutgoingMsg::FileReject(offer.id.clone()));
                        }
                        app.pending_file_offer = None;
                    }
                });
            });
            ui.add_space(8.0);
        }

        // Capture / record / send
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong("📷 Chụp / Quay / Gửi cho kỹ thuật viên (cần chấp nhận)");
            ui.horizontal_wrapped(|ui| {
                if ui.button("📸 Chụp màn hình & gửi").clicked() {
                    app.capture_screen_and_offer();
                }
                if ui.button("📷 Chụp camera & gửi").clicked() {
                    app.capture_camera_and_offer();
                }
                if ui.button("🎥 Bắt đầu/Dừng quay màn hình").clicked() {
                    app.toggle_screen_recording();
                }
            });
            ui.small("File/ảnh/quay sẽ chỉ gửi khi bên kia bấm Chấp nhận.");
            if let Some(p) = &app.screen_recording_path {
                ui.colored_label(egui::Color32::from_rgb(234,179,8), format!("Đang quay: {}", p));
            }
        });
        ui.add_space(8.0);

        // Chat box
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong("💬 Nhắn tin hỗ trợ trong phiên");
            egui::ScrollArea::vertical()
                .max_height(100.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in &app.remote_chat_log {
                        ui.label(line);
                    }
                });
            ui.horizontal(|ui| {
                let enter = ui
                    .text_edit_singleline(&mut app.remote_chat_input)
                    .lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ui.button("Gửi").clicked() || enter) && !app.remote_chat_input.trim().is_empty()
                {
                    let msg = app.remote_chat_input.trim().to_string();
                    if let Some(h) = &app.remote_handle {
                        let _ = h.tx.send(OutgoingMsg::Chat(msg.clone()));
                        app.remote_chat_log.push(format!("Bạn: {}", msg));
                    }
                    app.remote_chat_input.clear();
                }
            });
        });
    });
}
