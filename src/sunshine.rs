// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
//! Sunshine (https://github.com/SunshineStream/Sunshine) integration.
//!
//! Laptop Health Check does not embed Sunshine or Moonlight. It installs and
//! manages the official Sunshine host on this machine so a technician can
//! connect with a Moonlight client from another network.
//!
//! Everything here is explicit and opt-in:
//! - nothing is downloaded until the user presses "Cài Sunshine";
//! - Sunshine only runs after the user presses "Bật";
//! - the host is stopped when the app exits and can be stopped at any time.

use serde::Deserialize;
use std::fs;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::net::{IpAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

pub const APP_ID: &str = "dev.lizardbyte.app.Sunshine";
pub const MOONLIGHT_APP_ID: &str = "com.moonlight_stream.Moonlight";
pub const SUNSHINE_RELEASES_API: &str =
    "https://api.github.com/repos/SunshineStream/Sunshine/releases/latest";
pub const FALLBACK_APPIMAGE_URL: &str = "https://github.com/SunshineStream/Sunshine/releases/download/v2026.914.233613/Sunshine_2026.914.233613_x86_64.AppImage";
pub const MOONLIGHT_SITE: &str = "https://moonlight-stream.org/";
pub const TAILSCALE_SITE: &str = "https://tailscale.com/download";

pub const WEB_PORT: u16 = 47990;
pub const HTTPS_PORT: u16 = 47984;
pub const HTTP_PORT: u16 = 47989;
pub const RTSP_PORT: u16 = 48010;

/// Ports Sunshine needs for streaming. Kept in one place so the UI and the
/// port check always agree with each other.
pub const STREAM_PORTS: &[(u16, &str, &str)] = &[
    (HTTPS_PORT, "TCP", "HTTPS / control"),
    (HTTP_PORT, "TCP", "HTTP / control"),
    (RTSP_PORT, "TCP", "RTSP / video"),
    (47998, "UDP", "Video"),
    (47999, "UDP", "Control"),
    (48000, "UDP", "Audio"),
    (48002, "UDP", "Microphone"),
    (RTSP_PORT, "UDP", "RTSP"),
];

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpnpState {
    #[default]
    Unknown,
    Active(String),
    Failed(String),
}

#[derive(Clone, Debug, Default)]
pub struct SunshineStatus {
    pub installed: bool,
    pub running: bool,
    pub version: Option<String>,
    /// Path to the executable / AppRun, when we manage it directly.
    pub binary: Option<PathBuf>,
    /// Human readable installation source: AppImage, Hệ thống, Flatpak, Windows.
    pub source: String,
    /// True when the local HTTPS web manager answers.
    pub web_up: bool,
    pub config_path: Option<PathBuf>,
    pub log_path: Option<PathBuf>,
    pub upnp: UpnpState,
    pub log_tail: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct InstallResult {
    pub binary: PathBuf,
    pub version: String,
    pub source: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pairing {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub address: String,
}

#[derive(Clone, Debug, Default)]
pub struct MoonlightStatus {
    pub installed: bool,
    pub source: String,
    pub binary: Option<PathBuf>,
    pub flatpak: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TailscaleStatus {
    pub installed: bool,
    pub ip: Option<String>,
    pub message: String,
}

// ---------------------------------------------------------------------------
// Paths and detection
// ---------------------------------------------------------------------------

pub fn tools_dir() -> PathBuf {
    let dir = crate::storage::default_data_dir()
        .join("tools")
        .join("sunshine");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn appimage_path() -> PathBuf {
    tools_dir().join("Sunshine.AppImage")
}

fn extracted_apprun_path() -> PathBuf {
    tools_dir().join("squashfs-root").join("AppRun")
}

fn version_file() -> PathBuf {
    tools_dir().join("version.txt")
}

pub fn config_root() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        // Sunshine looks for its config next to sunshine.exe.
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            return PathBuf::from(program_files).join("Sunshine").join("config");
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("sunshine");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".config").join("sunshine");
        }
    }
    tools_dir()
}

fn flatpak_config_root() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(
        PathBuf::from(home)
            .join(".var/app")
            .join(APP_ID)
            .join("config/sunshine"),
    )
}

