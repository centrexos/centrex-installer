use serde::{Deserialize, Serialize};
use anyhow::{bail, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub full_name: String,
    pub username: String,
    pub hostname: String,
    pub autologin: bool,
    // Stored as a shadow-compatible hash; never store plain-text passwords
    #[serde(skip)]
    pub password_hash: String,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            full_name: String::new(),
            username: String::new(),
            hostname: "centrexos".into(),
            autologin: false,
            password_hash: String::new(),
        }
    }
}

impl UserConfig {
    pub fn validate(&self) -> Result<()> {
        if self.username.is_empty() {
            bail!("username cannot be empty");
        }
        if !self.username.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-') {
            bail!("username must contain only lowercase letters, digits, _ or -");
        }
        if self.username.len() > 32 {
            bail!("username must be 32 characters or fewer");
        }
        if self.hostname.is_empty() {
            bail!("hostname cannot be empty");
        }
        if self.password_hash.is_empty() {
            bail!("password has not been set");
        }
        Ok(())
    }

    /// Hash a plain-text password using SHA-512 crypt (compatible with /etc/shadow).
    /// Requires `openssl` to be available.
    pub fn hash_password(plain: &str) -> Result<String> {
        use std::process::Command;
        let output = Command::new("openssl")
            .args(["passwd", "-6", plain])
            .output()?;
        if !output.status.success() {
            bail!("openssl passwd failed");
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

pub fn default_user_groups() -> Vec<&'static str> {
    vec!["sudo", "audio", "video", "plugdev", "netdev", "bluetooth", "lpadmin"]
}
