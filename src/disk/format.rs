use std::path::Path;
use std::process::Command;
use anyhow::{bail, Result};

use super::{FilesystemKind, PartitionEntry};

pub fn format_partition(device: &Path, entry: &PartitionEntry) -> Result<()> {
    let dev = device.to_string_lossy();
    log::info!("Formatting {} as {} ({})", dev, entry.fs.as_str(), entry.label);

    match &entry.fs {
        FilesystemKind::Fat32 => {
            run("mkfs.fat", &["-F", "32", "-n", &entry.label, &dev])?;
        }
        FilesystemKind::Ext4 => {
            run("mkfs.ext4", &["-L", &entry.label, "-q", &dev])?;
        }
        FilesystemKind::Btrfs => {
            run("mkfs.btrfs", &["-L", &entry.label, "--force", &dev])?;
        }
        FilesystemKind::Xfs => {
            run("mkfs.xfs", &["-L", &entry.label, "-f", &dev])?;
        }
        FilesystemKind::Swap => {
            run("mkswap", &["-L", &entry.label, &dev])?;
            run("swapon", &[&dev])?;
        }
    }

    Ok(())
}

fn run(cmd: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(cmd).args(args).status()?;
    if !status.success() {
        bail!("{} failed with args: {:?}", cmd, args);
    }
    Ok(())
}
