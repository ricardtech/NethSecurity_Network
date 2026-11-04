use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use crate::models::security::PortScanResult;

pub struct PortScanner;

impl PortScanner {
    const COMMON_PORTS: &'static [(u16, &'static str)] = &[
        (21, "FTP Transfer"),
        (22, "SSH Terminal"),
        (53, "DNS Service"),
        (80, "HTTP Web"),
        (443, "HTTPS Web Seguro"),
        (554, "RTSP Câmera IP"),
        (1883, "MQTT Automação"),
        (8883, "MQTT Seguro"),
        (3000, "Node / Web App"),
        (5000, "UPnP / Synology NAS"),
        (8000, "Streaming HTTP"),
        (8080, "HTTP Proxy / Admin"),
        (8443, "HTTPS Admin / Alt"),
        (9090, "NethSecurity Cockpit"),
    ];

    pub async fn scan_host(ip: &str) -> Vec<PortScanResult> {
        let mut results = Vec::new();
        let timeout_duration = Duration::from_millis(200);

        // Se for IPv6 ou IPv4 válido
        let ip_parsed = match ip.parse::<std::net::IpAddr>() {
            Ok(addr) => addr,
            Err(_) => return results,
        };

        for &(port, service) in Self::COMMON_PORTS {
            let socket_addr = SocketAddr::new(ip_parsed, port);
            let is_open = match timeout(timeout_duration, TcpStream::connect(&socket_addr)).await {
                Ok(Ok(_)) => true,
                _ => false,
            };

            if is_open {
                results.push(PortScanResult {
                    ip: ip.to_string(),
                    port,
                    service: service.to_string(),
                    open: true,
                });
            }
        }

        results
    }
}
