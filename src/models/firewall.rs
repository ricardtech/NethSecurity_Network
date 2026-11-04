use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallRule {
    pub id: String,
    pub name: String,
    pub src_zone: String,
    pub dest_zone: String,
    pub proto: Vec<String>,
    pub target: String,
    pub enabled: bool,
    pub log: bool,
    pub dest_port: Option<String>,
    pub src_ip: Vec<String>,
    pub dest_ip: Vec<String>,
    pub system_rule: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct FirewallZone {
    pub name: String,
    pub input: String,
    pub output: String,
    pub forward: String,
    pub networks: Vec<String>,
}