pub fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(target_os = "windows")]
        {
            let exe = dir.join(format!("{}.exe", name));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

fn flatpak_app_installed(app_id: &str) -> bool {
    Command::new("flatpak")
        .args(["info", app_id])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn command_ok(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Locate the best Sunshine installation available on this machine.
pub fn find_sunshine() -> Option<(PathBuf, String)> {
    // 1. App managed by Laptop Health Check (portable AppImage).
    // Prefer the extracted runtime when FUSE was unavailable, because the
    // AppImage file itself may not be executable in that case.
    let extracted = extracted_apprun_path();
    if extracted.is_file() {
        return Some((extracted, "AppImage".to_string()));
    }
    let appimage = appimage_path();
    if appimage.is_file() {
        return Some((appimage, "AppImage".to_string()));
    }

    // 2. A normal system installation (Arch/Debian/Fedora packages).
    if let Some(binary) = find_in_path("sunshine") {
        return Some((binary, "Hệ thống".to_string()));
    }

    #[cfg(target_os = "windows")]
    {
        let mut candidates = Vec::new();
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            candidates.push(
                PathBuf::from(program_files)
                    .join("Sunshine")
                    .join("sunshine.exe"),
            );
        }
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local_app)
                    .join("Programs")
                    .join("Sunshine")
                    .join("sunshine.exe"),
            );
        }
        for candidate in candidates {
            if candidate.is_file() {
                return Some((candidate, "Windows".to_string()));
            }
        }
    }

    // 3. Flatpak. `flatpak run` is not a real binary path, so we keep the
    //    marker and use run_sunshine() to add the flatpak wrapper later.
    if flatpak_app_installed(APP_ID) {
        return Some((PathBuf::from("flatpak"), "Flatpak".to_string()));
    }

    None
}

pub fn is_running() -> bool {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq sunshine.exe", "/FO", "CSV", "/NH"])
            .output();
        return output
            .map(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .to_lowercase()
                    .contains("sunshine.exe")
            })
            .unwrap_or(false);
    }
    #[cfg(not(target_os = "windows"))]
    {
        // The AppImage mounts itself and executes usr/bin/sunshine, so the
        // process name is "sunshine" even when started through the AppRun.
        command_ok("pgrep", &["-x", "sunshine"])
    }
}

fn read_version_file() -> Option<String> {
    fs::read_to_string(version_file())
        .ok()
        .map(|s| s.trim().trim_start_matches('v').to_string())
        .filter(|s| !s.is_empty())
}

fn query_version(binary: &Path, source: &str) -> Option<String> {
    let mut command = if source == "Flatpak" {
        let mut c = Command::new("flatpak");
        c.args(["run", "--command=sunshine", APP_ID]);
        c
    } else {
        Command::new(binary)
    };
    let output = command.arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).to_string()
        + &String::from_utf8_lossy(&output.stderr);
    for line in text.lines() {
        if let Some(rest) = line.split("Sunshine version:").nth(1) {
            return Some(rest.trim().split(' ').next().unwrap_or("").to_string());
        }
    }
    None
}

pub fn detect(full: bool) -> SunshineStatus {
    let mut status = SunshineStatus::default();
    if let Some((binary, source)) = find_sunshine() {
        status.installed = true;
        status.binary = Some(binary.clone());
        status.source = source.clone();
        status.config_path = Some(if source == "Flatpak" {
            flatpak_config_root()
                .unwrap_or_else(config_root)
                .join("sunshine.conf")
        } else if source == "Windows" {
            binary
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join("config")
                .join("sunshine.conf")
        } else {
            config_root().join("sunshine.conf")
        });
        status.version = if source == "AppImage" {
            read_version_file()
        } else {
            None
        };
        if full {
            if let Some(version) = query_version(&binary, &source) {
                status.version = Some(version);
            }
        }
    }
    status.running = is_running();
    status.web_up = port_open("127.0.0.1", WEB_PORT);
    status.log_path = Some(log_path());
    status.log_tail = tail_log(40);
    status.upnp = parse_upnp(&status.log_tail);
    status
}

