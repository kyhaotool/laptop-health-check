// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::sunshine;
use crate::ui::{theme, HealthCheckApp};
use eframe::egui;
use std::time::Duration;

/// Remote support is delegated to Sunshine (host) + Moonlight (viewer).
/// This tab is a small, explicit control panel: install, start, pair and show
/// which address the technician should use over the internet.
pub fn show(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    if app.sunshine_status_at.elapsed() > Duration::from_secs(5) {
        app.refresh_remote_support(false);
    }

    egui::Frame::none()
        .fill(theme::glass_fill())
        .stroke(egui::Stroke::new(1.0_f32, theme::glass_stroke()))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                theme::pill(ui, "🌐 Qua Internet", theme::CYAN);
                theme::pill(ui, "Chỉ bật khi bạn đồng ý", theme::GREEN);
                ui.label(
                    egui::RichText::new(
                        "Sunshine + Moonlight • mã hoá khi qua Internet • không cần cùng Wi-Fi • tự tắt khi đóng app",
                    )
                    .size(11.0)
                    .color(theme::MUTED),
                );
            });
        });
    ui.add_space(10.0);

    let refresh = status_card(app, ui);
    if refresh {
        app.refresh_remote_support(true);
    }
    ui.add_space(10.0);

    let mut install_sunshine = false;
    let mut start_sunshine = false;
    let mut stop_sunshine = false;
    let mut restart_sunshine = false;
    let mut open_web_ui = false;
    let mut scan_pairings = false;
    let mut submit_pin = false;
    let mut install_moonlight = false;
    let mut open_moonlight = false;
    let mut save_creds = false;
    let mut install_tailscale = false;
    let mut tailscale_login = false;

    ui.columns(2, |cols| {
        // ------------------------------------------------------------------
        // Host: this laptop (Sunshine)
        // ------------------------------------------------------------------
        theme::glass().show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.strong("Máy này cần hỗ trợ");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (text, color) = if app.sunshine_status.running {
                        ("• Đang bật", theme::GREEN)
                    } else if app.sunshine_status.installed {
                        ("• Đã cài, đang tắt", theme::AMBER)
                    } else {
                        ("• Chưa cài", theme::FAINT)
                    };
                    ui.colored_label(color, egui::RichText::new(text).size(11.0));
                });
            });
            ui.separator();

            // 1. Install / update -----------------------------------------
            step_label(ui, "1", "Cài Sunshine trên máy này");
            if app.sunshine_status.installed {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        theme::GREEN,
                        format!(
                            "Đã có Sunshine {}",
                            app.sunshine_status
                                .version
                                .clone()
                                .unwrap_or_else(|| "?".to_string())
                        ),
                    );
                    ui.label(
                        egui::RichText::new(format!("({})", app.sunshine_status.source))
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                    if app.sunshine_install_rx.is_none()
                        && ui.small_button("↻ Cập nhật").clicked()
                    {
                        install_sunshine = true;
                    }
                });
            } else {
                ui.label(
                    egui::RichText::new(
                        "Chưa có Sunshine. App sẽ tải bản chính thức từ GitHub và chạy ngay, không cần quyền root.",
                    )
                    .size(11.5)
                    .color(theme::MUTED),
                );
                if ui
                    .add_enabled(
                        app.sunshine_install_rx.is_none(),
                        egui::Button::new("⬇ Cài Sunshine (~42 MB)"),
                    )
                    .clicked()
                {
                    install_sunshine = true;
                }
            }
            if app.sunshine_install_rx.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        app.sunshine_install_status
                            .clone()
                            .unwrap_or_else(|| "Đang cài...".to_string()),
                    );
                });
            } else if let Some(status) = &app.sunshine_install_status {
                ui.label(
                    egui::RichText::new(status)
                        .size(11.0)
                        .color(theme::MUTED),
                );
            }

            ui.add_space(8.0);

            // 2. Start / stop ---------------------------------------------
            step_label(ui, "2", "Bật Sunshine (chỉ lúc cần hỗ trợ)");
            ui.horizontal_wrapped(|ui| {
                if app.sunshine_status.running {
                    if ui.button("Tắt").clicked() {
                        stop_sunshine = true;
                    }
                    if ui.button("🔄 Khởi động lại").clicked() {
                        restart_sunshine = true;
                    }
                } else if ui
                    .add_enabled(
                        app.sunshine_status.installed && app.sunshine_install_rx.is_none(),
                        egui::Button::new("▶ Bật Sunshine"),
                    )
                    .clicked()
                {
                    start_sunshine = true;
                }
                if ui
                    .add_enabled(app.sunshine_status.running, egui::Button::new("🌐 Web UI"))
                    .clicked()
                {
                    open_web_ui = true;
                }
            });
            if app.sunshine_status.running {
                if app.sunshine_status.web_up {
                    ui.colored_label(
                        theme::GREEN,
                        egui::RichText::new("Web quản trị đã sẵn sàng trên cổng 47990.")
                            .size(11.0),
                    );
                } else {
                    ui.colored_label(
                        theme::AMBER,
                        egui::RichText::new(
                            "Sunshine đang khởi động... (lần đầu có thể hiện hộp thoại chia sẻ màn hình của GNOME)",
                        )
                        .size(11.0),
                    );
                }
                ui.label(
                    egui::RichText::new(
                        "Khi đóng Laptop Health Check, Sunshine sẽ tự tắt. Không có dịch vụ chạy ngầm.",
                    )
                    .size(10.5)
                    .color(theme::FAINT),
                );
            }

            ui.add_space(8.0);

            // 3. Network --------------------------------------------------
            step_label(ui, "3", "Địa chỉ cho kỹ thuật viên");
            let mut upnp = app.sunshine_upnp;
            if ui
                .checkbox(&mut upnp, "Tự mở cổng router (UPnP) để dùng qua Internet")
                .changed()
            {
                app.sunshine_upnp = upnp;
                app.save_settings();
                app.sunshine_pairing_status = if app.sunshine_status.running {
                    "Đã đổi cài đặt mạng. Bấm 'Khởi động lại' để áp dụng.".to_string()
                } else {
                    String::new()
                };
            }

            let lan_addr = format!("{}:{}", app.local_ip, sunshine::HTTP_PORT);
            copy_line(ui, "Cùng Wi-Fi", &lan_addr, theme::CYAN_BRIGHT);

            match &app.sunshine_public_ip {
                Some(ip) if !sunshine::is_private_ip(ip) => {
                    let addr = format!("{}:{}", ip, sunshine::HTTP_PORT);
                    copy_line(ui, "Internet (WAN)", &addr, theme::GREEN);
                }
                Some(ip) => {
                    ui.label(
                        egui::RichText::new(format!(
                            "IP công cộng {} là địa chỉ nội bộ/CGNAT — mở cổng có thể không đủ, hãy dùng Tailscale bên dưới.",
                            ip
                        ))
                        .size(11.0)
                        .color(theme::AMBER),
                    );
                }
                None => {
                    ui.label(
                        egui::RichText::new(if app.sunshine_status.installed {
                            "Đang kiểm tra IP công cộng qua api.ipify.org..."
                        } else {
                            "Cài Sunshine để app kiểm tra địa chỉ Internet của máy này."
                        })
                        .size(11.0)
                        .color(theme::MUTED),
                    );
                }
            }

            if let Some(ip) = &app.tailscale_status.ip {
                copy_line(ui, "Tailscale", &format!("{}:{}", ip, sunshine::HTTP_PORT), theme::CYAN);
            }

            match &app.sunshine_status.upnp {
                sunshine::UpnpState::Active(line) => {
                    ui.colored_label(
                        theme::GREEN,
                        egui::RichText::new("✓ Router đã tự mở cổng cho Sunshine.")
                            .size(11.0),
                    )
                    .on_hover_text(line);
                }
                sunshine::UpnpState::Failed(line) => {
                    ui.colored_label(
                        theme::AMBER,
                        egui::RichText::new(
                            "Router không hỗ trợ UPnP hoặc đang tắt. Hãy dùng Tailscale bên dưới.",
                        )
                        .size(11.0),
                    )
                    .on_hover_text(line);
                }
                sunshine::UpnpState::Unknown => {
                    ui.label(
                        egui::RichText::new(
                            "UPnP: chưa có thông tin. Bật Sunshine rồi kiểm tra lại sau vài giây.",
                        )
                        .size(11.0)
                        .color(theme::MUTED),
                    );
                }
            }

            egui::CollapsingHeader::new("Cổng cần thiết (nếu mở cổng thủ công)")
                .id_salt("sunshine_ports")
                .show(ui, |ui| {
                    egui::Grid::new("sunshine_ports_grid")
                        .num_columns(3)
                        .spacing([12.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Cổng").strong());
                            ui.label(egui::RichText::new("Giao thức").strong());
                            ui.label(egui::RichText::new("Dùng cho").strong());
                            ui.end_row();
                            for (port, proto, purpose) in sunshine::STREAM_PORTS {
                                ui.label(egui::RichText::new(port.to_string()).monospace());
                                ui.label(*proto);
                                ui.label(
                                    egui::RichText::new(*purpose).size(11.0).color(theme::MUTED),
                                );
                                ui.end_row();
                            }
                        });
                    ui.label(
                        egui::RichText::new(
                            "Mở các cổng này trong router tới IP Wi-Fi của máy này. Nếu router không hỗ trợ UPnP, hãy dùng Tailscale để không phải mở cổng.",
                        )
                        .size(10.5)
                        .color(theme::MUTED),
                    );
                });

            ui.horizontal_wrapped(|ui| {
                if app.tailscale_status.installed {
                    match &app.tailscale_status.ip {
                        Some(ip) => {
                            ui.colored_label(
                                theme::GREEN,
                                egui::RichText::new(format!("Tailscale: {}", ip)).size(11.0),
                            );
                        }
                        None => {
                            ui.colored_label(
                                theme::AMBER,
                                egui::RichText::new(&app.tailscale_status.message).size(11.0),
                            );
                            if ui.small_button("Đăng nhập Tailscale").clicked() {
                                tailscale_login = true;
                            }
                        }
                    }
                } else if app.tailscale_install_rx.is_some() {
                    ui.spinner();
                    ui.label(
                        app.tailscale_install_status
                            .clone()
                            .unwrap_or_else(|| "Đang cài Tailscale...".to_string()),
                    );
                } else {
                    ui.label(
                        egui::RichText::new("Không mở được cổng? Cài Tailscale trên cả 2 máy.")
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                    if ui
                        .button("⬇ Cài Tailscale (cần quyền quản trị)")
                        .clicked()
                    {
                        install_tailscale = true;
                    }
                    if ui.small_button("Trang tải").clicked() {
                        sunshine::open_url(sunshine::TAILSCALE_SITE);
                    }
                }
            });
            if app.tailscale_install_rx.is_none() && !app.tailscale_status.installed {
                if let Some(status) = &app.tailscale_install_status {
                    ui.label(
                        egui::RichText::new(status)
                            .size(10.5)
                            .color(theme::MUTED),
                    );
                }
            }
            ui.label(
                egui::RichText::new(
                    "Tailscale (miễn phí cho cá nhân) tạo mạng riêng giữa 2 máy, không cần mở cổng và an toàn hơn khi dùng Wi-Fi công cộng. Địa chỉ Tailscale không đổi kể cả khi IP công cộng thay đổi.",
                )
                .size(10.5)
                .color(theme::FAINT),
            );

            ui.add_space(8.0);

            // 4. Pair -----------------------------------------------------
            step_label(ui, "4", "Ghép nối Moonlight");
            if !app.sunshine_status.running {
                ui.label(
                    egui::RichText::new("Bật Sunshine trước, sau đó nhập PIN mà Moonlight hiển thị.")
                        .size(11.0)
                        .color(theme::MUTED),
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.label("PIN (4 số):");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.sunshine_pin)
                            .desired_width(52.0)
                            .char_limit(4),
                    );
                    if ui
                        .add_enabled(
                            app.sunshine_pair_submit_rx.is_none(),
                            egui::Button::new("Ghép nối"),
                        )
                        .clicked()
                    {
                        submit_pin = true;
                    }
                    if ui
                        .add_enabled(
                            app.sunshine_pairing_rx.is_none(),
                            egui::Button::new("Quét thiết bị"),
                        )
                        .clicked()
                    {
                        scan_pairings = true;
                    }
                });
                if !app.sunshine_pairing_status.is_empty() {
                    ui.label(
                        egui::RichText::new(&app.sunshine_pairing_status)
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                }
                for pairing in &app.sunshine_pairings {
                    ui.label(
                        egui::RichText::new(format!(
                            "• {} {} đang chờ PIN",
                            pairing.name,
                            if pairing.address.is_empty() {
                                String::new()
                            } else {
                                format!("({})", pairing.address)
                            }
                        ))
                        .size(11.0)
                        .color(theme::CYAN_BRIGHT),
                    );
                }

                egui::CollapsingHeader::new("Tài khoản web Sunshine (tuỳ chọn)")
                    .id_salt("sunshine_creds")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(
                                "Chỉ cần khi muốn ghép nối ngay trong app. Nếu đã tạo tài khoản trên web Sunshine, nhập vào đây.",
                            )
                            .size(10.5)
                            .color(theme::MUTED),
                        );
                        ui.horizontal(|ui| {
                            ui.label("Tài khoản:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.sunshine_user)
                                    .desired_width(170.0),
                            );
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Mật khẩu:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.sunshine_pass)
                                    .password(!app.show_sunshine_password)
                                    .desired_width(170.0),
                            );
                            ui.checkbox(&mut app.show_sunshine_password, "Hiện");
                            if ui.small_button("Sao chép").clicked() {
                                ui.ctx().copy_text(app.sunshine_pass.clone());
                            }
                            if ui.button("Lưu").clicked() {
                                save_creds = true;
                            }
                        });
                        ui.label(
                            egui::RichText::new(
                                "Tài khoản được lưu cục bộ trong settings.json (không gửi lên mạng).",
                            )
                            .size(10.0)
                            .color(theme::FAINT),
                        );
                    });
                ui.label(
                    egui::RichText::new(
                        "Không thấy PIN? Mở Web UI, đăng nhập rồi nhập PIN trong mục PIN.",
                    )
                    .size(10.5)
                    .color(theme::FAINT),
                );
            }

            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "⚠ Khi Sunshine đang bật và đã ghép nối, người có Moonlight có thể xem và điều khiển màn hình. Chỉ bật khi đang được hỗ trợ, tắt ngay khi xong.",
                )
                .size(10.5)
                .color(theme::AMBER),
            );
        });

        // ------------------------------------------------------------------
        // Viewer: the technician's machine (Moonlight)
        // ------------------------------------------------------------------
        theme::glass().show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.strong("Máy kỹ thuật viên");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.moonlight_status.installed {
                        ui.colored_label(
                            theme::GREEN,
                            egui::RichText::new(format!("• {}", app.moonlight_status.source))
                                .size(11.0),
                        );
                    } else {
                        ui.colored_label(
                            theme::FAINT,
                            egui::RichText::new("• Chưa cài Moonlight").size(11.0),
                        );
                    }
                });
            });
            ui.separator();

            ui.label(
                egui::RichText::new(
                    "Kỹ thuật viên dùng Moonlight để xem và điều khiển máy này. Moonlight có trên Windows, macOS, Linux, Android và iOS.",
                )
                .size(11.5)
                .color(theme::MUTED),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if app.moonlight_status.installed {
                    if ui.button("▶ Mở Moonlight").clicked() {
                        open_moonlight = true;
                    }
                } else if ui
                    .add_enabled(
                        app.moonlight_install_rx.is_none(),
                        egui::Button::new("⬇ Cài Moonlight"),
                    )
                    .clicked()
                {
                    install_moonlight = true;
                }
                if ui.small_button("Trang tải chính thức").clicked() {
                    sunshine::open_url(sunshine::MOONLIGHT_SITE);
                }
            });
            if app.moonlight_install_rx.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        app.moonlight_install_status
                            .clone()
                            .unwrap_or_else(|| "Đang cài...".to_string()),
                    );
                });
            } else if let Some(status) = &app.moonlight_install_status {
                ui.label(egui::RichText::new(status).size(11.0).color(theme::MUTED));
            }

            ui.add_space(8.0);
            ui.label(egui::RichText::new("Địa chỉ máy cần hỗ trợ").strong());
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.viewer_addr)
                        .hint_text("vd: 1.2.3.4:47989")
                        .desired_width(215.0),
                );
                if ui
                    .small_button("Sao chép")
                    .on_hover_text("Sao chép địa chỉ")
                    .clicked()
                {
                    ui.ctx().copy_text(app.viewer_addr.clone());
                }
            });
            if let Some(ip) = &app.sunshine_public_ip {
                if !sunshine::is_private_ip(ip) {
                    ui.label(
                        egui::RichText::new(format!(
                            "Gợi ý Internet: {}:{}",
                            ip,
                            sunshine::HTTP_PORT
                        ))
                        .size(10.5)
                        .color(theme::MUTED),
                    );
                }
            }
            if let Some(ip) = &app.tailscale_status.ip {
                ui.label(
                    egui::RichText::new(format!("Gợi ý Tailscale: {}:{}", ip, sunshine::HTTP_PORT))
                        .size(10.5)
                        .color(theme::MUTED),
                );
            }

            ui.add_space(8.0);
            ui.label(egui::RichText::new("Các bước kết nối").strong());
            ui.label(
                egui::RichText::new(
                    "1. Mở Moonlight, chọn Add PC, nhập địa chỉ ở trên.\n\
                     2. Moonlight hiện PIN 4 số: nhập PIN vào ô bên trái (hoặc Web UI của máy này).\n\
                     3. Chọn Desktop, đặt 1080p / 60 FPS / 10–20 Mbps / HEVC, bật FEC nếu mạng yếu.",
                )
                .size(11.0)
                .color(theme::TEXT),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "Moonlight không hỗ trợ chat hay gửi tệp. Nếu cần trao đổi, dùng điện thoại/chat ngoài trong lúc hỗ trợ.",
                )
                .size(10.5)
                .color(theme::FAINT),
            );

            ui.add_space(10.0);
            theme::glass()
                .fill(egui::Color32::from_rgba_unmultiplied(0, 180, 216, 18))
                .show(ui, |ui| {
                    ui.strong("Cùng Wi-Fi (nhanh nhất)");
                    ui.label(
                        egui::RichText::new(format!(
                            "Nhập {}:{} vào Moonlight khi 2 máy ở cùng mạng.",
                            app.local_ip,
                            sunshine::HTTP_PORT
                        ))
                        .size(11.0)
                        .color(theme::MUTED),
                    );
                });
        });
    });

    if install_sunshine {
        app.install_sunshine();
    }
    if start_sunshine {
        app.start_sunshine();
    }
    if stop_sunshine {
        app.stop_sunshine();
    }
    if restart_sunshine {
        app.restart_sunshine();
    }
    if open_web_ui {
        app.open_sunshine_ui();
    }
    if scan_pairings {
        app.refresh_sunshine_pairings();
    }
    if submit_pin {
        app.submit_sunshine_pin();
    }
    if install_moonlight {
        app.install_moonlight();
    }
    if open_moonlight {
        app.open_moonlight();
    }
    if install_tailscale {
        app.install_tailscale();
    }
    if tailscale_login {
        app.tailscale_login();
    }
    if save_creds {
        app.save_settings();
    }

    ui.add_space(10.0);
    log_card(app, ui);
}

