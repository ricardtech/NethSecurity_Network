use std::collections::HashMap;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{error, info};
use chrono::{Datelike, Timelike};

use crate::collectors::parser::Parsers;
use crate::config::{CollectorMode, Config};
use crate::models::SystemStats;
use crate::state::AppState;

pub struct CollectorRunner {
    config: Arc<Config>,
    state: Arc<AppState>,
}

impl CollectorRunner {
    pub fn new(config: Arc<Config>, state: Arc<AppState>) -> Self {
        Self { config, state }
    }

    pub async fn run(self: Arc<Self>) {
        info!("Iniciando coletor no modo: {:?}", self.config.mode);

        let mut prev_flows_map: HashMap<String, (u64, u64)> = HashMap::new();
        let mut prev_wan_rx: u64 = 0;
        let mut prev_wan_tx: u64 = 0;
        let mut prev_cpu: (u64, u64) = (0, 0);
        let mut prev_time = tokio::time::Instant::now();

        loop {
            let start = tokio::time::Instant::now();
            match self.fetch_raw_data().await {
                Ok(raw) => {
                    let now = tokio::time::Instant::now();
                    let dt = now.duration_since(prev_time).as_secs_f64().max(0.1);
                    prev_time = now;

                    // 0. Processar métricas de hardware do firewall
                    let (cpu_usage_pct, new_cpu, cpu_cores) = Parsers::parse_cpu_usage(prev_cpu, &raw.proc_stat);
                    prev_cpu = new_cpu;
                    let (mem_used_mb, mem_total_mb, mem_used_pct) = Parsers::parse_memory(&raw.proc_meminfo);
                    let (disk_used_gb, disk_total_gb, disk_free_gb, disk_used_pct) = Parsers::parse_disk(&raw.df_data);

                    // 1. Processar nomes de dispositivos e tabela de vizinhos IPv4 + IPv6
                    let (ip_to_name, mac_to_name, ip_is_static, ip_to_mac, failed_macs) = Parsers::parse_device_names(
                        &raw.leases,
                        &raw.uci,
                        &raw.hosts,
                        &raw.ip6_neigh,
                        &raw.arp,
                    );

                    // 2. Processar consumo acumulado do mês (VictoriaMetrics com fallback para SQLite)
                    let (monthly_map, db_down, db_up) = Parsers::parse_monthly_db(&raw.db_usage);
                    let vm_down = Parsers::parse_vm_bytes(&raw.vm_rx);
                    let vm_up = Parsers::parse_vm_bytes(&raw.vm_tx);

                    let monthly_down = if vm_down > 0 { vm_down } else { db_down };
                    let monthly_up = if vm_up > 0 { vm_up } else { db_up };

                    // 3. Processar dispositivos com nomes reais e dados mensais
                    let devices = Parsers::parse_arp_and_hosts(
                        &raw.arp,
                        &ip_to_name,
                        &mac_to_name,
                        &ip_is_static,
                        &monthly_map,
                        &failed_macs,
                    );

                    // 4. Processar Live Flows
                    let mut flows = Parsers::parse_conntrack(&raw.conntrack, &ip_to_name);

                    // Calcular velocidades de tráfego instantâneas de cada conexão
                    let mut new_prev_map = HashMap::new();
                    for f in flows.iter_mut() {
                        let total_rx = f.bytes_reply;
                        let total_tx = f.bytes_orig;

                        if let Some(&(prev_rx, prev_tx)) = prev_flows_map.get(&f.id) {
                            if total_rx >= prev_rx {
                                f.rx_speed_bps = (((total_rx - prev_rx) as f64 / dt) * 8.0) as u64;
                            }
                            if total_tx >= prev_tx {
                                f.tx_speed_bps = (((total_tx - prev_tx) as f64 / dt) * 8.0) as u64;
                            }
                        }

                        new_prev_map.insert(f.id.clone(), (total_rx, total_tx));
                    }
                    prev_flows_map = new_prev_map;

                    // Ordenar fluxos pelos mais ativos
                    flows.sort_by(|a, b| {
                        let total_a = a.rx_speed_bps + a.tx_speed_bps;
                        let total_b = b.rx_speed_bps + b.tx_speed_bps;
                        total_b.cmp(&total_a)
                    });

                    // 5. Atualizar dispositivos com a taxa em tempo real somando IPv4 e IPv6
                    let mut updated_devices = devices;
                    for d in updated_devices.iter_mut() {
                        // Se o dispositivo estiver offline (ex: em modo avião ou sem ARP ativo), zera tudo
                        if !d.online {
                            d.rx_speed_bps = 0;
                            d.tx_speed_bps = 0;
                            d.active_flows = 0;
                            continue;
                        }

                        let mut dev_rx_bps = 0;
                        let mut dev_tx_bps = 0;
                        let mut dev_flows = 0;
                        for f in &flows {
                            let norm_src = Parsers::normalize_ip(&f.src_ip);
                            let norm_dst = Parsers::normalize_ip(&f.dst_ip);

                            // Vincula pelo IP direto ou pelo MAC mapeado para IPv6/IPv4
                            let matches = f.src_ip == d.ip
                                || norm_src == d.ip
                                || ip_to_mac.get(&norm_src).map(|m| m == &d.mac).unwrap_or(false)
                                || ip_to_mac.get(&f.src_ip).map(|m| m == &d.mac).unwrap_or(false)
                                || ip_to_mac.get(&norm_dst).map(|m| m == &d.mac).unwrap_or(false)
                                || ip_to_mac.get(&f.dst_ip).map(|m| m == &d.mac).unwrap_or(false);

                            if matches {
                                // Só soma tráfego se a conexão estiver ativa com pacotes originais ou estabelecida
                                if f.state != "TIME_WAIT" && f.state != "CLOSE" {
                                    dev_rx_bps += f.rx_speed_bps;
                                    dev_tx_bps += f.tx_speed_bps;
                                    dev_flows += 1;
                                }
                            }
                        }
                        d.rx_speed_bps = dev_rx_bps;
                        d.tx_speed_bps = dev_tx_bps;
                        d.active_flows = dev_flows;
                    }

                    // 6. Calcular velocidade real da WAN a partir de /proc/net/dev (pppoe-wan / eth0)
                    let (curr_wan_rx, curr_wan_tx) = Parsers::parse_wan_traffic(&raw.dev);
                    let wan_rx_bps = if prev_wan_rx > 0 && curr_wan_rx >= prev_wan_rx {
                        (((curr_wan_rx - prev_wan_rx) as f64 / dt) * 8.0) as u64
                    } else {
                        updated_devices.iter().map(|d| d.rx_speed_bps).sum()
                    };

                    let wan_tx_bps = if prev_wan_tx > 0 && curr_wan_tx >= prev_wan_tx {
                        (((curr_wan_tx - prev_wan_tx) as f64 / dt) * 8.0) as u64
                    } else {
                        updated_devices.iter().map(|d| d.tx_speed_bps).sum()
                    };

                    prev_wan_rx = curr_wan_rx;
                    prev_wan_tx = curr_wan_tx;

                    // Mês atual em português
                    let local_now = chrono::Local::now();
                    let month_name = match local_now.month() {
                        1 => "Janeiro",
                        2 => "Fevereiro",
                        3 => "Março",
                        4 => "Abril",
                        5 => "Maio",
                        6 => "Junho",
                        7 => "Julho",
                        8 => "Agosto",
                        9 => "Setembro",
                        10 => "Outubro",
                        11 => "Novembro",
                        12 => "Dezembro",
                        _ => "Mês Atual",
                    }.to_string();

                    // 7. Montar SystemStats com dados 100% reais do firewall
                    let stats = SystemStats {
                        hostname: if !raw.hostname.trim().is_empty() {
                            raw.hostname.trim().to_string()
                        } else {
                            "home.ricardtech.top".to_string()
                        },
                        gateway_ip: if self.config.mode == CollectorMode::Ssh {
                            self.config.ssh_target.split('@').last().unwrap_or("192.168.16.1").to_string()
                        } else {
                            "127.0.0.1".to_string()
                        },
                        uptime: raw.uptime.trim().to_string(),
                        wan_download_bps: wan_rx_bps,
                        wan_upload_bps: wan_tx_bps,
                        monthly_download_bytes: monthly_down,
                        monthly_upload_bytes: monthly_up,
                        current_month_name: month_name,
                        total_active_flows: flows.len(),
                        total_devices_online: updated_devices.len(),
                        total_devices_registered: updated_devices.len(),
                        total_blocked_today: 0,
                        cpu_usage_pct: (cpu_usage_pct * 10.0).round() / 10.0,
                        cpu_cores,
                        memory_used_mb: mem_used_mb,
                        memory_total_mb: mem_total_mb,
                        memory_used_pct: (mem_used_pct * 10.0).round() / 10.0,
                        disk_used_gb: (disk_used_gb * 10.0).round() / 10.0,
                        disk_total_gb: (disk_total_gb * 10.0).round() / 10.0,
                        disk_free_gb: (disk_free_gb * 10.0).round() / 10.0,
                        disk_used_pct: (disk_used_pct * 10.0).round() / 10.0,
                        cpu_load_avg: raw.uptime.split("load average:").nth(1).unwrap_or("0.05, 0.05, 0.06").trim().to_string(),
                        cpu_temp_c: (raw.cpu_temp_c * 10.0).round() / 10.0,
                        disk_temp_c: (raw.disk_temp_c * 10.0).round() / 10.0,
                    };

                    // Atualizar estado global
                    self.state.update_data(flows, updated_devices, stats);
                }
                Err(e) => {
                    error!("Erro coletando métricas da rede: {}", e);
                }
            }

            let elapsed = start.elapsed();
            if elapsed < Duration::from_millis(self.config.poll_interval_ms) {
                sleep(Duration::from_millis(self.config.poll_interval_ms) - elapsed).await;
            }
        }
    }