pub fn port_open(host: &str, port: u16) -> bool {
    let addr = format!("{}:{}", host, port);
    if let Ok(mut addrs) = std::net::ToSocketAddrs::to_socket_addrs(&addr) {
        if let Some(socket) = addrs.next() {
            return TcpStream::connect_timeout(&socket, Duration::from_millis(250)).is_ok();
        }
    }
    false
}

pub fn log_path() -> PathBuf {
    crate::storage::default_data_dir().join("sunshine.log")
}

pub fn tail_log(lines: usize) -> Vec<String> {
    let path = log_path();
    let Ok(mut file) = fs::File::open(&path) else {
        return Vec::new();
    };
    let Ok(meta) = file.metadata() else {
        return Vec::new();
    };
    // Only read the last ~64 KiB so a large log never slows the UI down.
    let start = meta.len().saturating_sub(64 * 1024);
    let _ = file.seek(SeekFrom::Start(start));
    let reader = BufReader::new(file);
    let mut all: Vec<String> = reader
        .lines()
        .map_while(Result::ok)
        .filter(|line| !line.trim().is_empty())
        .collect();
    if all.len() > lines {
        all.drain(0..all.len() - lines);
    }
    all
}

fn parse_upnp(lines: &[String]) -> UpnpState {
    for line in lines.iter().rev() {
        let lower = line.to_lowercase();
        if lower.contains("completed upnp port mappings") {
            return UpnpState::Active(line.clone());
        }
        if lower.contains("couldn't discover any ipv4 upnp devices")
            || lower.contains("no valid igd")
            || lower.contains("failed to map")
            || lower.contains("upnp conflict")
        {
            return UpnpState::Failed(line.clone());
        }
        if lower.contains("unmapping upnp ports") {
            return UpnpState::Unknown;
        }
    }
    UpnpState::Unknown
}

// ---------------------------------------------------------------------------
// Config + credentials
// ---------------------------------------------------------------------------

