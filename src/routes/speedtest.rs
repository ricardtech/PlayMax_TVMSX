use axum::{
    body::Bytes,
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::{Arc, OnceLock};

use crate::state::AppState;

static DOWNLOAD_BUFFER: OnceLock<Bytes> = OnceLock::new();

fn shared_download_buffer() -> &'static Bytes {
    DOWNLOAD_BUFFER.get_or_init(|| Bytes::from(vec![0x55u8; 10 * 1024 * 1024]))
}

#[derive(Debug, Deserialize)]
pub struct DownloadQuery {
    pub bytes: Option<usize>,
}

/// Endpoint leve para medição de latência HTTP (Ping / Jitter).
pub async fn ping() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "no-store, no-cache, must-revalidate")],
        Json(json!({ "ok": true })),
    )
}

/// Entrega um payload pré-alocado em memória (zero alocação por requisição) para medição real de Download.
pub async fn download(
    State(state): State<Arc<AppState>>,
    Query(q): Query<DownloadQuery>,
) -> impl IntoResponse {
    let requested = q.bytes.unwrap_or(8 * 1024 * 1024).clamp(65_536, 10 * 1024 * 1024);
    state.traffic.add_bytes(requested as u64);

    let slice = shared_download_buffer().slice(0..requested);
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/octet-stream".parse().unwrap());
    headers.insert(header::CACHE_CONTROL, "no-store, no-cache, must-revalidate".parse().unwrap());

    (StatusCode::OK, headers, slice)
}

/// Recebe payload binário para medição real de Upload e descarta imediatamente da RAM.
pub async fn upload(State(state): State<Arc<AppState>>, body: Bytes) -> impl IntoResponse {
    let size = body.len() as u64;
    state.traffic.add_bytes(size);
    Json(json!({ "received_bytes": size }))
}
