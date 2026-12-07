use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

use crate::config::Config;
use crate::models::{Device, LiveFlow, SystemStats};
use crate::services::{AuthService, LatencyMonitor, ThreatService};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub flows: Arc<RwLock<Vec<LiveFlow>>>,
    pub devices: Arc<RwLock<Vec<Device>>>,
    pub stats: Arc<RwLock<SystemStats>>,
    pub threat_service: Arc<ThreatService>,
    pub latency_monitor: Arc<LatencyMonitor>,
    pub auth_service: Arc<AuthService>,
    pub ws_broadcast: broadcast::Sender<String>,
}

impl AppState {
    pub fn new(config: Arc<Config>) -> Self {
        let (ws_broadcast, _) = broadcast::channel(100);

        let gateway_ip = if config.mode == crate::config::CollectorMode::Ssh {
            config.ssh_target.split('@').last().unwrap_or("192.168.16.1").to_string()
        } else {
            "127.0.0.1".to_string()
        };

        let initial_stats = SystemStats {
            hostname: "Conectando...".to_string(),
            gateway_ip,
            uptime: "Carregando...".to_string(),
            wan_download_bps: 0,
            wan_upload_bps: 0,
            monthly_download_bytes: 0,
            monthly_upload_bytes: 0,
            current_month_name: String::new(),
            total_active_flows: 0,
            total_devices_online: 0,
            total_devices_registered: 0,
            total_blocked_today: 0,
            cpu_usage_pct: 0.0,
            cpu_cores: 0,
            memory_used_mb: 0,
            memory_total_mb: 0,
            memory_used_pct: 0.0,
            disk_used_gb: 0.0,
            disk_total_gb: 0.0,
            disk_free_gb: 0.0,
            disk_used_pct: 0.0,
            cpu_load_avg: "0.00".to_string(),
            cpu_temp_c: 0.0,
            disk_temp_c: 0.0,
        };

        let threat_service = Arc::new(ThreatService::new(config.clone()));
        let latency_monitor = Arc::new(LatencyMonitor::new());
        let auth_service = Arc::new(AuthService::new());

        Self {
            config,
            flows: Arc::new(RwLock::new(Vec::new())),
            devices: Arc::new(RwLock::new(Vec::new())),
            stats: Arc::new(RwLock::new(initial_stats)),
            threat_service,
            latency_monitor,
            auth_service,
            ws_broadcast,
        }
    }

    pub fn update_data(&self, flows: Vec<LiveFlow>, devices: Vec<Device>, stats: SystemStats) {
        let flows_clone = flows.clone();
        let devices_clone = devices.clone();
        let stats_clone = stats.clone();

        let flows_lock = self.flows.clone();
        let devices_lock = self.devices.clone();
        let stats_lock = self.stats.clone();
        let broadcast = self.ws_broadcast.clone();

        tokio::spawn(async move {
            *flows_lock.write().await = flows_clone.clone();
            *devices_lock.write().await = devices_clone.clone();
            *stats_lock.write().await = stats_clone.clone();

            // Mensagem transmitida via WebSocket a cada ciclo
            let payload = serde_json::json!({
                "type": "telemetry",
                "stats": stats_clone,
                "flows": flows_clone,
                "devices": devices_clone,
            });

            if let Ok(json_str) = serde_json::to_string(&payload) {
                let _ = broadcast.send(json_str);
            }
        });
    }

    /// Derruba uma conexão conntrack (Drop connection)
    pub async fn drop_flow(&self, flow_id: &str) -> Result<(), String> {
        let trimmed = flow_id.trim();
        if trimmed.is_empty()
            || trimmed.len() > 64
            || !trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
        {
            return Err("flow_id inválido".to_string());
        }
        let cmd = format!("ubus call ns.conntrack drop '{{\"id\":\"{}\"}}'", trimmed);
        self.execute_firewall_command(&cmd).await
    }

    /// Bloqueia ou desbloqueia o IP de um dispositivo
    pub async fn toggle_block_device(&self, ip: &str, block: bool) -> Result<(), String> {
        let parsed_ip: std::net::IpAddr = ip
            .trim()
            .parse()
            .map_err(|_| "Endereço IP inválido".to_string())?;
        let ip_str = parsed_ip.to_string();
        let cmd = if block {
            format!("ubus call ns.threatshield add-blocked '{{\"address\":\"{}\",\"description\":\"Bloqueado via NethSecurity Network\"}}'", ip_str)
        } else {
            format!("ubus call ns.threatshield delete-blocked '{{\"address\":\"{}\"}}'", ip_str)
        };
        self.execute_firewall_command(&cmd).await
    }

    async fn execute_firewall_command(&self, cmd: &str) -> Result<(), String> {
        match self.config.mode {
            crate::config::CollectorMode::Local => {
                let status = tokio::process::Command::new("sh")
                    .arg("-c")
                    .arg(cmd)
                    .status()
                    .await
                    .map_err(|e| format!("Falha ao executar comando local: {}", e))?;
                if status.success() {
                    Ok(())
                } else {
                    Err("Comando local falhou".to_string())
                }
            }
            crate::config::CollectorMode::Ssh => {
                let status = tokio::process::Command::new("ssh")
                    .args(["-o", "BatchMode=yes", &self.config.ssh_target, cmd])
                    .status()
                    .await
                    .map_err(|e| format!("Falha ao executar SSH: {}", e))?;
                if status.success() {
                    Ok(())
                } else {
                    Err("Comando SSH falhou".to_string())
                }
            }
        }
    }
}
