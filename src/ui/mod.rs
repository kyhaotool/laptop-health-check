// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
pub mod battery_tab;
pub mod dashboard;
pub mod files_tab;
pub mod hardware_tab;
pub mod history_tab;
pub mod remote_tab;
pub mod settings_tab;
pub mod system_tab;
pub mod theme;
pub mod thermal_tab;

use crate::hw_extra::HardwareExtra;
use crate::i18n::t;
use crate::models::{
    DiskInfo, HealthLevel, HistoryRecord, Language, ScanReport, TelemetryPoint,
    MAX_FILE_THRESHOLD_BYTES, MIN_FILE_THRESHOLD_BYTES,
};
use crate::report;
use crate::scanner::{self, admin, files as file_scanner, ScanMessage, ScanRequest};
use crate::storage::{self, AppSettings, RuntimeStatus};
use crate::sunshine::{self, MoonlightStatus, Pairing, SunshineStatus, TailscaleStatus};
use crate::updater::{self, UpdateInfo};
use chrono::{Duration as ChronoDuration, Local};
use eframe::egui;
use std::collections::{HashSet, VecDeque};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, System};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Battery,
    Cpu,
    Storage,
    Thermal,
    Diagnostics,
    Remote,
    History,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeUnit {
    B,
    KB,
    MB,
    GB,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSort {
    Size,
    Name,
    DaysOld,
}

pub struct HealthCheckApp {
    pub lang: Language,
    pub active_tab: Tab,
    pub is_admin: bool,
    pub show_admin_explain_modal: bool,
    pub admin_error: Option<String>,

    // Scan state
    pub scan_rx: Option<Receiver<ScanMessage>>,
    pub is_scanning: bool,
    pub progress: f32,
    pub progress_label: String,
    pub current_report: Option<ScanReport>,
    pub live_logs: Vec<String>,
    pub show_live_log_panel: bool,

    // Scan options
    pub scan_root: String,
    pub min_size_bytes: u64,
    pub size_unit: SizeUnit,
    pub size_input_val: f64,
    pub old_days_threshold: i64,
    pub include_system_repairs: bool,
    pub include_file_scan: bool,

    // Live telemetry
    pub tel_sys: System,
    pub last_tel_tick: Instant,
    pub telemetry: VecDeque<TelemetryPoint>,
    pub last_max_temp_c: Option<f32>,
    pub live_disks: Vec<DiskInfo>,
    pub last_disk_tick: Instant,

    // Battery / fan readings (refreshed in the background)
    pub hw_extra: HardwareExtra,
    pub hw_extra_rx: Option<Receiver<HardwareExtra>>,
    pub hw_extra_last_check: Instant,

    // Files tab state
    pub file_search: String,
    pub only_old_files: bool,
    pub sort_col: FileSort,
    pub sort_desc: bool,
    pub selected_files: HashSet<String>,
    pub show_delete_confirm: bool,
    pub delete_feedback: Option<String>,

    // Storage folder browser (disk-usage style drill-down)
    pub du_path: std::path::PathBuf,
    pub du_usage: Option<crate::scanner::usage::DirUsage>,
    pub du_cache: std::collections::HashMap<std::path::PathBuf, crate::scanner::usage::DirUsage>,
    pub du_rx: Option<Receiver<(std::path::PathBuf, crate::scanner::usage::DirUsage)>>,
    pub du_progress: Arc<std::sync::atomic::AtomicU64>,

    // History tab state
    pub history: Vec<HistoryRecord>,
    pub compare_a: Option<usize>,
    pub compare_b: Option<usize>,

    // General toast
    pub status_toast: Option<String>,
    pub status_toast_at: Option<Instant>,
    /// Every toast that was shown, persisted so it can be reviewed later.
    pub notifications: Vec<crate::models::NotificationEntry>,
    pub notifications_unread: usize,
    pub show_notifications_panel: bool,

    // Background mode (explicit user toggle; no hidden background service)
    pub background_mode_enabled: bool,
    pub auto_scan_enabled: bool,
    pub auto_scan_interval_minutes: u64,
    pub last_auto_scan_at: Option<Instant>,
    pub next_auto_scan_at: Option<Instant>,
    pub show_window: bool,
    pub start_minimized: bool,

    // Update check
    pub update_rx: Option<std::sync::mpsc::Receiver<Result<Option<UpdateInfo>, String>>>,
    pub update_checking: bool,
    pub update_available: Option<UpdateInfo>,
    pub update_status: Option<String>,

    // Remote support managed through Sunshine + Moonlight.
    pub local_ip: String,
    pub sunshine_status: SunshineStatus,
    pub sunshine_status_at: Instant,
    pub sunshine_child: Option<std::process::Child>,
    pub sunshine_install_rx: Option<Receiver<Result<sunshine::InstallResult, String>>>,
    pub sunshine_install_status: Option<String>,
    pub sunshine_upnp: bool,
    pub sunshine_user: String,
    pub sunshine_pass: String,
    pub show_sunshine_password: bool,
    pub sunshine_pin: String,
    pub sunshine_pairings: Vec<Pairing>,
    pub sunshine_pairing_status: String,
    pub sunshine_pairing_rx: Option<Receiver<Result<Vec<Pairing>, String>>>,
    pub sunshine_pair_submit_rx: Option<Receiver<Result<bool, String>>>,
    pub sunshine_public_ip: Option<String>,
    pub sunshine_public_ip_rx: Option<Receiver<Result<String, String>>>,
    pub sunshine_public_ip_at: Instant,
    pub moonlight_status: MoonlightStatus,
    pub moonlight_install_rx: Option<Receiver<Result<(), String>>>,
    pub moonlight_install_status: Option<String>,
    pub viewer_addr: String,
    pub tailscale_status: TailscaleStatus,
    pub tailscale_install_rx: Option<Receiver<Result<(), String>>>,
    pub tailscale_install_status: Option<String>,
}

impl Default for HealthCheckApp {
    fn default() -> Self {
        let is_admin = admin::is_elevated();
        let history = storage::load_history().unwrap_or_default();
        let settings = storage::load_settings();
        let mut tel_sys = System::new_all();
        tel_sys.refresh_all();

        let scan_root = file_scanner::default_scan_root();

        let mut app = Self {
            lang: Language::Vi,
            active_tab: Tab::Dashboard,
            is_admin,
            show_admin_explain_modal: false,
            admin_error: None,

            scan_rx: None,
            is_scanning: false,
            progress: 0.0,
            progress_label: String::new(),
            current_report: None,
            live_logs: vec![format!(
                "[{}] Ứng dụng sẵn sàng. Chế độ chạy ngầm: {}.",
                Local::now().format("%H:%M:%S"),
                if settings.background_mode_enabled {
                    "BẬT"
                } else {
                    "TẮT"
                }
            )],
            show_live_log_panel: false,

            scan_root: scan_root.clone(),
            min_size_bytes: 500 * 1024 * 1024, // Default 500 MB (adjustable 1B - 10GB)
            size_unit: SizeUnit::MB,
            size_input_val: 500.0,
            old_days_threshold: 180,
            include_system_repairs: is_admin,
            include_file_scan: true,

            tel_sys,
            last_tel_tick: Instant::now(),
            telemetry: VecDeque::with_capacity(60),
            last_max_temp_c: None,
            live_disks: Vec::new(),
            last_disk_tick: Instant::now() - Duration::from_secs(120),
            hw_extra: HardwareExtra::default(),
            hw_extra_rx: None,
            hw_extra_last_check: Instant::now() - Duration::from_secs(120),

            file_search: String::new(),
            only_old_files: false,
            sort_col: FileSort::Size,
            sort_desc: true,
            selected_files: HashSet::new(),
            show_delete_confirm: false,
            delete_feedback: None,

            du_path: std::path::PathBuf::from(&scan_root),
            du_usage: None,
            du_cache: std::collections::HashMap::new(),
            du_rx: None,
            du_progress: Arc::new(std::sync::atomic::AtomicU64::new(0)),

            history,
            compare_a: None,
            compare_b: None,

            status_toast: None,
            status_toast_at: None,
            notifications: storage::load_notifications(),
            notifications_unread: 0,
            show_notifications_panel: false,

            background_mode_enabled: settings.background_mode_enabled,
            auto_scan_enabled: settings.auto_scan_enabled,
            auto_scan_interval_minutes: settings.auto_scan_interval_minutes.clamp(1, 1440),
            last_auto_scan_at: None,
            next_auto_scan_at: None,
            show_window: true,
            start_minimized: settings.start_minimized,

            update_rx: None,
            update_checking: false,
            update_available: None,
            update_status: None,

            local_ip: sunshine::detect_local_ip(),
            sunshine_status: SunshineStatus::default(),
            sunshine_status_at: Instant::now() - Duration::from_secs(30),
            sunshine_child: None,
            sunshine_install_rx: None,
            sunshine_install_status: None,
            sunshine_upnp: settings.sunshine_upnp,
            sunshine_user: settings.sunshine_username.clone().unwrap_or_default(),
            sunshine_pass: settings.sunshine_password.clone().unwrap_or_default(),
            show_sunshine_password: false,
            sunshine_pin: String::new(),
            sunshine_pairings: Vec::new(),
            sunshine_pairing_status: String::new(),
            sunshine_pairing_rx: None,
            sunshine_pair_submit_rx: None,
            sunshine_public_ip: None,
            sunshine_public_ip_rx: None,
            sunshine_public_ip_at: Instant::now() - Duration::from_secs(600),
            moonlight_status: MoonlightStatus::default(),
            moonlight_install_rx: None,
            moonlight_install_status: None,
            viewer_addr: settings.last_remote_viewer.clone().unwrap_or_default(),
            tailscale_status: TailscaleStatus::default(),
            tailscale_install_rx: None,
            tailscale_install_status: None,
        };
        app.sync_auto_scan_schedule();
        app.persist_runtime_status();
        app
    }
}

impl HealthCheckApp {
    /// Show a toast and keep it in the persisted notifications history.
    pub fn notify(&mut self, message: impl Into<String>) {
        let message = message.into();
        self.status_toast = Some(message.clone());
        self.status_toast_at = Some(Instant::now());
        self.notifications.push(crate::models::NotificationEntry {
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            message,
        });
        const MAX_NOTIFICATIONS: usize = 200;
        if self.notifications.len() > MAX_NOTIFICATIONS {
            let extra = self.notifications.len() - MAX_NOTIFICATIONS;
            self.notifications.drain(0..extra);
        }
        self.notifications_unread += 1;
        let _ = storage::save_notifications(&self.notifications);
    }

    pub fn set_threshold_bytes(&mut self, bytes: u64) {
        let clamped = bytes.clamp(MIN_FILE_THRESHOLD_BYTES, MAX_FILE_THRESHOLD_BYTES);
        self.min_size_bytes = clamped;
        const KB: f64 = 1024.0;
        const MB: f64 = KB * 1024.0;
        const GB: f64 = MB * 1024.0;
        if clamped as f64 >= GB {
            self.size_unit = SizeUnit::GB;
            self.size_input_val = (clamped as f64 / GB * 100.0).round() / 100.0;
        } else if clamped as f64 >= MB {
            self.size_unit = SizeUnit::MB;
            self.size_input_val = (clamped as f64 / MB * 100.0).round() / 100.0;
        } else if clamped as f64 >= KB {
            self.size_unit = SizeUnit::KB;
            self.size_input_val = (clamped as f64 / KB * 100.0).round() / 100.0;
        } else {
            self.size_unit = SizeUnit::B;
            self.size_input_val = clamped as f64;
        }
    }

    /// Change the display unit while keeping the same absolute threshold (bytes).
    pub fn set_size_unit(&mut self, unit: SizeUnit) {
        if self.size_unit == unit {
            return;
        }
        let bytes = self.min_size_bytes.max(MIN_FILE_THRESHOLD_BYTES);
        let mult: f64 = match unit {
            SizeUnit::B => 1.0,
            SizeUnit::KB => 1024.0,
            SizeUnit::MB => 1024.0 * 1024.0,
            SizeUnit::GB => 1024.0 * 1024.0 * 1024.0,
        };
        self.size_unit = unit;
        self.size_input_val = (bytes as f64 / mult * 100.0).round() / 100.0;
    }

    pub fn start_self_update(&mut self) {
        let Some(info) = self.update_available.clone() else {
            self.notify("Chưa có bản cập nhật. Bấm 'Kiểm tra cập nhật' trước.".to_string());
            return;
        };
        self.notify("Đang tải bản cập nhật...".to_string());
        std::thread::spawn(move || {
            // Run download+apply; apply_update exits process on success.
            if let Err(e) = crate::updater::download_and_apply_update(&info) {
                // can't update UI from here; write a temp file log
                let _ = std::fs::write(std::env::temp_dir().join("lhc_update_error.txt"), e);
            }
        });
    }

    pub fn start_update_check(&mut self) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        self.update_status = Some("Đang kiểm tra cập nhật...".to_string());
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let res = updater::check_update();
            let _ = tx.send(res);
        });
    }

    fn poll_update_check(&mut self) {
        let mut done = None;
        if let Some(rx) = &self.update_rx {
            if let Ok(res) = rx.try_recv() {
                done = Some(res);
            }
        }
        if let Some(res) = done {
            self.update_rx = None;
            self.update_checking = false;
            match res {
                Ok(Some(info)) => {
                    self.update_status = Some(format!(
                        "Có bản mới {} (hiện tại {}).",
                        info.latest, info.current
                    ));
                    self.update_available = Some(info);
                }
                Ok(None) => {
                    self.update_status = Some(format!(
                        "Bạn đang dùng bản mới nhất (v{}).",
                        updater::CURRENT_VERSION
                    ));
                    self.update_available = None;
                }
                Err(e) => {
                    self.update_status = Some(format!("Không kiểm tra được cập nhật: {}", e));
                }
            }
        }
    }

    pub fn save_settings(&mut self) {
        let s = AppSettings {
            background_mode_enabled: self.background_mode_enabled,
            auto_scan_enabled: self.auto_scan_enabled,
            auto_scan_interval_minutes: self.auto_scan_interval_minutes.clamp(1, 1440),
            start_minimized: self.start_minimized,
            sunshine_username: if self.sunshine_user.trim().is_empty() {
                None
            } else {
                Some(self.sunshine_user.trim().to_string())
            },
            sunshine_password: if self.sunshine_pass.is_empty() {
                None
            } else {
                Some(self.sunshine_pass.clone())
            },
            sunshine_upnp: self.sunshine_upnp,
            last_remote_viewer: if self.viewer_addr.trim().is_empty() {
                None
            } else {
                Some(self.viewer_addr.trim().to_string())
            },
        };
        match storage::save_settings(&s) {
            Ok(_) => {
                self.notify("Đã lưu cài đặt.".to_string());
            }
            Err(e) => {
                self.notify(e);
            }
        }
        self.persist_runtime_status();
    }

    pub fn sync_auto_scan_schedule(&mut self) {
        if self.background_mode_enabled && self.auto_scan_enabled {
            let mins = self.auto_scan_interval_minutes.clamp(1, 1440);
            self.auto_scan_interval_minutes = mins;
            if self.next_auto_scan_at.is_none() {
                self.next_auto_scan_at =
                    Some(Instant::now() + std::time::Duration::from_secs(mins * 60));
            }
        } else {
            self.next_auto_scan_at = None;
        }
    }

    pub fn persist_runtime_status(&self) {
        let next = self.next_auto_scan_at.map(|t| {
            let now = Instant::now();
            let secs = if t > now {
                (t - now).as_secs() as i64
            } else {
                0
            };
            (Local::now() + ChronoDuration::seconds(secs))
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        });
        let status = RuntimeStatus {
            background_mode_enabled: self.background_mode_enabled,
            auto_scan_enabled: self.auto_scan_enabled,
            auto_scan_interval_minutes: self.auto_scan_interval_minutes,
            last_scan_time: self
                .current_report
                .as_ref()
                .map(|r| r.timestamp.format("%Y-%m-%d %H:%M:%S").to_string()),
            next_auto_scan_time: next,
            is_admin: self.is_admin,
            updated_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        };
        let _ = storage::save_runtime_status(&status);
    }

    fn maybe_run_auto_scan(&mut self) {
        if !(self.background_mode_enabled && self.auto_scan_enabled) || self.is_scanning {
            return;
        }
        let Some(next) = self.next_auto_scan_at else {
            self.sync_auto_scan_schedule();
            return;
        };
        if Instant::now() >= next {
            self.live_logs.push(format!(
                "[{}] Tự động quét nền (theo lịch).",
                Local::now().format("%H:%M:%S")
            ));
            self.trigger_full_scan();
            self.last_auto_scan_at = Some(Instant::now());
            let mins = self.auto_scan_interval_minutes.clamp(1, 1440);
            self.next_auto_scan_at =
                Some(Instant::now() + std::time::Duration::from_secs(mins * 60));
            self.persist_runtime_status();
        }
    }

    pub fn sync_threshold_from_input(&mut self) {
        let mult: f64 = match self.size_unit {
            SizeUnit::B => 1.0,
            SizeUnit::KB => 1024.0,
            SizeUnit::MB => 1024.0 * 1024.0,
            SizeUnit::GB => 1024.0 * 1024.0 * 1024.0,
        };
        let raw = (self.size_input_val.max(0.0) * mult).round() as u64;
        let clamped = raw.clamp(MIN_FILE_THRESHOLD_BYTES, MAX_FILE_THRESHOLD_BYTES);
        if clamped != raw {
            self.size_input_val = (clamped as f64 / mult * 100.0).round() / 100.0;
        }
        self.min_size_bytes = clamped;
    }

    pub fn trigger_full_scan(&mut self) {
        if self.is_scanning {
            return;
        }
        self.is_scanning = true;
        self.progress = 0.02;
        self.progress_label = "Đang khởi tạo quét...".to_string();
        self.selected_files.clear();
        self.delete_feedback = None;
        self.status_toast = None;
        self.status_toast_at = None;

        let req = ScanRequest {
            root_path: self.scan_root.clone(),
            min_file_size_bytes: self.min_size_bytes,
            old_days_threshold: self.old_days_threshold,
            include_system_repairs: self.include_system_repairs,
            include_file_scan: self.include_file_scan,
        };
        self.scan_rx = Some(scanner::start_full_scan(req));
    }

    fn poll_scan_messages(&mut self) {
        let mut finished = false;
        let mut pending_toast: Option<String> = None;
        if let Some(rx) = &self.scan_rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    ScanMessage::Log(line) => {
                        self.live_logs.push(line);
                        if self.live_logs.len() > 1000 {
                            self.live_logs.remove(0);
                        }
                    }
                    ScanMessage::Progress(p, label) => {
                        self.progress = p;
                        self.progress_label = label;
                    }
                    ScanMessage::HardwareDone(hw) => {
                        let rep = self.current_report.get_or_insert_with(|| ScanReport {
                            id: None,
                            timestamp: Local::now(),
                            is_admin: self.is_admin,
                            hardware: hw.clone(),
                            system: None,
                            files: None,
                            logs: Vec::new(),
                        });
                        rep.hardware = hw;
                    }
                    ScanMessage::SystemDone(sys) => {
                        if let Some(rep) = &mut self.current_report {
                            rep.system = Some(sys);
                        }
                    }
                    ScanMessage::FilesDone(files) => {
                        if let Some(rep) = &mut self.current_report {
                            rep.files = Some(files);
                        }
                    }
                    ScanMessage::Finished(mut report) => {
                        let mut saved_msg = " (chưa lưu lịch sử)".to_string();
                        if let Ok(id) = storage::save_scan(&report) {
                            report.id = Some(id);
                            self.history = storage::load_history().unwrap_or_default();
                            saved_msg = format!(" (đã lưu lịch sử #{})", id);
                        }
                        let ts = report.timestamp.format("%H:%M:%S").to_string();
                        self.current_report = Some(report);
                        self.is_scanning = false;
                        self.progress = 1.0;
                        self.progress_label = "Hoàn tất!".to_string();
                        pending_toast = Some(format!("Quét hoàn tất lúc {}{}", ts, saved_msg));
                        self.live_logs
                            .push(format!("[{}] Quét hoàn tất{}", ts, saved_msg));
                        self.persist_runtime_status();
                        finished = true;
                    }
                }
            }
        }
        if let Some(msg) = pending_toast {
            self.notify(msg);
        }
        if finished {
            self.scan_rx = None;
        }
    }

    // ---- Remote support: Sunshine host + Moonlight client ----

    /// Refresh cached Sunshine/Moonlight/Tailscale state. `full` also asks the
    /// Sunshine binary for its version (a subprocess), so periodic polling
    /// uses `false` and only user actions use `true`.
    pub fn refresh_remote_support(&mut self, full: bool) {
        let mut child_running = false;
        if let Some(child) = self.sunshine_child.as_mut() {
            match child.try_wait() {
                Ok(Some(_)) => {
                    self.sunshine_child = None;
                }
                Ok(None) => child_running = true,
                Err(_) => {}
            }
        }
        let old_version = self.sunshine_status.version.clone();
        self.sunshine_status = sunshine::detect(full);
        if self.sunshine_status.version.is_none() {
            self.sunshine_status.version = old_version;
        }
        if child_running {
            self.sunshine_status.running = true;
        }
        self.sunshine_status_at = Instant::now();
        self.moonlight_status = sunshine::detect_moonlight();
        self.tailscale_status = sunshine::detect_tailscale();
        self.local_ip = sunshine::detect_local_ip();
    }

    fn ensure_sunshine_credentials(&mut self, force: bool) {
        if !force && !self.sunshine_user.trim().is_empty() && !self.sunshine_pass.is_empty() {
            return;
        }
        if !force && sunshine::has_user_credentials(&self.sunshine_status) {
            // Sunshine already has a web account that this app does not know.
            // Never overwrite it silently.
            return;
        }
        let user = "laptop-health-check".to_string();
        let pass = sunshine::make_password(20);
        match sunshine::set_credentials(&self.sunshine_status, &user, &pass) {
            Ok(_) => {
                self.sunshine_user = user;
                self.sunshine_pass = pass;
                self.save_settings();
                self.notify(
                    "Đã tạo tài khoản quản trị Sunshine riêng cho app (lưu trên máy này)."
                        .to_string(),
                );
            }
            Err(err) => {
                self.sunshine_install_status = Some(err.clone());
                self.notify(err);
            }
        }
    }

    pub fn install_sunshine(&mut self) {
        if self.sunshine_install_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.sunshine_install_rx = Some(rx);
        self.sunshine_install_status =
            Some("Đang tải Sunshine (~42 MB) từ GitHub chính thức...".to_string());
        std::thread::spawn(move || {
            let _ = tx.send(sunshine::install_blocking());
        });
    }

    pub fn start_sunshine(&mut self) {
        self.refresh_remote_support(true);
        if !self.sunshine_status.installed {
            self.notify("Chưa cài Sunshine. Bấm 'Cài Sunshine' trước.".to_string());
            return;
        }
        self.ensure_sunshine_credentials(false);
        match sunshine::start(&self.sunshine_status, self.sunshine_upnp) {
            Ok(child) => {
                self.sunshine_child = Some(child);
                self.sunshine_status.running = true;
                self.sunshine_status_at = Instant::now() - Duration::from_secs(30);
                self.notify(
                    "Đã bật Sunshine. Lần đầu GNOME sẽ hỏi chia sẻ màn hình — hãy bấm 'Chia sẻ'."
                        .to_string(),
                );
            }
            Err(err) => self.notify(err),
        }
    }

    pub fn stop_sunshine(&mut self) {
        if let Some(mut child) = self.sunshine_child.take() {
            sunshine::stop(&mut child);
        } else {
            sunshine::stop_background();
        }
        self.sunshine_status.running = false;
        self.sunshine_status.web_up = false;
        self.sunshine_pairings.clear();
        self.sunshine_pairing_status.clear();
        self.sunshine_status_at = Instant::now() - Duration::from_secs(30);
        self.notify("Đã tắt Sunshine. Không ai có thể kết nối từ xa.".to_string());
    }

    pub fn restart_sunshine(&mut self) {
        if let Some(mut child) = self.sunshine_child.take() {
            sunshine::stop(&mut child);
        } else {
            sunshine::stop_background();
        }
        std::thread::sleep(Duration::from_millis(350));
        self.start_sunshine();
    }

    pub fn open_sunshine_ui(&mut self) {
        sunshine::open_web_ui();
        if self.sunshine_user.is_empty() {
            self.notify(
                "Đăng nhập web Sunshine bằng tài khoản bạn đã tạo ở lần chạy đầu.".to_string(),
            );
        }
    }

    pub fn refresh_sunshine_pairings(&mut self) {
        if self.sunshine_pairing_rx.is_some() {
            return;
        }
        if self.sunshine_user.trim().is_empty() || self.sunshine_pass.is_empty() {
            self.sunshine_pairing_status =
                "Chưa có tài khoản web Sunshine. Hãy nhập tài khoản bên dưới, hoặc ghép nối trong web UI."
                    .to_string();
            return;
        }
        let user = self.sunshine_user.trim().to_string();
        let pass = self.sunshine_pass.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.sunshine_pairing_rx = Some(rx);
        self.sunshine_pairing_status = "Đang tìm Moonlight đang chờ ghép nối...".to_string();
        std::thread::spawn(move || {
            let _ = tx.send(sunshine::fetch_pairings(&user, &pass));
        });
    }

    pub fn submit_sunshine_pin(&mut self) {
        if self.sunshine_pair_submit_rx.is_some() {
            return;
        }
        let pin = self.sunshine_pin.trim().to_string();
        if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
            self.sunshine_pairing_status =
                "PIN phải gồm đúng 4 chữ số (Moonlight hiển thị PIN sau khi bấm Connect)."
                    .to_string();
            return;
        }
        if self.sunshine_user.trim().is_empty() || self.sunshine_pass.is_empty() {
            self.sunshine_pairing_status =
                "Chưa có tài khoản web Sunshine để ghép nối tự động. Hãy ghép nối trong web UI."
                    .to_string();
            return;
        }
        let user = self.sunshine_user.trim().to_string();
        let pass = self.sunshine_pass.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.sunshine_pair_submit_rx = Some(rx);
        self.sunshine_pairing_status = "Đang gửi PIN tới Sunshine...".to_string();
        std::thread::spawn(move || {
            let _ = tx.send(sunshine::submit_pin(&user, &pass, None, &pin));
        });
    }

    pub fn install_moonlight(&mut self) {
        if self.moonlight_install_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.moonlight_install_rx = Some(rx);
        self.moonlight_install_status = Some("Đang cài Moonlight...".to_string());
        std::thread::spawn(move || {
            let _ = tx.send(sunshine::install_moonlight_blocking());
        });
    }

    pub fn open_moonlight(&mut self) {
        sunshine::open_moonlight(&self.moonlight_status);
    }

    pub fn install_tailscale(&mut self) {
        if self.tailscale_install_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.tailscale_install_rx = Some(rx);
        self.tailscale_install_status =
            Some("Đang cài Tailscale (nhập mật khẩu trong hộp thoại hệ thống)...".to_string());
        std::thread::spawn(move || {
            let _ = tx.send(sunshine::install_tailscale_blocking());
        });
    }

    pub fn tailscale_login(&mut self) {
        sunshine::open_tailscale_login();
        self.notify(
            "Đăng nhập Tailscale trên trình duyệt, sau đó bấm 'Làm mới' để lấy địa chỉ."
                .to_string(),
        );
    }

    /// Poll background tasks and keep the remote tab's status fresh.
    pub fn tick_remote_support(&mut self) {
        // Sunshine installer
        let mut install_result: Option<Result<sunshine::InstallResult, String>> = None;
        if let Some(rx) = &self.sunshine_install_rx {
            match rx.try_recv() {
                Ok(result) => install_result = Some(result),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.sunshine_install_status =
                        Some("Tiến trình cài Sunshine đã dừng bất thường.".to_string());
                    self.sunshine_install_rx = None;
                }
            }
        }
        if let Some(result) = install_result {
            self.sunshine_install_rx = None;
            match result {
                Ok(installed) => {
                    self.sunshine_install_status = Some(format!(
                        "Đã cài Sunshine {} ({}). Bấm 'Bật Sunshine' để dùng.",
                        installed.version, installed.source
                    ));
                    self.refresh_remote_support(true);
                    let _ = installed.binary;
                    self.ensure_sunshine_credentials(false);
                    self.notify(format!("Đã cài Sunshine {}.", installed.version));
                }
                Err(err) => {
                    self.sunshine_install_status = Some(err.clone());
                    self.notify(format!("Cài Sunshine thất bại: {}", err));
                }
            }
        }

        // Pairing list
        let mut pairings_result: Option<Result<Vec<Pairing>, String>> = None;
        if let Some(rx) = &self.sunshine_pairing_rx {
            match rx.try_recv() {
                Ok(result) => pairings_result = Some(result),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.sunshine_pairing_status = "Không đọc được danh sách ghép nối.".to_string();
                    self.sunshine_pairing_rx = None;
                }
            }
        }
        if let Some(result) = pairings_result {
            self.sunshine_pairing_rx = None;
            match result {
                Ok(list) if list.is_empty() => {
                    self.sunshine_pairings.clear();
                    self.sunshine_pairing_status =
                        "Chưa có yêu cầu nào. Trên Moonlight hãy nhập địa chỉ máy này và bấm Connect."
                            .to_string();
                }
                Ok(list) => {
                    self.sunshine_pairing_status =
                        format!("Có {} thiết bị đang chờ PIN.", list.len());
                    self.sunshine_pairings = list;
                }
                Err(err) => {
                    self.sunshine_pairing_status = err;
                    self.sunshine_pairings.clear();
                }
            }
        }

        // PIN submission
        let mut submit_result: Option<Result<bool, String>> = None;
        if let Some(rx) = &self.sunshine_pair_submit_rx {
            match rx.try_recv() {
                Ok(result) => submit_result = Some(result),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.sunshine_pairing_status = "Ghép nối bị gián đoạn.".to_string();
                    self.sunshine_pair_submit_rx = None;
                }
            }
        }
        if let Some(result) = submit_result {
            self.sunshine_pair_submit_rx = None;
            match result {
                Ok(true) => {
                    self.sunshine_pin.clear();
                    self.sunshine_pairings.clear();
                    self.sunshine_pairing_status = "Ghép nối thành công!".to_string();
                    self.notify("Đã ghép nối Moonlight với máy này.".to_string());
                }
                Ok(false) => {
                    self.sunshine_pairing_status =
                        "PIN không đúng hoặc Moonlight đã huỷ. Thử lại với PIN mới.".to_string();
                }
                Err(err) => {
                    self.sunshine_pairing_status = err;
                }
            }
        }

        // Moonlight installer
        let mut moonlight_result: Option<Result<(), String>> = None;
        if let Some(rx) = &self.moonlight_install_rx {
            match rx.try_recv() {
                Ok(result) => moonlight_result = Some(result),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.moonlight_install_status = Some("Cài Moonlight bị gián đoạn.".to_string());
                    self.moonlight_install_rx = None;
                }
            }
        }
        if let Some(result) = moonlight_result {
            self.moonlight_install_rx = None;
            match result {
                Ok(_) => {
                    self.moonlight_install_status = Some("Đã cài Moonlight.".to_string());
                    self.moonlight_status = sunshine::detect_moonlight();
                    self.notify("Đã cài Moonlight.".to_string());
                }
                Err(err) => {
                    self.moonlight_install_status = Some(err);
                }
            }
        }

        // Tailscale installer (runs pkexec, so the user sees a system prompt).
        let mut tailscale_result: Option<Result<(), String>> = None;
        if let Some(rx) = &self.tailscale_install_rx {
            match rx.try_recv() {
                Ok(result) => tailscale_result = Some(result),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.tailscale_install_status = Some("Cài Tailscale bị gián đoạn.".to_string());
                    self.tailscale_install_rx = None;
                }
            }
        }
        if let Some(result) = tailscale_result {
            self.tailscale_install_rx = None;
            match result {
                Ok(_) => {
                    self.tailscale_install_status =
                        Some("Đã cài Tailscale. Bấm 'Đăng nhập' để kết nối tài khoản.".to_string());
                    self.refresh_remote_support(true);
                    self.notify("Đã cài Tailscale.".to_string());
                }
                Err(err) => {
                    self.tailscale_install_status = Some(err);
                }
            }
        }

        // Public IP (used for the internet address shown to the technician).
        if self.active_tab == Tab::Remote {
            if self.sunshine_status.installed
                && self.sunshine_public_ip_rx.is_none()
                && self.sunshine_public_ip_at.elapsed() > Duration::from_secs(300)
            {
                let (tx, rx) = std::sync::mpsc::channel();
                self.sunshine_public_ip_rx = Some(rx);
                self.sunshine_public_ip_at = Instant::now();
                std::thread::spawn(move || {
                    let _ = tx.send(sunshine::fetch_public_ip());
                });
            }
            let mut public_ip_result: Option<Result<String, String>> = None;
            if let Some(rx) = &self.sunshine_public_ip_rx {
                match rx.try_recv() {
                    Ok(result) => public_ip_result = Some(result),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        self.sunshine_public_ip_rx = None;
                    }
                }
            }
            if let Some(result) = public_ip_result {
                self.sunshine_public_ip_rx = None;
                self.sunshine_public_ip = result.ok();
            }

            if self.sunshine_status_at.elapsed() > Duration::from_secs(5) {
                self.refresh_remote_support(false);
            }
        }
    }

    fn tick_telemetry(&mut self) {
        if self.last_tel_tick.elapsed().as_secs_f32() >= 1.0 {
            self.last_tel_tick = Instant::now();
            self.tel_sys.refresh_cpu_usage();
            self.tel_sys.refresh_memory();
            let cpu = self.tel_sys.global_cpu_usage();
            let total_ram = self.tel_sys.total_memory().max(1) as f32;
            let used_ram = self.tel_sys.used_memory() as f32;
            let ram_pct = (used_ram / total_ram) * 100.0;

            let comps = Components::new_with_refreshed_list();
            let max_temp = comps
                .iter()
                .map(|c| c.temperature())
                .filter(|&t| t > 0.0 && t < 150.0)
                .reduce(f32::max);
            self.last_max_temp_c = max_temp;

            if self.telemetry.len() >= 60 {
                self.telemetry.pop_front();
            }
            self.telemetry.push_back(TelemetryPoint {
                timestamp_label: Local::now().format("%H:%M:%S").to_string(),
                cpu_percent: cpu,
                ram_percent: ram_pct,
                max_temp_c: max_temp,
            });
        }
    }

    fn tick_hw_extra(&mut self) {
        let mut done = None;
        if let Some(rx) = &self.hw_extra_rx {
            match rx.try_recv() {
                Ok(extra) => done = Some(extra),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.hw_extra_rx = None;
                }
            }
        }
        if let Some(extra) = done {
            self.hw_extra = extra;
            self.hw_extra_rx = None;
        }
        if self.hw_extra_rx.is_none()
            && self.hw_extra_last_check.elapsed() >= Duration::from_secs(30)
        {
            let (tx, rx) = std::sync::mpsc::channel();
            self.hw_extra_rx = Some(rx);
            self.hw_extra_last_check = Instant::now();
            std::thread::spawn(move || {
                let _ = tx.send(crate::hw_extra::read_extra());
            });
        }
    }

    pub fn du_scanning(&self) -> bool {
        self.du_rx.is_some()
    }

    /// Open a folder in the storage browser (cached results are instant).
    pub fn navigate_du(&mut self, path: std::path::PathBuf) {
        self.du_path = path;
        if let Some(cached) = self.du_cache.get(&self.du_path).cloned() {
            self.du_rx = None;
            self.du_usage = Some(cached);
        } else {
            self.du_usage = None;
            self.start_dir_usage_scan();
        }
    }

    /// Start a background disk-usage scan for `du_path`.
    pub fn start_dir_usage_scan(&mut self) {
        self.du_progress
            .store(0, std::sync::atomic::Ordering::Relaxed);
        let (tx, rx) = std::sync::mpsc::channel();
        self.du_rx = Some(rx);
        let path = self.du_path.clone();
        let counter = self.du_progress.clone();
        std::thread::spawn(move || {
            let usage = crate::scanner::usage::scan_dir(&path, &counter);
            let _ = tx.send((path, usage));
        });
    }

    fn tick_dir_usage(&mut self) {
        let mut done = None;
        if let Some(rx) = &self.du_rx {
            match rx.try_recv() {
                Ok(v) => done = Some(v),
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.du_rx = None;
                }
            }
        }
        if let Some((path, usage)) = done {
            self.du_rx = None;
            if self.du_cache.len() > 64 {
                self.du_cache.clear();
            }
            self.du_cache.insert(path.clone(), usage.clone());
            if path == self.du_path {
                self.du_usage = Some(usage);
            }
        }
    }

    fn tick_disks(&mut self) {
        if self.last_disk_tick.elapsed() < Duration::from_secs(30) {
            return;
        }
        self.last_disk_tick = Instant::now();
        let list = Disks::new_with_refreshed_list();
        self.live_disks = list
            .iter()
            .map(|d| DiskInfo {
                name: d.name().to_string_lossy().to_string(),
                mount_point: d.mount_point().to_string_lossy().to_string(),
                file_system: d.file_system().to_string_lossy().to_string(),
                total_bytes: d.total_space(),
                available_bytes: d.available_space(),
                is_removable: d.is_removable(),
            })
            .collect();
    }

    /// Approximate overall health score (0-100) using the latest scan and live sensors.
    pub fn health_score(&self) -> (u8, HealthLevel) {
        let mut score = 100.0_f32;

        let total_ram = self.tel_sys.total_memory().max(1) as f32;
        let ram_pct = self.tel_sys.used_memory() as f32 / total_ram * 100.0;
        if ram_pct > 90.0 {
            score -= 10.0;
        } else if ram_pct > 80.0 {
            score -= 6.0;
        } else if ram_pct > 70.0 {
            score -= 3.0;
        }

        if let Some(temp) = self.last_max_temp_c {
            if temp >= 90.0 {
                score -= 14.0;
            } else if temp >= 80.0 {
                score -= 8.0;
            } else if temp >= 72.0 {
                score -= 4.0;
            }
        }

        if let Some(battery) = &self.hw_extra.battery {
            match battery.health_percent {
                Some(h) if h < 60.0 => score -= 16.0,
                Some(h) if h < 80.0 => score -= 8.0,
                _ => {}
            }
            if battery.percent.is_some_and(|p| p < 15.0) {
                score -= 4.0;
            }
        }

        if let Some(rep) = &self.current_report {
            for disk in &rep.hardware.smart_disks {
                score -= match disk.level {
                    HealthLevel::Critical => 14.0,
                    HealthLevel::Warning => 6.0,
                    _ => 0.0,
                };
            }
            if let Some(sys) = &rep.system {
                for level in [sys.chkdsk_level, sys.sfc_level, sys.dism_level] {
                    score -= match level {
                        HealthLevel::Critical => 8.0,
                        HealthLevel::Warning => 3.0,
                        _ => 0.0,
                    };
                }
                if sys
                    .events
                    .iter()
                    .any(|e| e.severity == HealthLevel::Critical)
                {
                    score -= 4.0;
                }
            }
        }

        let score = score.clamp(0.0, 100.0).round() as u8;
        let level = if score >= 85 {
            HealthLevel::Good
        } else if score >= 65 {
            HealthLevel::Warning
        } else {
            HealthLevel::Critical
        };
        (score, level)
    }

    pub fn tab_meta(tab: Tab) -> (&'static str, &'static str) {
        match tab {
            Tab::Dashboard => ("Dashboard", "Tổng quan sức khỏe laptop theo thời gian thực"),
            Tab::Battery => ("Battery Health", "Dung lượng, độ chai và nhiệt độ pin"),
            Tab::Cpu => ("CPU & Performance", "Tải CPU, RAM và biểu đồ hiệu năng"),
            Tab::Storage => ("Storage & SSD", "Dung lượng ổ đĩa, SMART và tệp lớn"),
            Tab::Thermal => ("Thermal & Cooling", "Nhiệt độ cảm biến và tốc độ quạt"),
            Tab::Diagnostics => ("Diagnostics & Scan", "Quét phần cứng, hệ thống và tệp tin"),
            Tab::Remote => ("Remote Support", "Sunshine • điều khiển từ xa qua Internet"),
            Tab::History => ("History", "Các lần quét đã lưu trên máy"),
            Tab::Settings => ("Settings", "Cài đặt, cập nhật và quyền riêng tư"),
        }
    }

    pub fn health_color(level: HealthLevel) -> egui::Color32 {
        match level {
            HealthLevel::Good => egui::Color32::from_rgb(34, 197, 94),
            HealthLevel::Warning => egui::Color32::from_rgb(234, 179, 8),
            HealthLevel::Critical => egui::Color32::from_rgb(239, 68, 68),
            HealthLevel::Unknown => egui::Color32::from_rgb(148, 163, 184),
        }
    }

    pub fn health_label(&self, level: HealthLevel) -> &'static str {
        let tx = t(self.lang);
        match level {
            HealthLevel::Good => tx.status_good,
            HealthLevel::Warning => tx.status_warning,
            HealthLevel::Critical => tx.status_critical,
            HealthLevel::Unknown => tx.status_unknown,
        }
    }

    pub fn export_report_html(&mut self) {
        let Some(rep) = &self.current_report else {
            self.notify("Vui lòng quét máy trước khi xuất báo cáo.".to_string());
            return;
        };
        let default_name = format!(
            "LaptopHealthReport_{}.html",
            rep.timestamp.format("%Y%m%d_%H%M%S")
        );
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("HTML Report", &["html"])
            .save_file()
        {
            match report::export_html(rep, &path) {
                Ok(_) => {
                    self.notify(format!("Đã xuất báo cáo HTML: {}", path.display()));
                }
                Err(e) => self.notify(e),
            }
        }
    }

    pub fn export_report_csv(&mut self) {
        let Some(rep) = &self.current_report else {
            self.notify("Vui lòng quét máy trước khi xuất CSV.".to_string());
            return;
        };
        let default_name = format!("ScannedFiles_{}.csv", rep.timestamp.format("%Y%m%d_%H%M%S"));
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("CSV", &["csv"])
            .save_file()
        {
            match report::export_files_csv(rep, &path) {
                Ok(_) => {
                    self.notify(format!("Đã xuất CSV: {}", path.display()));
                }
                Err(e) => self.notify(e),
            }
        }
    }

    pub fn export_report_json(&mut self) {
        let Some(rep) = &self.current_report else {
            self.notify("Vui lòng quét máy trước khi xuất JSON.".to_string());
            return;
        };
        let default_name = format!(
            "LaptopHealth_{}.json",
            rep.timestamp.format("%Y%m%d_%H%M%S")
        );
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("JSON", &["json"])
            .save_file()
        {
            match report::export_json(rep, &path) {
                Ok(_) => {
                    self.notify(format!("Đã xuất JSON: {}", path.display()));
                }
                Err(e) => self.notify(e),
            }
        }
    }
}

