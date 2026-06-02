use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocaleConfig {
    pub locale: String,
    pub timezone: String,
    pub keyboard: String,
}

impl Default for LocaleConfig {
    fn default() -> Self {
        Self {
            locale: "en_US.UTF-8".into(),
            timezone: "UTC".into(),
            keyboard: "us".into(),
        }
    }
}

pub fn available_timezones() -> Vec<String> {
    let mut zones = Vec::new();
    let tz_dir = std::path::Path::new("/usr/share/zoneinfo");
    if !tz_dir.exists() {
        return COMMON_TIMEZONES.iter().map(|s| s.to_string()).collect();
    }
    collect_timezones(tz_dir, "", &mut zones);
    zones.sort();
    zones
}

fn collect_timezones(dir: &std::path::Path, prefix: &str, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('+') || name == "posix" || name == "right" || name == "leap-seconds.list" {
            continue;
        }
        let full_name = if prefix.is_empty() { name.clone() } else { format!("{}/{}", prefix, name) };
        let path = entry.path();
        if path.is_dir() {
            collect_timezones(&path, &full_name, out);
        } else if path.is_file() {
            out.push(full_name);
        }
    }
}

const COMMON_TIMEZONES: &[&str] = &[
    "UTC",
    "America/New_York", "America/Chicago", "America/Denver", "America/Los_Angeles",
    "America/Sao_Paulo", "America/Buenos_Aires",
    "Europe/London", "Europe/Paris", "Europe/Berlin", "Europe/Moscow",
    "Asia/Kolkata", "Asia/Tokyo", "Asia/Shanghai", "Asia/Dubai",
    "Australia/Sydney", "Pacific/Auckland",
    "Africa/Nairobi", "Africa/Johannesburg",
];

pub fn available_locales() -> Vec<String> {
    vec![
        "en_US.UTF-8", "en_GB.UTF-8", "de_DE.UTF-8", "fr_FR.UTF-8",
        "es_ES.UTF-8", "pt_BR.UTF-8", "ja_JP.UTF-8", "zh_CN.UTF-8",
        "ko_KR.UTF-8", "ru_RU.UTF-8", "ar_SA.UTF-8", "hi_IN.UTF-8",
    ].iter().map(|s| s.to_string()).collect()
}
