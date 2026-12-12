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

        let mut args: Vec<String> = vec!["env".to_string()];
        for var in [
            "DISPLAY",
            "XAUTHORITY",
            "WAYLAND_DISPLAY",
            "XDG_RUNTIME_DIR",
            "DBUS_SESSION_BUS_ADDRESS",
        ] {
            if let Ok(val) = std::env::var(var) {
                if !val.is_empty() {
                    args.push(format!("{}={}", var, val));
                }
            }
        }
        args.push(exe.to_string_lossy().to_string());

        let mut child = Command::new("pkexec")
            .args(&args)
            .spawn()
            .map_err(|e| format!("Không thể chạy pkexec (Polkit): {}", e))?;

        // Wait briefly to see if pkexec immediately fails (e.g. cancelled)
        std::thread::sleep(std::time::Duration::from_millis(300));
        match child.try_wait() {
            Ok(Some(status)) if !status.success() => {
                Err("Người dùng đã hủy hoặc xác thực Polkit (root) thất bại.".to_string())
            }
            Ok(Some(_)) => {
                std::process::exit(0);
            }
            Ok(None) => {
                // Elevated process is running; exit unprivileged instance
                std::process::exit(0);
            }
            Err(e) => Err(format!("Lỗi kiểm tra tiến trình pkexec: {}", e)),
        }
    }
}
