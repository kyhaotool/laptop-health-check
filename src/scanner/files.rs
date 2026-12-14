// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
use crate::models::{
    FileScanResult, ScannedFile, MAX_FILE_THRESHOLD_BYTES, MIN_FILE_THRESHOLD_BYTES,
};
use chrono::{DateTime, Local};
use std::path::Path;
use std::time::SystemTime;
use walkdir::WalkDir;

pub fn default_scan_root() -> String {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").unwrap_or_else(|_| "/".to_string())
    }
}

pub fn scan_files(
    root_path: &str,
    min_size_bytes: u64,
    old_days_threshold: i64,
    log: &mut dyn FnMut(&str),
    progress: &mut dyn FnMut(usize),
) -> FileScanResult {
    let clamped_min = min_size_bytes.clamp(MIN_FILE_THRESHOLD_BYTES, MAX_FILE_THRESHOLD_BYTES);
    log(&format!(
        "[Files] Đang quét thư mục '{}' (ngưỡng >= {} bytes, file cũ >= {} ngày)...",
        root_path, clamped_min, old_days_threshold
    ));

    let now = Local::now();
    let mut total_files_scanned: usize = 0;
    let mut matching_files: Vec<ScannedFile> = Vec::new();
    let mut old_files_count: usize = 0;
    let mut total_matching_bytes: u64 = 0;

    for entry in WalkDir::new(root_path).follow_links(false).into_iter() {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue, // Skip permission-denied or unreadable paths gracefully
        };
        if !entry.file_type().is_file() {
            continue;
        }

        total_files_scanned += 1;
        if total_files_scanned.is_multiple_of(2500) {
            progress(total_files_scanned);
        }

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        let size_bytes = meta.len();
        if size_bytes < clamped_min {
            continue;
        }

        let access_sys = meta
            .accessed()
            .or_else(|_| meta.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let access_dt: DateTime<Local> = access_sys.into();
        let days_since_access = (now - access_dt).num_days().max(0);
        let is_old = days_since_access >= old_days_threshold;
        if is_old {
            old_files_count += 1;
        }
        total_matching_bytes = total_matching_bytes.saturating_add(size_bytes);

        let path_str = entry.path().to_string_lossy().to_string();
        let name = entry.file_name().to_string_lossy().to_string();

        matching_files.push(ScannedFile {
            path: path_str,
            name,
            size_bytes,
            last_accessed: access_dt.format("%Y-%m-%d %H:%M").to_string(),
            days_since_access,
            is_old,
        });
    }

    matching_files.sort_by_key(|f| std::cmp::Reverse(f.size_bytes));
    let matching_count = matching_files.len();
    // Cap UI table list at 5,000 largest items to keep UI responsive while preserving exact counts
    if matching_files.len() > 5000 {
        matching_files.truncate(5000);
    }

    log(&format!(
        "[Files] Đã quét {} file. Tìm thấy {} file đạt ngưỡng (trong đó {} file lâu không dùng >= {} ngày).",
        total_files_scanned,
        matching_files.len(),
        old_files_count,
        old_days_threshold
    ));

    FileScanResult {
        root_path: root_path.to_string(),
        min_size_bytes: clamped_min,
        old_days_threshold,
        total_files_scanned,
        matching_files,
        matching_count,
        old_files_count,
        total_matching_bytes,
    }
}

/// Deletes files ONLY when explicitly confirmed by the user in the UI.
pub fn delete_files_safely(paths: &[String]) -> Vec<(String, Result<(), String>)> {
    paths
        .iter()
        .map(|p| {
            let res = if Path::new(p).is_file() {
                std::fs::remove_file(p).map_err(|e| e.to_string())
            } else {
                Err("Tệp không tồn tại hoặc không phải tệp thường.".to_string())
            };
            (p.clone(), res)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_scan_files_threshold_clamping_and_filtering() {
        let tmp = std::env::temp_dir().join(format!("lh_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        fs::write(tmp.join("tiny.txt"), vec![b'a'; 10]).unwrap();
        fs::write(tmp.join("medium.bin"), vec![b'b'; 2048]).unwrap();

        let mut logs = Vec::new();
        let mut log_fn = |s: &str| logs.push(s.to_string());
        let mut prog_fn = |_: usize| {};

        // Threshold 1024 B: should only match medium.bin
        let res = scan_files(tmp.to_str().unwrap(), 1024, 180, &mut log_fn, &mut prog_fn);
        assert_eq!(res.total_files_scanned, 2);
        assert_eq!(res.matching_files.len(), 1);
        assert_eq!(res.matching_files[0].name, "medium.bin");

        // Clamping test: 0 B -> clamped to 1 B; > 10 GB -> clamped to 10 GB
        let res_min = scan_files(tmp.to_str().unwrap(), 0, 180, &mut log_fn, &mut prog_fn);
        assert_eq!(res_min.min_size_bytes, MIN_FILE_THRESHOLD_BYTES);
        assert_eq!(res_min.matching_files.len(), 2);

        let res_max = scan_files(
            tmp.to_str().unwrap(),
            MAX_FILE_THRESHOLD_BYTES + 9999,
            180,
            &mut log_fn,
            &mut prog_fn,
        );
        assert_eq!(res_max.min_size_bytes, MAX_FILE_THRESHOLD_BYTES);
        assert_eq!(res_max.matching_files.len(), 0);

        let _ = fs::remove_dir_all(&tmp);
    }
}
