pub mod dashboard;
pub mod files_tab;
pub mod hardware_tab;
pub mod history_tab;
pub mod remote_tab;
pub mod settings_tab;
pub mod system_tab;

use crate::i18n::t;
use crate::models::{
    HealthLevel, HistoryRecord, Language, ScanReport, TelemetryPoint, MAX_FILE_THRESHOLD_BYTES,
    MIN_FILE_THRESHOLD_BYTES,
};
use crate::remote::{self, RemoteEvent, RemoteSessionHandle, DEFAULT_REMOTE_PORT};
use crate::report;
use crate::scanner::{self, admin, files as file_scanner, ScanMessage, ScanRequest};
use crate::storage::{self, AppSettings, RuntimeStatus};
use crate::updater::{self, UpdateInfo};
use chrono::{Duration as ChronoDuration, Local};
use eframe::egui;
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Instant;
use sysinfo::{Components, System};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Hardware,
    Files,
    System,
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
    pub dark_mode: bool,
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

    // Files tab state
    pub file_search: String,
    pub only_old_files: bool,
    pub sort_col: FileSort,
    pub sort_desc: bool,
    pub selected_files: HashSet<String>,
    pub show_delete_confirm: bool,
    pub delete_feedback: Option<String>,

    // History tab state
    pub history: Vec<HistoryRecord>,
    pub compare_a: Option<usize>,
    pub compare_b: Option<usize>,

    // General toast
    pub status_toast: Option<String>,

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

    // Wi-Fi Remote Support (UltraViewer-style View Only)
    pub local_ip: String,
    pub remote_port: u16,
    pub host_invite_code: String,
    pub share_screen_enabled: bool,
    pub share_screen_atomic: Arc<AtomicBool>,
    pub allow_remote_control: bool,
    pub allow_remote_control_atomic: Arc<AtomicBool>,
    pub connect_ip: String,
    pub connect_port: u16,
    pub connect_invite_code: String,
    pub remote_handle: Option<RemoteSessionHandle>,
    pub remote_is_host: bool,
    pub remote_peer: Option<String>,
    pub remote_status: String,
    pub remote_screen_tex: Option<egui::TextureHandle>,
    pub remote_last_frame: Option<(usize, usize, Vec<u8>)>,
    pub remote_last_frame_at: Option<Instant>,
    pub remote_host_state: Option<crate::remote::HostState>,
    pub remote_received_report: Option<ScanReport>,
    pub remote_chat_log: Vec<String>,
    pub remote_chat_input: String,
    pub pending_file_offer: Option<crate::remote::FileOffer>,
    pub outgoing_file_path: Option<String>,
    pub screen_recording_path: Option<String>,
    pub screen_recording_child: Option<std::process::Child>,
}

impl Default for HealthCheckApp {
    fn default() -> Self {
        let is_admin = admin::is_elevated();
        let history = storage::load_history().unwrap_or_default();
        let settings = storage::load_settings();
        let mut tel_sys = System::new_all();
        tel_sys.refresh_all();

        let saved_remote_port = settings.remote_port.unwrap_or(DEFAULT_REMOTE_PORT);
        let saved_invite_code = settings
            .remote_invite_code
            .clone()
            .filter(|c| c.len() == 8)
            .unwrap_or_else(remote::generate_invite_code);

        let mut app = Self {
            lang: Language::Vi,
            dark_mode: false,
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
                if settings.background_mode_enabled { "BẬT" } else { "TẮT" }
            )],
            show_live_log_panel: true,

            scan_root: file_scanner::default_scan_root(),
            min_size_bytes: 500 * 1024 * 1024, // Default 500 MB (adjustable 1B - 10GB)
            size_unit: SizeUnit::MB,
            size_input_val: 500.0,
            old_days_threshold: 180,
            include_system_repairs: is_admin,
            include_file_scan: true,

            tel_sys,
            last_tel_tick: Instant::now(),
            telemetry: VecDeque::with_capacity(60),

            file_search: String::new(),
            only_old_files: false,
            sort_col: FileSort::Size,
            sort_desc: true,
            selected_files: HashSet::new(),
            show_delete_confirm: false,
            delete_feedback: None,

            history,
            compare_a: None,
            compare_b: None,

            status_toast: None,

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

