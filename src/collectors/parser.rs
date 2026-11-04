use std::collections::HashMap;
use crate::models::{Device, FlowStatus, LiveFlow};

pub struct Parsers;

impl Parsers {
    pub fn normalize_ip(ip: &str) -> String {
        let clean = ip.trim();
        if let Ok(addr) = clean.parse::<std::net::IpAddr>() {
            addr.to_string()
        } else {
            clean.to_string()
        }
    }

    /// Extrai mapeamento de nomes e MACs combinando:
    /// 1. /mnt/data/dnsmasq/dhcp.leases
    /// 2. UCI DHCP (reservas e nomes oficiais)
    /// 3. /tmp/hosts/*
    /// 4. ip -6 neigh show (tabela de vizinhos IPv6 com SLAAC para cada aparelho)
    /// 5. /proc/net/arp (IPv4)
    pub fn parse_device_names(
        leases_content: &str,
        uci_content: &str,
        hosts_content: &str,
        ip6_neigh_content: &str,
        arp_content: &str,
    ) -> (HashMap<String, String>, HashMap<String, String>, HashMap<String, bool>, HashMap<String, String>, std::collections::HashSet<String>) {
        let mut ip_to_name = HashMap::new();
        let mut mac_to_name = HashMap::new();
        let mut ip_is_static = HashMap::new();
        let mut ip_to_mac = HashMap::new();

        // 1. Processar /tmp/hosts/*
        for line in hosts_content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let ip = parts[0].to_string();
                let name = parts[1].replace(".lan", "");
                let norm_ip = Self::normalize_ip(&ip);
                ip_to_name.insert(norm_ip.clone(), name.clone());
                ip_to_name.insert(ip, name);
            }
        }

        // 2. Processar /mnt/data/dnsmasq/dhcp.leases
        for line in leases_content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let mac = parts[1].to_lowercase();
                let ip = parts[2].to_string();
                let name = parts[3];
                if name != "*" && !name.is_empty() {
                    let clean_name = name.replace(".lan", "");
                    let norm_ip = Self::normalize_ip(&ip);
                    ip_to_name.insert(norm_ip.clone(), clean_name.clone());
                    ip_to_name.insert(ip.clone(), clean_name.clone());
                    mac_to_name.insert(mac.clone(), clean_name);
                    ip_to_mac.insert(norm_ip, mac.clone());
                    ip_to_mac.insert(ip, mac);
                }
            }
        }

        // 3. Processar UCI DHCP (nomes de reserva no NethSecurity)
        let mut current_ip = String::new();
        let mut current_mac = String::new();

        for line in uci_content.lines() {
            let line = line.trim();
            if let Some(val) = line.split(".ip='").nth(1) {
                current_ip = val.trim_end_matches('\'').to_string();
            } else if let Some(val) = line.split(".mac='").nth(1) {
                current_mac = val.trim_end_matches('\'').to_lowercase();
            } else if let Some(val) = line.split(".name='").nth(1) {
                let name = val.trim_end_matches('\'').to_string();
                if !name.is_empty() {
                    if !current_ip.is_empty() {
                        let norm_ip = Self::normalize_ip(&current_ip);
                        ip_to_name.insert(norm_ip.clone(), name.clone());
                        ip_to_name.insert(current_ip.clone(), name.clone());
                        ip_is_static.insert(norm_ip.clone(), true);
                        ip_is_static.insert(current_ip.clone(), true);
                        if !current_mac.is_empty() {
                            ip_to_mac.insert(norm_ip, current_mac.clone());
                            ip_to_mac.insert(current_ip.clone(), current_mac.clone());
                        }
                    }
                    if !current_mac.is_empty() {
                        mac_to_name.insert(current_mac.clone(), name);
                    }
                }
                current_ip.clear();
                current_mac.clear();
            }
        }

        // 4. Processar /proc/net/arp (IPv4 -> MAC)
        for line in arp_content.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let ip = parts[0].to_string();
                let mac = parts[3].to_lowercase();
                if mac.len() >= 11 && mac != "00:00:00:00:00:00" {
                    let norm_ip = Self::normalize_ip(&ip);
                    ip_to_mac.insert(norm_ip.clone(), mac.clone());
                    ip_to_mac.insert(ip.clone(), mac.clone());
                    if let Some(name) = mac_to_name.get(&mac) {
                        ip_to_name.insert(norm_ip, name.clone());
                        ip_to_name.insert(ip, name.clone());
                    }
                }
            }
        }

        // 5. Processar 'ip -6 neigh show' (IPv6 -> MAC dos celulares e dispositivos)
        let mut failed_macs = std::collections::HashSet::new();
        for line in ip6_neigh_content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if line.contains("FAILED") {
                if let Some(first) = parts.first() {
                    let norm_first = Self::normalize_ip(first);
                    if let Some(m) = ip_to_mac.get(&norm_first).or_else(|| ip_to_mac.get(*first)) {
                        failed_macs.insert(m.clone());
                    }
                }
            } else if parts.len() >= 5 {
                let ip6 = parts[0].to_string();
                if let Some(pos) = parts.iter().position(|&x| x == "lladdr") {
                    if let Some(mac_str) = parts.get(pos + 1) {
                        let mac = mac_str.to_lowercase();
                        if mac.len() >= 11 && mac != "00:00:00:00:00:00" {
                            let norm_ip = Self::normalize_ip(&ip6);
                            ip_to_mac.insert(norm_ip.clone(), mac.clone());
                            ip_to_mac.insert(ip6.clone(), mac.clone());
                            if let Some(name) = mac_to_name.get(&mac) {
                                ip_to_name.insert(norm_ip, name.clone());
                                ip_to_name.insert(ip6, name.clone());
                            }
                        }
                    }
                }
            }
        }

        (ip_to_name, mac_to_name, ip_is_static, ip_to_mac, failed_macs)
    }

    /// Faz o parsing dos bytes totais acumulados no mês vindos do SQLite
    pub fn parse_monthly_db(db_output: &str) -> (HashMap<String, u64>, u64, u64) {
        let mut map = HashMap::new();
        let mut total_down = 0;
        let mut total_up = 0;

        for line in db_output.lines() {
            let parts: Vec<&str> = line.trim().split('|').collect();
            if parts.len() >= 2 {
                let key = parts[0].trim().to_lowercase();
                if key == "__total_wan__" && parts.len() >= 3 {
                    total_down = parts[1].trim().parse::<u64>().unwrap_or(0);
                    total_up = parts[2].trim().parse::<u64>().unwrap_or(0);
                } else if let Ok(bytes) = parts[1].trim().parse::<u64>() {
                    map.insert(key, bytes);
                }
            }
        }
        (map, total_down, total_up)
    }

    /// Faz o parsing dos bytes mensais acumulados na Time-Series do VictoriaMetrics
    /// Dá prioridade para 'pppoe-wan' (túnel WAN) e fallback para 'eth0' (interface física)
    pub fn parse_vm_bytes(json_str: &str) -> u64 {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_str) {
            let mut pppoe_val: Option<u64> = None;
            let mut eth0_val: Option<u64> = None;

            if let Some(results) = v["data"]["result"].as_array() {
                for item in results {
                    let iface = item["metric"]["interface"].as_str().unwrap_or("");
                    if let Some(val_arr) = item["value"].as_array() {
                        if let Some(val_str) = val_arr.get(1).and_then(|v| v.as_str()) {
                            if let Ok(val) = val_str.parse::<f64>() {
                                let val_u64 = val as u64;
                                if iface == "pppoe-wan" {
                                    pppoe_val = Some(val_u64);
                                } else if iface == "eth0" {
                                    eth0_val = Some(val_u64);
                                }
                            }
                        }
                    }
                }
            }

            if let Some(val) = pppoe_val {
                return val;
            }
            if let Some(val) = eth0_val {
                return val;
            }
        }
        0
    }

    /// Faz o parsing de /proc/net/dev para calcular o tráfego total da WAN
    pub fn parse_wan_traffic(dev_content: &str) -> (u64, u64) {
        // 1. Prioridade absoluta para o túnel PPPoE
        for line in dev_content.lines() {
            let line = line.trim();
            if line.starts_with("pppoe-wan:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 10 {
                    let rx_bytes = parts[1].parse::<u64>().unwrap_or(0);
                    let tx_bytes = parts[9].parse::<u64>().unwrap_or(0);
                    return (rx_bytes, tx_bytes);
                }
            }
        }
        // 2. Fallback para interface física eth0
        for line in dev_content.lines() {
            let line = line.trim();
            if line.starts_with("eth0:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 10 {
                    let rx_bytes = parts[1].parse::<u64>().unwrap_or(0);
                    let tx_bytes = parts[9].parse::<u64>().unwrap_or(0);
                    return (rx_bytes, tx_bytes);
                }
            }
        }
        (0, 0)
    }

    /// Faz o parsing do arquivo de conntrack do kernel Linux (/proc/net/nf_conntrack)
    pub fn parse_conntrack(
        content: &str,
        ip_to_name: &HashMap<String, String>,
    ) -> Vec<LiveFlow> {
        let mut flows = Vec::new();
        let now = chrono::Local::now().format("%H:%M:%S").to_string();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 8 {
                continue;
            }

            let proto = if parts[0].starts_with("ipv") && parts.len() > 2 {
                parts[2].to_lowercase()
            } else {
                "ip".to_string()
            };

            let state = if line.contains("ESTABLISHED") {
                "ESTABLISHED".to_string()
            } else if line.contains("TIME_WAIT") {
                "TIME_WAIT".to_string()
            } else if line.contains("SYN_SENT") {
                "SYN_SENT".to_string()
            } else if line.contains("CLOSE_WAIT") {
                "CLOSE_WAIT".to_string()
            } else if line.contains("[UNREPLIED]") {
                "UNREPLIED".to_string()
            } else {
                "ACTIVE".to_string()
            };

            let mut src_ip = String::new();
            let mut dst_ip = String::new();
            let mut src_port: u16 = 0;
            let mut dst_port: u16 = 0;
            let mut bytes_orig: u64 = 0;
            let mut bytes_reply: u64 = 0;
            let mut packets_orig: u64 = 0;
            let mut packets_reply: u64 = 0;

            let mut is_reply = false;
            for token in parts.iter() {
                if let Some(val) = token.strip_prefix("src=") {
                    if !is_reply {
                        src_ip = val.to_string();
                    }
                } else if let Some(val) = token.strip_prefix("dst=") {
                    if !is_reply {
                        dst_ip = val.to_string();
                    }
                } else if let Some(val) = token.strip_prefix("sport=") {
                    if !is_reply {
                        src_port = val.parse().unwrap_or(0);
                    }
                } else if let Some(val) = token.strip_prefix("dport=") {
                    if !is_reply {
                        dst_port = val.parse().unwrap_or(0);
                        is_reply = true;
                    }
                } else if let Some(val) = token.strip_prefix("bytes=") {
                    let b = val.parse().unwrap_or(0);
                    if !is_reply {
                        bytes_orig = b;
                    } else {
                        bytes_reply = b;
                    }
                } else if let Some(val) = token.strip_prefix("packets=") {
                    let p = val.parse().unwrap_or(0);
                    if !is_reply {
                        packets_orig = p;
                    } else {
                        packets_reply = p;
                    }
                }
            }

            if src_ip.is_empty() || dst_ip.is_empty() {
                continue;
            }

            if src_ip == "127.0.0.1" && dst_ip == "127.0.0.1" {
                continue;
            }

            let norm_src = Self::normalize_ip(&src_ip);
            let norm_dst = Self::normalize_ip(&dst_ip);

            // Nome de Origem:
            // 1. Se estiver mapeado (DHCP/leases/SLAAC), usa o nome do aparelho.
            // 2. Se for anônimo, NÃO duplica o IP! Usa "Dispositivo Local" ou "Cliente Externo".
            let src_name = if let Some(name) = ip_to_name.get(&norm_src).or_else(|| ip_to_name.get(&src_ip)) {
                name.clone()
            } else if norm_src.starts_with("192.168.") || norm_src.starts_with("10.") || norm_src.starts_with("fe80:") || norm_src.starts_with("2804:27b0:a885:80a3:") {
                "Dispositivo Local (LAN)".to_string()
            } else {
                "Cliente Externo (WAN)".to_string()
            };

            // Nome de Destino:
            // 1. Se estiver mapeado na rede local, usa o nome do gateway/host local.
            // 2. Caso contrário, consulta o RdnsResolver (rDNS assíncrono + cache de domínios + ASNs).
            let dst_name = if let Some(name) = ip_to_name.get(&norm_dst).or_else(|| ip_to_name.get(&dst_ip)) {
                name.clone()
            } else {
                crate::services::RdnsResolver::resolve_or_guess(&norm_dst, dst_port)
            };

            let app_name = Self::guess_application(&proto, dst_port, &dst_name);
            let id = format!("{}_{}_{}_{}_{}", proto, norm_src, src_port, norm_dst, dst_port);

            let status = if state == "UNREPLIED" && packets_orig > 3 && packets_reply == 0 {
                FlowStatus::Bloqueado
            } else {
                FlowStatus::Permitido
            };

            let (country_code, country_flag) = Self::guess_country(&dst_ip);

            flows.push(LiveFlow {
                id,
                protocol: proto.to_uppercase(),
                state,
                src_ip: norm_src,
                src_port,
                dst_ip: norm_dst,
                dst_port,
                src_name,
                dst_name,
                app_name,
                bytes_orig,
                bytes_reply,
                packets_orig,
                packets_reply,
                rx_speed_bps: 0,
                tx_speed_bps: 0,
                status,
                country_code,
                country_flag,
                timestamp: now.clone(),
            });
        }

        flows
    }

    /// Identifica país e bandeira de um IP externo
    pub fn guess_country(ip: &str) -> (String, String) {
        if ip.starts_with("192.168.") || ip.starts_with("10.") || ip.starts_with("127.") || ip.starts_with("fe80:") {
            ("LAN".to_string(), "🏠".to_string())
        } else if ip.starts_with("2804:") || ip.starts_with("177.") || ip.starts_with("189.") || ip.starts_with("200.") || ip.starts_with("201.") || ip.starts_with("45.160.") {
            ("BR".to_string(), "🇧🇷".to_string())
        } else if ip.starts_with("2606:4700:") || ip.starts_with("104.") || ip.starts_with("172.67.") || ip == "1.1.1.1" || ip == "1.0.0.1" {
            ("US".to_string(), "🇺🇸".to_string())
        } else if ip.starts_with("142.250.") || ip.starts_with("172.217.") || ip.starts_with("34.") || ip.starts_with("2001:4860:") || ip == "8.8.8.8" || ip == "8.8.4.4" {
            ("US".to_string(), "🇺🇸".to_string())
        } else if ip.starts_with("157.240.") || ip.starts_with("31.13.") || ip.starts_with("2a03:2880:") {
            ("US".to_string(), "🇺🇸".to_string())
        } else if ip == "23.26.127.31" {
            ("US".to_string(), "🇺🇸".to_string())
        } else if ip.starts_with("2a02:") || ip.starts_with("2a01:") || ip.starts_with("51.") || ip.starts_with("185.") {
            ("EU".to_string(), "🇪🇺".to_string())
        } else {
            ("US".to_string(), "🌐".to_string())
        }
    }

    /// Faz parsing de /proc/net/arp com mapeamento inteligente e verificação de status online/offline
    pub fn parse_arp_and_hosts(
        arp_content: &str,
        ip_to_name: &HashMap<String, String>,
        mac_to_name: &HashMap<String, String>,
        ip_is_static: &HashMap<String, bool>,
        monthly_map: &HashMap<String, u64>,
        failed_macs: &std::collections::HashSet<String>,
    ) -> Vec<Device> {
        let mut devices = Vec::new();
        let now = chrono::Local::now().format("%H:%M:%S").to_string();

        for line in arp_content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 6 {
                let ip = parts[0].to_string();
                let flags = parts[2];
                let mac = parts[3].to_lowercase();
                let iface = parts[5].to_string();

                if ip == "IP" || !ip.contains('.') || mac == "00:00:00:00:00:00" || flags == "0x0" || mac.len() < 11 {
                    continue;
                }

                let hostname = mac_to_name
                    .get(&mac)
                    .or_else(|| ip_to_name.get(&ip))
                    .cloned()
                    .unwrap_or_else(|| format!("Dispositivo-{}", &mac[mac.len().saturating_sub(5)..]));

                let vendor = Device::guess_vendor(&mac, &hostname);
                let device_type = Device::guess_device_type(&hostname, &vendor);
                let is_static = ip_is_static.get(&ip).copied().unwrap_or(false);
                let ip_type = if is_static { "Estático".to_string() } else { "DHCP".to_string() };

                // Flag 0x2 significa ARP Completo. Se estiver em failed_macs, o aparelho entrou em modo avião ou desconectou
                let is_online = flags == "0x2" && !failed_macs.contains(&mac);

                // Ponto de Conexão Real (connected_to) e Tipo de Link
                let (connected_to, link) = if hostname.contains("Desktop") {
                    ("Roteador Quarto".to_string(), "GbE (1 Gbps - Roteador Quarto)".to_string())
                } else if hostname.contains("Roteador") {
                    ("NethSecurity Gateway".to_string(), "GbE (1 Gbps - eth1)".to_string())
                } else if hostname.contains("Sala") || hostname.contains("Alexa") {
                    if is_online {
                        ("Roteador Sala".to_string(), "Wi-Fi 5 GHz (AP Sala)".to_string())
                    } else {
                        ("Roteador Sala".to_string(), "Wi-Fi (Desconectado / Modo Avião)".to_string())
                    }
                } else if hostname.contains("Quarto") || hostname.contains("Ana") || hostname.contains("Alana") || hostname.contains("Aluisio") {
                    if is_online {
                        ("Roteador Quarto".to_string(), "Wi-Fi 5 GHz (AP Quarto)".to_string())
                    } else {
                        ("Roteador Quarto".to_string(), "Wi-Fi (Desconectado)".to_string())
                    }
                } else {
                    if is_online {
                        ("Roteador Sala".to_string(), "Wi-Fi (2.4/5 GHz)".to_string())
                    } else {
                        ("Roteador Sala".to_string(), "Wi-Fi (Desconectado / Modo Avião)".to_string())
                    }
                };

                let monthly_bytes = monthly_map.get(&mac).copied().unwrap_or(0);

                devices.push(Device {
                    ip,
                    mac,
                    hostname,
                    vendor,
                    device_type,
                    interface: iface,
                    link,
                    ip_type,
                    connected_to,
                    online: is_online,
                    blocked: false,
                    active_flows: 0,
                    rx_bytes: 0,
                    tx_bytes: 0,
                    monthly_bytes,
                    rx_speed_bps: 0,
                    tx_speed_bps: 0,
                    last_seen: now.clone(),
                });
            }
        }

        devices.sort_by(|a, b| b.monthly_bytes.cmp(&a.monthly_bytes));
        devices
    }

    #[allow(dead_code)]
    fn guess_service_name(ip: &str, port: u16) -> String {
        // 1. Detecção de domínios e IPs de IPTV Ricard Play (IPv4 e IPv6 compactado ou expandido)
        let is_ricpro = ip.contains("2606:4700:3035") 
            || ip.contains("2606:4700:3034") 
            || ip.contains("ac43:b84c") 
            || ip.contains("6815:2bbc")
            || ip == "172.67.184.76" 
            || ip == "104.21.43.188";

        let is_rictv = ip == "23.26.127.31";

        if is_ricpro {
            return "ricpro.top (IPTV Streaming)".to_string();
        } else if is_rictv {
            return "rictv.top (IPTV Aplicativos)".to_string();
        }

        // 2. Google / YouTube (IPv4 e IPv6 2001:4860)
        if ip.starts_with("2001:4860:") || ip.starts_with("142.250.") || ip.starts_with("172.217.") || ip.starts_with("34.54.") || ip == "8.8.8.8" || ip == "8.8.4.4" {
            if port == 443 {
                return "Google / YouTube Cloud".to_string();
            } else if port == 53 {
                return "Google Public DNS".to_string();
            } else {
                return "Google Services".to_string();
            }
        }

        // 3. Amazon AWS / Nuvem da Alexa (ex: 34.236.9.173, 52.*, 54.*)
        if ip.starts_with("34.236.") || ip.starts_with("34.192.") || ip.starts_with("52.") || ip.starts_with("54.") || ip.starts_with("18.") {
            if port == 443 {
                return "Amazon AWS (Alexa / Cloud)".to_string();
            } else {
                return "Amazon AWS Services".to_string();
            }
        }

        // 4. Cloudflare Edge / CDN (1.1.1.1, 162.159.*, 104.16-31.*, 2606:4700:*)
        if ip == "1.1.1.1" || ip == "1.0.0.1" {
            return "Cloudflare Public DNS".to_string();
        }
        if ip.starts_with("162.159.") || ip.starts_with("2606:4700:") || ip.starts_with("104.16.") || ip.starts_with("104.17.") || ip.starts_with("104.18.") || ip.starts_with("104.19.") || ip.starts_with("104.20.") || ip.starts_with("104.21.") || ip.starts_with("172.67.") || ip.starts_with("172.64.") {
            return "Cloudflare Edge (WARP / CDN)".to_string();
        }

        // 5. Meta / WhatsApp / Instagram
        if ip.starts_with("157.240.") || ip.starts_with("31.13.") || ip.starts_with("2a03:2880:") {
            return "Meta (WhatsApp / Instagram)".to_string();
        }

        // 6. Akamai / Linode Cloud (ex: 2604:9a00:*, 23.*)
        if ip.starts_with("2604:9a00:") {
            return "Linode / Akamai Cloud".to_string();
        }
        if ip.starts_with("2600:1400:") || ip.starts_with("23.") {
            return "Akamai CDN Network".to_string();
        }

        // 7. Servidores Dedicados / VPS Remotos conhecidos
        if ip == "82.38.28.209" {
            return "Servidor VPS Remoto (82.38.28.209)".to_string();
        }

        // 8. IPv6 da Rede Local / Provedor
        if ip.starts_with("2804:27b0:") {
            return "Dispositivo IPv6 LAN".to_string();
        }

        // 9. Portas padrão de serviços
        match port {
            53 => "DNS Consulta".to_string(),
            853 => "DNS Seguro (DoT)".to_string(),
            80 => "Web HTTP".to_string(),
            443 => "Web HTTPS (TLS)".to_string(),
            8443 => "NethSecurity HTTPS".to_string(),
            9090 => "NethSecurity Painel".to_string(),
            9443 => "Painel Web (9443)".to_string(),
            22 => "Terminal SSH".to_string(),
            123 => "NTP Sincronização".to_string(),
            1883 | 8883 => "MQTT Automação (IoT)".to_string(),
            5228 => "Google Play Services".to_string(),
            _ => ip.to_string(),
        }
    }

    fn guess_application(proto: &str, port: u16, dst_name: &str) -> String {
        let name = dst_name.to_lowercase();
        
        // Detecção Prioritária de IPTV (Ricard Play / Xtream)
        let iptv_ports = [8880, 8000, 8080, 2095, 2096, 2082, 2083, 2052, 2053, 25461];
        if name.contains("ricpro") || name.contains("rictv") || name.contains("playmax") || name.contains("iptv") || iptv_ports.contains(&port) {
            return "IPTV Streaming (Ricard Play)".to_string();
        } else if name.contains("whatsapp") {
            "WhatsApp".to_string()
        } else if name.contains("youtube") || name.contains("google") {
            "Google / YouTube".to_string()
        } else if name.contains("cloudflare") {
            "Cloudflare CDN".to_string()
        } else if name.contains("meta") || name.contains("instagram") {
            "Instagram / Meta".to_string()
        } else if port == 443 {
            "Tráfego Web HTTPS (TLS)".to_string()
        } else if port == 80 {
            "Web HTTP".to_string()
        } else if port == 53 || port == 853 {
            "Consulta DNS".to_string()
        } else if port == 8883 || port == 1883 || port == 6667 {
            "IoT / Smart Life (Tuya)".to_string()
        } else if port == 22 {
            "Acesso SSH Remoto".to_string()
        } else if proto == "udp" && port > 10000 {
            "Streaming / Voz (WebRTC)".to_string()
        } else {
            format!("{}/{}", proto.to_uppercase(), port)
        }
    }

    /// Calcula percentual de uso de CPU comparando jiffies ocupados vs totais e detecta número de cores
    pub fn parse_cpu_usage(prev: (u64, u64), stat_content: &str) -> (f64, (u64, u64), usize) {
        let mut cpu_cores = 0;
        let mut usage_pct = 0.0;
        let mut new_prev = prev;

        for line in stat_content.lines() {
            let line = line.trim();
            if line.starts_with("cpu") {
                let first_word = line.split_whitespace().next().unwrap_or("");
                if first_word.len() > 3 && first_word[3..].chars().all(|c| c.is_ascii_digit()) {
                    cpu_cores += 1;
                } else if first_word == "cpu" {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 8 {
                        let user: u64 = parts[1].parse().unwrap_or(0);
                        let nice: u64 = parts[2].parse().unwrap_or(0);
                        let system: u64 = parts[3].parse().unwrap_or(0);
                        let idle: u64 = parts[4].parse().unwrap_or(0);
                        let iowait: u64 = parts[5].parse().unwrap_or(0);
                        let irq: u64 = parts[6].parse().unwrap_or(0);
                        let softirq: u64 = parts[7].parse().unwrap_or(0);

                        let idle_time = idle + iowait;
                        let non_idle_time = user + nice + system + irq + softirq;
                        let total_time = idle_time + non_idle_time;

                        let (prev_idle, prev_total) = prev;
                        if prev_total > 0 && total_time > prev_total {
                            let total_diff = (total_time - prev_total) as f64;
                            let idle_diff = (idle_time.saturating_sub(prev_idle)) as f64;
                            usage_pct = ((total_diff - idle_diff) / total_diff * 100.0).clamp(0.0, 100.0);
                        }
                        new_prev = (idle_time, total_time);
                    }
                }
            }
        }

        if cpu_cores == 0 {
            cpu_cores = 1;
        }

        (usage_pct, new_prev, cpu_cores)
    }

    /// Processa /proc/meminfo para extrair RAM usada, total e %
    pub fn parse_memory(mem_content: &str) -> (u64, u64, f64) {
        let mut total_kb = 0;
        let mut avail_kb = 0;

        for line in mem_content.lines() {
            if line.starts_with("MemTotal:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    total_kb = parts[1].parse::<u64>().unwrap_or(0);
                }
            } else if line.starts_with("MemAvailable:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    avail_kb = parts[1].parse::<u64>().unwrap_or(0);
                }
            }
        }

        let total_mb = total_kb / 1024;
        let used_mb = (total_kb.saturating_sub(avail_kb)) / 1024;
        let used_pct = if total_mb > 0 {
            (used_mb as f64 / total_mb as f64) * 100.0
        } else {
            0.0
        };

        (used_mb, total_mb, used_pct)
    }

    /// Processa saída de 'df -k /mnt/data' para extrair espaço do SSD
    pub fn parse_disk(df_content: &str) -> (f64, f64, f64, f64) {
        for line in df_content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("Filesystem") {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 5 {
                let total_kb: f64 = parts[1].parse().unwrap_or(0.0);
                let used_kb: f64 = parts[2].parse().unwrap_or(0.0);
                let avail_kb: f64 = parts[3].parse().unwrap_or(0.0);

                if total_kb > 0.0 {
                    let total_gb = total_kb / 1024.0 / 1024.0;
                    let used_gb = used_kb / 1024.0 / 1024.0;
                    let free_gb = avail_kb / 1024.0 / 1024.0;
                    let used_pct = (used_gb / total_gb) * 100.0;
                    return (used_gb, total_gb, free_gb, used_pct);
                }
            }
        }
        (0.0, 0.0, 0.0, 0.0)
    }
}
