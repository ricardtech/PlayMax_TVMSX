use jiff::Timestamp;
use reqwest::Client;
use serde_json::{json, Value};
use tracing::{debug, warn};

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

        let payload = json!({
            "timestamp": Timestamp::now().to_string(),
            "sessionId": session_id,
            "eventName": event_name,
            "systemProps": {
                "isDebug": false,
                "osName": os_name,
                "osVersion": os_version,
                "locale": "pt-BR",
                "appVersion": "8.0.9",
                "appBuildNumber": "80009",
                "sdkVersion": "playmax-tvmsx-rust@8.0.9",
                "deviceModel": device_model
            },
            "props": props
        });

        match http
            .post(&url)
            .header("App-Key", APTABASE_APP_KEY)
            .json(&payload)
            .send()
            .await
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
        let payload = json!({
            "timestamp": Timestamp::now().to_string(),
            "sessionId": session_id,
            "platform": "SmartTV",
            "osName": os_name,
            "osVersion": os_version,
            "locale": "pt-BR",
            "appVersion": "8.0.9",
            "appBuildNumber": "80009",
            "sdkVersion": "playmax-tvmsx-rust@8.0.9",
            "errorMessage": error_message,
            "errorType": error_type,
            "severity": "erro",
            "kind": "tratado",
            "stackTrace": stack_trace,
            "metadata": metadata
        });

        match http
            .post(&url)
            .header("App-Key", APTABASE_APP_KEY)
            .json(&payload)
            .send()
            .await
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