/// Write the keys we need without destroying the rest of the user's config.
/// Existing unknown keys/comments are preserved.
pub fn ensure_config(config_path: &Path, upnp: bool) -> Result<(), String> {
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Không tạo được thư mục Sunshine: {}", e))?;
    }
    let mut lines: Vec<String> = if config_path.exists() {
        // One-time backup before the first time we touch an existing config.
        let backup = config_path.with_extension("conf.lhc-backup");
        if !backup.exists() {
            let _ = fs::copy(config_path, &backup);
        }
        fs::read_to_string(config_path)
            .map_err(|e| format!("Không đọc được sunshine.conf: {}", e))?
            .lines()
            .map(|line| line.to_string())
            .collect()
    } else {
        vec![
            "# Cấu hình Sunshine do Laptop Health Check quản lý.".to_string(),
            "# Mọi thay đổi trực tiếp trong tệp này vẫn được giữ nguyên.".to_string(),
        ]
    };

    set_key(
        &mut lines,
        "upnp",
        if upnp { "enabled" } else { "disabled" },
    );
    ensure_key(&mut lines, "address_family", "both");
    // Reasonable internet defaults. Only added when the user has no value.
    ensure_key(&mut lines, "fec_percentage", "20");

    let mut text = lines.join("\n");
    text.push('\n');
    fs::write(config_path, text).map_err(|e| format!("Không ghi được sunshine.conf: {}", e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(config_path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn key_of(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') || trimmed.starts_with(';') {
        return None;
    }
    let (key, _) = trimmed.split_once('=')?;
    Some(key.trim())
}

fn set_key(lines: &mut Vec<String>, key: &str, value: &str) {
    let mut replaced = false;
    for line in lines.iter_mut() {
        if key_of(line)
            .map(|k| k.eq_ignore_ascii_case(key))
            .unwrap_or(false)
        {
            *line = format!("{} = {}", key, value);
            replaced = true;
        }
    }
    if !replaced {
        lines.push(format!("{} = {}", key, value));
    }
}

fn ensure_key(lines: &mut Vec<String>, key: &str, value: &str) {
    if !lines.iter().any(|line| {
        key_of(line)
            .map(|k| k.eq_ignore_ascii_case(key))
            .unwrap_or(false)
    }) {
        lines.push(format!("{} = {}", key, value));
    }
}

pub fn has_user_credentials(status: &SunshineStatus) -> bool {
    let Some(dir) = status.config_path.as_ref().and_then(|path| path.parent()) else {
        return false;
    };
    let Ok(text) = fs::read_to_string(dir.join("sunshine_state.json")) else {
        return false;
    };
    state_has_username(&text)
}

/// Sunshine writes a state file on first start even without a web account,
/// so only treat it as credentials when a username is actually present.
fn state_has_username(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|value| {
            value
                .get("username")
                .and_then(|name| name.as_str())
                .map(|name| !name.trim().is_empty())
        })
        .unwrap_or(false)
}

pub fn make_password(len: usize) -> String {
    use rand::Rng;
    const CHARS: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..len)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

/// `sunshine --creds user pass` stores web manager credentials and exits.
pub fn set_credentials(status: &SunshineStatus, user: &str, password: &str) -> Result<(), String> {
    let binary = status
        .binary
        .as_ref()
        .ok_or_else(|| "Chưa cài Sunshine.".to_string())?;
    let output = if status.source == "Flatpak" {
        Command::new("flatpak")
            .args([
                "run",
                "--command=sunshine",
                APP_ID,
                "--creds",
                user,
                password,
            ])
            .output()
    } else {
        Command::new(binary)
            .args(["--creds", user, password])
            .output()
    }
    .map_err(|e| format!("Không chạy được Sunshine: {}", e))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Không đặt được tài khoản Sunshine: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

// ---------------------------------------------------------------------------
// Start / stop
// ---------------------------------------------------------------------------

fn sunshine_command(status: &SunshineStatus) -> Command {
    if status.source == "Flatpak" {
        let mut command = Command::new("flatpak");
        command.args(["run", APP_ID]);
        command
    } else {
        let binary = status
            .binary
            .clone()
            .unwrap_or_else(|| PathBuf::from("sunshine"));
        Command::new(binary)
    }
}

pub fn start(status: &SunshineStatus, upnp: bool) -> Result<Child, String> {
    if !status.installed {
        return Err("Sunshine chưa được cài trên máy này.".to_string());
    }
    if status.config_path.is_none() {
        return Err("Không xác định được thư mục cấu hình Sunshine.".to_string());
    }
    ensure_config(status.config_path.as_ref().unwrap(), upnp)?;

    let log =
        fs::File::create(log_path()).map_err(|e| format!("Không tạo được log Sunshine: {}", e))?;
    let log_err = log
        .try_clone()
        .map_err(|e| format!("Không tạo được log Sunshine: {}", e))?;

    let mut command = sunshine_command(status);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Own process group: killing the group also stops the inner binary
        // started by the AppImage runtime.
        command.process_group(0);
    }
    command
        .spawn()
        .map_err(|e| format!("Không bật được Sunshine: {}", e))
}

pub fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
    // The AppImage wrapper can leave the real sunshine child behind.
    stop_background();
}

