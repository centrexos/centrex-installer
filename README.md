# centrex-installer

Interactive terminal-based installer for CentrexOS. Written in Rust using [ratatui](https://ratatui.rs) for the TUI layer.

---

## Features

- Automatic disk detection via `/sys/block`
- GPT/MBR partition layout with recommended sizing
- Filesystem formatting (ext4, btrfs, xfs, vfat, swap)
- squashfs or `.tar.xz` rootfs deployment
- Bootloader installation: GRUB EFI, GRUB BIOS, systemd-boot
- Automatic `/etc/fstab` generation (UUID-based)
- Locale, timezone, hostname, and user account configuration
- Chroot-based post-install setup (locale-gen, useradd, systemctl enable)
- Full SHA-512 password hashing (plain-text passwords are never stored)

---

## Installation Wizard Screens

```
1. Welcome        — key hints, safety warning
2. Disk Select    — list of available disks with size + model
3. Locale Setup   — language / locale + timezone selection
4. User Account   — full name, username, hostname, password
5. Summary        — review all choices before committing
6. Progress       — live progress gauge during installation
7. Done           — reboot prompt
```

Navigation: `↑/↓` or `j/k` to move, `Enter` to confirm, `Esc` to go back, `Q` to quit (all screens except Installing).

---

## Module Structure

```
installer/src/
├── main.rs
├── config/
│   ├── mod.rs          InstallConfig, DesktopChoice
│   ├── locale.rs       LocaleConfig, available_timezones/locales
│   ├── user.rs         UserConfig, hash_password(), validation
│   └── network.rs      NetworkConfig, networkd config writer
├── disk/
│   ├── mod.rs
│   ├── probe.rs        DiskProber — /sys/block enumeration
│   ├── partition.rs    PartitionPlan — layout builder + parted driver
│   └── format.rs       format_partition — mkfs.* dispatch
├── install/
│   ├── mod.rs
│   ├── deploy.rs       Deployer — squashfs / tar rootfs extraction
│   ├── bootloader.rs   GRUB EFI/BIOS, systemd-boot installation
│   ├── fstab.rs        /etc/fstab generator with blkid UUID lookup
│   └── chroot.rs       Chroot helper — run commands, set locale/tz/user
└── ui/
    ├── mod.rs
    ├── app.rs          App state machine + ratatui event loop
    ├── welcome.rs      Welcome screen
    ├── disk.rs         Disk selection list
    ├── locale.rs       Locale + timezone picker
    ├── user.rs         User account form
    ├── summary.rs      Installation summary
    └── progress.rs     Progress gauge + done screen
```

---

## Building

```sh
cargo build --manifest-path installer/Cargo.toml --release
# Binary: installer/target/release/centrex-installer
```

## Running

```sh
# TUI navigation test (no disk writes — navigate freely, press Q to quit)
./installer/target/release/centrex-installer

# Full installation (requires root and a target disk)
sudo ./installer/target/release/centrex-installer
```

## Dependencies

| Crate | Purpose |
|---|---|
| `ratatui` | Terminal UI framework |
| `crossterm` | Cross-platform terminal control |
| `anyhow` | Error propagation |
| `thiserror` | Typed error variants |
| `serde` / `serde_json` | Config serialisation |
| `nix` | POSIX APIs (user management, mounts) |
| `libc` | Low-level system calls |
| `log` / `env_logger` | Logging |

---

## Notes

- Disk partitioning uses `parted` via `std::process::Command` — `parted` must be installed on the live ISO
- The installer does **not** call cxpkg; it deploys a pre-built squashfs image directly
- Post-install package management is handled by cxpkg after first boot
