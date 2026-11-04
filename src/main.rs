use std::sync::Arc;
use axum::{routing::get, Router};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;

mod api;
mod collectors;
mod config;
mod models;
pub mod services;
mod state;
mod web;

use api::{create_api_router, ws_handler};
use collectors::CollectorRunner;
use config::Config;
use state::AppState;
use web::static_handler;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Inicializar observabilidade e logs
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "nethsecurity_network=info,tower_http=info".into()),
        )
        .init();

    let config = Arc::new(Config::from_env());
    let state = Arc::new(AppState::new(config.clone()));

    // Iniciar o coletor de telemetria em segundo plano
    let runner = Arc::new(CollectorRunner::new(config.clone(), state.clone()));
    tokio::spawn(async move {
        runner.run().await;
    });

    // Iniciar o monitor de latência e saúde da WAN
    let latency = state.latency_monitor.clone();
    tokio::spawn(async move {
        latency.run().await;
    });

    // Configuração do CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Montar as rotas da aplicação
    let app = Router::new()
        .nest("/api", create_api_router((*state).clone()))
        .route("/ws", get(ws_handler))
        .fallback(static_handler)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state((*state).clone());

    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║                   NETHSECURITY NETWORK                           ║");
    println!("║       Painel de Fluxos em Tempo Real & Topologia de Rede        ║");
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!("║  Status:        ONLINE                                           ║");
    println!("║  Endereço Web:  http://{:<41} ║", addr);
    println!("║  Modo Coleta:   {:<48} ║", format!("{:?}", config.mode));
    println!("║  Alvo Firewall: {:<48} ║", config.ssh_target);
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();

    info!("Servidor HTTP e WebSockets escutando em {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