/// Stop a Sunshine process that this app did not start (e.g. one left over
/// from a previous app run). Called only from an explicit "Tắt" action.
pub fn stop_background() {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("taskkill")
            .args(["/IM", "sunshine.exe", "/F"])
            .status();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("pkill").args(["-x", "sunshine"]).status();
        let _ = Command::new("flatpak")
            .args(["kill", APP_ID])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

pub fn open_web_ui() {
    open_url(&format!("https://localhost:{}", WEB_PORT));
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

// ---------------------------------------------------------------------------
// Install / update
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

fn curl(args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("curl")
        .args(args)
        .output()
        .map_err(|e| format!("Không chạy được curl: {}", e))?;
    if !output.status.success() {
        return Err(format!(
            "curl lỗi: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

fn download(url: &str, destination: &Path) -> Result<(), String> {
    let tmp = destination.with_extension("part");
    let _ = fs::remove_file(&tmp);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let url_string = url.to_string();
    let tmp_string = tmp.to_string_lossy().to_string();
    curl(&[
        "-fL",
        "--retry",
        "3",
        "--connect-timeout",
        "20",
        "--max-time",
        "1200",
        "-o",
        &tmp_string,
        &url_string,
    ])?;
    if !tmp.is_file() {
        return Err("Tải xong nhưng không thấy tệp.".to_string());
    }
    fs::rename(&tmp, destination).map_err(|e| format!("Không lưu được tệp: {}", e))?;
    Ok(())
}

fn latest_appimage_url() -> (String, String) {
    let response = curl(&[
        "-fsSL",
        "--connect-timeout",
        "15",
        "--max-time",
        "30",
        SUNSHINE_RELEASES_API,
    ])
    .ok()
    .and_then(|body| serde_json::from_slice::<GithubRelease>(&body).ok());
    if let Some(release) = response {
        if let Some(asset) = release
            .assets
            .iter()
            .find(|asset| asset.name.ends_with("_x86_64.AppImage") && asset.size > 1_000_000)
        {
            return (
                asset.browser_download_url.clone(),
                release.tag_name.trim_start_matches('v').to_string(),
            );
        }
    }
    (
        FALLBACK_APPIMAGE_URL.to_string(),
        "2026.914.233613".to_string(),
    )
}

pub fn install_blocking() -> Result<InstallResult, String> {
    #[cfg(target_os = "windows")]
    {
        install_windows_blocking()
    }
    #[cfg(not(target_os = "windows"))]
    {
        install_appimage_blocking()
    }
}

#[cfg(not(target_os = "windows"))]
fn install_appimage_blocking() -> Result<InstallResult, String> {
    let (url, version) = latest_appimage_url();
    let destination = appimage_path();
    // Drop a previously extracted runtime so an update can never fall back to
    // the old version.
    let _ = fs::remove_dir_all(tools_dir().join("squashfs-root"));
    download(&url, &destination)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("Không đặt quyền chạy cho Sunshine: {}", e))?;
    }

    // Validate the AppImage. If FUSE is unavailable, extract it and use the
    // bundled AppRun instead of failing with a cryptic runtime error.
    let check = Command::new(&destination).arg("--version").output();
    let usable = check
        .as_ref()
        .map(|out| out.status.success())
        .unwrap_or(false);
    let mut binary = destination.clone();
    if !usable {
        let _ = Command::new(&destination)
            .arg("--appimage-extract")
            .current_dir(tools_dir())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if extracted_apprun_path().is_file() {
            binary = extracted_apprun_path();
        } else {
            return Err(
                "Không chạy được AppImage của Sunshine (thiếu FUSE và không giải nén được)."
                    .to_string(),
            );
        }
    }

    fs::write(version_file(), &version).map_err(|e| e.to_string())?;
    Ok(InstallResult {
        binary,
        version,
        source: "AppImage".to_string(),
    })
}

#[cfg(target_os = "windows")]
fn install_windows_blocking() -> Result<InstallResult, String> {
    let release = curl(&[
        "-fsSL",
        "--connect-timeout",
        "15",
        "--max-time",
        "30",
        SUNSHINE_RELEASES_API,
    ])
    .ok()
    .and_then(|body| serde_json::from_slice::<GithubRelease>(&body).ok())
    .ok_or_else(|| "Không đọc được thông tin bản phát hành Sunshine.".to_string())?;
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name.ends_with("Windows-AMD64-installer.msi"))
        .ok_or_else(|| "Không tìm thấy bộ cài Sunshine cho Windows.".to_string())?;
    let destination = std::env::temp_dir().join(&asset.name);
    download(&asset.browser_download_url, &destination)?;
    let status = Command::new("msiexec")
        .arg("/i")
        .arg(&destination)
        .status()
        .map_err(|e| format!("Không mở được bộ cài Sunshine: {}", e))?;
    if !status.success() {
        return Err("Bộ cài Sunshine đã đóng hoặc cài đặt thất bại.".to_string());
    }
    let (binary, source) =
        find_sunshine().ok_or_else(|| "Cài xong nhưng không tìm thấy sunshine.exe.".to_string())?;
    Ok(InstallResult {
        binary,
        version: release.tag_name.trim_start_matches('v').to_string(),
        source,
    })
}

// ---------------------------------------------------------------------------
// Pairing (via Sunshine's local REST API)
// ---------------------------------------------------------------------------

fn api_url(path: &str) -> String {
    format!("https://127.0.0.1:{}{}", WEB_PORT, path)
}

fn api_get(path: &str, user: &str, password: &str) -> Result<String, String> {
    let url = api_url(path);
    let auth = format!("{}:{}", user, password);
    let body = curl(&[
        "-sk",
        "--connect-timeout",
        "2",
        "--max-time",
        "6",
        "-u",
        &auth,
        &url,
    ])?;
    Ok(String::from_utf8_lossy(&body).to_string())
}

fn api_post_json(path: &str, user: &str, password: &str, json: &str) -> Result<String, String> {
    let url = api_url(path);
    let auth = format!("{}:{}", user, password);
    let body = curl(&[
        "-sk",
        "--connect-timeout",
        "2",
        "--max-time",
        "20",
        "-u",
        &auth,
        "-H",
        "Content-Type: application/json",
        "-X",
        "POST",
        "-d",
        json,
        &url,
    ])?;
    Ok(String::from_utf8_lossy(&body).to_string())
}

#[derive(Deserialize)]
struct PinList {
    #[serde(default)]
    pairings: Vec<Pairing>,
}

pub fn fetch_pairings(user: &str, password: &str) -> Result<Vec<Pairing>, String> {
    let body = api_get("/api/pin", user, password)?;
    let list: PinList = serde_json::from_str(&body).map_err(|_| {
        "Sunshine trả về dữ liệu không hợp lệ (kiểm tra tài khoản web).".to_string()
    })?;
    Ok(list.pairings)
}

pub fn submit_pin(
    user: &str,
    password: &str,
    pairing_id: Option<&str>,
    pin: &str,
) -> Result<bool, String> {
    let pin = pin.trim();
    if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err("PIN phải gồm đúng 4 chữ số (Moonlight hiển thị PIN).".to_string());
    }
    let pairings = fetch_pairings(user, password)?;
    if pairings.is_empty() {
        return Err(
            "Chưa thấy yêu cầu ghép nối. Trên Moonlight hãy nhập địa chỉ máy này rồi bấm Connect để lấy PIN."
                .to_string(),
        );
    }
    let pairing = pairing_id
        .and_then(|id| pairings.iter().find(|p| p.id == id))
        .or_else(|| pairings.first())
        .unwrap();
    let json = serde_json::json!({
        "pairing_id": pairing.id,
        "pin": pin,
        "name": "Laptop Health Check",
    })
    .to_string();
    let body = api_post_json("/api/pin", user, password, &json)?;
    let value: serde_json::Value = serde_json::from_str(&body)
        .map_err(|_| "Sunshine không trả về kết quả ghép nối.".to_string())?;
    Ok(value
        .get("status")
        .and_then(|s| s.as_bool())
        .unwrap_or(false))
}

// ---------------------------------------------------------------------------
// Moonlight client (the technician side)
// ---------------------------------------------------------------------------

pub fn detect_moonlight() -> MoonlightStatus {
    let mut status = MoonlightStatus::default();
    if let Some(binary) = find_in_path("moonlight") {
        status.installed = true;
        status.source = "Hệ thống".to_string();
        status.binary = Some(binary);
        return status;
    }

    #[cfg(target_os = "windows")]
    {
        let mut candidates = Vec::new();
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            candidates.push(
                PathBuf::from(program_files)
                    .join("Moonlight")
                    .join("Moonlight.exe"),
            );
        }
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local_app)
                    .join("Moonlight")
                    .join("Moonlight.exe"),
            );
        }
        for candidate in candidates {
            if candidate.is_file() {
                status.installed = true;
                status.source = "Windows".to_string();
                status.binary = Some(candidate);
                return status;
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let candidate = PathBuf::from("/Applications/Moonlight.app");
        if candidate.is_dir() {
            status.installed = true;
            status.source = "macOS".to_string();
            status.binary = Some(candidate);
            return status;
        }
    }

    if flatpak_app_installed(MOONLIGHT_APP_ID) {
        status.installed = true;
        status.flatpak = true;
        status.source = "Flatpak".to_string();
    }
    status
}

