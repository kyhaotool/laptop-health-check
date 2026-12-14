// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::models::{EventLogEntry, HealthLevel, SystemHealthResult};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub fn collect_system_health(
    is_admin: bool,
    run_heavy_repairs: bool,
    log: &mut dyn FnMut(&str),
) -> SystemHealthResult {
    #[cfg(target_os = "windows")]
    {
        collect_windows_system_health(is_admin, run_heavy_repairs, log)
    }
    #[cfg(not(target_os = "windows"))]
    {
        collect_linux_system_health(is_admin, run_heavy_repairs, log)
    }
}

#[cfg(target_os = "windows")]
fn collect_windows_system_health(
    is_admin: bool,
    run_heavy_repairs: bool,
    log: &mut dyn FnMut(&str),
) -> SystemHealthResult {
    let mut chkdsk_summary = "Chưa chạy (cần quyền Admin hoặc tùy chọn quét sâu)".to_string();
    let mut chkdsk_level = HealthLevel::Unknown;
    let mut sfc_summary = "Chưa chạy (cần quyền Admin hoặc tùy chọn quét sâu)".to_string();
    let mut sfc_level = HealthLevel::Unknown;
    let mut dism_summary = "Chưa chạy (cần quyền Admin hoặc tùy chọn quét sâu)".to_string();
    let mut dism_level = HealthLevel::Unknown;

    if run_heavy_repairs {
        if !is_admin {
            log("[System] Bỏ qua chkdsk/sfc/DISM vì chưa có quyền Administrator.");
            chkdsk_summary = "Bị bỏ qua: Cần bấm 'Cấp quyền Admin (1 lần)'".to_string();
            sfc_summary = "Bị bỏ qua: Cần bấm 'Cấp quyền Admin (1 lần)'".to_string();
            dism_summary = "Bị bỏ qua: Cần bấm 'Cấp quyền Admin (1 lần)'".to_string();
        } else {
            // 1. chkdsk /scan
            log("[System] Đang chạy chkdsk /scan (chế độ chỉ đọc, không sửa/restart)...");
            if let Ok(out) = Command::new("cmd")
                .args(["/C", "chkdsk %SystemDrive% /scan"])
                .creation_flags(0x08000000)
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout).to_string();
                let lower = text.to_lowercase();
                if lower.contains("found no problems") || out.status.success() {
                    chkdsk_summary =
                        "Không phát hiện lỗi hệ thống tệp (chkdsk /scan OK)".to_string();
                    chkdsk_level = HealthLevel::Good;
                } else {
                    chkdsk_summary = text.lines().take(5).collect::<Vec<_>>().join(" | ");
                    chkdsk_level = HealthLevel::Warning;
                }
                log(&format!("[chkdsk] {}", chkdsk_summary));
            }

            // 2. sfc /scannow
            log("[System] Đang chạy sfc /scannow (có thể mất vài phút)...");
            if let Ok(out) = Command::new("sfc")
                .arg("/scannow")
                .creation_flags(0x08000000)
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout).replace('\0', "");
                let lower = text.to_lowercase();
                if lower.contains("did not find any integrity violations") {
                    sfc_summary = "Không phát hiện file hệ thống bị hỏng".to_string();
                    sfc_level = HealthLevel::Good;
                } else if lower.contains("successfully repaired") {
                    sfc_summary = "Đã phát hiện và tự động sửa file hệ thống bị hỏng".to_string();
                    sfc_level = HealthLevel::Warning;
                } else if out.status.success() {
                    sfc_summary = "Hoàn tất kiểm tra SFC".to_string();
                    sfc_level = HealthLevel::Good;
                } else {
                    sfc_summary = "SFC phát hiện vấn đề hoặc không thể sửa một số file".to_string();
                    sfc_level = HealthLevel::Critical;
                }
                log(&format!("[SFC] {}", sfc_summary));
            }

            // 3. DISM RestoreHealth
            log("[System] Đang chạy DISM /Online /Cleanup-Image /RestoreHealth...");
            if let Ok(out) = Command::new("DISM")
                .args(["/Online", "/Cleanup-Image", "/RestoreHealth"])
                .creation_flags(0x08000000)
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout).to_string();
                if out.status.success() {
                    dism_summary = "Windows Image khỏe mạnh / Đã khôi phục thành công".to_string();
                    dism_level = HealthLevel::Good;
                } else {
                    dism_summary = format!(
                        "DISM kết thúc với mã lỗi ({}): {}",
                        out.status.code().unwrap_or(-1),
                        text.lines().last().unwrap_or("")
                    );
                    dism_level = HealthLevel::Warning;
                }
                log(&format!("[DISM] {}", dism_summary));
            }
        }
    }

    log("[Event Viewer] Đang đọc 20 lỗi gần nhất từ System & Application log...");
    let mut events = Vec::new();
    events.extend(read_win_events("System", log));
    events.extend(read_win_events("Application", log));
    log(&format!(
        "[Event Viewer] Đã đọc {} sự kiện lỗi/cảnh báo.",
        events.len()
    ));

    SystemHealthResult {
        chkdsk_summary,
        chkdsk_level,
        sfc_summary,
        sfc_level,
        dism_summary,
        dism_level,
        events,
        ran_with_admin: is_admin,
    }
}

