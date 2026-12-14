// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
//! Extra hardware readings that `sysinfo` does not provide: battery health and fan speed.
//!
//! Linux reads `/sys/class/power_supply` and `/sys/class/hwmon` directly.
//! Windows uses a single hidden PowerShell call (no console window).

use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct BatteryInfo {
    pub percent: Option<f32>,
    pub status: String,
    /// Full charge capacity / design capacity * 100.
    pub health_percent: Option<f32>,
    pub cycle_count: Option<u32>,
    pub temp_c: Option<f32>,
    pub design_wh: Option<f32>,
    pub full_wh: Option<f32>,
}

#[derive(Debug, Clone, Default)]
pub struct HardwareExtra {
    pub battery: Option<BatteryInfo>,
    pub fan_rpm: Option<u32>,
}

/// Reads battery + fan. Safe to call from a background thread.
pub fn read_extra() -> HardwareExtra {
    #[cfg(target_os = "linux")]
    {
        HardwareExtra {
            battery: read_battery_linux(),
            fan_rpm: read_fan_linux(),
        }
    }
    #[cfg(target_os = "windows")]
    {
        read_windows()
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        HardwareExtra::default()
    }
}

#[cfg(target_os = "linux")]
fn read_battery_linux() -> Option<BatteryInfo> {
    let base = PathBuf::from("/sys/class/power_supply");
    let entries = fs::read_dir(base).ok()?;
    let mut battery_dir: Option<PathBuf> = None;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("BAT") {
            battery_dir = Some(entry.path());
            break;
        }
    }
    let dir = battery_dir?;

    let read = |file: &str| -> Option<String> {
        fs::read_to_string(dir.join(file))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let num = |file: &str| -> Option<f32> { read(file).and_then(|s| s.parse::<f32>().ok()) };

    let percent = num("capacity");
    let status = read("status").unwrap_or_default();
    let cycle_count = num("cycle_count").map(|v| v as u32).filter(|v| *v > 0);
    let temp_c = num("temp")
        .map(|t| t / 10.0)
        .filter(|t| *t > 0.0 && *t < 100.0);

    let design_wh = num("energy_full_design")
        .or_else(|| num("charge_full_design"))
        .map(|v| v / 1_000_000.0);
    let full_wh = num("energy_full")
        .or_else(|| num("charge_full"))
        .map(|v| v / 1_000_000.0);
    let health_percent = match (full_wh, design_wh) {
        (Some(full), Some(design)) if design > 0.0 => {
            Some(((full / design) * 100.0).clamp(0.0, 100.0))
        }
        _ => None,
    };

    Some(BatteryInfo {
        percent,
        status,
        health_percent,
        cycle_count,
        temp_c,
        design_wh,
        full_wh,
    })
}

#[cfg(target_os = "linux")]
fn read_fan_linux() -> Option<u32> {
    let base = PathBuf::from("/sys/class/hwmon");
    let mut best: Option<u32> = None;
    for entry in fs::read_dir(base).ok()?.flatten() {
        let dir = entry.path();
        let Ok(files) = fs::read_dir(&dir) else {
            continue;
        };
        for file in files.flatten() {
            let name = file.file_name().to_string_lossy().to_string();
            if name.starts_with("fan") && name.ends_with("_input") {
                if let Ok(text) = fs::read_to_string(file.path()) {
                    if let Ok(rpm) = text.trim().parse::<u32>() {
                        if rpm > 0 {
                            best = Some(best.map_or(rpm, |b: u32| b.max(rpm)));
                        }
                    }
                }
            }
        }
    }
    best
}

#[cfg(target_os = "windows")]
fn read_windows() -> HardwareExtra {
    use std::os::windows::process::CommandExt;
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$b = Get-CimInstance Win32_Battery | Select-Object -First 1
$s = Get-CimInstance -Namespace root/wmi -ClassName BatteryStaticData | Select-Object -First 1
$f = Get-CimInstance -Namespace root/wmi -ClassName BatteryFullChargedCapacity | Select-Object -First 1
$fan = Get-CimInstance Win32_Fan | Select-Object -First 1
if ($b) {
  "percent=" + $b.EstimatedChargeRemaining
  "status=" + $b.BatteryStatus
  "design=" + $s.DesignedCapacity
  "full=" + $f.FullChargedCapacity
  "cycles=" + $s.CycleCount
}
if ($fan -and $fan.DesiredSpeed) { "fan=" + $fan.DesiredSpeed }
"#;
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x08000000)
        .output();
    let Ok(out) = output else {
        return HardwareExtra::default();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut battery = BatteryInfo::default();
    let mut present = false;
    let mut fan_rpm = None;
    for line in text.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key {
            "percent" => {
                battery.percent = value.parse::<f32>().ok();
                present = true;
            }
            "status" => battery.status = value.to_string(),
            "design" => {
                battery.design_wh = value
                    .parse::<f32>()
                    .ok()
                    .map(|v| v / 1000.0)
                    .filter(|v| *v > 0.0)
            }
            "full" => {
                battery.full_wh = value
                    .parse::<f32>()
                    .ok()
                    .map(|v| v / 1000.0)
                    .filter(|v| *v > 0.0)
            }
            "cycles" => {
                battery.cycle_count = value.parse::<u32>().ok().filter(|v| *v > 0);
            }
            "fan" => fan_rpm = value.parse::<u32>().ok().filter(|v| *v > 0),
            _ => {}
        }
    }
    if let (Some(full), Some(design)) = (battery.full_wh, battery.design_wh) {
        battery.health_percent = Some(((full / design) * 100.0).clamp(0.0, 100.0));
    }
    HardwareExtra {
        battery: if present { Some(battery) } else { None },
        fan_rpm,
    }
}

impl BatteryInfo {
    pub fn health_level(&self) -> crate::models::HealthLevel {
        use crate::models::HealthLevel;
        match self.health_percent {
            Some(h) if h >= 80.0 => HealthLevel::Good,
            Some(h) if h >= 60.0 => HealthLevel::Warning,
            Some(_) => HealthLevel::Critical,
            None => HealthLevel::Unknown,
        }
    }

    pub fn status_text(&self) -> &'static str {
        match self.status.as_str() {
            "Charging" => "Đang sạc",
            "Discharging" => "Đang xả pin",
            "Full" => "Đã đầy",
            "Not charging" => "Không sạc",
            "" => "Không rõ",
            _ => "Đang dùng pin",
        }
    }
}
