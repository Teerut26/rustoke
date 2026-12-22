use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::model::{PlayMode, SearchResult};
use crate::state::{Shared, StateDto};

/// Serve the web remote until shutdown.
pub async fn serve(shared: Arc<Shared>, listener: tokio::net::TcpListener) {
    let shutdown = shared.shutdown.clone();
    let result = axum::serve(listener, router(shared))
        .with_graceful_shutdown(shutdown.cancelled_owned())
        .await;
    if let Err(e) = result {
        eprintln!("[server] เซิร์ฟเวอร์หยุดทำงาน: {e}");
    }
}

fn router(shared: Arc<Shared>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/state", get(api_state))
        .route("/api/search", post(api_search))
        .route("/api/queue", post(api_queue))
        .route("/api/remove", post(api_remove))
        .route("/api/install/retry", post(api_install_retry))
        .route("/api/install/cancel", post(api_install_cancel))
        .with_state(shared)
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}

#[derive(Deserialize)]
struct StateQuery {
    client_id: Option<String>,
}

async fn api_state(
    State(shared): State<Arc<Shared>>,
    Query(q): Query<StateQuery>,
) -> Json<StateDto> {
    let client_id = q.client_id.unwrap_or_default();
    Json(shared.state_dto(&client_id))
}

#[derive(Deserialize)]
struct SearchReq {
    q: String,
}

#[derive(Serialize)]
struct SearchResp {
    results: Vec<SearchResult>,
}

#[derive(Serialize)]
struct QueueResp {
    ok: bool,
    id: String,
}

#[derive(Deserialize)]
struct QueueReq {
    client_id: Option<String>,
    name: Option<String>,
    video_id: Option<String>,
    url: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    duration_secs: Option<f64>,
    mode: Option<String>,
}

#[derive(Deserialize)]
struct RemoveReq {
    client_id: String,
    song_id: String,
}

#[derive(Serialize)]
struct OkResp {
    ok: bool,
}

#[derive(Serialize)]
struct ErrResp {
    error: String,
}

type ApiError = (StatusCode, Json<ErrResp>);

fn bad_request(message: impl Into<String>) -> ApiError {
    (
        StatusCode::BAD_REQUEST,
        Json(ErrResp {
            error: message.into(),
        }),
    )
}

async fn api_search(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<SearchReq>,
) -> Result<Json<SearchResp>, ApiError> {
    match shared.search(&req.q).await {
        Ok(results) => Ok(Json(SearchResp { results })),
        Err(msg) => {
            let status = if msg.starts_with("เซิร์ฟเวอร์") {
                StatusCode::SERVICE_UNAVAILABLE
            } else {
                StatusCode::BAD_REQUEST
            };
            Err((status, Json(ErrResp { error: msg })))
        }
    }
}

async fn api_queue(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<QueueReq>,
) -> Result<Json<QueueResp>, ApiError> {
    let client_id = req.client_id.unwrap_or_default();
    let name = req.name.unwrap_or_default();
    let mode = PlayMode::parse(req.mode.as_deref()).map_err(bad_request)?;
    let (meta, from_url) =
        if let Some(url) = req.url.as_deref().map(str::trim).filter(|u| !u.is_empty()) {
            (shared.resolve_link(url).await.map_err(bad_request)?, true)
        } else if let Some(video_id) = req
            .video_id
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            (
                SearchResult {
                    video_id: video_id.to_string(),
                    title: req.title.unwrap_or_else(|| "ไม่ทราบชื่อเพลง".to_string()),
                    artist: req.artist.unwrap_or_else(|| "YouTube".to_string()),
                    duration_secs: req.duration_secs,
                },
                false,
            )
        } else {
            return Err(bad_request("ต้องระบุชื่อเพลงจากผลค้นหา หรือลิงก์ YouTube"));
        };
    // Video modes search YouTube with "karaoke" appended and stream the first
    // matching video. Pasted links are explicit and are kept as-is.
    let meta = if mode.is_video() && !from_url {
        shared
            .resolve_karaoke_meta(&meta)
            .await
            .map_err(bad_request)?
    } else {
        meta
    };

    match shared.enqueue(&client_id, &name, meta, mode) {
        Ok(id) => Ok(Json(QueueResp { ok: true, id })),
        Err(msg) => Err(bad_request(msg)),
    }
}

async fn api_remove(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<RemoveReq>,
) -> Result<Json<OkResp>, ApiError> {
    match shared.remove_song(req.client_id.trim(), req.song_id.trim(), false) {
        Ok(()) => Ok(Json(OkResp { ok: true })),
        Err(msg) => Err(bad_request(msg)),
    }
}

async fn api_install_retry(State(shared): State<Arc<Shared>>) -> Result<Json<OkResp>, ApiError> {
    shared.start_install().map_err(bad_request)?;
    Ok(Json(OkResp { ok: true }))
}

async fn api_install_cancel(State(shared): State<Arc<Shared>>) -> Json<OkResp> {
    shared.cancel_install();
    Json(OkResp { ok: true })
}