            local_ip: remote::detect_local_ip(),
            remote_port: saved_remote_port,
            host_invite_code: saved_invite_code,
            share_screen_enabled: true,
            share_screen_atomic: Arc::new(AtomicBool::new(true)),
            allow_remote_control: false,
            allow_remote_control_atomic: Arc::new(AtomicBool::new(false)),
            connect_ip: settings.last_connect_ip.clone().unwrap_or_default(),
            connect_port: saved_remote_port,
            connect_invite_code: settings.last_connect_code.clone().unwrap_or_default(),
            remote_handle: None,
            remote_is_host: false,
            remote_peer: None,
            remote_status: String::new(),
            remote_screen_tex: None,
            remote_last_frame: None,
            remote_last_frame_at: None,
            remote_host_state: None,
            remote_received_report: None,
            remote_chat_log: Vec::new(),
            remote_chat_input: String::new(),
            pending_file_offer: None,
            outgoing_file_path: None,
            screen_recording_path: None,
            screen_recording_child: None,
        };
        app.sync_auto_scan_schedule();
        app.persist_runtime_status();
        app
    }
}

impl HealthCheckApp {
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
            self.status_toast = Some("Chưa có bản cập nhật. Bấm 'Kiểm tra cập nhật' trước.".to_string());
            return;
        };
        self.status_toast = Some("Đang tải bản cập nhật...".to_string());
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
            remote_invite_code: Some(self.host_invite_code.clone()),
            remote_port: Some(self.remote_port),
            last_connect_ip: if self.connect_ip.trim().is_empty() {
                None
            } else {
                Some(self.connect_ip.trim().to_string())
            },
            last_connect_code: if self.connect_invite_code.trim().is_empty() {
                None
            } else {
                Some(self.connect_invite_code.trim().to_string())
            },
        };
        match storage::save_settings(&s) {
            Ok(_) => {
                self.status_toast = Some("Đã lưu cài đặt.".to_string());
            }
            Err(e) => {
                self.status_toast = Some(e);
            }
        }
        self.persist_runtime_status();
    }

    pub fn sync_auto_scan_schedule(&mut self) {
        if self.background_mode_enabled && self.auto_scan_enabled {
            let mins = self.auto_scan_interval_minutes.clamp(1, 1440);
            self.auto_scan_interval_minutes = mins;
            if self.next_auto_scan_at.is_none() {
                self.next_auto_scan_at = Some(Instant::now() + std::time::Duration::from_secs(mins * 60));
            }
        } else {
            self.next_auto_scan_at = None;
        }
    }

    pub fn persist_runtime_status(&self) {
        let next = self.next_auto_scan_at.map(|t| {
            let now = Instant::now();
            let secs = if t > now { (t - now).as_secs() as i64 } else { 0 };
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
            self.next_auto_scan_at = Some(Instant::now() + std::time::Duration::from_secs(mins * 60));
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
                        self.status_toast = Some(format!("Quét hoàn tất lúc {}{}", ts, saved_msg));
                        self.live_logs.push(format!("[{}] Quét hoàn tất{}", ts, saved_msg));
                        self.persist_runtime_status();
                        finished = true;
                    }
                }
            }
        }
        if finished {
            self.scan_rx = None;
        }
    }

    pub fn capture_screen_and_offer(&mut self) {
        let path = std::env::temp_dir().join(format!("screen_{}.png", chrono::Local::now().format("%Y%m%d_%H%M%S")));
        let ok = if cfg!(target_os = "windows") {
            std::process::Command::new("powershell").args(["-NoProfile","-Command",
                &format!("Add-Type -AssemblyName System.Windows.Forms; $b=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $bmp=New-Object System.Drawing.Bitmap $b.Width,$b.Height; $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size); $bmp.Save('{}')", path.display())
            ]).status().map(|s|s.success()).unwrap_or(false)
        } else {
            std::process::Command::new("bash").args(["-lc", &format!("grim '{}' || gnome-screenshot -f '{}' || import -window root '{}'", path.display(), path.display(), path.display())]).status().map(|s|s.success()).unwrap_or(false)
        };
        if !ok || !path.exists() {
            self.status_toast = Some("Không chụp được màn hình (cần grim/gnome-screenshot/ImageMagick).".to_string());
            return;
        }
        self.offer_file(path.to_string_lossy().to_string());
    }

    pub fn capture_camera_and_offer(&mut self) {
        let path = std::env::temp_dir().join(format!("camera_{}.jpg", chrono::Local::now().format("%Y%m%d_%H%M%S")));
        let ok = if cfg!(target_os = "windows") {
            std::process::Command::new("ffmpeg").args(["-y","-f","dshow","-i","video=Integrated Camera","-frames:v","1", path.to_str().unwrap_or("camera.jpg")]).status().map(|s|s.success()).unwrap_or(false)
        } else {
            std::process::Command::new("ffmpeg").args(["-y","-f","v4l2","-i","/dev/video0","-frames:v","1", path.to_str().unwrap_or("camera.jpg")]).status().map(|s|s.success()).unwrap_or(false)
        };
        if !ok || !path.exists() {
            self.status_toast = Some("Không chụp được camera (cần ffmpeg và camera).".to_string());
            return;
        }
        self.offer_file(path.to_string_lossy().to_string());
    }

    pub fn toggle_screen_recording(&mut self) {
        if let Some(mut child) = self.screen_recording_child.take() {
            let _ = child.kill();
            let _ = child.wait();
            let p = self.screen_recording_path.take();
            if let Some(path) = p {
                self.status_toast = Some(format!("Đã dừng quay: {}", path));
                self.offer_file(path);
            }
            return;
        }
        let path = std::env::temp_dir().join(format!("record_{}.mp4", chrono::Local::now().format("%Y%m%d_%H%M%S")));
        let child = if cfg!(target_os = "windows") {
            std::process::Command::new("ffmpeg").args(["-y","-f","gdigrab","-framerate","10","-i","desktop", path.to_str().unwrap_or("record.mp4")]).spawn()
        } else {
            std::process::Command::new("ffmpeg").args(["-y","-f","x11grab","-framerate","10","-i", &std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into()), path.to_str().unwrap_or("record.mp4")]).spawn()
        };
        match child {
            Ok(c) => {
                self.screen_recording_path = Some(path.to_string_lossy().to_string());
                self.screen_recording_child = Some(c);
                self.status_toast = Some("Đang quay màn hình... bấm lại để dừng và gửi.".to_string());
            }
            Err(e) => { self.status_toast = Some(format!("Không quay được (cần ffmpeg): {}", e)); }
        }
    }

    fn offer_file(&mut self, path: String) {
        let Some(h) = &self.remote_handle else {
            self.status_toast = Some("Chưa có phiên kết nối để gửi file.".to_string());
            return;
        };
        let meta = match std::fs::metadata(&path) {
            Ok(m) => m,
            Err(e) => { self.status_toast = Some(format!("Không đọc được file: {}", e)); return; }
        };
        let name = std::path::Path::new(&path).file_name().and_then(|s| s.to_str()).unwrap_or("file.bin").to_string();
        let id = format!("{:x}", chrono::Local::now().timestamp_nanos_opt().unwrap_or(0));
        let offer = crate::remote::FileOffer { id, name: name.clone(), size: meta.len() };
        self.outgoing_file_path = Some(path.clone());
        let _ = h.tx.send(crate::remote::OutgoingMsg::FileOffer(offer));
        self.status_toast = Some(format!("Đã gửi yêu cầu gửi file '{}' (chờ đối tác chấp nhận).", name));
    }

    pub fn stop_remote_session(&mut self) {
        if let Some(h) = self.remote_handle.take() {
            h.stop();
        }
        self.remote_peer = None;
        self.remote_screen_tex = None;
        self.remote_last_frame = None;
        self.remote_last_frame_at = None;
        self.remote_host_state = None;
        self.remote_status = "Phiên hỗ trợ Wi-Fi đã ngắt.".to_string();
    }

    fn poll_remote_events(&mut self, ctx: &egui::Context) {
        let mut should_clear = false;
        let is_host = self.remote_is_host;
        if let Some(h) = &self.remote_handle {
            while let Ok(ev) = h.rx.try_recv() {
                match ev {
                    RemoteEvent::Status(s) => self.remote_status = s,
                    RemoteEvent::PeerConnected(peer) => {
                        self.remote_peer = Some(peer.clone());
                        self.remote_status = format!("Đã kết nối: {}", peer);
                        // New session: do not show a frame from a previous connection.
                        self.remote_screen_tex = None;
                        self.remote_last_frame = None;
                        self.remote_last_frame_at = None;
                        self.remote_host_state = None;
                    }
                    RemoteEvent::PeerDisconnected => {
                        self.remote_peer = None;
                        if is_host {
                            self.remote_status =
                                "Đối tác đã ngắt kết nối. Đang chờ kết nối mới...".to_string();
                        } else {
                            // The viewer thread exits after a disconnect: release the
                            // handle so the "Kết nối" button comes back.
                            self.remote_status = format!(
                                "Mất kết nối tới {}. Bấm 'Kết nối qua Wi-Fi' để thử lại.",
                                self.connect_ip
                            );
                            should_clear = true;
                        }
                    }
                    RemoteEvent::FrameReceived { width, height, rgba } => {
                        let color_img = egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
                        self.remote_screen_tex = Some(ctx.load_texture(
                            "remote_screen",
                            color_img,
                            egui::TextureOptions::LINEAR,
                        ));
                        self.remote_last_frame = Some((width, height, rgba));
                        self.remote_last_frame_at = Some(Instant::now());
                    }
                    RemoteEvent::HostState(state) => {
                        self.remote_host_state = Some(state);
                    }
                    RemoteEvent::ReportReceived(rep) => {
                        self.remote_received_report = Some(*rep);
                    }
                    RemoteEvent::ChatReceived(msg) => {
                        self.remote_chat_log.push(format!("Đối tác: {}", msg));
                    }
                    RemoteEvent::FileOfferReceived(offer) => {
                        self.remote_chat_log.push(format!("Đối tác muốn gửi file: {} ({} bytes)", offer.name, offer.size));
                        self.pending_file_offer = Some(offer);
                    }
                    RemoteEvent::FileAccepted(id) => {
                        self.remote_chat_log.push(format!("Đối tác đã chấp nhận nhận file ({})", id));
                        // send file if pending
                        if let (Some(path), Some(h)) = (self.outgoing_file_path.clone(), &self.remote_handle) {
                            let tx = h.tx.clone();
                            let idc = id.clone();
                            std::thread::spawn(move || {
                                if let Ok(data) = std::fs::read(&path) {
                                    for chunk in data.chunks(48 * 1024) {
                                        let _ = tx.send(crate::remote::OutgoingMsg::FileChunk { id: idc.clone(), data: chunk.to_vec() });
                                    }
                                    let _ = tx.send(crate::remote::OutgoingMsg::FileDone(idc));
                                }
                            });
                            self.outgoing_file_path = None;
                        }
                    }
                    RemoteEvent::FileRejected(id) => {
                        self.remote_chat_log.push(format!("Đối tác từ chối file ({})", id));
                        self.outgoing_file_path = None;
                    }
                    RemoteEvent::FileReceived { offer, path } => {
                        self.remote_chat_log.push(format!("Đã nhận file {} -> {}", offer.name, path));
                        self.status_toast = Some(format!("Đã nhận file: {}", path));
                    }
                    RemoteEvent::Error(err) => {
                        self.remote_status = format!("Lỗi: {}", err);
                        self.remote_peer = None;
                        should_clear = true;
                    }
                }
            }
        }
        if should_clear {
            self.remote_handle = None;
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
            self.status_toast = Some("Vui lòng quét máy trước khi xuất báo cáo.".to_string());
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
                    self.status_toast = Some(format!("Đã xuất báo cáo HTML: {}", path.display()));
                }
                Err(e) => self.status_toast = Some(e),
            }
        }
    }

    pub fn export_report_csv(&mut self) {
        let Some(rep) = &self.current_report else {
            self.status_toast = Some("Vui lòng quét máy trước khi xuất CSV.".to_string());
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
                    self.status_toast = Some(format!("Đã xuất CSV: {}", path.display()));
                }
                Err(e) => self.status_toast = Some(e),
            }
        }
    }

    pub fn export_report_json(&mut self) {
        let Some(rep) = &self.current_report else {
            self.status_toast = Some("Vui lòng quét máy trước khi xuất JSON.".to_string());
            return;
        };
        let default_name = format!("LaptopHealth_{}.json", rep.timestamp.format("%Y%m%d_%H%M%S"));
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("JSON", &["json"])
            .save_file()
        {
            match report::export_json(rep, &path) {
                Ok(_) => {
                    self.status_toast = Some(format!("Đã xuất JSON: {}", path.display()));
                }
                Err(e) => self.status_toast = Some(e),
            }
        }
    }
}

