// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use serde::Deserialize;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO: &str = "kyhaotool/laptop-health-check";

#[derive(Debug, Clone, Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Clone, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub url: String,
    pub download_url: Option<String>,
}

fn parse_version(v: &str) -> (u64, u64, u64) {
    let s = v.trim().trim_start_matches('v');
    let mut parts = s.split('.').filter_map(|p| p.parse::<u64>().ok());
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    parse_version(latest) > parse_version(current)
}

pub fn check_update() -> Result<Option<UpdateInfo>, String> {
    let api = format!("https://api.github.com/repos/{}/releases/latest", REPO);
    let body = fetch_url(&api)?;
    let rel: GithubRelease =
        serde_json::from_str(&body).map_err(|e| format!("Lỗi đọc phản hồi update: {}", e))?;
    let latest = rel.tag_name.trim().to_string();
    if !is_newer(&latest, CURRENT_VERSION) {
        return Ok(None);
    }

    let preferred = preferred_asset_name(&latest);
    let download_url = rel
        .assets
        .iter()
        .find(|a| a.name == preferred)
        .or_else(|| rel.assets.iter().find(|a| a.name.ends_with(".exe")))
        .or_else(|| rel.assets.iter().find(|a| a.name.ends_with(".deb")))
        .map(|a| a.browser_download_url.clone());

    Ok(Some(UpdateInfo {
        current: CURRENT_VERSION.to_string(),
        latest,
        url: rel.html_url,
        download_url,
    }))
}

fn preferred_asset_name(latest_tag: &str) -> String {
    let ver = latest_tag.trim_start_matches('v');
    if cfg!(target_os = "windows") {
        format!("laptop-health-check-{}-windows-x64.exe", ver)
    } else if cfg!(target_os = "linux") {
        format!("laptop-health-check-{}-linux-x86_64.tar.gz", ver)
    } else {
        String::new()
    }
}

fn fetch_url(url: &str) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        // Use PowerShell to avoid depending on curl on Windows.
        let script = format!(
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; \
             $r=Invoke-WebRequest -UseBasicParsing -Uri '{}' -Headers @{{'User-Agent'='laptop-health-check-updater'}}; \
             $r.Content",
            url.replace('\'', "''")
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .map_err(|e| format!("Không chạy được PowerShell để kiểm tra update: {}", e))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        return Ok(String::from_utf8_lossy(&out.stdout).to_string());
    }
    #[cfg(not(target_os = "windows"))]
    {
        let out = std::process::Command::new("curl")
            .args([
                "-fsSL",
                "-H",
                "User-Agent: laptop-health-check-updater",
                url,
            ])
            .output()
            .map_err(|e| format!("Không chạy được curl để kiểm tra update: {}", e))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map_err(|e| format!("Không mở được link: {}", e))?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Không mở được link: {}", e))?;
        return Ok(());
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Không mở được link: {}", e))?;
        Ok(())
    }
}

pub fn download_file(url: &str, dest: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let script = format!(
            "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -UseBasicParsing -Uri '{}' -OutFile '{}' -Headers @{{'User-Agent'='laptop-health-check-updater'}}",
            url.replace('\'', "''"),
            dest.to_string_lossy().replace('\'', "''")
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .map_err(|e| format!("Không tải được bản cập nhật: {}", e))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let out = std::process::Command::new("curl")
            .args([
                "-fL",
                "-H",
                "User-Agent: laptop-health-check-updater",
                "-o",
                &dest.to_string_lossy(),
                url,
            ])
            .output()
            .map_err(|e| format!("Không tải được bản cập nhật: {}", e))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(())
    }
}

pub fn download_and_apply_update(info: &UpdateInfo) -> Result<(), String> {
    let url = info
        .download_url
        .clone()
        .ok_or_else(|| "Không tìm thấy file tải phù hợp cho hệ máy.".to_string())?;
    let name = url.rsplit('/').next().unwrap_or("update.bin");
    let dest = std::env::temp_dir().join(name);
    download_file(&url, &dest)?;

    // If it's a tar.gz (Linux release), extract binary
    let actual = if name.ends_with(".tar.gz") {
        let out_dir = std::env::temp_dir().join("lhc_update_extract");
        let _ = std::fs::remove_dir_all(&out_dir);
        std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
        let status = std::process::Command::new("tar")
            .args([
                "-xzf",
                &dest.to_string_lossy(),
                "-C",
                &out_dir.to_string_lossy(),
            ])
            .status()
            .map_err(|e| format!("Không giải nén bản cập nhật: {}", e))?;
        if !status.success() {
            return Err("Giải nén bản cập nhật thất bại.".to_string());
        }
        // find binary
        let mut found = None;
        let mut stack = vec![out_dir.clone()];
        while let Some(d) = stack.pop() {
            if let Ok(entries) = std::fs::read_dir(d) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                    } else if p.file_name().and_then(|s| s.to_str()) == Some("laptop-health-check")
                    {
                        found = Some(p);
                        break;
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        found.ok_or_else(|| "Không tìm thấy binary trong gói cập nhật.".to_string())?
    } else {
        dest
    };

    apply_update(&actual)
}

pub fn apply_update(downloaded: &std::path::Path) -> Result<(), String> {
    let current =
        std::env::current_exe().map_err(|e| format!("Không xác định được file hiện tại: {}", e))?;
    let pid = std::process::id();

    #[cfg(target_os = "windows")]
    {
        let script_path = std::env::temp_dir().join("lhc_update.cmd");
        let script = format!(
            "@echo off\r\n\
             :wait\r\n\
             tasklist /FI \"PID eq {pid}\" | find \"{pid}\" >nul\r\n\
             if not errorlevel 1 (timeout /t 1 /nobreak >nul & goto wait)\r\n\
             copy /Y \"{new}\" \"{cur}\" >nul\r\n\
             start \"\" \"{cur}\"\r\n\
             del \"%~f0\"\r\n",
            pid = pid,
            new = downloaded.display(),
            cur = current.display()
        );
        std::fs::write(&script_path, script).map_err(|e| e.to_string())?;
        std::process::Command::new("cmd")
            .args([
                "/C",
                "start",
                "",
                "/min",
                script_path.to_str().unwrap_or(""),
            ])
            .spawn()
            .map_err(|e| format!("Không chạy updater: {}", e))?;
        std::process::exit(0);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let script_path = std::env::temp_dir().join("lhc_update.sh");
        let script = format!(
            "#!/usr/bin/env bash\n\
             for i in $(seq 1 30); do kill -0 {pid} 2>/dev/null || break; sleep 1; done\n\
             cp '{new}' '{cur}' && chmod +x '{cur}'\n\
             nohup '{cur}' >/tmp/lhc-updated.log 2>&1 &\n\
             rm -f '{script}'\n",
            pid = pid,
            new = downloaded.display(),
            cur = current.display(),
            script = script_path.display()
        );
        std::fs::write(&script_path, script).map_err(|e| e.to_string())?;
        std::process::Command::new("bash")
            .arg(&script_path)
            .spawn()
            .map_err(|e| format!("Không chạy updater: {}", e))?;
        std::process::exit(0);
    }
}
