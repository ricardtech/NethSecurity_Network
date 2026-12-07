use std::sync::Arc;
use tokio::sync::RwLock;
use crate::config::{CollectorMode, Config};
use crate::models::security::{DpiAppFilter, GeoCountry};

pub struct ThreatService {
    config: Arc<Config>,
    blocked_countries: Arc<RwLock<Vec<String>>>,
}

impl ThreatService {
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            blocked_countries: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub const COUNTRIES_CATALOG: &'static [(&'static str, &'static str, &'static str)] = &[
        ("RU", "Rússia", "🇷🇺"),
        ("CN", "China", "🇨🇳"),
        ("IR", "Irã", "🇮🇷"),
        ("KP", "Coreia do Norte", "🇰🇵"),
        ("BY", "Belarus", "🇧🇾"),
        ("IN", "Índia", "🇮🇳"),
        ("US", "Estados Unidos", "🇺🇸"),
        ("BR", "Brasil", "🇧🇷"),
        ("DE", "Alemanha", "🇩🇪"),
        ("FR", "França", "🇫🇷"),
        ("GB", "Reino Unido", "🇬🇧"),
        ("NL", "Holanda", "🇳🇱"),
        ("UA", "Ucrânia", "🇺🇦"),
        ("IL", "Israel", "🇮🇱"),
        ("TR", "Turquia", "🇹🇷"),
        ("VN", "Vietnã", "🇻🇳"),
        ("ID", "Indonésia", "🇮🇩"),
        ("PK", "Paquistão", "🇵🇰"),
        ("SY", "Síria", "🇸🇾"),
        ("RO", "Romênia", "🇷🇴"),
        ("KR", "Coreia do Sul", "🇰🇷"),
        ("JP", "Japão", "🇯🇵"),
        ("AR", "Argentina", "🇦🇷"),
        ("CO", "Colômbia", "🇨🇴"),
    ];

    pub const DPI_APPS_CATALOG: &'static [(&'static str, &'static str, &'static str, &'static str)] = &[
        ("netify.tiktok", "TikTok", "Redes Sociais", "📱"),
        ("netify.instagram", "Instagram", "Redes Sociais", "📸"),
        ("netify.facebook", "Facebook", "Redes Sociais", "👥"),
        ("netify.twitter", "X (Twitter)", "Redes Sociais", "🐦"),
        ("netify.snapchat", "Snapchat", "Redes Sociais", "👻"),
        ("netify.youtube", "YouTube", "Streaming & Vídeo", "▶️"),
        ("netify.netflix", "Netflix", "Streaming & Vídeo", "🍿"),
        ("netify.amazon-prime", "Prime Video", "Streaming & Vídeo", "📺"),
        ("netify.twitch", "Twitch", "Jogos & Streaming", "🎮"),
        ("netify.whatsapp", "WhatsApp", "Mensageiros", "💬"),
        ("netify.telegram", "Telegram", "Mensageiros", "✈️"),
        ("netify.nordvpn", "NordVPN", "Anonimização & VPN", "🛡️"),
        ("DoH", "DNS sobre HTTPS (DoH)", "Segurança & Bypass", "🔒"),
        ("DoT", "DNS sobre TLS (DoT)", "Segurança & Bypass", "🔐"),
    ];

    pub async fn fetch_banip_countries(&self) -> Vec<GeoCountry> {
        let raw = self.exec_command("uci get banip.global.ban_country 2>/dev/null").await;
        let blocked_list: Vec<String> = raw
            .split_whitespace()
            .map(|s| s.to_uppercase())
            .collect();

        {
            let mut w = self.blocked_countries.write().await;
            *w = blocked_list.clone();
        }

        Self::COUNTRIES_CATALOG
            .iter()
            .map(|&(code, name, flag)| {
                let is_blocked = blocked_list.contains(&code.to_string());
                GeoCountry {
                    code: code.to_string(),
                    name: name.to_string(),
                    flag: flag.to_string(),
                    blocked: is_blocked,
                    threat_count: if is_blocked { 142 } else { 0 },
                }
            })
            .collect()
    }

    pub async fn toggle_country(&self, country_code: &str) -> Result<bool, String> {
        let trimmed = country_code.trim();
        if trimmed.len() != 2 || !trimmed.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err("Código de país inválido (esperado ISO-2)".to_string());
        }
        let code_lower = trimmed.to_ascii_lowercase();
        let is_blocked = {
            let r = self.blocked_countries.read().await;
            r.contains(&trimmed.to_ascii_uppercase())
        };

        let cmd = if is_blocked {
            format!("uci del_list banip.global.ban_country='{}'; uci commit banip; /etc/init.d/banip reload 2>/dev/null &", code_lower)
        } else {
            format!("uci add_list banip.global.ban_country='{}'; uci commit banip; /etc/init.d/banip reload 2>/dev/null &", code_lower)
        };

        self.exec_command(&cmd).await;
        self.fetch_banip_countries().await;
        Ok(!is_blocked)
    }

    pub async fn fetch_dpi_apps(&self) -> Vec<DpiAppFilter> {
        let py_cmd = r#"python3 -c "from euci import EUci; from nethsec import dpi; import json; e = EUci(); rules = dpi.list_rules(e); grps = dpi.list_appgroups(e).get('data', []); blocked_apps = []; [blocked_apps.extend(g.get('applications', [])) for r in rules if r.get('enabled') and r.get('action') == 'block' for g in grps if any(rg['id'] == g['id'] for rg in r.get('appgroups', []))]; print(json.dumps(blocked_apps))" 2>/dev/null"#;
        let raw = self.exec_command(py_cmd).await;
        let blocked_apps: Vec<String> = serde_json::from_str(raw.trim()).unwrap_or_default();

        Self::DPI_APPS_CATALOG
            .iter()
            .map(|&(id, name, category, icon)| {
                let is_blocked = blocked_apps.contains(&id.to_string());
                DpiAppFilter {
                    id: id.to_string(),
                    name: name.to_string(),
                    category: category.to_string(),
                    icon: icon.to_string(),
                    blocked: is_blocked,
                }
            })
            .collect()
    }

    pub async fn toggle_dpi_app(&self, app_id: &str) -> Result<bool, String> {
        let trimmed = app_id.trim();
        if !Self::DPI_APPS_CATALOG.iter().any(|&(id, _, _, _)| id == trimmed) {
            return Err("Aplicativo DPI inválido".to_string());
        }
        let active = self.fetch_dpi_apps().await;
        let is_currently_blocked = active.iter().find(|a| a.id == trimmed).map(|a| a.blocked).unwrap_or(false);
        let action = if is_currently_blocked { "unblock" } else { "block" };

        let py_cmd = format!(
            r#"python3 -c "from euci import EUci; from nethsec import dpi; app_id = '{}'; action = '{}'; e = EUci(); rules = dpi.list_rules(e); grps = dpi.list_appgroups(e).get('data', []); target_grp = next((g for g in grps if app_id in g.get('applications', [])), None); [dpi.delete_rule(e, r['id']) for r in rules if target_grp and any(rg['id'] == target_grp['id'] for rg in r.get('appgroups', []))]; [dpi.delete_appgroup(e, target_grp['id']) if target_grp else None]; [dpi.add_rule(e, f'Bloquear {{app_id}}', True, 'block', [], [dpi.add_appgroup(e, f'unifi_{{app_id}}', [app_id], [], [], [])], 'top') if action == 'block' else None]" 2>/dev/null"#,
            trimmed, action
        );

        self.exec_command(&py_cmd).await;
        Ok(!is_currently_blocked)
    }

    async fn exec_command(&self, cmd: &str) -> String {
        match self.config.mode {
            CollectorMode::Local => {
                tokio::process::Command::new("sh")
                    .arg("-c")
                    .arg(cmd)
                    .output()
                    .await
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default()
            }
            CollectorMode::Ssh => {
                tokio::process::Command::new("ssh")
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
                    .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                    .unwrap_or_default()
            }
        }
    }
}
