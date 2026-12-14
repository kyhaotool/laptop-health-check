// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::models::{format_bytes, format_duration, HealthLevel, ScanReport};
use std::path::Path;

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn level_badge(level: HealthLevel) -> &'static str {
    match level {
        HealthLevel::Good => "<span class='badge good'>Tốt</span>",
        HealthLevel::Warning => "<span class='badge warn'>Cảnh báo</span>",
        HealthLevel::Critical => "<span class='badge crit'>Nguy hiểm</span>",
        HealthLevel::Unknown => "<span class='badge unk'>Chưa rõ</span>",
    }
}

pub fn export_html(report: &ScanReport, path: &Path) -> Result<(), String> {
    let hw = &report.hardware;
    let total_ram = format_bytes(hw.total_ram_bytes);
    let free_ram = format_bytes(hw.available_ram_bytes);

    let mut smart_rows = String::new();
    for d in &hw.smart_disks {
        smart_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            html_escape(&d.friendly_name),
            html_escape(&d.media_type),
            html_escape(&d.health_status),
            level_badge(d.level)
        ));
    }

    let mut sys_section = String::new();
    if let Some(sys) = &report.system {
        sys_section.push_str(&format!(
            "<h2>2. Sức khỏe hệ thống</h2>
            <ul>
              <li><b>chkdsk /scan:</b> {} {}</li>
              <li><b>SFC (/scannow):</b> {} {}</li>
              <li><b>DISM:</b> {} {}</li>
            </ul>
            <h3>Sự kiện lỗi gần đây ({} mục)</h3>
            <table><tr><th>Thời gian</th><th>Nguồn</th><th>Mức độ</th><th>Nội dung & Gợi ý</th></tr>",
            html_escape(&sys.chkdsk_summary), level_badge(sys.chkdsk_level),
            html_escape(&sys.sfc_summary), level_badge(sys.sfc_level),
            html_escape(&sys.dism_summary), level_badge(sys.dism_level),
            sys.events.len()
        ));
        for ev in sys.events.iter().take(40) {
            sys_section.push_str(&format!(
                "<tr><td>{}</td><td>{} ({})</td><td>{}</td><td><b>{}</b><br><small>Gợi ý: {}</small></td></tr>",
                html_escape(&ev.time_created),
                html_escape(&ev.provider),
                html_escape(&ev.log_name),
                level_badge(ev.severity),
                html_escape(&ev.message),
                html_escape(&ev.hint)
            ));
        }
        sys_section.push_str("</table>");
    }

    let mut file_section = String::new();
    if let Some(files) = &report.files {
        file_section.push_str(&format!(
            "<h2>3. Quét ổ cứng & Tệp tin</h2>
            <p>Thư mục: <code>{}</code> | Ngưỡng dung lượng: <b>{}</b> | Tổng số file đã duyệt: <b>{}</b> | Đạt ngưỡng: <b>{}</b> ({} file lâu không dùng)</p>
            <table><tr><th>Tên tệp</th><th>Dung lượng</th><th>Truy cập gần nhất</th><th>Đường dẫn</th></tr>",
            html_escape(&files.root_path),
            format_bytes(files.min_size_bytes),
            files.total_files_scanned,
            files.matching_files.len(),
            files.old_files_count
        ));
        for f in files.matching_files.iter().take(200) {
            file_section.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{} ({} ngày)</td><td><code>{}</code></td></tr>",
                html_escape(&f.name),
                format_bytes(f.size_bytes),
                html_escape(&f.last_accessed),
                f.days_since_access,
                html_escape(&f.path)
            ));
        }
        file_section.push_str("</table>");
    }

    let html = format!(
        "<!DOCTYPE html>
<html lang='vi'>
<head>
<meta charset='utf-8'>
<title>Báo cáo Laptop Health Check - {}</title>
<style>
  body {{ font-family: 'Segoe UI', Arial, sans-serif; margin: 32px; color: #1f2937; line-height: 1.5; }}
  h1 {{ color: #0f172a; border-bottom: 2px solid #e2e8f0; padding-bottom: 8px; }}
  h2 {{ color: #1e293b; margin-top: 28px; }}
  table {{ width: 100%; border-collapse: collapse; margin-top: 10px; font-size: 13px; }}
  th, td {{ border: 1px solid #cbd5e1; padding: 8px; text-align: left; vertical-align: top; }}
  th {{ background: #f1f5f9; }}
  .badge {{ padding: 2px 8px; border-radius: 999px; font-size: 12px; font-weight: 600; }}
  .good {{ background: #dcfce7; color: #166534; }}
  .warn {{ background: #fef9c3; color: #854d0e; }}
  .crit {{ background: #fee2e2; color: #991b1b; }}
  .unk {{ background: #e2e8f0; color: #475569; }}
  @media print {{ body {{ margin: 12px; }} }}
</style>
</head>
<body>
  <h1>Báo cáo Sức khỏe Laptop</h1>
  <p><b>Thời gian:</b> {} | <b>Máy:</b> {} | <b>Hệ điều hành:</b> {} ({}) | <b>Uptime:</b> {} | <b>Quyền Admin:</b> {}</p>
  <p><i>Lưu ý: Báo cáo được tạo cục bộ bởi Laptop Health Check Tool. Bạn có thể bấm Ctrl+P và chọn 'Save as PDF' để lưu PDF.</i></p>

  <h2>1. Phần cứng & Ổ đĩa</h2>
  <ul>
    <li><b>CPU:</b> {} ({} nhân / {} luồng) — Tải lúc quét: {:.1}%</li>
    <li><b>RAM:</b> Tổng {} | Còn trống {}</li>
  </ul>
  <table>
    <tr><th>Ổ đĩa</th><th>Loại</th><th>Trạng thái</th><th>Đánh giá</th></tr>
    {}
  </table>
  {}
  {}
</body>
</html>",
        report.timestamp.format("%Y-%m-%d %H:%M"),
        report.timestamp.format("%Y-%m-%d %H:%M:%S"),
        html_escape(&hw.hostname),
        html_escape(&hw.os_name),
        html_escape(&hw.os_version),
        format_duration(hw.uptime_seconds),
        if report.is_admin { "Có" } else { "Không" },
        html_escape(&hw.cpu_brand),
        hw.physical_cores,
        hw.logical_cores,
        hw.cpu_usage_percent,
        total_ram,
        free_ram,
        smart_rows,
        sys_section,
        file_section
    );

    std::fs::write(path, html).map_err(|e| format!("Lỗi ghi file HTML: {}", e))
}

pub fn export_files_csv(report: &ScanReport, path: &Path) -> Result<(), String> {
    let Some(files) = &report.files else {
        return Err("Chưa có dữ liệu quét file để xuất CSV.".to_string());
    };
    let mut out = String::from(
        "\u{FEFF}Name,SizeBytes,SizeHuman,LastAccessed,DaysSinceAccess,IsOld,FullPath\n",
    );
    for f in &files.matching_files {
        let escaped_name = f.name.replace('"', "\"\"");
        let escaped_path = f.path.replace('"', "\"\"");
        out.push_str(&format!(
            "\"{}\",{},\"{}\",\"{}\",{},{},\"{}\"\n",
            escaped_name,
            f.size_bytes,
            format_bytes(f.size_bytes),
            f.last_accessed,
            f.days_since_access,
            f.is_old,
            escaped_path
        ));
    }
    std::fs::write(path, out).map_err(|e| format!("Lỗi ghi file CSV: {}", e))
}

pub fn export_json(report: &ScanReport, path: &Path) -> Result<(), String> {
    let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("Lỗi ghi file JSON: {}", e))
}
