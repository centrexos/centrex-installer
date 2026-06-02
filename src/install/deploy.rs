use std::path::{Path, PathBuf};
use std::process::Command;
use anyhow::{bail, Context, Result};

pub struct Deployer {
    pub target_root: PathBuf,
    pub source: DeploySource,
}

pub enum DeploySource {
    Squashfs(PathBuf),
    Rootfs(PathBuf),
    Network { url: String },
}

impl Deployer {
    pub fn new(target_root: impl Into<PathBuf>, source: DeploySource) -> Self {
        Self { target_root: target_root.into(), source }
    }

    pub fn deploy<F>(&self, mut progress: F) -> Result<()>
    where
        F: FnMut(u8, &str),
    {
        std::fs::create_dir_all(&self.target_root)
            .context("creating target root directory")?;

        progress(5, "Preparing target filesystem...");

        match &self.source {
            DeploySource::Squashfs(path) => {
                self.deploy_squashfs(path, &mut progress)
            }
            DeploySource::Rootfs(path) => {
                self.deploy_rootfs(path, &mut progress)
            }
            DeploySource::Network { url } => {
                self.deploy_network(url, &mut progress)
            }
        }
    }

    fn deploy_squashfs(&self, squashfs: &Path, progress: &mut impl FnMut(u8, &str)) -> Result<()> {
        progress(10, "Unsquashing base system...");
        log::info!("Unsquashing {:?} → {:?}", squashfs, self.target_root);

        let status = Command::new("unsquashfs")
            .args(["-f", "-d"])
            .arg(&self.target_root)
            .arg(squashfs)
            .status()
            .context("running unsquashfs")?;

        if !status.success() {
            bail!("unsquashfs failed");
        }

        progress(80, "Base system deployed.");
        self.post_deploy(progress)
    }

    fn deploy_rootfs(&self, rootfs: &Path, progress: &mut impl FnMut(u8, &str)) -> Result<()> {
        let ext = rootfs.extension().and_then(|e| e.to_str()).unwrap_or("");
        progress(10, "Extracting rootfs archive...");
        log::info!("Extracting {:?} → {:?}", rootfs, self.target_root);

        let status = match ext {
            "xz" => Command::new("tar")
                .args(["xJf"])
                .arg(rootfs)
                .arg("-C")
                .arg(&self.target_root)
                .status()?,
            "gz" => Command::new("tar")
                .args(["xzf"])
                .arg(rootfs)
                .arg("-C")
                .arg(&self.target_root)
                .status()?,
            "zst" => Command::new("tar")
                .args(["x", "--zstd", "-f"])
                .arg(rootfs)
                .arg("-C")
                .arg(&self.target_root)
                .status()?,
            _ => bail!("unsupported rootfs format: {}", ext),
        };

        if !status.success() {
            bail!("rootfs extraction failed");
        }

        progress(80, "Rootfs extracted.");
        self.post_deploy(progress)
    }

    fn deploy_network(&self, _url: &str, progress: &mut impl FnMut(u8, &str)) -> Result<()> {
        progress(10, "Network deployment not yet implemented.");
        bail!("network deployment is not implemented in this release");
    }

    fn post_deploy(&self, progress: &mut impl FnMut(u8, &str)) -> Result<()> {
        progress(82, "Writing OS identity...");
        self.write_os_release()?;

        progress(85, "Configuring machine ID...");
        self.setup_machine_id()?;

        progress(88, "Installing CentrexOS packages...");
        self.install_centrex_binaries()?;

        progress(95, "Cleaning up...");
        self.cleanup()?;

        progress(100, "Deployment complete.");
        Ok(())
    }

    fn write_os_release(&self) -> Result<()> {
        let path = self.target_root.join("etc/os-release");
        let content = r#"NAME="CentrexOS"
ID=centrexos
PRETTY_NAME="CentrexOS 0.1.0"
VERSION="0.1.0"
VERSION_ID="0.1.0"
HOME_URL="https://centrexos.org"
SUPPORT_URL="https://github.com/centrexos"
BUG_REPORT_URL="https://github.com/centrexos/centrexos/issues"
LOGO=centrexos-logo
"#;
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, content)?;
        Ok(())
    }

    fn setup_machine_id(&self) -> Result<()> {
        let mid_path = self.target_root.join("etc/machine-id");
        // Cleared machine-id forces systemd to generate a unique one on first boot
        std::fs::write(mid_path, "\n")?;
        Ok(())
    }

    fn install_centrex_binaries(&self) -> Result<()> {
        let bins = [
            ("/usr/local/bin/centrex-core", "usr/local/bin/centrex-core"),
            ("/usr/local/bin/cxpkg", "usr/local/bin/cxpkg"),
        ];
        for (src, rel_dst) in &bins {
            let dst = self.target_root.join(rel_dst);
            if Path::new(src).exists() {
                std::fs::create_dir_all(dst.parent().unwrap())?;
                std::fs::copy(src, &dst)?;
                log::info!("Installed {} → {:?}", src, dst);
            }
        }
        Ok(())
    }

    fn cleanup(&self) -> Result<()> {
        // Remove installer artifacts from the deployed system
        for path in &["root/install.log", "tmp/centrex-installer"] {
            let full = self.target_root.join(path);
            if full.exists() {
                let _ = std::fs::remove_file(full);
            }
        }
        Ok(())
    }
}
