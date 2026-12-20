use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::warn;

use crate::config::AppConfig;

/// Dados de acesso liberados pelo Painel Unificado (`/api/v2/auth`) para o MAC/ID da Smart TV.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PainelAuthSession {
    pub authenticated: bool,
    pub blocked: bool,
    pub expired: bool,
    pub device_code: String,
    pub username: String,
    pub password: String,
    pub primary_dns: String,
    pub backup_dns: Option<String>,
    pub expire_date: String,
    pub status_label: String,
    pub error_message: Option<String>,
}

/// Autentica o dispositivo (MAC / Device ID) na API v2 do Painel Unificado (`painel.ricardtv.top/api/v2/auth`)
/// obtendo DNS principal, DNS de backup, usuário, senha e validade dinamicamente.
pub async fn authenticate_device(
    http: &Client,
    cfg: &AppConfig,
    device_code: &str,
    device_model: &str,
    device_type: &str,
    user_agent: &str,
    client_ip: &str,
) -> PainelAuthSession {
    let body = json!({
        "mac": device_code,
        "device_code": device_code,
        "device_id": device_code,
        "device_model": device_model,
        "device_type": device_type,
        "client_ip": client_ip,
        "ip": client_ip,
        "app_name": "PlayMax TVMSX",
        "app_version": crate::config::APP_VERSION,
        "version_code": crate::config::app_version_code()
    });

    // Tenta URL interna na dokploy-network (se configurada) com fallback automático para URL pública
    let mut targets: Vec<String> = Vec::with_capacity(2);
    if let Some(internal) = cfg.painel_internal_url.as_deref() {
        targets.push(format!("{internal}/api/v2/auth"));
    }
    targets.push(format!("{}/api/v2/auth", cfg.painel_url));

    let mut last_err = String::new();
    for (idx, url) in targets.iter().enumerate() {
        let mut req = http
            .post(url)
            .header("User-Agent", user_agent)
            .header("x-device-code", device_code);
        if idx == 0 && cfg.painel_internal_url.is_some() {
            req = req.timeout(std::time::Duration::from_secs(3));
        }
        if !client_ip.is_empty() && client_ip != "0.0.0.0" {
            req = req
                .header("X-Forwarded-For", client_ip)
                .header("X-Real-IP", client_ip);
        }
        match req.json(&body).send().await {
            Ok(r) => {
                let status_code = r.status();
                let raw_text = r.text().await.unwrap_or_default();
                if let Ok(v) = serde_json::from_str::<Value>(&raw_text) {
                    return parse_auth_response(device_code, status_code.is_success(), &v);
                }
                warn!("Resposta não-JSON do Painel Unificado ({url}, HTTP {status_code}): {raw_text}");
                last_err = "Resposta inválida do Painel Unificado".to_string();
            }
            Err(err) => {
                warn!("Falha ao consultar Painel Unificado ({url}): {err}");
                last_err = "Falha de comunicação com o Painel Unificado".to_string();
            }
        }
    }

    fallback_unauthenticated(
        device_code,
        if last_err.is_empty() {
            "Falha de comunicação com o Painel Unificado"
        } else {
            &last_err
        },
    )
}

fn parse_auth_response(device_code: &str, http_ok: bool, v: &Value) -> PainelAuthSession {
    let blocked = v.get("blocked").and_then(|x| x.as_bool()).unwrap_or(false);
    let success = v.get("success").and_then(|x| x.as_bool()).unwrap_or(http_ok);
    let authenticated = v.get("authenticated").and_then(|x| x.as_bool()).unwrap_or(success);
    let expired = v.get("is_expired").and_then(|x| x.as_bool()).unwrap_or(false);

    // Extrai do nível raiz ou do primeiro item em `urls` / `result`
    let first_profile = v
        .get("urls")
        .and_then(|u| u.as_array())
        .and_then(|arr| arr.first())
        .or_else(|| v.get("result").and_then(|u| u.as_array()).and_then(|arr| arr.first()));

    let username = pick_str(v, first_profile, &["username", "user"]).unwrap_or_default();
    let password = pick_str(v, first_profile, &["password", "pass"]).unwrap_or_default();
    let primary_dns = pick_str(v, first_profile, &["server_url", "dns_url", "dns"])
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_string();
    let backup_dns = pick_str(v, first_profile, &["backup_url", "backup_dns", "dns_backup"])
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty());

    let expire_date = pick_str(v, first_profile, &["expire_date", "exp_date"])
        .unwrap_or_else(|| "Não informado".to_string());

    let error_message = v
        .get("error")
        .or_else(|| v.get("message"))
        .and_then(|x| x.as_str())
        .map(str::to_string);

    let status_label = if blocked {
        "Bloqueado".to_string()
    } else if expired {
        "Vencido".to_string()
    } else if authenticated && !primary_dns.is_empty() && !username.is_empty() {
        "Ativo".to_string()
    } else {
        "Aguardando Liberação".to_string()
    };

    PainelAuthSession {
        authenticated: authenticated && !blocked && !primary_dns.is_empty() && !username.is_empty(),
        blocked,
        expired,
        device_code: device_code.to_string(),
        username,
        password,
        primary_dns,
        backup_dns,
        expire_date,
        status_label,
        error_message,
    }
}

fn pick_str(root: &Value, profile: Option<&Value>, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(s) = root.get(*k).and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
            return Some(s.to_string());
        }
        if let Some(p) = profile {
            if let Some(s) = p.get(*k).and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
                return Some(s.to_string());
            }
        }
    }
    None
}

pub fn fallback_unauthenticated(device_code: &str, msg: &str) -> PainelAuthSession {
    PainelAuthSession {
        authenticated: false,
        blocked: false,
        expired: false,
        device_code: device_code.to_string(),
        username: String::new(),
        password: String::new(),
        primary_dns: String::new(),
        backup_dns: None,
        expire_date: "--".to_string(),
        status_label: "Aguardando Liberação".to_string(),
        error_message: Some(msg.to_string()),
    }
}
