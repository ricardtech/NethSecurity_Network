# 📘 Documentação Oficial Completa — NethSecurity_Network (Ecossistema Ricard Tech)

> **Versão Documentada**: **`v0.1.1`**  
> **Stack**: Backend Rust (`Axum` + `Tokio` + `WebSocket`) + Frontend Vue 3 (`Pinia` + `Radix Vue` + `Tailwind`)  
> **Última Atualização**: 07/12/2026  

---

## 1. Visão Geral
O **NethSecurity_Network** é o painel de monitoramento de fluxos em tempo real (`conntrack`), topologia de dispositivos, bloqueio por país/DPI e inteligência de rede estilo UniFi Network para gateways NethSecurity.

## 2. Arquitetura & Diretórios
- `src/api/`: Rotas REST (`routes.rs`) e streaming WebSocket (`ws.rs`).
- `src/collectors/`: Coleta (`runner.rs`) e parsing (`parser.rs`) de `conntrack`, ARP/IPv6 e métricas.
- `src/services/`: Controle DPI/país (`threat.rs`), rDNS (`rdns.rs`), autenticação (`auth.rs`) e scanner (`scanner.rs`).
- `src/state.rs`: Estado compartilhado e execução de ações de bloqueio (`drop_flow`, `toggle_block_device`).
- `frontend/`: SPA Vue 3 (`src/stores/network.js`, `src/views/`).

## 3. Segurança & Estabilidade (v0.1.1)
- Validação estrita de `flow_id`, `ip` (`IpAddr`), `country_code` (ISO-2) e `app_id` (whitelist DPI) em `state.rs` e `threat.rs` contra *command injection*.
- Tratamento de `RecvError::Lagged` em `ws.rs` sem derrubar a conexão WebSocket + heartbeat `Message::Ping` a cada `25s`.
- Throttle de `10s` no `localStorage` e validação de sessão em `code 1006` no frontend (`network.js`).

## 4. Build & Métricas
- **Build Backend**: `cargo check` / `cargo build --release`
- **Build Frontend**: `cd frontend && bun run build`
- **Métricas de Código**: **9.911 linhas** de código em **50 arquivos-fonte** (`23` `.rs` · `12` `.vue` · `10` `.js` · `2` `.html` · `2` `.css` · `1` `.sh`).