impl eframe::App for HealthCheckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply(ctx);

        // Toasts are transient; the same message stays available in the
        // notifications panel (🔔) after the toast disappears.
        if self
            .status_toast_at
            .map(|at| at.elapsed() > Duration::from_secs(6))
            .unwrap_or(false)
        {
            self.status_toast = None;
            self.status_toast_at = None;
        }

        // Close-to-background behavior (explicit user opt-in)
        if ctx.input(|i| i.viewport().close_requested()) && self.background_mode_enabled {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            self.show_window = false;
            self.notify("Đang chạy ngầm (đã thu nhỏ cửa sổ).".to_string());
            self.persist_runtime_status();
        }

        self.poll_scan_messages();
        self.tick_remote_support();
        self.tick_telemetry();
        self.tick_hw_extra();
        self.tick_dir_usage();
        self.tick_disks();
        self.maybe_run_auto_scan();
        self.poll_update_check();
        ctx.request_repaint_after(std::time::Duration::from_millis(
            if self.is_scanning
                || self.sunshine_install_rx.is_some()
                || self.moonlight_install_rx.is_some()
                || self.tailscale_install_rx.is_some()
                || self.sunshine_pairing_rx.is_some()
                || self.sunshine_pair_submit_rx.is_some()
            {
                100
            } else {
                1000
            },
        ));

        let tx = t(self.lang);
        let (score, level) = self.health_score();
        let (page_title, page_sub) = Self::tab_meta(self.active_tab);

        // Left Navigation Sidebar
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(234.0)
            .frame(
                egui::Frame::none()
                    .fill(theme::SIDEBAR)
                    .inner_margin(egui::Margin::symmetric(14.0, 16.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    theme::logo(ui);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.add_space(3.0);
                        ui.label(
                            egui::RichText::new("LAPTOP HEALTH")
                                .size(14.5)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.label(
                            egui::RichText::new("CHECK TOOL")
                                .size(9.5)
                                .strong()
                                .color(theme::CYAN),
                        );
                    });
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    theme::pill(
                        ui,
                        concat!("v", env!("CARGO_PKG_VERSION")),
                        theme::CYAN_BRIGHT,
                    );
                    theme::pill(ui, "Mã nguồn mở", theme::GREEN);
                });
                ui.add_space(14.0);
                theme::section_label(ui, "Workspace");
                ui.add_space(4.0);

                let nav_height = (ui.available_height() - 96.0).max(200.0);
                egui::ScrollArea::vertical()
                    .max_height(nav_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let tabs = [
                            (Tab::Dashboard, "🏠", "Dashboard", "Tổng quan"),
                            (Tab::Battery, "🔋", "Battery Health", "Pin"),
                            (Tab::Cpu, "🖥", "CPU & Performance", "Hiệu năng"),
                            (Tab::Storage, "💾", "Storage & SSD", "Ổ cứng"),
                            (Tab::Thermal, "♨", "Thermal & Cooling", "Nhiệt độ"),
                            (Tab::Diagnostics, "✚", "Diagnostics & Scan", "Chẩn đoán"),
                            (Tab::Remote, "📡", "Remote Support", "Hỗ trợ từ xa"),
                            (Tab::History, "🕘", "History", "Lịch sử"),
                            (Tab::Settings, "⚙", "Settings", "Cài đặt"),
                        ];
                        for (tab, glyph, label, sub) in tabs {
                            if theme::nav_item(ui, glyph, label, sub, self.active_tab == tab)
                                .clicked()
                            {
                                self.active_tab = tab;
                            }
                            ui.add_space(2.0);
                        }
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.label(
                        egui::RichText::new("🔒 Dữ liệu chỉ lưu trên máy này")
                            .size(10.0)
                            .color(theme::FAINT),
                    );
                    ui.add_space(6.0);

                    if self.is_admin {
                        theme::pill(ui, "● ADMIN đã bật", theme::GREEN);
                    } else {
                        let resp = ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("⚠ Cấp quyền Admin (1 lần)")
                                        .size(11.5)
                                        .color(theme::AMBER),
                                )
                                .fill(theme::a(theme::AMBER, 18))
                                .stroke(egui::Stroke::new(1.0_f32, theme::a(theme::AMBER, 70)))
                                .rounding(egui::Rounding::same(10.0)),
                            )
                            .on_hover_text(tx.btn_request_admin);
                        if resp.clicked() {
                            self.show_admin_explain_modal = true;
                            self.admin_error = None;
                        }
                    }
                    ui.add_space(8.0);
                });
            });

        // Header
        egui::TopBottomPanel::top("app_header")
            .exact_height(72.0)
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgba_unmultiplied(9, 15, 33, 242))
                    .inner_margin(egui::Margin::symmetric(22.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(page_title)
                                .size(20.0)
                                .strong()
                                .color(theme::TEXT),
                        );
                        ui.label(egui::RichText::new(page_sub).size(11.5).color(theme::MUTED));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        theme::pill(
                            ui,
                            &format!("● {} {}%", self.health_label(level), score),
                            Self::health_color(level),
                        );

                        let bell = if self.notifications_unread > 0 {
                            format!("🔔 {}", self.notifications_unread)
                        } else {
                            "🔔".to_string()
                        };
                        if ui
                            .selectable_label(
                                self.show_notifications_panel,
                                egui::RichText::new(bell).size(12.0),
                            )
                            .on_hover_text("Thông báo đã hiển thị")
                            .clicked()
                        {
                            self.show_notifications_panel = !self.show_notifications_panel;
                            if self.show_notifications_panel {
                                self.notifications_unread = 0;
                            }
                        }

                        if ui
                            .selectable_label(
                                self.show_live_log_panel,
                                egui::RichText::new("☰ Nhật ký").size(12.0),
                            )
                            .on_hover_text(tx.live_log_title)
                            .clicked()
                        {
                            self.show_live_log_panel = !self.show_live_log_panel;
                        }

                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(match self.lang {
                                        Language::Vi => "VI",
                                        Language::En => "EN",
                                    })
                                    .size(12.0),
                                )
                                .frame(false),
                            )
                            .on_hover_text("Đổi ngôn ngữ")
                            .clicked()
                        {
                            self.lang = match self.lang {
                                Language::Vi => Language::En,
                                Language::En => Language::Vi,
                            };
                        }
                    });
                });
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(rect.left(), rect.bottom() + 8.0),
                        egui::pos2(rect.right(), rect.bottom() + 8.0),
                    ],
                    egui::Stroke::new(1.0_f32, theme::a(theme::CYAN, 32)),
                );
            });

        // Bottom Live Log Panel
        if self.show_live_log_panel {
            egui::TopBottomPanel::bottom("live_log_panel")
                .resizable(true)
                .default_height(140.0)
                .min_height(90.0)
                .frame(
                    egui::Frame::none()
                        .fill(theme::BG_DEEP)
                        .inner_margin(egui::Margin::symmetric(22.0, 12.0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        theme::section_label(ui, "Live Log");
                        ui.label(
                            egui::RichText::new(tx.live_log_title)
                                .size(11.0)
                                .color(theme::MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").on_hover_text("Ẩn nhật ký").clicked() {
                                self.show_live_log_panel = false;
                            }
                        });
                    });
                    egui::ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for line in &self.live_logs {
                                ui.label(
                                    egui::RichText::new(line)
                                        .monospace()
                                        .size(11.5)
                                        .color(theme::MUTED),
                                );
                            }
                        });
                });
        }

        // Main Content
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(20.0, 14.0)),
            )
            .show(ctx, |ui| {
                theme::paint_background(ui);
                // Whole page scrolls as one; individual tabs must not nest
                // their own vertical ScrollArea around the full content.
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.active_tab {
                        Tab::Dashboard => dashboard::show(self, ui),
                        Tab::Battery => battery_tab::show(self, ui),
                        Tab::Cpu => hardware_tab::show(self, ui),
                        Tab::Storage => files_tab::show(self, ui),
                        Tab::Thermal => thermal_tab::show(self, ui),
                        Tab::Diagnostics => system_tab::show(self, ui),
                        Tab::Remote => remote_tab::show(self, ui),
                        Tab::History => history_tab::show(self, ui),
                        Tab::Settings => settings_tab::show(self, ui),
                    });
            });

        // Toast
        if let Some(toast) = self.status_toast.clone() {
            let mut dismiss = false;
            egui::Area::new(egui::Id::new("status_toast"))
                .anchor(egui::Align2::RIGHT_BOTTOM, [-18.0, -18.0])
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgba_unmultiplied(15, 24, 46, 246))
                        .stroke(egui::Stroke::new(1.0_f32, theme::a(theme::CYAN, 110)))
                        .rounding(egui::Rounding::same(12.0))
                        .inner_margin(egui::Margin::symmetric(14.0, 9.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("ℹ")
                                        .size(14.0)
                                        .color(theme::CYAN_BRIGHT),
                                );
                                ui.label(egui::RichText::new(&toast).size(12.0).color(theme::TEXT));
                                if ui.small_button("x").on_hover_text("Đóng").clicked() {
                                    dismiss = true;
                                }
                            });
                        });
                });
            if dismiss {
                self.status_toast = None;
                self.status_toast_at = None;
            }
        }

        // Notifications history panel
        if self.show_notifications_panel {
            let mut open = self.show_notifications_panel;
            egui::Window::new("Thông báo")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(480.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{} thông báo đã lưu trên máy",
                            self.notifications.len()
                        ));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !self.notifications.is_empty(),
                                    egui::Button::new("Xoá tất cả"),
                                )
                                .clicked()
                            {
                                self.notifications.clear();
                                let _ = storage::save_notifications(&self.notifications);
                            }
                        });
                    });
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(380.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if self.notifications.is_empty() {
                                ui.label(
                                    egui::RichText::new("Chưa có thông báo nào.")
                                        .size(11.5)
                                        .color(theme::MUTED),
                                );
                            }
                            for n in &self.notifications {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(&n.timestamp)
                                            .size(10.5)
                                            .monospace()
                                            .color(theme::FAINT),
                                    );
                                    ui.label(
                                        egui::RichText::new(&n.message)
                                            .size(12.0)
                                            .color(theme::TEXT),
                                    );
                                });
                            }
                        });
                });
            self.show_notifications_panel = open;
        }

        // UAC / Polkit Elevation Explanation Modal (Transparency Rule)
        if self.show_admin_explain_modal {
            egui::Window::new("Giải thích quyền Administrator / Root")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Ứng dụng chỉ cần quyền Administrator (Windows UAC) hoặc Root (Linux Polkit/pkexec) 1 lần duy nhất nếu bạn muốn:");
                    ui.add_space(6.0);
                    ui.label("• Windows: chạy chkdsk /scan, sfc /scannow, DISM RestoreHealth");
                    ui.label("• Linux: đọc đầy đủ log hệ thống (journalctl) và quét các thư mục hệ thống bị giới hạn quyền");
                    ui.add_space(8.0);
                    ui.label("Ứng dụng KHÔNG tự ý chạy ngầm và KHÔNG gửi dữ liệu ra ngoài.");
                    if let Some(err) = &self.admin_error {
                        ui.colored_label(egui::Color32::RED, err);
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Đồng ý & Cấp quyền (UAC / Polkit)").clicked() {
                            if let Err(e) = admin::request_elevation_once() {
                                self.admin_error = Some(e);
                            }
                        }
                        if ui.button("Hủy (tiếp tục chế độ thường)").clicked() {
                            self.show_admin_explain_modal = false;
                        }
                    });
                });
        }
    }
}

impl Drop for HealthCheckApp {
    fn drop(&mut self) {
        // Remote support is opt-in for this app session: never leave the
        // Sunshine host running after Laptop Health Check closes.
        if let Some(mut child) = self.sunshine_child.take() {
            sunshine::stop(&mut child);
        }
    }
}
