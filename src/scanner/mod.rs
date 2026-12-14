// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
pub mod admin;
pub mod files;
pub mod hardware;
pub mod system;
pub mod usage;

use crate::models::{FileScanResult, HardwareInfo, ScanReport, SystemHealthResult};
use chrono::Local;
use std::sync::mpsc;

#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)] // Reports are sent once per scan; boxing would only complicate call sites.
pub enum ScanMessage {
    Log(String),
    Progress(f32, String),
    HardwareDone(HardwareInfo),
    SystemDone(SystemHealthResult),
    FilesDone(FileScanResult),
    Finished(ScanReport),
}

#[derive(Debug, Clone)]
pub struct ScanRequest {
    pub root_path: String,
    pub min_file_size_bytes: u64,
    pub old_days_threshold: i64,
    pub include_system_repairs: bool,
    pub include_file_scan: bool,
}

pub fn start_full_scan(req: ScanRequest) -> mpsc::Receiver<ScanMessage> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut logs = Vec::new();
        let is_admin = admin::is_elevated();

        let mut emit_log = |msg: &str| {
            let line = format!("[{}] {}", Local::now().format("%H:%M:%S"), msg);
            logs.push(line.clone());
            let _ = tx.send(ScanMessage::Log(line));
        };

        emit_log("Bắt đầu quét sức khỏe máy tính (Minh bạch, chỉ đọc/lưu cục bộ)...");
        let _ = tx.send(ScanMessage::Progress(
            0.05,
            "Đang kiểm tra phần cứng...".to_string(),
        ));

        // 1. Hardware & SMART
        let hw = hardware::collect_hardware_info(&mut emit_log);
        let _ = tx.send(ScanMessage::HardwareDone(hw.clone()));
        let _ = tx.send(ScanMessage::Progress(
            0.30,
            "Đang kiểm tra hệ thống & Event Log...".to_string(),
        ));

        // 2. System Health & Event Viewer
        let sys =
            system::collect_system_health(is_admin, req.include_system_repairs, &mut emit_log);
        let _ = tx.send(ScanMessage::SystemDone(sys.clone()));
        let _ = tx.send(ScanMessage::Progress(
            0.55,
            "Đang quét ổ cứng & tệp tin...".to_string(),
        ));

        // 3. File Scanner
        let files = if req.include_file_scan {
            let mut on_prog = |count: usize| {
                let _ = tx.send(ScanMessage::Progress(
                    0.80,
                    format!("Đang quét tệp tin... ({} tệp đã duyệt)", count),
                ));
            };
            let f = files::scan_files(
                &req.root_path,
                req.min_file_size_bytes,
                req.old_days_threshold,
                &mut emit_log,
                &mut on_prog,
            );
            let _ = tx.send(ScanMessage::FilesDone(f.clone()));
            Some(f)
        } else {
            None
        };

        emit_log("Hoàn tất toàn bộ quá trình quét.");
        let _ = tx.send(ScanMessage::Progress(1.0, "Hoàn tất!".to_string()));

        let report = ScanReport {
            id: None,
            timestamp: Local::now(),
            is_admin,
            hardware: hw,
            system: Some(sys),
            files,
            logs,
        };
        let _ = tx.send(ScanMessage::Finished(report));
    });
    rx
}
