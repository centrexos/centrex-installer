pub mod locale;
pub mod user;
pub mod network;

pub use locale::LocaleConfig;
pub use user::UserConfig;
pub use network::NetworkConfig;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstallConfig {
    pub locale: LocaleConfig,
    pub user: UserConfig,
    pub network: NetworkConfig,
    pub desktop: DesktopChoice,
    pub rootfs_source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub enum DesktopChoice {
    #[default]
    Kde,
    Gnome,
    Minimal,
}

impl std::fmt::Display for DesktopChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Kde     => write!(f, "KDE Plasma"),
            Self::Gnome   => write!(f, "GNOME"),
            Self::Minimal => write!(f, "Minimal (no desktop)"),
        }
    }
}
