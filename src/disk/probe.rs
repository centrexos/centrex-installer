use std::fs;
use std::path::{Path, PathBuf};
use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Disk {
    pub path: PathBuf,
    pub name: String,
    pub size_bytes: u64,
    pub model: String,
    pub removable: bool,
    pub partitions: Vec<DiskPartition>,
}

impl Disk {
    pub fn size_gib(&self) -> f64 {
        self.size_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    }

    pub fn display_name(&self) -> String {
        format!("{} — {:.1} GiB  [{}]", self.name, self.size_gib(), self.model)
    }
}

#[derive(Debug, Clone)]
pub struct DiskPartition {
    pub name: String,
    pub size_bytes: u64,
    pub fs_type: Option<String>,
    pub mount_point: Option<String>,
}

pub struct DiskProber;

impl DiskProber {
    pub fn list_disks() -> Result<Vec<Disk>> {
        let mut disks = Vec::new();

        for entry in fs::read_dir("/sys/block").context("reading /sys/block")? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();

            // Skip loop, ram, cd/dvd devices
            if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("sr") {
                continue;
            }

            let sys_path = entry.path();
            let dev_path = PathBuf::from(format!("/dev/{}", name));
            if !dev_path.exists() {
                continue;
            }

            let size_bytes = read_sysfs_u64(sys_path.join("size"))
                .map(|sectors| sectors * 512)
                .unwrap_or(0);

            let model = read_sysfs_string(sys_path.join("device/model"))
                .unwrap_or_else(|| "Unknown".into());

            let removable = read_sysfs_u64(sys_path.join("removable"))
                .map(|v| v != 0)
                .unwrap_or(false);

            let partitions = probe_partitions(&name, &sys_path);

            disks.push(Disk {
                path: dev_path,
                name: name.clone(),
                size_bytes,
                model,
                removable,
                partitions,
            });
        }

        disks.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(disks)
    }
}

fn probe_partitions(disk_name: &str, sys_path: &Path) -> Vec<DiskPartition> {
    let mut parts = Vec::new();
    let Ok(entries) = fs::read_dir(sys_path) else { return parts; };

    for entry in entries.flatten() {
        let part_name = entry.file_name().to_string_lossy().to_string();
        if !part_name.starts_with(disk_name) {
            continue;
        }

        let size_bytes = read_sysfs_u64(entry.path().join("size"))
            .map(|sectors| sectors * 512)
            .unwrap_or(0);

        parts.push(DiskPartition {
            name: part_name,
            size_bytes,
            fs_type: None,
            mount_point: None,
        });
    }

    parts.sort_by(|a, b| a.name.cmp(&b.name));
    parts
}

fn read_sysfs_u64(path: impl AsRef<Path>) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn read_sysfs_string(path: impl AsRef<Path>) -> Option<String> {
    Some(fs::read_to_string(path).ok()?.trim().to_string())
}
