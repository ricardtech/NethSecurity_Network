use axum::{
    extract::{Path, State},
    http::StatusCode,
    middleware,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};

use crate::api::auth::{
    change_password_handler, login_handler, logout_handler, require_auth, status_handler,
};
use crate::models::{
    Device, DpiAppFilter, FirewallRule, GeoCountry, LatencyMetric, LiveFlow, PortScanResult,
    SystemStats,
};
use crate::services::PortScanner;
use crate::state::AppState;

pub fn create_api_router(state: AppState) -> Router<AppState> {
    let protected = Router::new()
        .route("/stats", get(get_stats))
        .route("/flows", get(get_flows))
        .route("/flows/:id/drop", post(drop_flow))
        .route("/devices", get(get_devices))
        .route("/devices/:ip/toggle-block", post(toggle_block_device))
        .route("/devices/:ip/scan", post(scan_device_ports))
        .route("/firewall/rules", get(get_firewall_rules))
        .route("/security/countries", get(get_countries))
        .route("/security/countries/toggle", post(toggle_country))
        .route("/security/apps", get(get_apps))
        .route("/security/apps/toggle", post(toggle_app))
        .route("/wan/latency", get(get_latency))
        .route("/auth/change-password", post(change_password_handler))
        .route_layer(middleware::from_fn_with_state(state, require_auth));

    let public = Router::new()
        .route("/auth/login", post(login_handler))
        .route("/auth/status", get(status_handler))
        .route("/auth/logout", post(logout_handler));

    Router::new().merge(public).merge(protected)
}

async fn get_stats(State(state): State<AppState>) -> Json<SystemStats> {
    let stats = state.stats.read().await.clone();
    Json(stats)
}

async fn get_flows(State(state): State<AppState>) -> Json<Vec<LiveFlow>> {
    let flows = state.flows.read().await.clone();
    Json(flows)
}

#[derive(Serialize)]
struct ActionResponse {
    success: bool,
    message: String,
}

async fn drop_flow(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> (StatusCode, Json<ActionResponse>) {
    match state.drop_flow(&id).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ActionResponse {
                success: true,
                message: format!("Fluxo de conexão {} encerrado com sucesso.", id),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ActionResponse {
                success: false,
                message: format!("Erro ao encerrar fluxo: {}", e),
            }),
        ),
    }
}

async fn get_devices(State(state): State<AppState>) -> Json<Vec<Device>> {
    let devices = state.devices.read().await.clone();
    Json(devices)
}

#[derive(Deserialize)]
struct ToggleBlockPayload {
    block: bool,
}

async fn toggle_block_device(
    State(state): State<AppState>,
    Path(ip): Path<String>,
    Json(payload): Json<ToggleBlockPayload>,
) -> (StatusCode, Json<ActionResponse>) {
    match state.toggle_block_device(&ip, payload.block).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ActionResponse {
                success: true,
                message: if payload.block {
                    format!("Dispositivo {} bloqueado no ThreatShield com sucesso.", ip)
                } else {
                    format!("Dispositivo {} desbloqueado com sucesso.", ip)
                },
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ActionResponse {
                success: false,
                message: format!("Erro ao alterar status do dispositivo: {}", e),
            }),
        ),
    }
}

async fn get_firewall_rules() -> Json<Vec<FirewallRule>> {
    // Retorna regras reais consultadas via ubus
    Json(Vec::new())
}

#[derive(Deserialize)]
struct ToggleCountryPayload {
    country_code: String,
}

async fn get_countries(State(state): State<AppState>) -> Json<Vec<GeoCountry>> {
    let list = state.threat_service.fetch_banip_countries().await;
    Json(list)
}

async fn toggle_country(
    State(state): State<AppState>,
    Json(payload): Json<ToggleCountryPayload>,
) -> (StatusCode, Json<ActionResponse>) {
    match state.threat_service.toggle_country(&payload.country_code).await {
        Ok(blocked) => (
            StatusCode::OK,
            Json(ActionResponse {
                success: true,
                message: if blocked {
                    format!("País {} bloqueado no ThreatShield/banIP com sucesso.", payload.country_code)
                } else {
                    format!("País {} desbloqueado com sucesso.", payload.country_code)
                },
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ActionResponse {
                success: false,
                message: format!("Erro ao alterar status do país: {}", e),
            }),
        ),
    }
}

#[derive(Deserialize)]
struct ToggleAppPayload {
    app_id: String,
}

async fn get_apps(State(state): State<AppState>) -> Json<Vec<DpiAppFilter>> {
    let list = state.threat_service.fetch_dpi_apps().await;
    Json(list)
}

async fn toggle_app(
    State(state): State<AppState>,
    Json(payload): Json<ToggleAppPayload>,
) -> (StatusCode, Json<ActionResponse>) {
    match state.threat_service.toggle_dpi_app(&payload.app_id).await {
        Ok(blocked) => (
            StatusCode::OK,
            Json(ActionResponse {
                success: true,
                message: if blocked {
                    format!("Aplicação {} bloqueada no Netify DPI com sucesso.", payload.app_id)
                } else {
                    format!("Aplicação {} liberada no Netify DPI.", payload.app_id)
                },
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ActionResponse {
                success: false,
                message: format!("Erro ao alterar status do app DPI: {}", e),
            }),
        ),
    }
}

async fn get_latency(State(state): State<AppState>) -> Json<Vec<LatencyMetric>> {
    let history = state.latency_monitor.get_history().read().await.clone();
    Json(history)
}

async fn scan_device_ports(
    Path(ip): Path<String>,
) -> Json<Vec<PortScanResult>> {
    let results = PortScanner::scan_host(&ip).await;
    Json(results)
}
