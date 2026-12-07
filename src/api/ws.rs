use axum::{
    extract::{
        ws::{Message, WebSocket},
        Query, State, WebSocketUpgrade,
    },
    http::{header, HeaderMap, StatusCode},
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use tracing::{debug, info, warn};

use crate::state::AppState;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    State(state): State<AppState>,
) -> Result<Response, StatusCode> {
    // 1. Tenta extrair token da query string (?token=...)
    let mut token_opt = params.get("token").cloned();

    // 2. Tenta extrair do Header Authorization: Bearer <token>
    if token_opt.is_none() {
        if let Some(auth_val) = headers.get(header::AUTHORIZATION).and_then(|h| h.to_str().ok()) {
            if let Some(tok) = auth_val.strip_prefix("Bearer ") {
                token_opt = Some(tok.trim().to_string());
            }
        }
    }

    // 3. Tenta extrair dos cookies (nethsecurity_session)
    if token_opt.is_none() {
        if let Some(cookie_hdr) = headers.get(header::COOKIE).and_then(|h| h.to_str().ok()) {
            for part in cookie_hdr.split(';') {
                let trimmed = part.trim();
                if let Some(tok) = trimmed.strip_prefix("nethsecurity_session=") {
                    token_opt = Some(tok.trim().to_string());
                    break;
                }
            }
        }
    }

    match token_opt {
        Some(tok) if state.auth_service.validate_token(&tok).is_some() => {
            Ok(ws.on_upgrade(move |socket| handle_socket(socket, state)))
        }
        _ => {
            warn!("Tentativa não autorizada de conexão WebSocket rejeitada.");
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.ws_broadcast.subscribe();

    info!("Novo cliente conectado ao WebSocket do NethSecurity Network");

    // 1. Enviar estado inicial imediatamente para o cliente recém-conectado
    {
        let stats = state.stats.read().await.clone();
        let flows = state.flows.read().await.clone();
        let devices = state.devices.read().await.clone();

        let initial_payload = serde_json::json!({
            "type": "telemetry",
            "stats": stats,
            "flows": flows,
            "devices": devices,
        });

        if let Ok(msg) = serde_json::to_string(&initial_payload) {
            let _ = sender.send(Message::Text(msg.into())).await;
        }
    }

    // 2. Loop de streaming contínuo das atualizações em tempo real + heartbeat Ping
    let mut send_task = tokio::spawn(async move {
        let mut ping_interval = tokio::time::interval(std::time::Duration::from_secs(25));
        ping_interval.tick().await;
        loop {
            tokio::select! {
                recv_res = rx.recv() => {
                    match recv_res {
                        Ok(msg) => {
                            if sender.send(Message::Text(msg.into())).await.is_err() {
                                break;
                            }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                            tracing::warn!("WebSocket cliente atrasou {} frames; mantendo conexão ativa", skipped);
                            continue;
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    }
                }
                _ = ping_interval.tick() => {
                    if sender.send(Message::Ping(Vec::new().into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    // 3. Receber mensagens do cliente (ex: ping/comandos)
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Close(_) = msg {
                break;
            }
            debug!("Mensagem recebida do cliente WebSocket: {:?}", msg);
        }
    });

    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };

    info!("Cliente desconectado do WebSocket");
}
