use std::path::{Path, PathBuf};
use std::process::Command;
use anyhow::{bail, Result};

pub struct Chroot {
    pub root: PathBuf,
}

impl Chroot {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn run(&self, cmd: &str, args: &[&str]) -> Result<()> {
        log::debug!("chroot {} {} {:?}", self.root.display(), cmd, args);
        let status = Command::new("chroot")
            .arg(&self.root)
            .arg(cmd)
            .args(args)
            .status()?;
        if !status.success() {
            bail!("chroot command failed: {} {:?}", cmd, args);
        }
        Ok(())
    }

    pub fn run_output(&self, cmd: &str, args: &[&str]) -> Result<String> {
        let out = Command::new("chroot")
            .arg(&self.root)
            .arg(cmd)
            .args(args)
            .output()?;
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    pub fn write_file(&self, rel_path: &str, content: &str) -> Result<()> {
        let full = self.root.join(rel_path.trim_start_matches('/'));
        std::fs::create_dir_all(full.parent().unwrap())?;
        std::fs::write(&full, content)?;
        Ok(())
    }

    pub fn mount_pseudo(&self) -> Result<()> {
        for (src, dst_rel) in &[
            ("/dev",     "dev"),
            ("/dev/pts", "dev/pts"),
            ("/proc",    "proc"),
            ("/sys",     "sys"),
            ("/run",     "run"),
        ] {
            let dst = self.root.join(dst_rel);
            std::fs::create_dir_all(&dst)?;
            let status = Command::new("mount")
                .args(["--bind", src, &dst.to_string_lossy()])
                .status()?;
            if !status.success() {
                bail!("bind mount failed: {} → {}", src, dst.display());
            }
        }
        Ok(())
    }

    pub fn umount_pseudo(&self) {
        for rel in &["run", "sys", "proc", "dev/pts", "dev"] {
            let path = self.root.join(rel);
            let _ = Command::new("umount").args(["-l", &path.to_string_lossy()]).status();
        }
    }

    pub fn set_locale(&self, locale: &str) -> Result<()> {
        self.write_file("etc/locale.conf", &format!("LANG={}\n", locale))?;
        self.write_file("etc/locale.gen", &format!("{} UTF-8\n", locale))?;
        self.run("locale-gen", &[])?;
        Ok(())
    }

    pub fn set_timezone(&self, tz: &str) -> Result<()> {
        // Remove old localtime and symlink the new zone
        let localtime = self.root.join("etc/localtime");
        let _ = std::fs::remove_file(&localtime);
        std::os::unix::fs::symlink(
            format!("/usr/share/zoneinfo/{}", tz),
            &localtime,
        )?;
        self.write_file("etc/timezone", &format!("{}\n", tz))?;
        Ok(())
    }

    pub fn set_hostname(&self, hostname: &str) -> Result<()> {
        self.write_file("etc/hostname", &format!("{}\n", hostname))?;
        self.write_file("etc/hosts", &format!(
            "127.0.0.1   localhost\n127.0.1.1   {hostname}\n::1         localhost ip6-localhost ip6-loopback\n"
        ))?;
        Ok(())
    }

    pub fn create_user(&self, username: &str, password_hash: &str, groups: &[&str]) -> Result<()> {
        self.run("useradd", &[
            "-m", "-s", "/bin/bash",
            "-G", &groups.join(","),
            username,
        ])?;
        // Write password via chpasswd
        let input = format!("{}:{}", username, password_hash);
        let mut child = Command::new("chroot")
            .arg(&self.root)
            .args(["chpasswd", "-e"])
            .stdin(std::process::Stdio::piped())
            .spawn()?;
        if let Some(stdin) = child.stdin.as_mut() {
            use std::io::Write;
            stdin.write_all(input.as_bytes())?;
        }
        child.wait()?;
        Ok(())
    }

    pub fn enable_service(&self, service: &str) -> Result<()> {
        self.run("systemctl", &["enable", service])
    }
}
