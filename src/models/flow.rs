use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveFlow {
    pub id: String,
    pub protocol: String,
    pub state: String,
    pub src_ip: String,
    pub src_port: u16,
    pub dst_ip: String,
    pub dst_port: u16,
    pub src_name: String,
    pub dst_name: String,
    pub app_name: String,
    pub bytes_orig: u64,
    pub bytes_reply: u64,
    pub packets_orig: u64,
    pub packets_reply: u64,
    pub rx_speed_bps: u64,
    pub tx_speed_bps: u64,
    pub status: FlowStatus,
    pub country_code: String,
    pub country_flag: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FlowStatus {
    Permitido,
    Bloqueado,
    Ativo,
}