impl eframe::App for HealthCheckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        // Close-to-background behavior (explicit user opt-in)
        if ctx.input(|i| i.viewport().close_requested()) && self.background_mode_enabled {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            self.show_window = false;
            self.status_toast = Some("Đang chạy ngầm (đã thu nhỏ cửa sổ).".to_string());
            self.persist_runtime_status();
        }

        self.poll_scan_messages();
        self.poll_remote_events(ctx);
        self.tick_telemetry();
        self.maybe_run_auto_scan();
        self.poll_update_check();
        ctx.request_repaint_after(std::time::Duration::from_millis(
            if self.is_scanning || self.remote_handle.is_some() {
                100
            } else if self.background_mode_enabled && self.auto_scan_enabled {
                1000
            } else {
                1000
            },
        ));

        let tx = t(self.lang);

        // Top Bar
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading(tx.app_title);
                ui.separator();

                // Admin badge + 1-time elevation button
                if self.is_admin {
                    ui.colored_label(egui::Color32::from_rgb(34, 197, 94), tx.admin_active);
                } else {
                    ui.colored_label(egui::Color32::from_rgb(234, 179, 8), tx.admin_inactive);
                    if ui.button(tx.btn_request_admin).clicked() {
                        self.show_admin_explain_modal = true;
                        self.admin_error = None;
                    }
                }

                ui.separator();
                let (bg_text, bg_color) = if self.background_mode_enabled {
                    ("Chạy ngầm: BẬT", egui::Color32::from_rgb(34, 197, 94))
                } else {
                    ("Chạy ngầm: TẮT", egui::Color32::from_rgb(148, 163, 184))
                };
                ui.colored_label(bg_color, bg_text);
                if self.background_mode_enabled && self.auto_scan_enabled {
                    ui.label(format!("(tự quét mỗi {} phút)", self.auto_scan_interval_minutes));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(if self.dark_mode { "☀ Light" } else { "🌙 Dark" })
                        .clicked()
                    {
                        self.dark_mode = !self.dark_mode;
                    }
                    if ui
                        .button(match self.lang {
                            Language::Vi => "🌐 VI",
                            Language::En => "🌐 EN",
                        })
                        .clicked()
                    {
                        self.lang = match self.lang {
                            Language::Vi => Language::En,
                            Language::En => Language::Vi,
                        };
                    }
                    ui.checkbox(&mut self.show_live_log_panel, "Live Log");
                });
            });
            ui.label(
                egui::RichText::new(tx.transparency_banner)
                    .small()
                    .weak(),
            );
            ui.add_space(2.0);
        });

        // Bottom Live Log Panel
        if self.show_live_log_panel {
            egui::TopBottomPanel::bottom("live_log_panel")
                .resizable(true)
                .default_height(130.0)
                .min_height(80.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(tx.live_log_title);
                        if let Some(toast) = &self.status_toast {
                            ui.separator();
                            ui.colored_label(egui::Color32::from_rgb(59, 130, 246), toast);
                        }
                    });
                    egui::ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in &self.live_logs {
                                ui.monospace(line);
                            }
                        });
                });
        }

        // Left Navigation Sidebar
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .default_width(185.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                let tabs = [
                    (Tab::Dashboard, tx.tab_dashboard),
                    (Tab::Hardware, tx.tab_hardware),
                    (Tab::Files, tx.tab_files),
                    (Tab::System, tx.tab_system),
                    (Tab::Remote, tx.tab_remote),
                    (Tab::History, tx.tab_history),
                    (Tab::Settings, tx.tab_settings),
                ];
                for (tab, label) in tabs {
                    let selected = self.active_tab == tab;
                    if ui
                        .selectable_label(selected, egui::RichText::new(label).size(14.0))
                        .clicked()
                    {
                        self.active_tab = tab;
                    }
                    ui.add_space(4.0);
                }

                ui.separator();
                ui.add_space(4.0);
                if ui.button(tx.export_html).clicked() {
                    self.export_report_html();
                }
                if ui.button(tx.export_csv).clicked() {
                    self.export_report_csv();
                }
                if ui.button(tx.export_json).clicked() {
                    self.export_report_json();
                }
            });

        // Main Content
        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            Tab::Dashboard => dashboard::show(self, ui),
            Tab::Hardware => hardware_tab::show(self, ui),
            Tab::Files => files_tab::show(self, ui),
            Tab::System => system_tab::show(self, ui),
            Tab::Remote => remote_tab::show(self, ui),
            Tab::History => history_tab::show(self, ui),
            Tab::Settings => settings_tab::show(self, ui),
        });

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
