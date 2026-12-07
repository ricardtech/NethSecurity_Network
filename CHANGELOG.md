# Registro de Alterações (Changelog)

Todas as alterações notáveis neste projeto serão documentadas neste arquivo.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

---

## [0.1.1] - 07/12/2026

### Segurança
- **Proteção contra Command Injection (`src/state.rs`, `src/services/threat.rs`)**: Validação estrita de `flow_id`, `ip` (`IpAddr`), `country_code` (ISO-2) e `app_id` (whitelist do catálogo DPI) antes de executar comandos no firewall.

### Corrigido
- **Estabilidade WebSocket (`src/api/ws.rs`, `frontend/src/stores/network.js`)**: Tratamento de `RecvError::Lagged` sem derrubar a conexão, adição de heartbeat `Message::Ping` a cada 25s, throttle de 10s no `localStorage` (removendo gravação síncrona de `flows`) e validação de sessão no erro `1006`.

### 📊 Métricas de Código
- **Total**: **9.911 linhas** de código em **50 arquivos-fonte** (`23` `.rs` · `12` `.vue` · `10` `.js` · `2` `.html` · `2` `.css` · `1` `.sh`).
