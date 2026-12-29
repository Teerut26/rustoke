use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::model::{PlayMode, Playlist, SearchKind, SearchPage, SearchResult};
use crate::state::{Control, Recommendations, Shared, StateDto};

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
        .route("/api/recommend", get(api_recommend))
        .route("/api/search", post(api_search))
        .route("/api/playlist", post(api_playlist))
        .route("/api/collection", post(api_collection))
        .route("/api/queue", post(api_queue))
        .route("/api/remove", post(api_remove))
        .route("/api/control", post(api_control))
        .route("/api/reorder", post(api_reorder))
        .route("/api/react", post(api_react))
        .route("/api/install/retry", post(api_install_retry))
        .route("/api/install/cancel", post(api_install_cancel))
        .with_state(shared)
}

async fn index() -> Html<&'static str> {
    // Built from `web/` by build.rs.
    Html(include_str!(concat!(env!("OUT_DIR"), "/web/index.html")))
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

async fn api_recommend(State(shared): State<Arc<Shared>>) -> Json<Recommendations> {
    Json(shared.recommendations().as_ref().clone())
}

#[derive(Deserialize)]
struct SearchReq {
    #[serde(default)]
    q: String,
    mode: Option<String>,
    /// What to list in karaoke mode.
    #[serde(default)]
    kind: SearchKind,
    /// Token of a further page, instead of `q`.
    more: Option<String>,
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
    /// Key to start the song in, in semitones.
    key: Option<i32>,
    /// Queue this very video (singing again), without searching for another.
    #[serde(default)]
    exact: bool,
    /// The video is an entry of a pasted playlist.
    #[serde(default)]
    playlist: bool,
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
) -> Result<Json<SearchPage>, ApiError> {
    let mode = PlayMode::parse(req.mode.as_deref()).map_err(bad_request)?;
    let found = match &req.more {
        Some(token) => shared.search_more(token, req.kind).await,
        None => shared.search(&req.q, mode, req.kind).await,
    };
    match found {
        Ok(page) => Ok(Json(page)),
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

#[derive(Deserialize)]
struct PlaylistReq {
    url: String,
}

async fn api_playlist(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<PlaylistReq>,
) -> Result<Json<Playlist>, ApiError> {
    shared
        .resolve_playlist(&req.url)
        .await
        .map(Json)
        .map_err(bad_request)
}

#[derive(Deserialize)]
struct CollectionReq {
    kind: SearchKind,
    id: String,
}

async fn api_collection(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<CollectionReq>,
) -> Result<Json<Playlist>, ApiError> {
    shared
        .open_collection(req.kind, &req.id)
        .await
        .map(Json)
        .map_err(bad_request)
}

async fn api_queue(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<QueueReq>,
) -> Result<Json<QueueResp>, ApiError> {
    let client_id = req.client_id.unwrap_or_default();
    let name = req.name.unwrap_or_default();
    let mode = PlayMode::parse(req.mode.as_deref()).map_err(bad_request)?;
    if mode == PlayMode::Midi && req.url.is_some() {
        return Err(bad_request("โหมด MIDI เพิ่มได้เฉพาะเพลงในคลังของเครื่องหลัก"));
    }
    let (meta, exact) =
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
                    song: !req.playlist,
                },
                req.exact,
            )
        } else {
            return Err(bad_request("ต้องระบุชื่อเพลงจากผลค้นหา หรือลิงก์ YouTube"));
        };
    // Video modes search YouTube with "karaoke" appended and stream the first
    // matching video. Pasted links are explicit and are kept as-is.
    // Karaoke mode plays songs, so a pasted or playlist video is swapped for one.
    let pasted = req.playlist || req.url.is_some_and(|u| !u.trim().is_empty());
    let meta = if mode.is_video() && !exact {
        shared
            .resolve_karaoke_meta(&meta)
            .await
            .map_err(bad_request)?
    } else if mode == PlayMode::Karaoke && pasted {
        shared.song_for(&meta).await.map_err(bad_request)?
    } else {
        meta
    };

    match shared.enqueue(&client_id, &name, meta, mode, req.key.unwrap_or(0)) {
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

#[derive(Deserialize)]
struct ControlReq {
    client_id: String,
    song_id: String,
    action: String,
    #[serde(default)]
    step: i32,
}

async fn api_control(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<ControlReq>,
) -> Result<Json<OkResp>, ApiError> {
    let command = Control::parse(&req.action, req.step).map_err(bad_request)?;
    shared
        .control(req.client_id.trim(), req.song_id.trim(), command)
        .map_err(bad_request)?;
    Ok(Json(OkResp { ok: true }))
}

#[derive(Deserialize)]
struct ReorderReq {
    client_id: String,
    song_id: String,
    up: bool,
}

async fn api_reorder(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<ReorderReq>,
) -> Result<Json<OkResp>, ApiError> {
    shared
        .move_song(req.client_id.trim(), req.song_id.trim(), req.up)
        .map_err(bad_request)?;
    Ok(Json(OkResp { ok: true }))
}

#[derive(Deserialize)]
struct ReactReq {
    client_id: String,
    name: String,
    kind: String,
}

async fn api_react(
    State(shared): State<Arc<Shared>>,
    Json(req): Json<ReactReq>,
) -> Result<Json<OkResp>, ApiError> {
    shared
        .react(req.client_id.trim(), &req.name, &req.kind)
        .map_err(bad_request)?;
    Ok(Json(OkResp { ok: true }))
}

async fn api_install_retry(State(shared): State<Arc<Shared>>) -> Result<Json<OkResp>, ApiError> {
    shared.start_install().map_err(bad_request)?;
    Ok(Json(OkResp { ok: true }))
}

async fn api_install_cancel(State(shared): State<Arc<Shared>>) -> Json<OkResp> {
    shared.cancel_install();
    Json(OkResp { ok: true })
}
