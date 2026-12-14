// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::models::{HistoryRecord, NotificationEntry, ScanReport};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub fn default_db_path() -> PathBuf {
    let base = default_data_dir();
    let _ = std::fs::create_dir_all(&base);
    base.join("health_history.db")
}

pub fn default_settings_path() -> PathBuf {
    let base = default_data_dir();
    let _ = std::fs::create_dir_all(&base);
    base.join("settings.json")
}

pub fn default_status_path() -> PathBuf {
    let base = default_data_dir();
    let _ = std::fs::create_dir_all(&base);
    base.join("runtime_status.json")
}

pub fn default_notifications_path() -> PathBuf {
    let base = default_data_dir();
    let _ = std::fs::create_dir_all(&base);
    base.join("notifications.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub background_mode_enabled: bool,
    pub auto_scan_enabled: bool,
    pub auto_scan_interval_minutes: u64,
    #[serde(default)]
    pub start_minimized: bool,
    /// Sunshine web-manager credentials. They only live on this machine and
    /// are used to approve Moonlight pairing requests from the app itself.
    #[serde(default)]
    pub sunshine_username: Option<String>,
    #[serde(default)]
    pub sunshine_password: Option<String>,
    /// Let Sunshine ask the router to open its streaming ports (UPnP).
    #[serde(default = "default_true")]
    pub sunshine_upnp: bool,
    /// Last Moonlight address typed by the technician.
    #[serde(default)]
    pub last_remote_viewer: Option<String>,
}

fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            background_mode_enabled: false,
            auto_scan_enabled: false,
            auto_scan_interval_minutes: 30,
            start_minimized: false,
            sunshine_username: None,
            sunshine_password: None,
            sunshine_upnp: true,
            last_remote_viewer: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeStatus {
    pub background_mode_enabled: bool,
    pub auto_scan_enabled: bool,
    pub auto_scan_interval_minutes: u64,
    pub last_scan_time: Option<String>,
    pub next_auto_scan_time: Option<String>,
    pub is_admin: bool,
    pub updated_at: String,
}

pub fn load_settings() -> AppSettings {
    let path = default_settings_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<AppSettings>(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = default_settings_path();
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| format!("Lỗi lưu cài đặt: {}", e))?;
    // settings.json may contain the local Sunshine web password.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn save_runtime_status(status: &RuntimeStatus) -> Result<(), String> {
    let path = default_status_path();
    let json = serde_json::to_string_pretty(status).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("Lỗi lưu trạng thái: {}", e))
}

pub fn load_notifications() -> Vec<NotificationEntry> {
    let path = default_notifications_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<NotificationEntry>>(&s).ok())
        .unwrap_or_default()
}

pub fn save_notifications(list: &[NotificationEntry]) -> Result<(), String> {
    let path = default_notifications_path();
    let json = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("Lỗi lưu thông báo: {}", e))
}

pub fn default_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local_app).join("LaptopHealthCheck");
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/laptop-health-check");
        }
    }
    PathBuf::from(".")
}

pub fn open_db() -> Result<Connection, String> {
    let path = default_db_path();
    let conn = Connection::open(&path).map_err(|e| format!("Lỗi mở SQLite: {}", e))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS scan_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL,
            hostname TEXT NOT NULL,
            ram_total_gb REAL NOT NULL,
            ram_free_gb REAL NOT NULL,
            cpu_usage REAL NOT NULL,
            disk_health TEXT NOT NULL,
            matching_files_count INTEGER NOT NULL,
            old_files_count INTEGER NOT NULL,
            error_events_count INTEGER NOT NULL,
            report_json TEXT NOT NULL
        );",
    )
    .map_err(|e| format!("Lỗi tạo bảng SQLite: {}", e))?;
    Ok(conn)
}

pub fn save_scan(report: &ScanReport) -> Result<i64, String> {
    let conn = open_db()?;
    let ram_total_gb = report.hardware.total_ram_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let ram_free_gb = report.hardware.available_ram_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let disk_health = report
        .hardware
        .smart_disks
        .iter()
        .map(|d| format!("{}: {}", d.friendly_name, d.health_status))
        .collect::<Vec<_>>()
        .join(" | ");
    let matching_files_count = report
        .files
        .as_ref()
        .map(|f| f.matching_files.len())
        .unwrap_or(0);
    let old_files_count = report
        .files
        .as_ref()
        .map(|f| f.old_files_count)
        .unwrap_or(0);
    let error_events_count = report.system.as_ref().map(|s| s.events.len()).unwrap_or(0);
    let report_json = serde_json::to_string(report).map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO scan_history (
            timestamp, hostname, ram_total_gb, ram_free_gb, cpu_usage,
            disk_health, matching_files_count, old_files_count, error_events_count, report_json
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            report.timestamp.format("%Y-%m-%d %H:%M:%S").to_string(),
            report.hardware.hostname,
            ram_total_gb,
            ram_free_gb,
            report.hardware.cpu_usage_percent,
            disk_health,
            matching_files_count as i64,
            old_files_count as i64,
            error_events_count as i64,
            report_json,
        ],
    )
    .map_err(|e| format!("Lỗi lưu lịch sử SQLite: {}", e))?;

    Ok(conn.last_insert_rowid())
}

pub fn load_history() -> Result<Vec<HistoryRecord>, String> {
    let conn = open_db()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, timestamp, hostname, ram_total_gb, ram_free_gb, cpu_usage,
                    disk_health, matching_files_count, old_files_count, error_events_count, report_json
             FROM scan_history ORDER BY id DESC LIMIT 100",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(HistoryRecord {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                hostname: row.get(2)?,
                ram_total_gb: row.get(3)?,
                ram_free_gb: row.get(4)?,
                cpu_usage: row.get(5)?,
                disk_health: row.get(6)?,
                matching_files_count: row.get::<_, i64>(7)? as usize,
                old_files_count: row.get::<_, i64>(8)? as usize,
                error_events_count: row.get::<_, i64>(9)? as usize,
                report_json: row.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for r in rows.flatten() {
        out.push(r);
    }
    Ok(out)
}

pub fn delete_history_record(id: i64) -> Result<(), String> {
    let conn = open_db()?;
    conn.execute("DELETE FROM scan_history WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    // Reclaim the space of the deleted report instead of leaving the DB bloated.
    let _ = conn.execute_batch("VACUUM;");
    Ok(())
}
