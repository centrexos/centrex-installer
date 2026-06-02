use std::path::Path;
use std::process::Command;
use anyhow::{bail, Context, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum BootloaderKind {
    GrubEfi,
    GrubBios,
    Systemd,
}

pub fn install_bootloader(
    kind: BootloaderKind,
    target_root: &Path,
    disk: &Path,
    efi_dir: Option<&Path>,
) -> Result<()> {
    match kind {
        BootloaderKind::GrubEfi => install_grub_efi(target_root, efi_dir),
        BootloaderKind::GrubBios => install_grub_bios(target_root, disk),
        BootloaderKind::Systemd => install_systemd_boot(target_root),
    }
}

fn install_grub_efi(target_root: &Path, efi_dir: Option<&Path>) -> Result<()> {
    let efi = efi_dir
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "/boot/efi".into());

    log::info!("Installing GRUB (UEFI) to {}", efi);

    // Bind-mount required pseudo-filesystems
    for (src, dst_rel) in &[("/dev", "dev"), ("/proc", "proc"), ("/sys", "sys")] {
        let dst = target_root.join(dst_rel);
        std::fs::create_dir_all(&dst)?;
        bind_mount(src, &dst.to_string_lossy())?;
    }

    let root_str = target_root.to_string_lossy();

    let status = Command::new("chroot")
        .arg(&*root_str)
        .args(["grub-install", "--target=x86_64-efi",
               "--efi-directory=/boot/efi",
               "--bootloader-id=CentrexOS",
               "--recheck"])
        .status()
        .context("running grub-install")?;

    if !status.success() {
        bail!("grub-install (EFI) failed");
    }

    write_grub_config(target_root)?;

    let status = Command::new("chroot")
        .arg(&*root_str)
        .args(["update-grub"])
        .status()?;

    if !status.success() {
        // update-grub may not exist; try grub-mkconfig
        Command::new("chroot")
            .arg(&*root_str)
            .args(["grub-mkconfig", "-o", "/boot/grub/grub.cfg"])
            .status()?;
    }

    umount_bind_mounts(target_root);
    log::info!("GRUB (UEFI) installed successfully");
    Ok(())
}

fn install_grub_bios(target_root: &Path, disk: &Path) -> Result<()> {
    log::info!("Installing GRUB (BIOS) to {}", disk.display());

    for (src, dst_rel) in &[("/dev", "dev"), ("/proc", "proc"), ("/sys", "sys")] {
        let dst = target_root.join(dst_rel);
        std::fs::create_dir_all(&dst)?;
        bind_mount(src, &dst.to_string_lossy())?;
    }

    let root_str = target_root.to_string_lossy();
    let disk_str = disk.to_string_lossy();

    let status = Command::new("chroot")
        .arg(&*root_str)
        .args(["grub-install", "--target=i386-pc", "--recheck", &disk_str])
        .status()
        .context("running grub-install (bios)")?;

    if !status.success() {
        bail!("grub-install (BIOS) failed");
    }

    write_grub_config(target_root)?;
    Command::new("chroot").arg(&*root_str).args(["update-grub"]).status()?;

    umount_bind_mounts(target_root);
    log::info!("GRUB (BIOS) installed successfully");
    Ok(())
}

fn install_systemd_boot(target_root: &Path) -> Result<()> {
    log::info!("Installing systemd-boot");

    let root_str = target_root.to_string_lossy();
    let status = Command::new("chroot")
        .arg(&*root_str)
        .args(["bootctl", "install"])
        .status()
        .context("running bootctl")?;

    if !status.success() {
        bail!("bootctl install failed");
    }

    // Write loader.conf
    let loader_conf = target_root.join("boot/loader/loader.conf");
    std::fs::create_dir_all(loader_conf.parent().unwrap())?;
    std::fs::write(&loader_conf, "default centrexos\ntimeout 5\neditor no\n")?;

    // Write boot entry
    let entries_dir = target_root.join("boot/loader/entries");
    std::fs::create_dir_all(&entries_dir)?;

    let vmlinuz = find_latest_kernel(target_root, "vmlinuz").unwrap_or("vmlinuz".into());
    let initrd  = find_latest_kernel(target_root, "initrd.img").unwrap_or("initrd.img".into());

    let entry = format!(
        "title   CentrexOS\nlinux   /boot/{}\ninitrd  /boot/{}\noptions root=LABEL=CentrexOS rw quiet splash\n",
        vmlinuz, initrd
    );
    std::fs::write(entries_dir.join("centrexos.conf"), entry)?;

    log::info!("systemd-boot configured");
    Ok(())
}

fn write_grub_config(target_root: &Path) -> Result<()> {
    let grub_default = target_root.join("etc/default/grub");
    std::fs::create_dir_all(grub_default.parent().unwrap())?;
    let content = r#"GRUB_DEFAULT=0
GRUB_TIMEOUT=5
GRUB_DISTRIBUTOR="CentrexOS"
GRUB_CMDLINE_LINUX_DEFAULT="quiet splash"
GRUB_CMDLINE_LINUX=""
GRUB_TERMINAL_OUTPUT="console"
GRUB_GFXMODE="auto"
GRUB_GFXPAYLOAD_LINUX="keep"
"#;
    std::fs::write(grub_default, content)?;
    Ok(())
}

fn find_latest_kernel(target_root: &Path, prefix: &str) -> Option<String> {
    let boot_dir = target_root.join("boot");
    let entries = std::fs::read_dir(boot_dir).ok()?;
    let mut matches: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with(prefix) { Some(name) } else { None }
        })
        .collect();
    matches.sort();
    matches.pop()
}

fn bind_mount(src: &str, dst: &str) -> Result<()> {
    let status = Command::new("mount").args(["--bind", src, dst]).status()?;
    if !status.success() {
        bail!("bind mount {} → {} failed", src, dst);
    }
    Ok(())
}

fn umount_bind_mounts(target_root: &Path) {
    for rel in &["sys", "proc", "dev"] {
        let path = target_root.join(rel);
        let _ = Command::new("umount").arg("-l").arg(path).status();
    }
}
