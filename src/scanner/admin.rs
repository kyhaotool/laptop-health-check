// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")]
use std::process::Command;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Checks if the current process has Administrator privileges.
pub fn is_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("net")
            .arg("session")
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        matches!(output, Ok(o) if o.status.success())
    }
    #[cfg(not(target_os = "windows"))]
    {
        // On Linux, check if effective UID is 0
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("Uid:"))
                    .and_then(|l| l.split_whitespace().nth(2))
                    .map(|euid| euid == "0")
            })
            .unwrap_or(false)
    }
}

/// Requests elevation once by relaunching the application with UAC on Windows.
/// Never bypasses UAC; relies on standard OS prompt after user explicitly clicks the button.
pub fn request_elevation_once() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Không tìm thấy đường dẫn ứng dụng: {}", e))?;
        let exe_str = exe.to_string_lossy().replace('\'', "''");
        let ps_cmd = format!("Start-Process -FilePath '{}' -Verb RunAs", exe_str);
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("Không thể mở hộp thoại UAC: {}", e))?;

        if status.success() {
            std::process::exit(0);
        } else {
            Err("Người dùng đã hủy hoặc không thể cấp quyền Administrator.".to_string())
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        use std::process::Command;
        let exe = std::env::current_exe()
            .map_err(|e| format!("Không tìm thấy đường dẫn ứng dụng: {}", e))?;
        let exe_str = exe.to_string_lossy().to_string();

        // Build a small wrapper script so pkexec runs a single executable path and
        // we can preserve display/session env vars (needed for GUI on Wayland/X11).
        let mut script = String::from("#!/usr/bin/env bash\nset -e\n");
        for var in [
            "DISPLAY",
            "XAUTHORITY",
            "WAYLAND_DISPLAY",
            "XDG_RUNTIME_DIR",
            "DBUS_SESSION_BUS_ADDRESS",
            "XDG_SESSION_TYPE",
        ] {
            if let Ok(val) = std::env::var(var) {
                if !val.is_empty() {
                    let escaped = val.replace('\'', "'\"'\"'");
                    script.push_str(&format!("export {}='{}'\n", var, escaped));
                }
            }
        }
        let escaped_exe = exe_str.replace('\'', "'\"'\"'");
        script.push_str(&format!("exec '{}' \"$@\"\n", escaped_exe));

        let script_path = std::env::temp_dir().join("laptop-health-check-elevate.sh");
        std::fs::write(&script_path, script)
            .map_err(|e| format!("Không thể tạo script nâng quyền: {}", e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o700));
        }

        let mut child = Command::new("pkexec")
            .arg("bash")
            .arg(&script_path)
            .spawn()
            .map_err(|e| format!("Không thể chạy pkexec (Polkit): {}", e))?;

        // Give pkexec a moment to fail fast (missing policy/cancelled immediately).
        std::thread::sleep(std::time::Duration::from_millis(700));
        match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                std::process::exit(0);
            }
            Ok(Some(status)) => Err(format!(
                "Không thể cấp quyền Admin (Polkit thoát: {}). Bạn có thể chạy thủ công: sudo -E '{}'",
                status,
                exe_str
            )),
            Ok(None) => Err(
                "Đã mở hộp thoại nhập mật khẩu Admin (Polkit). Hãy nhập mật khẩu; app admin sẽ mở sau khi xác thực.".to_string(),
            ),
            Err(e) => Err(format!("Lỗi kiểm tra tiến trình pkexec: {}", e)),
        }
    }
}
