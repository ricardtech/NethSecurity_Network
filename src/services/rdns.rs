use dashmap::DashMap;
use std::net::IpAddr;
use std::sync::LazyLock;

/// Cache Global Thread-Safe de DNS Reverso e Mapeamento de Domínios
/// `Some(nome)` = resolvido; `None` = em andamento ou sem PTR (evita loop infinito de rDNS)
static RDNS_CACHE: LazyLock<DashMap<String, Option<String>>> = LazyLock::new(DashMap::new);

pub struct RdnsResolver;

impl RdnsResolver {
    /// Obtém o domínio/link amigável de um IP externo.
    /// Se já estiver no cache, retorna imediatamente.
    /// Caso contrário, dispara uma resolução assíncrona de PTR uma única vez e retorna a melhor estimativa.
    pub fn resolve_or_guess(ip_str: &str, port: u16) -> String {
        let clean_ip = if let Ok(addr) = ip_str.parse::<IpAddr>() {
            addr.to_string()
        } else {
            ip_str.to_string()
        };

        // 1. Verificar se já temos no cache (resolvido, pendente ou falha)
        if let Some(entry) = RDNS_CACHE.get(&clean_ip) {
            if let Some(resolved) = entry.value() {
                return resolved.clone();
            }
            return Self::fallback_label(port);
        }

        // 2. Mapeamentos rápidos conhecidos por blocos de IP / ASNs
        if let Some(known) = Self::match_known_asn_or_cloud(&clean_ip) {
            if RDNS_CACHE.len() < 20_000 {
                RDNS_CACHE.insert(clean_ip, Some(known.clone()));
            }
            return known;
        }

        // 3. Se for IP privado / LAN / Loopback ou prefixo do provedor local
        if clean_ip.starts_with("192.168.")
            || clean_ip.starts_with("10.")
            || clean_ip.starts_with("127.")
            || clean_ip.starts_with("fe80:")
            || clean_ip.starts_with("2804:27b0:")
        {
            return "Rede Local / Provedor (LAN)".to_string();
        }

        // 4. Marca imediatamente como pendente antes de disparar spawn_blocking (evita avalanche de threads/DNS)
        if RDNS_CACHE.len() >= 20_000 {
            RDNS_CACHE.clear();
        }
        let mut should_spawn = false;
        RDNS_CACHE.entry(clean_ip.clone()).or_insert_with(|| {
            should_spawn = true;
            None
        });

        if should_spawn {
            let ip_to_resolve = clean_ip;
            tokio::task::spawn_blocking(move || {
                if let Ok(addr) = ip_to_resolve.parse::<IpAddr>() {
                    if let Ok(hostname) = dns_lookup::lookup_addr(&addr) {
                        let friendly_name = Self::clean_hostname(&hostname, &ip_to_resolve);
                        RDNS_CACHE.insert(ip_to_resolve, Some(friendly_name));
                    }
                }
            });
        }

        // 5. Enquanto a consulta rDNS corre em segundo plano, retorna a identificação amigável do serviço
        Self::fallback_label(port)
    }

    fn fallback_label(port: u16) -> String {
        match port {
            443 => "Web HTTPS (TLS)".to_string(),
            80 => "Web HTTP".to_string(),
            53 => "DNS Query".to_string(),
            853 => "DNS Seguro (DoT)".to_string(),
            22 => "SSH Terminal".to_string(),
            0 => "ICMP / Sinalização de Rede".to_string(),
            _ => format!("Serviço Remoto (Porta {})", port),
        }
    }

