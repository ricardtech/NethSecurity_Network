use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub ip: String,
    pub mac: String,
    pub hostname: String,
    pub vendor: String,
    pub device_type: String,
    pub interface: String,
    pub link: String,
    pub ip_type: String,
    pub connected_to: String,
    pub online: bool,
    pub blocked: bool,
    pub active_flows: usize,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub monthly_bytes: u64,
    pub rx_speed_bps: u64,
    pub tx_speed_bps: u64,
    pub last_seen: String,
}

impl Device {
    /// Detecta o fabricante com base no prefixo MAC (OUI) ou nome do dispositivo
    pub fn guess_vendor(mac: &str, hostname: &str) -> String {
        let h = hostname.to_lowercase();
        if h.contains("intelbras") {
            return "Intelbras".to_string();
        }
        if h.contains("samsung") || h.contains("galaxy") {
            return "Samsung".to_string();
        }
        if h.contains("redmi") || h.contains("xiaomi") {
            return "Xiaomi (Redmi)".to_string();
        }
        if h.contains("moto") || h.contains("motorola") {
            return "Motorola".to_string();
        }
        if h.contains("realme") {
            return "Realme".to_string();
        }
        if h.contains("tcl") {
            return "TCL Electronics".to_string();
        }
        if h.contains("lg") {
            return "LG Electronics".to_string();
        }
        if h.contains("alexa") || h.contains("echo") {
            return "Amazon (Alexa)".to_string();
        }
        if h.contains("epson") {
            return "Epson".to_string();
        }
        if h.contains("tomada") || h.contains("inteligente") {
            return "Tuya / Smart Life".to_string();
        }
        if h.contains("desktop") || h.contains("notebook") {
            return "Intel / Realtek".to_string();
        }

        let clean = mac.replace([':', '-'], "").to_uppercase();
        if clean.len() < 6 {
            return "Desconhecido".to_string();
        }
        let prefix = &clean[0..6];
        match prefix {
            "982A0A" | "808544" | "40A5EF" | "E448C7" => "Intelbras".to_string(),
            "90B622" | "508BB9" | "A88055" | "E484D3" | "589396" | "34E12C" => "Samsung".to_string(),
            "B03795" | "C07982" | "001FD7" => "LG Electronics".to_string(),
            "38E7C0" => "TCL Electronics".to_string(),
            "6C999D" | "44650D" | "FC65DE" | "68545A" => "Amazon (Alexa)".to_string(),
            "D09466" | "940853" | "96088B" => "Intel / PC".to_string(),
            "A8EF5F" | "6490C1" | "7C2587" | "7811DC" | "4CE0DB" => "Xiaomi".to_string(),
            "00FADE" | "F8EF5D" => "Motorola".to_string(),
            "E0BB9E" => "Epson".to_string(),
            _ => "Dispositivo Local".to_string(),
        }
    }

    /// Identifica o tipo de dispositivo a partir do hostname e vendor
    pub fn guess_device_type(hostname: &str, vendor: &str) -> String {
        let h = hostname.to_lowercase();
        let v = vendor.to_lowercase();

        if h.contains("tv") || h.contains("smarttv") || v.contains("tcl") || v.contains("lg") {
            "tv".to_string()
        } else if h.contains("alexa") || h.contains("echo") || v.contains("amazon") {
            "iot".to_string()
        } else if h.contains("tomada") || h.contains("plug") || v.contains("tuya") {
            "smartplug".to_string()
        } else if h.contains("roteador") || h.contains("router") || v.contains("intelbras") {
            "router".to_string()
        } else if h.contains("impressora") || v.contains("epson") {
            "printer".to_string()
        } else if h.contains("tablet") {
            "tablet".to_string()
        } else if h.contains("samsung") || h.contains("galaxy") || h.contains("moto") || h.contains("redmi") || h.contains("realme") || h.contains("iphone") || h.contains("celular") {
            "smartphone".to_string()
        } else if h.contains("notebook") || h.contains("laptop") {
            "laptop".to_string()
        } else if h.contains("desktop") || h.contains("pc") || h.contains("computador") {
            "desktop".to_string()
        } else {
            "device".to_string()
        }
    }
}
