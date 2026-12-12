use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;
use walkdir::WalkDir;

/// One direct child of a directory with its recursive size/usage.
#[derive(Clone)]
pub struct UsageEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub items: u64,
    pub modified: Option<SystemTime>,
}

/// Aggregated disk usage for the direct children of one directory.
#[derive(Clone)]
pub struct DirUsage {
    pub path: PathBuf,
    pub total_size: u64,
    pub total_items: u64,
    pub total_files: u64,
    pub entries: Vec<UsageEntry>,
}

/// Walk `path` and aggregate size/item counts per direct child (like a disk
/// usage viewer). `counter` is incremented for every filesystem entry visited
/// so the UI can show live progress. Unreadable entries are skipped.
pub fn scan_dir(path: &Path, counter: &AtomicU64) -> DirUsage {
    let mut entries = Vec::new();
    let mut total_size = 0u64;
    let mut total_items = 0u64;
    let mut total_files = 0u64;

    let read = match std::fs::read_dir(path) {
        Ok(r) => r,
        Err(_) => {
            return DirUsage {
                path: path.to_path_buf(),
                total_size: 0,
                total_items: 0,
                total_files: 0,
                entries: Vec::new(),
            }
        }
    };

    for child in read.flatten() {
        let child_path = child.path();
        let meta = match std::fs::symlink_metadata(&child_path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let modified = meta.modified().ok();
        let file_type = meta.file_type();
        let name = child.file_name().to_string_lossy().to_string();

        if file_type.is_dir() {
            let mut size = 0u64;
            let mut items = 0u64;
            for entry in WalkDir::new(&child_path)
                .follow_links(false)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                counter.fetch_add(1, Ordering::Relaxed);
                if entry.depth() == 0 {
                    continue;
                }
                items += 1;
                if entry.file_type().is_file() {
                    total_files += 1;
                    if let Ok(m) = entry.metadata() {
                        size = size.saturating_add(m.len());
                    }
                }
            }
            total_size = total_size.saturating_add(size);
            total_items = total_items.saturating_add(items);
            entries.push(UsageEntry {
                name,
                path: child_path,
                is_dir: true,
                size,
                items,
                modified,
            });
        } else if file_type.is_file() {
            let size = meta.len();
            counter.fetch_add(1, Ordering::Relaxed);
            total_size = total_size.saturating_add(size);
            total_items += 1;
            total_files += 1;
            entries.push(UsageEntry {
                name,
                path: child_path,
                is_dir: false,
                size,
                items: 1,
                modified,
            });
        } else {
            // Symlinks, sockets, devices...: counted but no recursive size.
            counter.fetch_add(1, Ordering::Relaxed);
            total_items += 1;
            entries.push(UsageEntry {
                name,
                path: child_path,
                is_dir: false,
                size: 0,
                items: 1,
                modified,
            });
        }
    }

    // Folders first, then biggest first.
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(b.size.cmp(&a.size))
            .then(a.name.cmp(&b.name))
    });

    DirUsage {
        path: path.to_path_buf(),
        total_size,
        total_items,
        total_files,
        entries,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_scan_dir_aggregates_sizes_and_items() {
        let tmp = std::env::temp_dir().join(format!("lh_usage_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("sub/deep")).unwrap();
        fs::write(tmp.join("a.bin"), vec![b'a'; 100]).unwrap();
        fs::write(tmp.join("sub/b.bin"), vec![b'b'; 200]).unwrap();
        fs::write(tmp.join("sub/deep/c.bin"), vec![b'c'; 300]).unwrap();

        let counter = AtomicU64::new(0);
        let usage = scan_dir(&tmp, &counter);

        assert_eq!(usage.total_size, 600);
        // a.bin + sub/b.bin + sub/deep + sub/deep/c.bin
        assert_eq!(usage.total_items, 4);
        assert_eq!(usage.total_files, 3);
        assert_eq!(usage.entries.len(), 2);
        // Folders sorted first.
        assert!(usage.entries[0].is_dir);
        assert_eq!(usage.entries[0].name, "sub");
        assert_eq!(usage.entries[0].size, 500);
        assert_eq!(usage.entries[1].name, "a.bin");
        assert_eq!(usage.entries[1].size, 100);
        assert!(counter.load(Ordering::Relaxed) >= 4);

        let _ = fs::remove_dir_all(&tmp);
    }
}