    /// Limpa e extrai o nome de domínio mais amigável a partir do PTR retornado
    fn clean_hostname(hostname: &str, original_ip: &str) -> String {
        let h = hostname.trim().trim_end_matches('.').to_lowercase();

        // Se o PTR for apenas o próprio IP invertido (arpa) ou igual ao IP
        if h.ends_with(".in-addr.arpa") || h.ends_with(".ip6.arpa") || h == original_ip {
            return original_ip.to_string();
        }

        // Casos especiais de grandes provedores com hostnames longos
        if h.contains("globo.com") {
            return "globo.com".to_string();
        }
        if h.contains("telegram.org") || h.contains("telegram") {
            return "telegram.org".to_string();
        }
        if h.contains("1e100.net") || h.contains("google.com") || h.contains("googleusercontent.com") {
            return "google.com".to_string();
        }
        if h.contains("cloudflare.com") || h.contains("cloudflare") {
            return "cloudflare.com".to_string();
        }
        if h.contains("frontiernet.net") {
            return "frontiernet.net".to_string();
        }
        if h.contains("linodeusercontent.com") || h.contains("linode.com") {
            return "linode.com".to_string();
        }
        if h.contains("akamaitechnologies.com") || h.contains("akamai.net") {
            return "akamai.net".to_string();
        }
        if h.contains("amazon.com") || h.contains("amazonaws.com") {
            return "aws.amazon.com".to_string();
        }
        if h.contains("netflix.com") || h.contains("nflxvideo.net") {
            return "netflix.com".to_string();
        }

        // Tenta extrair os 2 últimos níveis de domínio (ex: servidor.site.com -> site.com)
        let parts: Vec<&str> = h.split('.').collect();
        if parts.len() >= 2 {
            let last = parts[parts.len() - 1];
            let second_last = parts[parts.len() - 2];
            
            // Domínios com sufixo de país (ex: .com.br, .gov.br, .net.br)
            if parts.len() >= 3 && (last == "br" || last == "uk" || last == "ar" || last == "jp") {
                let third_last = parts[parts.len() - 3];
                format!("{}.{}.{}", third_last, second_last, last)
            } else {
                format!("{}.{}", second_last, last)
            }
        } else {
            h
        }
    }

    /// Reconhece ASNs e nuvens conhecidas de primeira grandeza
    fn match_known_asn_or_cloud(ip: &str) -> Option<String> {
        // IPTV Ricard Play
        if ip.contains("2606:4700:3035") 
            || ip.contains("2606:4700:3034") 
            || ip.contains("ac43:b84c") 
            || ip.contains("6815:2bbc")
            || ip == "172.67.184.76" 
            || ip == "104.21.43.188" 
        {
            return Some("ricpro.top (IPTV Streaming)".to_string());
        }
        if ip == "23.26.127.31" {
            return Some("rictv.top (IPTV Apps)".to_string());
        }

        // Grupo Globo (AS28573 - 186.192.80.0/20 e 45.160.0.0/20)
        if ip.starts_with("186.192.") || ip.starts_with("45.160.") {
            return Some("globo.com (Grupo Globo)".to_string());
        }

        // Telegram Messenger (AS62041 - 2001:67c:4e8::, 149.154.160.0/20, 91.108.4.0/22)
        if ip.starts_with("2001:67c:4e8:") 
            || ip.starts_with("2001:067c:04e8:") 
            || ip.starts_with("149.154.") 
            || ip.starts_with("91.108.") 
        {
            return Some("telegram.org (Telegram Messenger)".to_string());
        }

        // Google / YouTube
        if ip.starts_with("2001:4860:") || ip.starts_with("142.250.") || ip.starts_with("172.217.") || ip == "8.8.8.8" || ip == "8.8.4.4" {
            return Some("google.com / youtube.com".to_string());
        }

        // Cloudflare
        if ip == "1.1.1.1" || ip == "1.0.0.1" || ip.starts_with("162.159.") || ip.starts_with("2606:4700:") {
            return Some("cloudflare.com (WARP / CDN)".to_string());
        }

        // Amazon AWS (Alexa / Cloud)
        if ip.starts_with("34.236.") || ip.starts_with("34.192.") || ip.starts_with("52.") || ip.starts_with("54.") || ip.starts_with("18.") {
            return Some("aws.amazon.com (Alexa / AWS)".to_string());
        }

        // Meta / WhatsApp / Instagram
        if ip.starts_with("157.240.") || ip.starts_with("31.13.") || ip.starts_with("2a03:2880:") {
            return Some("whatsapp.com / instagram.com".to_string());
        }

        // Servidor Remoto / VPS
        if ip == "82.38.28.209" {
            return Some("Servidor Remoto (82.38.28.209)".to_string());
        }

        None
    }
}
