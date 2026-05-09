mod config;

use anyhow::Result;
use axum::http::HeaderMap;
use axum::http::header::CONTENT_TYPE;
use axum::{
    Router,
    http::StatusCode,
    routing::{get, post},
};
use tower_http::trace::TraceLayer;

use config::CONFIG;
use std::{
    net::{Ipv4Addr, SocketAddr},
    process::Command,
    str::FromStr,
};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_max_level(CONFIG.server.log_level).init();

    if let Err(e) = move_files().await {
        tracing::error!("failed to move files: {e}");
    }

    let router = Router::new() //
        .route("/ping", get(get_ping))
        .route("/dvr", post(post_dvr))
        .layer(TraceLayer::new_for_http());

    let host = Ipv4Addr::from_str(&CONFIG.server.host).expect("invalid host");
    let socket = SocketAddr::from((host, CONFIG.server.port));
    let listener = tokio::net::TcpListener::bind(&socket).await?;

    tracing::info!("listening on http://{}", &socket);

    axum::serve(
        listener, //
        router.into_make_service(),
    )
    .await?;

    Ok(())
}

// GET /ping
async fn get_ping() -> impl axum::response::IntoResponse {
    (StatusCode::OK, "OK")
}

// POST /dvr
async fn post_dvr() -> impl axum::response::IntoResponse {
    let mut headers = HeaderMap::new();

    tracing::info!("starting rclone move");

    if let Err(e) = move_files().await {
        tracing::error!("failed to move files: {e}");
        return (StatusCode::INTERNAL_SERVER_ERROR, headers, "{\"code\": 1}");
    }

    headers.insert(CONTENT_TYPE, "application/json".parse().unwrap());
    (StatusCode::OK, headers, "{\"code\": 0}")
}

async fn move_files() -> Result<()> {
    let output = Command::new("rclone")
        .args([
            "-v", //
            "--min-age=1ms",
            "move",
            "/recordings",
            "s3:recordings",
            "--include=*.flv",
        ])
        .output()
        .expect("failed to execute process");

    tracing::info!("stdout: {}", String::from_utf8_lossy(&output.stdout));
    tracing::info!("stderr: {}", String::from_utf8_lossy(&output.stderr));

    Ok(())
}