fn status_card(app: &HealthCheckApp, ui: &mut egui::Ui) -> bool {
    let mut refresh = false;
    theme::glass().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let (sunshine_text, sunshine_color) = if app.sunshine_status.running {
                ("Sunshine: Đang chạy", theme::GREEN)
            } else if app.sunshine_status.installed {
                ("Sunshine: Đã cài", theme::AMBER)
            } else {
                ("Sunshine: Chưa cài", theme::FAINT)
            };
            ui.colored_label(sunshine_color, egui::RichText::new(sunshine_text).strong());
            if let Some(version) = &app.sunshine_status.version {
                ui.label(
                    egui::RichText::new(format!("v{}", version))
                        .size(10.5)
                        .monospace()
                        .color(theme::FAINT),
                );
            }
            ui.separator();
            if app.moonlight_status.installed {
                ui.colored_label(
                    theme::GREEN,
                    format!("Moonlight: {}", app.moonlight_status.source),
                );
            } else {
                ui.colored_label(theme::FAINT, "Moonlight: chưa cài");
            }
            ui.separator();
            match &app.tailscale_status.ip {
                Some(ip) => {
                    ui.colored_label(theme::GREEN, format!("Tailscale: {}", ip));
                }
                None => {
                    ui.label(
                        egui::RichText::new(if app.tailscale_status.installed {
                            "Tailscale: chưa đăng nhập"
                        } else {
                            "Tailscale: chưa cài"
                        })
                        .size(11.0)
                        .color(theme::FAINT),
                    );
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("↻ Làm mới").clicked() {
                    refresh = true;
                }
            });
        });
        ui.label(
            egui::RichText::new(
                "Sunshine là máy chủ mã nguồn mở (GPL-3.0) của Moonlight; app chỉ tải bản chính thức từ GitHub khi bạn bấm cài.",
            )
            .size(10.5)
            .color(theme::FAINT),
        );
    });
    refresh
}

