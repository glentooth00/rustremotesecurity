
use std::env;

#[derive(Debug)]
pub struct SystemInfo {
    pub hostname: String,
    pub username: String,
    pub operating_system: String,
    pub architecture: String,
}

pub fn collect_system_info() -> SystemInfo {
    SystemInfo {
        hostname: env::var("COMPUTERNAME")
            .unwrap_or_else(|_| "Unknown".to_string()),

        username: env::var("USERNAME")
            .unwrap_or_else(|_| "Unknown".to_string()),

        operating_system: env::consts::OS.to_string(),

        architecture: env::consts::ARCH.to_string(),
    }
}