#[cfg(target_os = "windows")]
fn read_win_events(log_name: &str, _log: &mut dyn FnMut(&str)) -> Vec<EventLogEntry> {
    let ps = format!(
        "Get-WinEvent -FilterHashtable @{{LogName='{}'; Level=2,3}} -MaxEvents 20 -ErrorAction SilentlyContinue | Select-Object @{{N='TimeCreated';E={{$_.TimeCreated.ToString('yyyy-MM-dd HH:mm:ss')}}}}, LevelDisplayName, ProviderName, Id, Message | ConvertTo-Json -Compress",
        log_name
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps])
        .creation_flags(0x08000000)
        .output();

    let mut entries = Vec::new();
    if let Ok(out) = output {
        let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !raw.is_empty() {
            let parsed: Result<Vec<serde_json::Value>, _> = if raw.starts_with('[') {
                serde_json::from_str(&raw)
            } else {
                serde_json::from_str::<serde_json::Value>(&raw).map(|v| vec![v])
            };
            if let Ok(items) = parsed {
                for item in items {
                    let level = item["LevelDisplayName"]
                        .as_str()
                        .unwrap_or("Error")
                        .to_string();
                    let provider = item["ProviderName"]
                        .as_str()
                        .unwrap_or("Unknown")
                        .to_string();
                    let msg = item["Message"].as_str().unwrap_or("").to_string();
                    let severity = if level.to_lowercase().contains("error")
                        || level.to_lowercase().contains("critical")
                    {
                        HealthLevel::Critical
                    } else {
                        HealthLevel::Warning
                    };
                    let hint = infer_event_hint(&provider, &msg);
                    entries.push(EventLogEntry {
                        time_created: item["TimeCreated"].as_str().unwrap_or("").to_string(),
                        log_name: log_name.to_string(),
                        level,
                        severity,
                        provider,
                        event_id: item["Id"].as_u64().unwrap_or(0) as u32,
                        message: msg.chars().take(350).collect(),
                        hint,
                    });
                }
            }
        }
    }
    entries
}

#[cfg(not(target_os = "windows"))]
fn collect_linux_system_health(
    is_admin: bool,
    _run_heavy_repairs: bool,
    log: &mut dyn FnMut(&str),
) -> SystemHealthResult {
    log("[System] Đang chạy trên Linux: sfc/DISM/chkdsk chỉ khả dụng trên Windows.");
    log("[System] Đang đọc nhật ký lỗi gần đây (journalctl mức err, chỉ đọc)...");

    let mut events = Vec::new();
    if let Ok(out) = Command::new("journalctl")
        .args(["-p", "3", "-n", "15", "--no-pager", "-o", "short-iso"])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if line.starts_with("--") || line.trim().is_empty() {
                    continue;
                }
                let parts: Vec<&str> = line.splitn(4, ' ').collect();
                let (time_created, provider, msg) = if parts.len() >= 4 {
                    (
                        parts[0].to_string(),
                        parts[2].trim_end_matches(':').to_string(),
                        parts[3].to_string(),
                    )
                } else {
                    ("".to_string(), "journald".to_string(), line.to_string())
                };
                let hint = infer_event_hint(&provider, &msg);
                events.push(EventLogEntry {
                    time_created,
                    log_name: "System (journald)".to_string(),
                    level: "Error".to_string(),
                    severity: HealthLevel::Critical,
                    provider,
                    event_id: 0,
                    message: msg.chars().take(350).collect(),
                    hint,
                });
            }
        }
    }

    log(&format!(
        "[System] Đã đọc {} dòng lỗi từ journalctl.",
        events.len()
    ));

    SystemHealthResult {
        chkdsk_summary: "Chỉ áp dụng trên Windows (NTFS/chkdsk)".to_string(),
        chkdsk_level: HealthLevel::Unknown,
        sfc_summary: "Chỉ áp dụng trên Windows (sfc /scannow)".to_string(),
        sfc_level: HealthLevel::Unknown,
        dism_summary: "Chỉ áp dụng trên Windows (DISM)".to_string(),
        dism_level: HealthLevel::Unknown,
        events,
        ran_with_admin: is_admin,
    }
}

pub fn infer_event_hint(provider: &str, message: &str) -> String {
    let combined = format!("{} {}", provider, message).to_lowercase();
    if combined.contains("disk")
        || combined.contains("ntfs")
        || combined.contains("nvme")
        || combined.contains("io error")
    {
        "Có dấu hiệu lỗi đọc/ghi ổ cứng hoặc bad sector. Nên sao lưu dữ liệu quan trọng và kiểm tra SMART.".to_string()
    } else if combined.contains("kernel-power") || combined.contains("unexpectedly") {
        "Máy bị tắt nguồn đột ngột hoặc sập nguồn (có thể do pin/nguồn hoặc quá nhiệt).".to_string()
    } else if combined.contains("display")
        || combined.contains("gpu")
        || combined.contains("nvidia")
        || combined.contains("amd")
    {
        "Liên quan đến driver đồ họa (GPU). Nên cập nhật hoặc cài lại driver card màn hình."
            .to_string()
    } else if combined.contains("distributedcom") || combined.contains("dcom") {
        "Lỗi phân quyền DCOM phổ biến trên Windows, thường không gây hại nghiêm trọng.".to_string()
    } else if combined.contains("network")
        || combined.contains("wifi")
        || combined.contains("wlan")
        || combined.contains("dns")
    {
        "Sự cố kết nối mạng hoặc driver Wi-Fi/LAN.".to_string()
    } else if combined.contains("hang")
        || combined.contains("crash")
        || combined.contains("faulting")
    {
        "Ứng dụng bị treo hoặc văng đột ngột; kiểm tra cập nhật phần mềm hoặc xung đột thư viện."
            .to_string()
    } else {
        "Lỗi hệ thống/ứng dụng thông thường; theo dõi nếu lặp lại nhiều lần.".to_string()
    }
}