fn step_label(ui: &mut egui::Ui, number: &str, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 9.0, theme::a(theme::CYAN, 45));
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            number,
            egui::FontId::proportional(10.0),
            theme::CYAN_BRIGHT,
        );
        ui.label(egui::RichText::new(text).strong().size(12.5));
    });
}

fn copy_line(ui: &mut egui::Ui, label: &str, value: &str, color: egui::Color32) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new(format!("{}:", label))
                .size(11.0)
                .color(theme::MUTED),
        );
        ui.label(
            egui::RichText::new(value)
                .size(12.0)
                .monospace()
                .color(color),
        );
        if ui
            .small_button("Sao chép")
            .on_hover_text("Sao chép địa chỉ")
            .clicked()
        {
            ui.ctx().copy_text(value.to_string());
        }
    });
}

fn log_card(app: &mut HealthCheckApp, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Nhật ký Sunshine (xử lý sự cố)")
        .id_salt("sunshine_logs")
        .default_open(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} dòng cuối • {}",
                        app.sunshine_status.log_tail.len(),
                        app.sunshine_status
                            .log_path
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default()
                    ))
                    .size(10.5)
                    .color(theme::FAINT),
                );
            });
            egui::ScrollArea::vertical()
                .id_salt("sunshine_log_scroll")
                .max_height(210.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if app.sunshine_status.log_tail.is_empty() {
                        ui.label(
                            egui::RichText::new("Chưa có log. Bật Sunshine để xem.")
                                .size(11.0)
                                .color(theme::MUTED),
                        );
                    }
                    for line in &app.sunshine_status.log_tail {
                        ui.label(
                            egui::RichText::new(line)
                                .size(10.0)
                                .monospace()
                                .color(theme::MUTED),
                        );
                    }
                });
        });
}