pub fn install_moonlight_blocking() -> Result<(), String> {
    #[cfg(not(target_os = "windows"))]
    {
        if find_in_path("flatpak").is_some() {
            // A fresh user installation often has no Flathub remote even when
            // the system one exists; the app installs into the user account so
            // it never needs root.
            let _ = Command::new("flatpak")
                .args([
                    "remote-add",
                    "--user",
                    "--if-not-exists",
                    "flathub",
                    "https://flathub.org/repo/flathub.flatpakrepo",
                ])
                .status();
            let status = Command::new("flatpak")
                .args([
                    "install",
                    "--user",
                    "-y",
                    "--noninteractive",
                    "flathub",
                    MOONLIGHT_APP_ID,
                ])
                .status()
                .map_err(|e| format!("Không chạy được flatpak: {}", e))?;
            if status.success() {
                return Ok(());
            }
            return Err(
                "Flatpak không cài được Moonlight. Mở trang tải để cài thủ công.".to_string(),
            );
        }
        open_url(MOONLIGHT_SITE);
        Err("Đã mở trang tải Moonlight. Hãy cài rồi quay lại đây.".to_string())
    }
    #[cfg(target_os = "windows")]
    {
        open_url(MOONLIGHT_SITE);
        Err("Đã mở trang tải Moonlight. Hãy cài rồi quay lại đây.".to_string())
    }
}

