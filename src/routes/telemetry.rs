use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

use crate::services::{aptabase, device_detector};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct DeviceTelemetryPayload {
    pub device_id: Option<String>,
    pub platform: Option<String>,
    pub user_agent: Option<String>,
    pub app_version: Option<String>,
    pub event: Option<String>,
    pub current_channel: Option<String>,
    pub username: Option<String>,
    pub media_type: Option<String>,
    pub category: Option<String>,
    pub series_name: Option<String>,
    pub episode_name: Option<String>,
    pub connection_type: Option<String>,
    pub speed_mbps: Option<f64>,
    pub ping_ms: Option<u64>,
}

/// Recebe telemetria do Interaction Plugin do MSX, identifica a Smart TV/Navegador e envia ao Aptabase.
pub async fn report_device(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<DeviceTelemetryPayload>,
) -> Json<Value> {
    state.traffic.inc_request();

    let header_ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let ua = payload.user_agent.as_deref().unwrap_or(header_ua);

    let detected = device_detector::detect_device(payload.platform.as_deref(), ua);
    let device_id = payload
        .device_id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "SMART-TV".to_string());

    let device_model = detected
        .model_hint
        .clone()
        .unwrap_or_else(|| format!("{} {}", detected.brand, detected.os_family));

    state
        .traffic
        .upsert_device(
            device_id.clone(),
            &detected,
            payload.current_channel.clone(),
            payload.speed_mbps,
            payload.ping_ms,
        )
        .await;

    let event_name = match payload.event.as_deref() {
        Some("speedtest_completed") => "Teste de Velocidade",
        Some("play_channel") => "Reproduzir Canal",
        Some("play_movie") => "Reproduzir Filme",
        Some("play_series") => "Reproduzir Série",
        Some("cdn_proxy_blocked") | Some("Acesso Bloqueado pelo CDN Proxy") => "Acesso Bloqueado pelo CDN Proxy",
        _ => "Abriu Aplicativo",
    };

    let auth_session = state.auth_cache.get(&device_id).await;
    let resolved_user = payload
        .username
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            auth_session
                .as_ref()
                .map(|a| a.username.clone())
                .filter(|s| !s.trim().is_empty())
        });
    let resolved_dns = auth_session
        .as_ref()
        .map(|a| a.primary_dns.clone())
        .filter(|s| !s.trim().is_empty());

    let app_ver = payload.app_version.as_deref().unwrap_or(crate::config::APP_VERSION);
    let client_ip = aptabase::extract_client_ip(&headers);
    let mut props = json!({
        "Código do Dispositivo": device_id,
        "ID de Instalação": device_id,
        "Tipo de Aparelho": detected.device_type,
        "Dispositivo": format!("{} {}", detected.brand, detected.os_family),
        "Marca": detected.brand,
        "Modelo": device_model,
        "Sistema": detected.os_family,
        "Navegador": detected.browser_engine,
        "Pacote": "top.ricardtv.msx",
        "Conexão": payload.connection_type.as_deref().unwrap_or("Web / Smart TV"),
        "IP": client_ip,
        "Versão App": format!("{app_ver} ({})", crate::config::APP_VERSION_CODE_STR)
    });
    if let Some(u) = &resolved_user {
        props["Usuário"] = json!(u);
    }
    if let Some(dns) = &resolved_dns {
        props["Servidor DNS"] = json!(dns);
    }
    if let Some(ver) = &detected.os_version {
        props["Versão SO"] = json!(ver);
    }
    if let Some(mt) = &payload.media_type {
        props["Tipo"] = json!(mt);
    }
    if let Some(cat) = &payload.category {
        props["Categoria"] = json!(cat);
    }
    if let Some(sr) = &payload.series_name {
        props["Série"] = json!(sr);
    }
    if let Some(ep) = &payload.episode_name {
        props["Episódio"] = json!(ep);
    }
    if let Some(ch) = &payload.current_channel {
        props["Mídia"] = json!(ch);
    }
    if let Some(spd) = payload.speed_mbps {
        props["Velocidade (Mbps)"] = json!(spd);
    }
    if let Some(png) = payload.ping_ms {
        props["Ping (ms)"] = json!(png);
    }

    if !crate::routes::msx::is_automated_bot(&ua) {
        aptabase::track_event_async(state.http.clone(), event_name, device_id.clone(), props);
    }

    Json(json!({
        "ok": true,
        "device_id": device_id,
        "detected": detected
    }))
}

#[derive(Debug, Deserialize)]
pub struct ErrorTelemetryPayload {
    pub device_id: Option<String>,
    pub error_type: Option<String>,
    pub error_message: Option<String>,
    pub stack_trace: Option<String>,
    pub channel_or_title: Option<String>,
    pub stream_url: Option<String>,
}

/// Recebe erros detalhados do WebApp/Player e envia para a página "Erros e Falhas" do Aptabase (`/api/v0/error`).
pub async fn report_error(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<ErrorTelemetryPayload>,
) -> Json<Value> {
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let detected = device_detector::detect_device(None, ua);
    let device_id = payload
        .device_id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "SMART-TV".to_string());
    let model = detected
        .model_hint
        .clone()
        .unwrap_or_else(|| format!("{} {}", detected.brand, detected.os_family));

    let auth_session = state.auth_cache.get(&device_id).await;
    let client_ip = aptabase::extract_client_ip(&headers);
    let mut err_props = json!({
        "Código do Dispositivo": device_id,
        "ID de Instalação": device_id,
        "Tipo de Aparelho": detected.device_type,
        "Dispositivo": format!("{} {}", detected.brand, detected.os_family),
        "Modelo": model,
        "Navegador": detected.browser_engine,
        "Pacote": "top.ricardtv.msx",
        "Mídia": payload.channel_or_title,
        "URL": payload.stream_url,
        "IP": client_ip,
        "Versão App": crate::config::app_version_label()
    });
    if let Some(auth) = &auth_session {
        if !auth.username.trim().is_empty() {
            err_props["Usuário"] = json!(auth.username);
        }
        if !auth.primary_dns.trim().is_empty() {
            err_props["Servidor DNS"] = json!(auth.primary_dns);
        }
    }

    aptabase::track_error_async(
        state.http.clone(),
        device_id.clone(),
        payload.error_type.unwrap_or_else(|| "ErroDeReproducao".to_string()),
        payload.error_message.unwrap_or_else(|| "Falha ao reproduzir mídia".to_string()),
        payload.stack_trace.unwrap_or_default(),
        detected.os_family.clone(),
        detected.os_version.clone().unwrap_or_else(|| "1.0".to_string()),
        err_props,
    );

    Json(json!({ "ok": true }))
}

/// Lista os dispositivos conectados e a distribuição por marca/OS para consumo do Painel Unificado.
pub async fn list_devices(State(state): State<Arc<AppState>>) -> Json<Value> {
    let snap = state.traffic.snapshot().await;
    Json(json!({
        "connected_devices_count": snap.connected_devices_count,
        "brand_breakdown": snap.brand_breakdown,
        "devices": snap.active_sessions
    }))
}
