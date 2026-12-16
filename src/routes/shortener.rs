use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect},
    Json,
};
use chrono::Utc;
use rand::{distributions::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

use crate::state::{AppState, ShortLink};

#[derive(Debug, Deserialize)]
pub struct CreateShortLinkRequest {
    pub custom_code: Option<String>,
    pub target_url: Option<String>,
    pub generate_isgd: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CreateShortLinkResponse {
    pub code: String,
    pub short_url: String,
    pub painel_short_url: String,
    pub target_url: String,
    pub msx_id_isgd: Option<String>,
    pub isgd_url: Option<String>,
}

/// Redireciona `/s/:code` para a URL original (`msx.ricardtv.top` ou destino cadastrado).
pub async fn resolve_short_link(
    State(state): State<Arc<AppState>>,
    Path(code): Path<String>,
) -> impl IntoResponse {
    let clean_code = code.trim().to_ascii_lowercase();
    let target = {
        let mut map = state.shortlinks.write().await;
        if let Some(entry) = map.get_mut(&clean_code) {
            entry.clicks += 1;
            Some(entry.target_url.clone())
        } else {
            None
        }
    };

    if let Some(url) = target {
        let state_clone = Arc::clone(&state);
        tokio::spawn(async move {
            state_clone.persist_shortlinks().await;
        });
        return Redirect::temporary(&url).into_response();
    }

    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "Código encurtado não encontrado" })),
    )
        .into_response()
}

/// Lista os links encurtados cadastrados (protegido por `x-admin-token`).
pub async fn list_short_links(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if !is_authorized(&headers, &state.config.admin_api_token) {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "Token administrativo inválido" }))).into_response();
    }
    let map = state.shortlinks.read().await;
    let mut items: Vec<ShortLink> = map.values().cloned().collect();
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Json(json!({ "items": items })).into_response()
}

/// Cria um link encurtado no servidor (e opcionalmente gera um atalho `id:igd:xxx` via is.gd).
pub async fn create_short_link(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<CreateShortLinkRequest>,
) -> impl IntoResponse {
    if !is_authorized(&headers, &state.config.admin_api_token) {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "Token administrativo inválido" }))).into_response();
    }

    let target = body
        .target_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&state.config.public_msx_url)
        .to_string();

    if !target.starts_with("https://") && !target.starts_with("http://") {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "target_url deve começar com http:// ou https://" })),
        )
            .into_response();
    }

    let code = body
        .custom_code
        .as_deref()
        .map(sanitize_code)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(generate_code);

    let mut isgd_url: Option<String> = None;
    let mut msx_id_isgd: Option<String> = None;

    if body.generate_isgd.unwrap_or(false) {
        let api_url = format!(
            "https://is.gd/create.php?format=simple&url={}",
            urlencoding::encode(&target)
        );
        if let Ok(resp) = state.http.get(&api_url).send().await {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    let trimmed = text.trim().to_string();
                    if let Some(slug) = trimmed.strip_prefix("https://is.gd/") {
                        msx_id_isgd = Some(format!("id:igd:{slug}"));
                        isgd_url = Some(trimmed);
                    }
                }
            }
        }
    }

    let entry = ShortLink {
        code: code.clone(),
        target_url: target.clone(),
        created_at: Utc::now().to_rfc3339(),
        clicks: 0,
        isgd_url: isgd_url.clone(),
    };

    {
        let mut map = state.shortlinks.write().await;
        map.insert(code.clone(), entry);
    }
    state.persist_shortlinks().await;

    let resp = CreateShortLinkResponse {
        short_url: format!("{}/s/{code}", state.config.public_msx_url),
        painel_short_url: format!("{}/s/{code}", state.config.painel_url),
        code,
        target_url: target,
        msx_id_isgd,
        isgd_url,
    };

    (StatusCode::CREATED, Json(resp)).into_response()
}

fn is_authorized(headers: &HeaderMap, expected_token: &str) -> bool {
    if let Some(val) = headers.get("x-admin-token").and_then(|v| v.to_str().ok()) {
        return val == expected_token;
    }
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(bearer) = auth.strip_prefix("Bearer ") {
            return bearer.trim() == expected_token;
        }
    }
    false
}

fn sanitize_code(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(32)
        .collect()
}

fn generate_code() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(6)
        .map(char::from)
        .collect::<String>()
        .to_ascii_lowercase()
}