pub fn open_moonlight(status: &MoonlightStatus) {
    if status.flatpak {
        let _ = Command::new("flatpak")
            .args(["run", MOONLIGHT_APP_ID])
            .spawn();
        return;
    }
    if let Some(binary) = &status.binary {
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("open").arg(binary).spawn();
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = Command::new(binary).spawn();
        }
        return;
    }
    open_url(MOONLIGHT_SITE);
}

// ---------------------------------------------------------------------------
// Internet helpers
// ---------------------------------------------------------------------------

pub fn fetch_public_ip() -> Result<String, String> {
    let body = curl(&[
        "-4fsS",
        "--connect-timeout",
        "6",
        "--max-time",
        "10",
        "https://api.ipify.org",
    ])?;
    let ip = String::from_utf8_lossy(&body).trim().to_string();
    if ip.parse::<IpAddr>().is_ok() {
        Ok(ip)
    } else {
        Err("Không đọc được IP công cộng.".to_string())
    }
}

/// Install Tailscale through the desktop's Polkit prompt (Arch Linux).
/// We never run sudo silently: the user sees the normal system password
/// dialog and can cancel it.
pub fn install_tailscale_blocking() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if find_in_path("pacman").is_some() {
            let status = Command::new("pkexec")
                .args(["pacman", "-S", "--noconfirm", "tailscale"])
                .status()
                .map_err(|e| format!("Không mở được hộp thoại quyền: {}", e))?;
            if !status.success() {
                return Err("Chưa cài Tailscale (bạn có thể đã huỷ hộp thoại quyền).".to_string());
            }
            let _ = Command::new("pkexec")
                .args(["systemctl", "enable", "--now", "tailscaled"])
                .status();
            Ok(())
        } else {
            open_url(TAILSCALE_SITE);
            Err("Đã mở trang tải Tailscale. Hãy cài theo hướng dẫn của hệ điều hành.".to_string())
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        open_url(TAILSCALE_SITE);
        Err("Đã mở trang tải Tailscale. Hãy cài và đăng nhập trên máy này.".to_string())
    }
}

