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
    let rel: GithubRelease = serde_json::from_str(&body).map_err(|e| format!("Lỗi đọc phản hồi update: {}", e))?;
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
            .args(["-fsSL", "-H", "User-Agent: laptop-health-check-updater", url])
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
