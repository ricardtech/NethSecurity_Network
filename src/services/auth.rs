use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use chrono::{DateTime, Duration, Utc};
use dashmap::DashMap;
use rand::{distributions::Alphanumeric, Rng};
use sha2::{Digest, Sha256};
use tracing::{info, warn};

#[derive(Clone, Debug)]
pub struct SessionInfo {
    pub username: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct AuthService {
    config_path: PathBuf,
    sessions: Arc<DashMap<String, SessionInfo>>,
}

impl AuthService {
    pub fn new() -> Self {
        let config_path = Self::find_or_create_config();
        let sessions = Arc::new(DashMap::new());

        let service = Self {
            config_path,
            sessions,
        };

        service.ensure_config_exists();
        service
    }

    fn find_or_create_config() -> PathBuf {
        let etc_path = Path::new("/etc/nethsecurity_network.conf");
        if etc_path.exists() {
            return etc_path.to_path_buf();
        }

        // Se pudermos escrever em /etc, usamos /etc/nethsecurity_network.conf
        if Path::new("/etc").is_dir() {
            if let Ok(file) = fs::OpenOptions::new()
                .create(true)
                .write(true)
                .open(etc_path)
            {
                drop(file);
                return etc_path.to_path_buf();
            }
        }

        // Fallback para arquivo local no diretório da aplicação
        PathBuf::from("nethsecurity_network.conf")
    }

    fn ensure_config_exists(&self) {
        if !self.config_path.exists() {
            let default_content = "# Arquivo de Configuração de Autenticação do NethSecurity Network\n\
                AUTH_USER=admin\n\
                AUTH_PASSWORD=admin\n";
            if let Err(e) = fs::write(&self.config_path, default_content) {
                warn!("Não foi possível criar config inicial em {:?}: {}", self.config_path, e);
            } else {
                info!("Arquivo de credenciais criado em {:?}", self.config_path);
            }
        }
    }

    pub fn get_credentials(&self) -> (String, String) {
        let mut user = "admin".to_string();
        let mut pass = "admin".to_string();

        if let Ok(content) = fs::read_to_string(&self.config_path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with('#') || trimmed.is_empty() {
                    continue;
                }
                if let Some((k, v)) = trimmed.split_once('=') {
                    let key = k.trim();
                    let val = v.trim().trim_matches('"').trim_matches('\'');
                    if key == "AUTH_USER" {
                        user = val.to_string();
                    } else if key == "AUTH_PASSWORD" {
                        pass = val.to_string();
                    }
                }
            }
        }

        (user, pass)
    }

    fn hash_password(password: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    pub fn login(&self, input_user: &str, input_pass: &str) -> Result<String, &'static str> {
        let (expected_user, expected_pass) = self.get_credentials();

        let user_matches = input_user == expected_user;
        let pass_matches = input_pass == expected_pass 
            || Self::hash_password(input_pass) == expected_pass;

        if !user_matches || !pass_matches {
            return Err("Usuário ou senha incorretos");
        }

        // Gerar token de 64 caracteres criptograficamente aleatório
        let token: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(64)
            .map(char::from)
            .collect();

        let expires_at = Utc::now() + Duration::days(7); // Sessão válida por 7 dias

        self.sessions.insert(
            token.clone(),
            SessionInfo {
                username: input_user.to_string(),
                expires_at,
            },
        );

        info!("Usuário '{}' logado com sucesso. Sessão criada.", input_user);
        Ok(token)
    }

    pub fn validate_token(&self, token: &str) -> Option<String> {
        if token.is_empty() {
            return None;
        }

        if let Some(mut session) = self.sessions.get_mut(token) {
            if Utc::now() > session.expires_at {
                drop(session);
                self.sessions.remove(token);
                return None;
            }
            // Renova sliding window por mais 7 dias a cada uso
            session.expires_at = Utc::now() + Duration::days(7);
            return Some(session.username.clone());
        }

        None
    }

    pub fn logout(&self, token: &str) {
        self.sessions.remove(token);
    }

    pub fn change_password(&self, user: &str, current_pass: &str, new_pass: &str) -> Result<(), String> {
        let (expected_user, expected_pass) = self.get_credentials();

        if user != expected_user {
            return Err("Usuário inválido".to_string());
        }

        let pass_matches = current_pass == expected_pass 
            || Self::hash_password(current_pass) == expected_pass;

        if !pass_matches {
            return Err("A senha atual informada está incorreta".to_string());
        }

        if new_pass.trim().len() < 4 {
            return Err("A nova senha deve ter no mínimo 4 caracteres".to_string());
        }

        let new_content = format!(
            "# Arquivo de Configuração de Autenticação do NethSecurity Network\n\
            AUTH_USER={}\n\
            AUTH_PASSWORD={}\n",
            user, new_pass.trim()
        );

        fs::write(&self.config_path, new_content)
            .map_err(|e| format!("Erro ao gravar novo arquivo de configuração: {}", e))?;

        info!("Senha do usuário '{}' atualizada com sucesso em {:?}", user, self.config_path);
        Ok(())
    }
}
