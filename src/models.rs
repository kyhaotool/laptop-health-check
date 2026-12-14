// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

pub const MIN_FILE_THRESHOLD_BYTES: u64 = 1; // 1 B (cho phép nhập tay nhỏ nhất)
pub const SLIDER_MIN_FILE_THRESHOLD_BYTES: u64 = 1024; // 1 KB (điểm đầu slider)
pub const MAX_FILE_THRESHOLD_BYTES: u64 = 10 * 1024 * 1024 * 1024; // 10 GB

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Vi,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthLevel {
    Good,
    Warning,
    Critical,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub is_removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartDiskStatus {
    pub friendly_name: String,
    pub media_type: String,
    pub health_status: String,
    pub operational_status: String,
    pub level: HealthLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub cpu_usage_percent: f32,
    pub total_ram_bytes: u64,
    pub used_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub uptime_seconds: u64,
    pub temperatures_c: Vec<(String, f32)>,
    pub disks: Vec<DiskInfo>,
    pub smart_disks: Vec<SmartDiskStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLogEntry {
    pub time_created: String,
    pub log_name: String,
    pub level: String,
    pub severity: HealthLevel,
    pub provider: String,
    pub event_id: u32,
    pub message: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemHealthResult {
    pub chkdsk_summary: String,
    pub chkdsk_level: HealthLevel,
    pub sfc_summary: String,
    pub sfc_level: HealthLevel,
    pub dism_summary: String,
    pub dism_level: HealthLevel,
    pub events: Vec<EventLogEntry>,
    pub ran_with_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannedFile {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub last_accessed: String,
    pub days_since_access: i64,
    pub is_old: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileScanResult {
    pub root_path: String,
    pub min_size_bytes: u64,
    pub old_days_threshold: i64,
    pub total_files_scanned: usize,
    pub matching_files: Vec<ScannedFile>,
    /// True number of files matching the threshold (matching_files is capped
    /// for the UI table, so its len() can be smaller).
    #[serde(default)]
    pub matching_count: usize,
    pub old_files_count: usize,
    pub total_matching_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanReport {
    pub id: Option<i64>,
    pub timestamp: DateTime<Local>,
    pub is_admin: bool,
    pub hardware: HardwareInfo,
    pub system: Option<SystemHealthResult>,
    pub files: Option<FileScanResult>,
    pub logs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TelemetryPoint {
    pub timestamp_label: String,
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub max_temp_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub id: i64,
    pub timestamp: String,
    pub hostname: String,
    pub ram_total_gb: f64,
    pub ram_free_gb: f64,
    pub cpu_usage: f32,
    pub disk_health: String,
    pub matching_files_count: usize,
    pub old_files_count: usize,
    pub error_events_count: usize,
    pub report_json: String,
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.2} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn format_duration(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let mins = (seconds % 3600) / 60;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}

/// One message that was shown to the user as a toast, kept so it can be
/// reviewed later in the notifications panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationEntry {
    /// Formatted local time, e.g. "2026-12-12 20:15:03".
    pub timestamp: String,
    pub message: String,
}
