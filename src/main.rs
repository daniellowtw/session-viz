mod session;

use anyhow::Result;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use clap::Parser;
use rust_embed::RustEmbed;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

#[derive(RustEmbed)]
#[folder = "frontend/dist/"]
struct Assets;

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
        None => match Assets::get("index.html") {
            Some(content) => (
                [(header::CONTENT_TYPE, "text/html")],
                content.data.to_vec(),
            )
                .into_response(),
            None => (StatusCode::NOT_FOUND, "Not Found").into_response(),
        },
    }
}

struct AppState {
    projects_dir: PathBuf,
}

#[derive(Parser)]
#[command(name = "session-viz", about = "Visualise Claude Code chat sessions")]
struct Cli {
    /// Path to the projects directory (each subdir holds one project's sessions).
    /// Defaults to ~/.claude/projects.
    #[arg(long, default_value = "")]
    projects_dir: String,

    /// Port to listen on
    #[arg(long, default_value_t = 3000)]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let projects_dir = if cli.projects_dir.is_empty() {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home).join(".claude").join("projects")
    } else {
        PathBuf::from(&cli.projects_dir)
    };

    println!("session-viz starting");
    println!("  Projects dir: {}", projects_dir.display());
    println!("  Port:         {}", cli.port);

    if !projects_dir.exists() {
        eprintln!(
            "Warning: projects directory does not exist: {}",
            projects_dir.display()
        );
    }

    let state = Arc::new(AppState { projects_dir });

    let app = Router::new()
        .route("/api/projects", get(api_list_projects))
        .route("/api/projects/:project/sessions", get(api_list_sessions))
        .route(
            "/api/projects/:project/sessions/:id",
            get(api_get_session),
        )
        .route("/api/search", get(api_search))
        .fallback(static_handler)
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = format!("0.0.0.0:{}", cli.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("  Listening on http://localhost:{}", cli.port);

    axum::serve(listener, app).await?;
    Ok(())
}

async fn api_list_projects(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    match session::list_projects(&state.projects_dir) {
        Ok(projects) => Ok(Json(json!(projects))),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn api_list_sessions(
    Path(project): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let dir = state.projects_dir.join(&project);
    match session::list_sessions(&dir) {
        Ok(sessions) => Ok(Json(json!(sessions))),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn api_get_session(
    Path((project, id)): Path<(String, String)>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let dir = state.projects_dir.join(&project);
    match session::load_session(&dir, &id) {
        Ok(detail) => Ok(Json(json!(detail))),
        Err(e) => Err((StatusCode::NOT_FOUND, e.to_string())),
    }
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    #[serde(default)]
    project: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

async fn api_search(
    Query(params): Query<SearchParams>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let q = params.q.trim();
    if q.is_empty() {
        return Ok(Json(json!([])));
    }
    let limit = params.limit.unwrap_or(500).min(2000);
    match session::search(&state.projects_dir, q, params.project.as_deref(), limit) {
        Ok(hits) => Ok(Json(json!(hits))),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}
