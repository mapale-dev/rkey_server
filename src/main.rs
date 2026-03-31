mod api;
mod models;
mod config;
mod logging;
mod poller;
mod providers;
mod state;

use anyhow::Result;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() -> Result<()> {
    logging::init();

    let cfg = config::load_config();

    tracing::info!(
        rkey_server_type = cfg.rkey_server_type.as_str(),
        poll_interval_secs = cfg.poll_interval_secs,
        "config loaded"
    );

    let provider = providers::build_provider(&cfg)?;
    let state = state::AppState::new();

    poller::spawn(state.clone(), provider, cfg.poll_interval_secs);

    let app = api::router(state).layer(TraceLayer::new_for_http());

    let bind_addr = format!("{}:{}", cfg.bind_host, cfg.bind_port);
    tracing::info!(bind_addr = %bind_addr, "http server listening");

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
