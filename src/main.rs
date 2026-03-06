mod session;

use anyhow::Result;
use axum::{
    extract::{Path, State},
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use clap::Parser;
use rust_embed::RustEmbed;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

// Embed frontend/dist at compile time
#[derive(RustEmbed)]
#[folder = "frontend/dist/"]
struct Assets;

/// Serve embedded static assets
async fn static_handler(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    serve_asset(path).await
}

async fn serve_asset(path: &str) -> Response {
    match Assets::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            (
                [(header::CONTENT_TYPE, mime.as_ref())],
                content.data.to_vec(),
            )
                .into_response()
        }
        None => {
            // SPA fallback — serve index.html
            match Assets::get("index.html") {
                Some(content) => (
                    [(header::CONTENT_TYPE, "text/html")],
                    content.data.to_vec(),
                )
                    .into_response(),
                None => (StatusCode::NOT_FOUND, "Not Found").into_response(),
            }
        }
    }
}

/// App state shared across handlers
struct AppState {
    sessions_dir: PathBuf,
}

#[derive(Parser)]
#[command(name = "session-viz", about = "Visualise OpenClaw chat sessions")]
struct Cli {
    /// Path to the JSONL sessions directory
    #[arg(long, default_value = "")]
    sessions_dir: String,

    /// Port to listen on
    #[arg(long, default_value_t = 3000)]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let sessions_dir = if cli.sessions_dir.is_empty() {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home)
            .join(".openclaw")
            .join("agents")
            .join("main")
            .join("sessions")
    } else {
        PathBuf::from(&cli.sessions_dir)
    };

    println!("session-viz starting");
    println!("  Sessions dir: {}", sessions_dir.display());
    println!("  Port:         {}", cli.port);

    if !sessions_dir.exists() {
        eprintln!("Warning: sessions directory does not exist: {}", sessions_dir.display());
    }

    let state = Arc::new(AppState { sessions_dir });

    let app = Router::new()
        .route("/api/sessions", get(api_list_sessions))
        .route("/api/sessions/:id", get(api_get_session))
        .fallback(static_handler)
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = format!("0.0.0.0:{}", cli.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("  Listening on http://localhost:{}", cli.port);

    axum::serve(listener, app).await?;
    Ok(())
}

/// GET /api/sessions — list all sessions
async fn api_list_sessions(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    match session::list_sessions(&state.sessions_dir) {
        Ok(sessions) => Ok(Json(json!(sessions))),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

/// GET /api/sessions/:id — get full session
async fn api_get_session(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    match session::load_session(&state.sessions_dir, &id) {
        Ok(detail) => Ok(Json(json!(detail))),
        Err(e) => Err((StatusCode::NOT_FOUND, e.to_string())),
    }
}
