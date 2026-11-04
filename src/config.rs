use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub host: String,
    pub mode: CollectorMode,
    pub ssh_target: String,
    pub poll_interval_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectorMode {
    Local,
    Ssh,
}

impl Config {
    pub fn from_env() -> Self {
        let port = env::var("PORT")
            .unwrap_or_else(|_| "8443".to_string())
            .parse::<u16>()
            .unwrap_or(8443);

        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());

        // Se estamos rodando no próprio NethSecurity (existe /proc/net/nf_conntrack e ubus), usamos Local.
        // Caso contrário, usamos SSH para consultar o firewall remotamente.
        let is_running_on_firewall = std::path::Path::new("/usr/bin/ubus").exists()
            || std::path::Path::new("/bin/ubus").exists();

        let mode_str = env::var("COLLECTOR_MODE").unwrap_or_else(|_| {
            if is_running_on_firewall {
                "local".to_string()
            } else {
                "ssh".to_string()
            }
        });

        let mode = match mode_str.to_lowercase().as_str() {
            "local" => CollectorMode::Local,
            _ => CollectorMode::Ssh,
        };

        let ssh_target = env::var("SSH_TARGET").unwrap_or_else(|_| "firewall".to_string());

        let poll_interval_ms = env::var("POLL_INTERVAL_MS")
            .unwrap_or_else(|_| "750".to_string())
            .parse::<u64>()
            .unwrap_or(750);

        Self {
            port,
            host,
            mode,
            ssh_target,
            poll_interval_ms,
        }
    }
}
