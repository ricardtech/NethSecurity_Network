use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoCountry {
    pub code: String,
    pub name: String,
    pub flag: String,
    pub blocked: bool,
    pub threat_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DpiAppFilter {
    pub id: String,
    pub name: String,
    pub category: String,
    pub icon: String,
    pub blocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortScanResult {
    pub ip: String,
    pub port: u16,
    pub service: String,
    pub open: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencyMetric {
    pub timestamp: String,
    pub latency_ms: f64,
    pub packet_loss_percent: f64,
    pub status: String, // "Excelente", "Bom", "Oscilando", "Degradado"
}
