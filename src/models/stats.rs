use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStats {
    pub hostname: String,
    pub gateway_ip: String,
    pub uptime: String,
    pub wan_download_bps: u64,
    pub wan_upload_bps: u64,
    pub monthly_download_bytes: u64,
    pub monthly_upload_bytes: u64,
    pub current_month_name: String,
    pub total_active_flows: usize,
    pub total_devices_online: usize,
    pub total_devices_registered: usize,
    pub total_blocked_today: u64,
    
    // Recursos de Hardware do Firewall (Estilo UniFi / NOC)
    pub cpu_usage_pct: f64,
    pub cpu_cores: usize,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub memory_used_pct: f64,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub disk_free_gb: f64,
    pub disk_used_pct: f64,
    pub cpu_load_avg: String,
    pub cpu_temp_c: f64,
    pub disk_temp_c: f64,
}
