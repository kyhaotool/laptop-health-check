// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::models::{DiskInfo, HardwareInfo, HealthLevel, SmartDiskStatus};
use sysinfo::{Components, Disks, System};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")]
use std::process::Command;

pub fn collect_hardware_info(log: &mut dyn FnMut(&str)) -> HardwareInfo {
    log("[Hardware] Đang thu thập thông tin CPU, RAM, Ổ đĩa...");
    let mut sys = System::new_all();
    sys.refresh_all();
    // Short sleep to get an accurate CPU usage delta
    std::thread::sleep(std::time::Duration::from_millis(200));
    sys.refresh_cpu_usage();

    let hostname = System::host_name().unwrap_or_else(|| "Unknown".to_string());
    let os_name = System::name().unwrap_or_else(|| std::env::consts::OS.to_string());
    let os_version = System::long_os_version().unwrap_or_else(|| "Unknown".to_string());

    let cpu_brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown CPU".to_string());

    let physical_cores = sys.physical_core_count().unwrap_or(0);
    let logical_cores = sys.cpus().len();
    let cpu_usage_percent = sys.global_cpu_usage();

    let total_ram_bytes = sys.total_memory();
    let used_ram_bytes = sys.used_memory();
    let available_ram_bytes = sys.available_memory();
    let uptime_seconds = System::uptime();

    let components = Components::new_with_refreshed_list();
    #[cfg_attr(not(target_os = "windows"), allow(unused_mut))]
    let mut temperatures_c: Vec<(String, f32)> = components
        .iter()
        .filter(|c| c.temperature() > 0.0 && c.temperature() < 150.0)
        .map(|c| (c.label().to_string(), c.temperature()))
        .collect();

    #[cfg(target_os = "windows")]
    if temperatures_c.is_empty() {
        temperatures_c = read_windows_acpi_temps();
    }

    let disks_list = Disks::new_with_refreshed_list();
    let disks: Vec<DiskInfo> = disks_list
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

    let smart_disks = read_smart_status(&disks, log);

    log(&format!(
        "[Hardware] Hoàn tất: {} ({} nhân / {} luồng), RAM {:.1} GB",
        cpu_brand,
        physical_cores,
        logical_cores,
        total_ram_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    ));

    HardwareInfo {
        hostname,
        os_name,
        os_version,
        cpu_brand,
        physical_cores,
        logical_cores,
        cpu_usage_percent,
        total_ram_bytes,
        used_ram_bytes,
        available_ram_bytes,
        uptime_seconds,
        temperatures_c,
        disks,
        smart_disks,
    }
}

#[cfg(target_os = "windows")]
fn read_windows_acpi_temps() -> Vec<(String, f32)> {
    let mut temps = Vec::new();
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-CimInstance -Namespace root/WMI -ClassName MSAcpi_ThermalZoneTemperature -ErrorAction SilentlyContinue | Select-Object -ExpandProperty CurrentTemperature",
        ])
        .creation_flags(0x08000000)
        .output();

    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout);
        for (idx, line) in text.lines().enumerate() {
            if let Ok(raw) = line.trim().parse::<f32>() {
                let celsius = (raw / 10.0) - 273.15;
                if celsius > 0.0 && celsius < 130.0 {
                    temps.push((
                        format!("ACPI Zone {}", idx + 1),
                        (celsius * 10.0).round() / 10.0,
                    ));
                }
            }
        }
    }
    temps
}

fn read_smart_status(disks: &[DiskInfo], log: &mut dyn FnMut(&str)) -> Vec<SmartDiskStatus> {
    #[cfg(target_os = "windows")]
    {
        log("[SMART] Đang kiểm tra tình trạng ổ cứng (Get-PhysicalDisk)...");
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-PhysicalDisk | Select-Object FriendlyName, MediaType, HealthStatus, OperationalStatus | ConvertTo-Json -Compress",
            ])
            .creation_flags(0x08000000)
            .output();

        if let Ok(out) = output {
            if out.status.success() {
                let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !raw.is_empty() {
                    let parsed: Result<Vec<serde_json::Value>, _> = if raw.starts_with('[') {
                        serde_json::from_str(&raw)
                    } else {
                        serde_json::from_str::<serde_json::Value>(&raw).map(|v| vec![v])
                    };
                    if let Ok(items) = parsed {
                        return items
                            .into_iter()
                            .map(|item| {
                                let name =
                                    item["FriendlyName"].as_str().unwrap_or("Disk").to_string();
                                let media =
                                    item["MediaType"].as_str().unwrap_or("Unknown").to_string();
                                let health = item["HealthStatus"]
                                    .as_str()
                                    .unwrap_or("Unknown")
                                    .to_string();
                                let op = item["OperationalStatus"]
                                    .as_str()
                                    .unwrap_or("Unknown")
                                    .to_string();
                                let level = match health.to_lowercase().as_str() {
                                    "healthy" => HealthLevel::Good,
                                    "warning" => HealthLevel::Warning,
                                    "unhealthy" => HealthLevel::Critical,
                                    _ => HealthLevel::Unknown,
                                };
                                SmartDiskStatus {
                                    friendly_name: name,
                                    media_type: media,
                                    health_status: health,
                                    operational_status: op,
                                    level,
                                }
                            })
                            .collect();
                    }
                }
            }
        }
    }

    // Fallback (Linux or when WMI PhysicalDisk unavailable): evaluate free space health
    let _ = log;
    disks
        .iter()
        .filter(|d| d.total_bytes > 0)
        .map(|d| {
            let free_pct = (d.available_bytes as f64 / d.total_bytes as f64) * 100.0;
            let (health, level) = if free_pct < 5.0 {
                ("Dung lượng cực thấp (<5% trống)", HealthLevel::Critical)
            } else if free_pct < 12.0 {
                ("Dung lượng sắp đầy (<12% trống)", HealthLevel::Warning)
            } else {
                ("Healthy (Dung lượng ổn định)", HealthLevel::Good)
            };
            SmartDiskStatus {
                friendly_name: format!("{} ({})", d.name, d.mount_point),
                media_type: d.file_system.clone(),
                health_status: health.to_string(),
                operational_status: "OK".to_string(),
                level,
            }
        })
        .collect()
}