/// Open a terminal for `tailscale up`, because the login URL and the
/// browser confirmation must stay visible to the user.
pub fn open_tailscale_login() {
    #[cfg(target_os = "linux")]
    {
        let script = "pkexec tailscale up; echo; echo 'Đăng nhập Tailscale trên trình duyệt, rồi quay lại đây.'; read -r -p 'Nhấn Enter để đóng...' _";
        if find_in_path("kgx").is_some() {
            let _ = Command::new("kgx")
                .args(["--", "bash", "-lc", script])
                .spawn();
        } else if find_in_path("gnome-terminal").is_some() {
            let _ = Command::new("gnome-terminal")
                .args(["--", "bash", "-lc", script])
                .spawn();
        } else if find_in_path("konsole").is_some() {
            let _ = Command::new("konsole")
                .args(["-e", "bash", "-lc", script])
                .spawn();
        } else if find_in_path("xterm").is_some() {
            let _ = Command::new("xterm")
                .args(["-e", "bash", "-lc", script])
                .spawn();
        } else {
            open_url(TAILSCALE_SITE);
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        open_url(TAILSCALE_SITE);
    }
}

/// Read the Tailscale IPv4 address directly from its network interface.
///
/// `tailscale ip` talks to a root-owned daemon socket, so it can fail for a
/// normal user even when Tailscale is logged in. The interface address is
/// readable by everyone and is enough to show the connect address.
fn tailscale_interface_ip() -> Option<String> {
    let output = Command::new("ip")
        .args(["-4", "-o", "addr", "show", "dev", "tailscale0"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_ip_addr_output(&String::from_utf8_lossy(&output.stdout))
}

fn parse_ip_addr_output(text: &str) -> Option<String> {
    text.split_whitespace()
        .skip_while(|token| *token != "inet")
        .nth(1)
        .and_then(|cidr| cidr.split('/').next())
        .filter(|ip| !ip.is_empty() && ip.parse::<IpAddr>().is_ok())
        .map(str::to_string)
}

pub fn detect_tailscale() -> TailscaleStatus {
    let mut status = TailscaleStatus::default();
    let binary = match find_in_path("tailscale") {
        Some(binary) => binary,
        None => {
            status.message = "Chưa cài Tailscale.".to_string();
            return status;
        }
    };
    status.installed = true;

    let cli_ip = Command::new(&binary)
        .args(["ip", "-4"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            let text = String::from_utf8_lossy(&output.stdout);
            let ip = text.lines().next().unwrap_or("").trim();
            ip.parse::<IpAddr>().ok().map(|_| ip.to_string())
        });

    match cli_ip.or_else(tailscale_interface_ip) {
        Some(ip) => {
            status.ip = Some(ip);
            status.message = "Đã đăng nhập Tailscale.".to_string();
        }
        None => {
            status.message =
                "Tailscale đã cài nhưng chưa đăng nhập (chạy: sudo tailscale up).".to_string();
        }
    }
    status
}

pub fn detect_local_ip() -> String {
    if let Ok(socket) = std::net::UdpSocket::bind("0.0.0.0:0") {
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                if !addr.ip().is_loopback() {
                    return addr.ip().to_string();
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

pub fn is_private_ip(raw: &str) -> bool {
    match raw.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => {
            let octets = ip.octets();
            let cgnat = octets[0] == 100 && (64..=127).contains(&octets[1]);
            ip.is_private() || ip.is_loopback() || ip.is_link_local() || cgnat
        }
        Ok(IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unique_local(),
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_keys_are_upserted() {
        let mut lines = vec!["# hello".to_string(), "upnp = disabled".to_string()];
        set_key(&mut lines, "upnp", "enabled");
        ensure_key(&mut lines, "address_family", "both");
        ensure_key(&mut lines, "address_family", "ipv4");
        assert!(lines.iter().any(|line| line == "upnp = enabled"));
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.starts_with("address_family"))
                .count(),
            1
        );
    }

    #[test]
    fn private_ip_detection() {
        assert!(is_private_ip("10.30.0.2"));
        assert!(is_private_ip("192.168.1.20"));
        assert!(is_private_ip("100.64.1.2"));
        assert!(!is_private_ip("118.70.188.250"));
    }

    #[test]
    fn tailscale_interface_address_is_parsed() {
        let sample = "7: tailscale0    inet 100.101.102.103/32 scope global tailscale0\\       valid_lft forever preferred_lft forever\n";
        assert_eq!(
            parse_ip_addr_output(sample).as_deref(),
            Some("100.101.102.103")
        );
        assert_eq!(parse_ip_addr_output(""), None);
        assert_eq!(
            parse_ip_addr_output("7: tailscale0    inet not-an-ip/32"),
            None
        );
    }

    #[test]
    fn state_file_needs_a_username() {
        assert!(!state_has_username(r#"{"uniqueid":"abc"}"#));
        assert!(!state_has_username(r#"{"username":""}"#));
        assert!(state_has_username(
            r#"{"username":"laptop-health-check","salt":"x","password":"y"}"#
        ));
    }
}
