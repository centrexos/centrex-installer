use std::path::PathBuf;
use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct PartitionPlan {
    pub disk: PathBuf,
    pub table: PartitionTable,
    pub entries: Vec<PartitionEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PartitionTable {
    Gpt,
    Mbr,
}

#[derive(Debug, Clone)]
pub struct PartitionEntry {
    pub kind: PartitionKind,
    pub size_mib: u64,
    pub fs: FilesystemKind,
    pub mount: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PartitionKind {
    Efi,
    Boot,
    Swap,
    Root,
    Home,
    Data,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FilesystemKind {
    Fat32,
    Ext4,
    Btrfs,
    Xfs,
    Swap,
}

impl FilesystemKind {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Fat32 => "fat32",
            Self::Ext4  => "ext4",
            Self::Btrfs => "btrfs",
            Self::Xfs   => "xfs",
            Self::Swap  => "swap",
        }
    }

    pub fn mkfs_cmd(&self) -> Option<&str> {
        match self {
            Self::Fat32 => Some("mkfs.fat"),
            Self::Ext4  => Some("mkfs.ext4"),
            Self::Btrfs => Some("mkfs.btrfs"),
            Self::Xfs   => Some("mkfs.xfs"),
            Self::Swap  => Some("mkswap"),
        }
    }
}

impl PartitionPlan {
    /// Standard UEFI layout: 512 MiB EFI + swap + root
    pub fn default_uefi(disk: PathBuf, disk_size_gib: f64) -> Self {
        let swap_mib = recommended_swap_mib();
        let root_mib = (disk_size_gib * 1024.0) as u64 - 512 - swap_mib;

        Self {
            disk,
            table: PartitionTable::Gpt,
            entries: vec![
                PartitionEntry {
                    kind: PartitionKind::Efi,
                    size_mib: 512,
                    fs: FilesystemKind::Fat32,
                    mount: "/boot/efi".into(),
                    label: "EFI".into(),
                },
                PartitionEntry {
                    kind: PartitionKind::Swap,
                    size_mib: swap_mib,
                    fs: FilesystemKind::Swap,
                    mount: "swap".into(),
                    label: "swap".into(),
                },
                PartitionEntry {
                    kind: PartitionKind::Root,
                    size_mib: root_mib,
                    fs: FilesystemKind::Ext4,
                    mount: "/".into(),
                    label: "CentrexOS".into(),
                },
            ],
        }
    }

    /// Legacy BIOS layout: 1 MiB BIOS-boot + swap + root
    pub fn default_bios(disk: PathBuf, disk_size_gib: f64) -> Self {
        let swap_mib = recommended_swap_mib();
        let root_mib = (disk_size_gib * 1024.0) as u64 - 1 - swap_mib;

        Self {
            disk,
            table: PartitionTable::Mbr,
            entries: vec![
                PartitionEntry {
                    kind: PartitionKind::Boot,
                    size_mib: 1,
                    fs: FilesystemKind::Ext4,
                    mount: "/boot".into(),
                    label: "boot".into(),
                },
                PartitionEntry {
                    kind: PartitionKind::Swap,
                    size_mib: swap_mib,
                    fs: FilesystemKind::Swap,
                    mount: "swap".into(),
                    label: "swap".into(),
                },
                PartitionEntry {
                    kind: PartitionKind::Root,
                    size_mib: root_mib,
                    fs: FilesystemKind::Ext4,
                    mount: "/".into(),
                    label: "CentrexOS".into(),
                },
            ],
        }
    }

    pub fn validate(&self) -> Result<()> {
        let has_root = self.entries.iter().any(|e| e.kind == PartitionKind::Root);
        if !has_root {
            bail!("partition plan must include a root (/) partition");
        }
        if self.table == PartitionTable::Gpt {
            let has_efi = self.entries.iter().any(|e| e.kind == PartitionKind::Efi);
            if !has_efi {
                bail!("GPT layout requires an EFI partition");
            }
        }
        Ok(())
    }

    /// Apply the partition plan using `parted` (requires root).
    pub fn apply(&self) -> Result<()> {
        use std::process::Command;

        self.validate()?;

        let disk_str = self.disk.to_string_lossy();
        let table_label = match self.table {
            PartitionTable::Gpt => "gpt",
            PartitionTable::Mbr => "msdos",
        };

        log::info!("Wiping and creating {} partition table on {}", table_label, disk_str);
        let status = Command::new("parted")
            .args(["-s", &disk_str, "mklabel", table_label])
            .status()?;
        if !status.success() {
            bail!("parted mklabel failed on {}", disk_str);
        }

        let mut start_mib: u64 = 1;
        for (i, entry) in self.entries.iter().enumerate() {
            let end_mib = start_mib + entry.size_mib;
            let part_type = if self.table == PartitionTable::Mbr { "primary" } else { "" };

            log::info!("Creating partition {}: {} MiB {} at {}-{} MiB",
                i + 1, entry.label, entry.fs.as_str(), start_mib, end_mib);

            let mut args = vec!["-s".into(), disk_str.to_string(), "mkpart".into()];
            if !part_type.is_empty() { args.push(part_type.into()); }
            args.extend([
                entry.fs.as_str().into(),
                format!("{}MiB", start_mib),
                format!("{}MiB", end_mib),
            ]);

            let status = Command::new("parted").args(&args).status()?;
            if !status.success() {
                bail!("parted mkpart failed for partition {}", entry.label);
            }

            // Set EFI flag
            if entry.kind == PartitionKind::Efi {
                Command::new("parted")
                    .args(["-s", &disk_str, "set", &(i + 1).to_string(), "esp", "on"])
                    .status()?;
            }

            start_mib = end_mib;
        }

        Ok(())
    }
}

fn recommended_swap_mib() -> u64 {
    // Read RAM from /proc/meminfo
    if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                if let Some(kb_str) = rest.trim().split_whitespace().next() {
                    if let Ok(kb) = kb_str.parse::<u64>() {
                        let ram_gib = kb / (1024 * 1024);
                        return match ram_gib {
                            0..=2  => 2048,
                            3..=8  => 4096,
                            9..=16 => 8192,
                            _      => 8192,
                        };
                    }
                }
            }
        }
    }
    4096
}
