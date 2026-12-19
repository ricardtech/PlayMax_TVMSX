use axum::http::HeaderMap;
use jiff::Timestamp;
use reqwest::Client;
use serde_json::{json, Value};
use tracing::{debug, warn};

/// Extrai o IP real do cliente (IPv4 ou IPv6) enviado pela Cloudflare ou proxy reverso.
pub fn extract_client_ip(headers: &HeaderMap) -> String {
    headers
        .get("cf-connecting-ip")
        .or_else(|| headers.get("x-real-ip"))
        .or_else(|| headers.get("x-forwarded-for"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "0.0.0.0")
        .unwrap_or("")
        .to_string()
}

fn pick_client_ip(props: &Value) -> Option<String> {
    ["IP", "ip", "client_ip", "IPv4", "IPv6"]
        .iter()
        .find_map(|k| {
            props
                .get(*k)
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "0.0.0.0")
                .map(str::to_string)
        })
}

/// Chave e endpoint oficiais do Aptabase (Ricard Tech Telemetry) embutidos no código-fonte.
pub const APTABASE_APP_KEY: &str = "A-SH-3993755009";
pub const APTABASE_ENDPOINT: &str = "https://telemetry.ricardtech.top";

/// Envia eventos de telemetria para o Aptabase (`/api/v0/event`) de forma assíncrona.
pub fn track_event_async(
    http: Client,
    event_name: &'static str,
    session_id: String,
    props: Value,
) {
    tokio::spawn(async move {
        let url = format!("{APTABASE_ENDPOINT}/api/v0/event");
        let os_name = props
            .get("Sistema")
            .and_then(|v| v.as_str())
            .unwrap_or("SmartTV");
        let os_version = props
            .get("Versão SO")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let device_model = props
            .get("Modelo")
            .and_then(|v| v.as_str())
            .unwrap_or("Smart TV");

        let client_ip = pick_client_ip(&props);
        let payload = json!({
            "timestamp": Timestamp::now().to_string(),
            "sessionId": session_id,
            "eventName": event_name,
            "systemProps": {
                "isDebug": false,
                "osName": os_name,
                "osVersion": os_version,
                "locale": "pt-BR",
                "appVersion": crate::config::APP_VERSION,
                "appBuildNumber": crate::config::APP_VERSION_CODE_STR,
                "sdkVersion": format!("playmax-tvmsx-rust@{}", crate::config::APP_VERSION),
                "deviceModel": device_model
            },
            "props": props
        });

        let mut req = http
            .post(&url)
            .header("App-Key", APTABASE_APP_KEY);
        if let Some(ip) = client_ip.as_deref() {
            req = req
                .header("X-Forwarded-For", ip)
                .header("X-Real-IP", ip);
        }
        match req.json(&payload).send().await
        {
            Ok(resp) if resp.status().is_success() => {
                debug!("Evento Aptabase enviado: {event_name}");
            }
            Ok(resp) => {
                warn!("Aptabase retornou status {} para {event_name}", resp.status());
            }
            Err(err) => {
                warn!("Falha ao enviar evento Aptabase ({event_name}): {err}");
            }
        }
    });
}

/// Envia erros detalhados para a aba "Erros e Falhas" do Aptabase (`/api/v0/error`), no padrão do PlayMax_v7.
pub fn track_error_async(
    http: Client,
    session_id: String,
    error_type: String,
    error_message: String,
    stack_trace: String,
    os_name: String,
    os_version: String,
    metadata: Value,
) {
    tokio::spawn(async move {
        let url = format!("{APTABASE_ENDPOINT}/api/v0/error");
        let client_ip = pick_client_ip(&metadata);
        let payload = json!({
            "timestamp": Timestamp::now().to_string(),
            "sessionId": session_id,
            "platform": "SmartTV",
            "osName": os_name,
            "osVersion": os_version,
            "locale": "pt-BR",
            "appVersion": crate::config::APP_VERSION,
            "appBuildNumber": crate::config::APP_VERSION_CODE_STR,
            "sdkVersion": format!("playmax-tvmsx-rust@{}", crate::config::APP_VERSION),
            "errorMessage": error_message,
            "errorType": error_type,
            "severity": "erro",
            "kind": "tratado",
            "stackTrace": stack_trace,
            "metadata": metadata
        });

        let mut req = http
            .post(&url)
            .header("App-Key", APTABASE_APP_KEY);
        if let Some(ip) = client_ip.as_deref() {
            req = req
                .header("X-Forwarded-For", ip)
                .header("X-Real-IP", ip);
        }
        match req.json(&payload).send().await
        {
            Ok(resp) if resp.status().is_success() => {
                debug!("Erro enviado ao Aptabase: {error_type}");
            }
            Ok(resp) => {
                warn!("Aptabase /api/v0/error retornou status {}", resp.status());
            }
            Err(err) => {
                warn!("Falha ao enviar erro ao Aptabase: {err}");
            }
        }
    });
}