    async fn fetch_raw_data(&self) -> Result<RawMetrics, String> {
        match self.config.mode {
            CollectorMode::Local => {
                let conntrack = tokio::fs::read_to_string("/proc/net/nf_conntrack")
                    .await
                    .unwrap_or_default();
                let arp = tokio::fs::read_to_string("/proc/net/arp")
                    .await
                    .unwrap_or_default();
                let ip6_neigh = tokio::process::Command::new("ip")
                    .args(["-6", "neigh", "show"])
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();
                let leases = tokio::fs::read_to_string("/mnt/data/dnsmasq/dhcp.leases")
                    .await
                    .unwrap_or_default();
                let uci = tokio::process::Command::new("uci")
                    .args(["show", "dhcp"])
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();
                let hosts = tokio::process::Command::new("sh")
                    .args(["-c", "cat /tmp/hosts/* 2>/dev/null"])
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();
                let db_usage = tokio::process::Command::new("sqlite3")
                    .args([
                        "/mnt/data/dpireport_persistent/stats.db",
                        "SELECT s.local_mac, SUM(s.local_bytes + s.other_bytes) FROM aggregator_stats s JOIN aggregator_batches b ON s.batch_id = b.id WHERE b.log_time_end >= strftime('%s', date('now', 'start of month')) GROUP BY s.local_mac; SELECT '__total_wan__', SUM(s.other_bytes), SUM(s.local_bytes) FROM aggregator_stats s JOIN aggregator_batches b ON s.batch_id = b.id WHERE b.log_time_end >= strftime('%s', date('now', 'start of month'));",
                    ])
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();
                let dev = tokio::fs::read_to_string("/proc/net/dev")
                    .await
                    .unwrap_or_default();
                let uptime = tokio::process::Command::new("uptime")
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();
                let proc_stat = tokio::fs::read_to_string("/proc/stat")
                    .await
                    .unwrap_or_default();
                let proc_meminfo = tokio::fs::read_to_string("/proc/meminfo")
                    .await
                    .unwrap_or_default();
                let df_data = tokio::process::Command::new("df")
                    .args(["-k", "/mnt/data"])
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();
                let hostname = tokio::fs::read_to_string("/proc/sys/kernel/hostname")
                    .await
                    .unwrap_or_default();

                let now = chrono::Local::now();
                let day = now.day() as i64;
                let hour = now.hour() as i64;
                let min = now.minute() as i64;
                let sec = now.second() as i64;
                let secs_in_month = ((day - 1) * 86400 + hour * 3600 + min * 60 + sec).max(60);

                let vm_rx = tokio::process::Command::new("curl")
                    .args([
                        "-s",
                        "-m",
                        "2",
                        "-G",
                        "http://127.0.0.1:8428/api/v1/query",
                        "--data-urlencode",
                        &format!("query=increase(net_bytes_recv{{interface=~\"pppoe-wan|eth0\"}}[{secs_in_month}s])"),
                    ])
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();

                let vm_tx = tokio::process::Command::new("curl")
                    .args([
                        "-s",
                        "-m",
                        "2",
                        "-G",
                        "http://127.0.0.1:8428/api/v1/query",
                        "--data-urlencode",
                        &format!("query=increase(net_bytes_sent{{interface=~\"pppoe-wan|eth0\"}}[{secs_in_month}s])"),
                    ])
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default();

                let (cpu_temp_c, disk_temp_c) = read_temperatures_local().await;

                Ok(RawMetrics {
                    conntrack,
                    arp,
                    ip6_neigh,
                    leases,
                    uci,
                    hosts,
                    db_usage,
                    dev,
                    uptime,
                    proc_stat,
                    proc_meminfo,
                    df_data,
                    hostname,
                    vm_rx,
                    vm_tx,
                    cpu_temp_c,
                    disk_temp_c,
                })
            }
            CollectorMode::Ssh => {
                let cmd = "cat /proc/net/nf_conntrack 2>/dev/null; echo '===ARP==='; cat /proc/net/arp 2>/dev/null; echo '===IP6NEIGH==='; ip -6 neigh show 2>/dev/null; echo '===LEASES==='; cat /mnt/data/dnsmasq/dhcp.leases 2>/dev/null; echo '===UCI==='; uci show dhcp 2>/dev/null | grep -E '\\.name|\\.ip|\\.mac'; echo '===HOSTS==='; cat /tmp/hosts/* 2>/dev/null; echo '===DB==='; sqlite3 /mnt/data/dpireport_persistent/stats.db \"SELECT s.local_mac, SUM(s.local_bytes + s.other_bytes) FROM aggregator_stats s JOIN aggregator_batches b ON s.batch_id = b.id WHERE b.log_time_end >= strftime('%s', date('now', 'start of month')) GROUP BY s.local_mac; SELECT '__total_wan__', SUM(s.other_bytes), SUM(s.local_bytes) FROM aggregator_stats s JOIN aggregator_batches b ON s.batch_id = b.id WHERE b.log_time_end >= strftime('%s', date('now', 'start of month'));\" 2>/dev/null; echo '===DEV==='; cat /proc/net/dev 2>/dev/null; echo '===UPTIME==='; uptime; echo '===STAT==='; cat /proc/stat 2>/dev/null | grep '^cpu'; echo '===MEM==='; cat /proc/meminfo 2>/dev/null; echo '===DF==='; df -k /mnt/data 2>/dev/null || df -k /; echo '===HOSTNAME==='; cat /proc/sys/kernel/hostname 2>/dev/null; d=$(date +%d); h=$(date +%H); m=$(date +%M); s=$(date +%S); SECS=$(( (10#$d - 1)*86400 + 10#$h*3600 + 10#$m*60 + 10#$s )); [ $SECS -lt 60 ] && SECS=60; echo '===VM_RX==='; curl -s -m 2 -G 'http://127.0.0.1:8428/api/v1/query' --data-urlencode \"query=increase(net_bytes_recv{interface=~\\\"pppoe-wan|eth0\\\"}[${SECS}s])\" 2>/dev/null; echo '===VM_TX==='; curl -s -m 2 -G 'http://127.0.0.1:8428/api/v1/query' --data-urlencode \"query=increase(net_bytes_sent{interface=~\\\"pppoe-wan|eth0\\\"}[${SECS}s])\" 2>/dev/null";
                let output = tokio::process::Command::new("ssh")
                    .args([
                        "-o",
                        "BatchMode=yes",
                        "-o",
                        "ConnectTimeout=3",
                        &self.config.ssh_target,
                        cmd,
                    ])
                    .output()
                    .await
                    .map_err(|e| format!("Falha ao executar SSH: {}", e))?;

                if !output.status.success() {
                    return Err(format!(
                        "Comando SSH retornou código de erro: {:?}",
                        output.status.code()
                    ));
                }

                let full_text = String::from_utf8_lossy(&output.stdout);
                
                let parts: Vec<&str> = full_text.split("===ARP===").collect();
                let conntrack = parts.first().unwrap_or(&"").to_string();

                let rest1 = parts.get(1).unwrap_or(&"");
                let parts2: Vec<&str> = rest1.split("===IP6NEIGH===").collect();
                let arp = parts2.first().unwrap_or(&"").to_string();

                let rest2 = parts2.get(1).unwrap_or(&"");
                let parts3: Vec<&str> = rest2.split("===LEASES===").collect();
                let ip6_neigh = parts3.first().unwrap_or(&"").to_string();

                let rest3 = parts3.get(1).unwrap_or(&"");
                let parts4: Vec<&str> = rest3.split("===UCI===").collect();
                let leases = parts4.first().unwrap_or(&"").to_string();

                let rest4 = parts4.get(1).unwrap_or(&"");
                let parts5: Vec<&str> = rest4.split("===HOSTS===").collect();
                let uci = parts5.first().unwrap_or(&"").to_string();

                let rest5 = parts5.get(1).unwrap_or(&"");
                let parts6: Vec<&str> = rest5.split("===DB===").collect();
                let hosts = parts6.first().unwrap_or(&"").to_string();

                let rest6 = parts6.get(1).unwrap_or(&"");
                let parts7: Vec<&str> = rest6.split("===DEV===").collect();
                let db_usage = parts7.first().unwrap_or(&"").to_string();

                let rest7 = parts7.get(1).unwrap_or(&"");
                let parts8: Vec<&str> = rest7.split("===UPTIME===").collect();
                let dev = parts8.first().unwrap_or(&"").to_string();
                
                let rest8 = parts8.get(1).unwrap_or(&"");
                let parts9: Vec<&str> = rest8.split("===STAT===").collect();
                let uptime = parts9.first().unwrap_or(&"").to_string();

                let rest9 = parts9.get(1).unwrap_or(&"");
                let parts10: Vec<&str> = rest9.split("===MEM===").collect();
                let proc_stat = parts10.first().unwrap_or(&"").to_string();

                let rest10 = parts10.get(1).unwrap_or(&"");
                let parts11: Vec<&str> = rest10.split("===DF===").collect();
                let proc_meminfo = parts11.first().unwrap_or(&"").to_string();

                let rest11 = parts11.get(1).unwrap_or(&"");
                let parts12: Vec<&str> = rest11.split("===HOSTNAME===").collect();
                let df_data = parts12.first().unwrap_or(&"").to_string();
                
                let rest12 = parts12.get(1).unwrap_or(&"");
                let parts13: Vec<&str> = rest12.split("===VM_RX===").collect();
                let hostname = parts13.first().unwrap_or(&"").to_string();

                let rest13 = parts13.get(1).unwrap_or(&"");
                let parts14: Vec<&str> = rest13.split("===VM_TX===").collect();
                let vm_rx = parts14.first().unwrap_or(&"").to_string();
                let vm_tx = parts14.get(1).unwrap_or(&"").to_string();

                let (cpu_temp_c, disk_temp_c) = read_temperatures_local().await;

                Ok(RawMetrics {
                    conntrack,
                    arp,
                    ip6_neigh,
                    leases,
                    uci,
                    hosts,
                    db_usage,
                    dev,
                    uptime,
                    proc_stat,
                    proc_meminfo,
                    df_data,
                    hostname,
                    vm_rx,
                    vm_tx,
                    cpu_temp_c,
                    disk_temp_c,
                })
            }
        }
    }
}

