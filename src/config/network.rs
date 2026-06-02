use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub hostname: String,
    pub method: NetworkMethod,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NetworkMethod {
    Dhcp,
    Static {
        address: String,
        gateway: String,
        dns: Vec<String>,
    },
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            hostname: "centrexos".into(),
            method: NetworkMethod::Dhcp,
        }
    }
}

impl NetworkConfig {
    pub fn write_networkd_config(&self, target_root: &std::path::Path) -> anyhow::Result<()> {
        let dir = target_root.join("etc/systemd/network");
        std::fs::create_dir_all(&dir)?;

        let content = match &self.method {
            NetworkMethod::Dhcp => {
                "[Match]\nName=en*\n\n[Network]\nDHCP=yes\n".to_string()
            }
            NetworkMethod::Static { address, gateway, dns } => {
                format!(
                    "[Match]\nName=en*\n\n[Network]\nAddress={}\nGateway={}\nDNS={}\n",
                    address, gateway,
                    dns.join(" ")
                )
            }
        };

        std::fs::write(dir.join("10-centrex.network"), content)?;
        Ok(())
    }
}