pub struct RawMetrics {
    pub conntrack: String,
    pub arp: String,
    pub ip6_neigh: String,
    pub leases: String,
    pub uci: String,
    pub hosts: String,
    pub db_usage: String,
    pub dev: String,
    pub uptime: String,
    pub proc_stat: String,
    pub proc_meminfo: String,
    pub df_data: String,
    pub hostname: String,
    pub vm_rx: String,
    pub vm_tx: String,
    pub cpu_temp_c: f64,
    pub disk_temp_c: f64,
}

async fn read_temperatures_local() -> (f64, f64) {
    let mut cpu_temp = 0.0;
    let mut ssd_temp = 0.0;

    if let Ok(mut entries) = tokio::fs::read_dir("/sys/class/hwmon").await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            let path = entry.path();
            if let Ok(name) = tokio::fs::read_to_string(path.join("name")).await {
                let name = name.trim().to_lowercase();
                if (name.contains("coretemp") || name.contains("k10temp") || name.contains("cpu")) && cpu_temp == 0.0 {
                    if let Ok(val_str) = tokio::fs::read_to_string(path.join("temp1_input")).await {
                        if let Ok(val) = val_str.trim().parse::<f64>() {
                            cpu_temp = if val > 1000.0 { val / 1000.0 } else { val };
                        }
                    }
                } else if name.contains("nvme") && ssd_temp == 0.0 {
                    if let Ok(val_str) = tokio::fs::read_to_string(path.join("temp1_input")).await {
                        if let Ok(val) = val_str.trim().parse::<f64>() {
                            ssd_temp = if val > 1000.0 { val / 1000.0 } else { val };
                        }
                    }
                }
            }
        }
    }

    if cpu_temp == 0.0 {
        if let Ok(val_str) = tokio::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp").await {
            if let Ok(val) = val_str.trim().parse::<f64>() {
                cpu_temp = if val > 1000.0 { val / 1000.0 } else { val };
            }
        }
    }

    (cpu_temp, ssd_temp)
}

