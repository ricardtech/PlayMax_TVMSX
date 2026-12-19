use axum::{
    extract::{Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;

use crate::config::AppConfig;
use crate::services::{apifut, aptabase, device_detector, mac, msx_builder, painel_client, xtream};
use crate::services::painel_client::PainelAuthSession;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct MsxQuery {
    pub device_id: Option<String>,
    pub cat: Option<String>,
    pub broadcasters: Option<String>,
    pub id: Option<String>,
    pub refresh: Option<String>,
}

/// Detecta automaticamente a URL base da requisição (funciona em localhost, IP da rede LAN ou domínio Cloudflare).
pub fn resolve_base_url(headers: &HeaderMap, cfg: &AppConfig) -> String {
    if let Some(host) = headers.get("host").and_then(|v| v.to_str().ok()) {
        let host_clean = host.trim();
        let is_local = host_clean.starts_with("localhost")
            || host_clean.starts_with("127.")
            || host_clean.starts_with("192.168.")
            || host_clean.starts_with("10.")
            || host_clean.starts_with("172.");
        if is_local {
            return format!("http://{host_clean}");
        }
        let is_https = headers
            .get("x-forwarded-proto")
            .and_then(|v| v.to_str().ok())
            .map(|p| p.eq_ignore_ascii_case("https"))
            .unwrap_or(false)
            || headers
                .get("cf-visitor")
                .and_then(|v| v.to_str().ok())
                .map(|v| v.contains("https"))
                .unwrap_or(false);
        if is_https && !host_clean.is_empty() {
            return format!("https://{host_clean}");
        }
    }
    cfg.public_msx_url.clone()
}

fn is_bot_or_desktop_browser(user_agent: &str, device_type: &str) -> bool {
    let dt = device_type.trim().to_ascii_lowercase();
    if dt.contains("desktop / browser") || dt == "browser" || dt == "web" {
        return true;
    }
    let ua = user_agent.trim().to_ascii_lowercase();
    if ua.len() < 5 {
        return true;
    }
    const BOT_TOKENS: &[&str] = &[
        "bot", "crawler", "spider", "slurp", "googlebot", "bingbot", "yandex", "baiduspider",
        "duckduckbot", "ahrefs", "semrush", "mj12bot", "dotbot", "petalbot", "bytespider",
        "gptbot", "claudebot", "anthropic", "perplexitybot", "ccbot", "applebot", "amazonbot",
        "facebookexternalhit", "facebot", "twitterbot", "whatsapp", "telegrambot", "discordbot",
        "slackbot", "linkedinbot", "headless", "phantomjs", "playwright", "puppeteer", "selenium",
        "webdriver", "curl/", "wget/", "python-requests", "python-urllib", "go-http-client",
        "scrapy", "zgrab", "censys", "shodan", "masscan", "nuclei", "nikto", "nmap",
    ];
    BOT_TOKENS.iter().any(|t| ua.contains(t))
}

async fn resolve_auth(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    mac_address: &str,
) -> PainelAuthSession {
    if let Some(cached) = state.auth_cache.get(mac_address).await {
        return cached;
    }

    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let detected = device_detector::detect_device(None, ua);

    // Impede que crawlers e navegadores genéricos de computador registrem MACs falsos no painel.
    if is_bot_or_desktop_browser(ua, &detected.device_type) {
        return painel_client::fallback_unauthenticated(
            mac_address,
            "Acesso automático bloqueado para navegadores de desktop e robôs. Abra pela Smart TV.",
        );
    }

    let model = detected
        .model_hint
        .clone()
        .unwrap_or_else(|| format!("{} {}", detected.brand, detected.os_family));

    let client_ip = headers
        .get("cf-connecting-ip")
        .or_else(|| headers.get("x-real-ip"))
        .or_else(|| headers.get("x-forwarded-for"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .unwrap_or("");

    let session = painel_client::authenticate_device(
        &state.http,
        &state.config,
        mac_address,
        &model,
        &detected.device_type,
        ua,
        client_ip,
    )
    .await;

    if session.authenticated {
        state
            .auth_cache
            .insert(mac_address.to_string(), session.clone())
            .await;
    }
    session
}

pub async fn get_start_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    Json(msx_builder::build_start_json(&base, &mac_address))
}

pub async fn get_entry_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    Json(msx_builder::build_entry_json(&base, &mac_address))
}

pub async fn get_menu_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    Json(msx_builder::build_menu_json(&base, &mac_address))
}

pub async fn get_home_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
    let detected = device_detector::detect_device(None, ua);
    let model = detected
        .model_hint
        .clone()
        .unwrap_or_else(|| format!("{} {}", detected.brand, detected.os_family));

    aptabase::track_event_async(
        state.http.clone(),
        "Abriu Aplicativo",
        mac_address.clone(),
        serde_json::json!({
            "Código do Dispositivo": mac_address,
            "Marca": detected.brand,
            "Sistema": detected.os_family,
            "Tipo de Aparelho": detected.device_type,
            "Navegador": detected.browser_engine,
            "Modelo": model,
            "IP": aptabase::extract_client_ip(&headers),
            "Versão App": crate::config::app_version_label()
        }),
    );

    let auth = resolve_auth(&state, &headers, &mac_address).await;
    let account = xtream::account_summary_from_auth(&auth);

    let (_cats, vods) = if auth.authenticated {
        match state.vod_cache.get(&mac_address).await {
            Some(cached) => cached,
            None => {
                let fetched = xtream::fetch_vod_catalog(&state.http, &auth).await;
                state.vod_cache.insert(mac_address.clone(), fetched.clone()).await;
                fetched
            }
        }
    } else {
        (vec![], vec![])
    };

    Json(msx_builder::build_home_json(
        &state.config,
        &base,
        &mac_address,
        &account,
        vods.first(),
        &vods,
    ))
}

pub async fn get_live_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
    let detected = device_detector::detect_device(None, ua);
    let model = detected
        .model_hint
        .clone()
        .unwrap_or_else(|| format!("{} {}", detected.brand, detected.os_family));

    aptabase::track_event_async(
        state.http.clone(),
        "Abriu Aplicativo",
        mac_address.clone(),
        serde_json::json!({
            "Código do Dispositivo": mac_address,
            "Marca": detected.brand,
            "Sistema": detected.os_family,
            "Tipo de Aparelho": detected.device_type,
            "Navegador": detected.browser_engine,
            "Modelo": model,
            "IP": aptabase::extract_client_ip(&headers),
            "Versão App": crate::config::app_version_label()
        }),
    );

    let auth = resolve_auth(&state, &headers, &mac_address).await;

    let (cats, channels) = if auth.authenticated {
        match state.live_cache.get(&mac_address).await {
            Some(cached) => cached,
            None => {
                let fetched = xtream::fetch_live_catalog(&state.http, &auth).await;
                state.live_cache.insert(mac_address.clone(), fetched.clone()).await;
                fetched
            }
        }
    } else {
        (vec![], vec![])
    };

    Json(msx_builder::build_live_json(
        &base,
        &mac_address,
        &cats,
        &channels,
        q.cat.as_deref(),
        q.broadcasters.as_deref(),
    ))
}

pub async fn get_vod_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
    let detected = device_detector::detect_device(None, ua);
    let model = detected
        .model_hint
        .clone()
        .unwrap_or_else(|| format!("{} {}", detected.brand, detected.os_family));

    aptabase::track_event_async(
        state.http.clone(),
        "Abriu Aplicativo",
        mac_address.clone(),
        serde_json::json!({
            "Código do Dispositivo": mac_address,
            "Marca": detected.brand,
            "Sistema": detected.os_family,
            "Tipo de Aparelho": detected.device_type,
            "Navegador": detected.browser_engine,
            "Modelo": model,
            "IP": aptabase::extract_client_ip(&headers),
            "Versão App": crate::config::app_version_label()
        }),
    );

    let auth = resolve_auth(&state, &headers, &mac_address).await;

    let (cats, vods) = if auth.authenticated {
        match state.vod_cache.get(&mac_address).await {
            Some(cached) => cached,
            None => {
                let fetched = xtream::fetch_vod_catalog(&state.http, &auth).await;
                state.vod_cache.insert(mac_address.clone(), fetched.clone()).await;
                fetched
            }
        }
    } else {
        (vec![], vec![])
    };

    Json(msx_builder::build_vod_json(&base, &mac_address, &cats, &vods))
}

pub async fn get_series_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let auth = resolve_auth(&state, &headers, &mac_address).await;

    let (cats, series) = if auth.authenticated {
        match state.series_cache.get(&mac_address).await {
            Some(cached) => cached,
            None => {
                let fetched = xtream::fetch_series_catalog(&state.http, &auth).await;
                state.series_cache.insert(mac_address.clone(), fetched.clone()).await;
                fetched
            }
        }
    } else {
        (vec![], vec![])
    };

    Json(msx_builder::build_series_json(&mac_address, &cats, &series))
}

pub async fn get_sports_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    let games = match state.sports_cache.get("hoje").await {
        Some(cached) => cached,
        None => {
            let fetched = apifut::fetch_today_games(&state.http).await;
            state.sports_cache.insert("hoje".to_string(), fetched.clone()).await;
            fetched
        }
    };
    Json(msx_builder::build_sports_json(&base, &mac_address, &games))
}

pub async fn get_account_json(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
    let detected = device_detector::detect_device(None, ua);
    let model = detected
        .model_hint
        .clone()
        .unwrap_or_else(|| format!("{} {}", detected.brand, detected.os_family));

    aptabase::track_event_async(
        state.http.clone(),
        "Abriu Aplicativo",
        mac_address.clone(),
        serde_json::json!({
            "Código do Dispositivo": mac_address,
            "Marca": detected.brand,
            "Sistema": detected.os_family,
            "Tipo de Aparelho": detected.device_type,
            "Navegador": detected.browser_engine,
            "Modelo": model,
            "IP": aptabase::extract_client_ip(&headers),
            "Versão App": crate::config::app_version_label()
        }),
    );

    let auth = resolve_auth(&state, &headers, &mac_address).await;
    let account = xtream::account_summary_from_auth(&auth);
    Json(msx_builder::build_account_json(&state.config, &base, &mac_address, &account))
}

/// Proxy leve para sincronizar Favoritos e Histórico com o Painel Unificado (`/api/v2/favorites` e `/api/v2/progress`).
pub async fn proxy_painel_sync(
    State(state): State<Arc<AppState>>,
    method: axum::http::Method,
    uri: axum::http::Uri,
    body: axum::body::Bytes,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    let path_suffix = if uri.path().contains("favorites") {
        "/api/v2/favorites"
    } else {
        "/api/v2/progress"
    };
    let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
    let target = format!("{}{path_suffix}{query}", state.config.painel_url);

    let req = match method {
        axum::http::Method::POST => state.http.post(&target).body(body.to_vec()),
        axum::http::Method::DELETE => state.http.delete(&target).body(body.to_vec()),
        _ => state.http.get(&target),
    }
    .header("Content-Type", "application/json");

    match req.send().await {
        Ok(resp) => {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_else(|_| "{}".to_string());
            (status, [(axum::http::header::CONTENT_TYPE, "application/json")], text).into_response()
        }
        Err(_) => (axum::http::StatusCode::OK, Json(serde_json::json!({ "items": [] }))).into_response(),
    }
}

/// Retorna detalhes completos (sinopse, gênero, duração, nota) de um filme.
pub async fn get_vod_info(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let auth = resolve_auth(&state, &headers, &mac_address).await;
    let id = q.id.as_deref().unwrap_or("");
    let detail = xtream::fetch_vod_info(&state.http, &auth, id).await;
    Json(serde_json::json!({ "detail": detail }))
}

/// Retorna temporadas e episódios completos de uma série.
pub async fn get_series_info(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let auth = resolve_auth(&state, &headers, &mac_address).await;
    let id = q.id.as_deref().unwrap_or("");
    let detail = xtream::fetch_series_info(&state.http, &auth, id).await;
    Json(serde_json::json!({ "detail": detail }))
}

/// Retorna a programação atual e próxima (EPG curto) de um canal ao vivo com cache de 60s.
pub async fn get_channel_epg(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let id = q.id.as_deref().unwrap_or("").trim().to_string();
    if id.is_empty() {
        return Json(serde_json::json!({ "items": [] }));
    }
    let cache_key = format!("{mac_address}:{id}");
    if let Some(cached) = state.epg_cache.get(&cache_key).await {
        return Json(serde_json::json!({ "items": cached }));
    }
    let auth = resolve_auth(&state, &headers, &mac_address).await;
    let items = xtream::fetch_short_epg(&state.http, &auth, &id).await;
    state.epg_cache.insert(cache_key, items.clone()).await;
    Json(serde_json::json!({ "items": items }))
}

/// Endpoint JSON unificado para o WebApp full-screen do PlayMax TV (`/app/index.html`).
pub async fn get_app_bootstrap(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<MsxQuery>,
) -> Json<Value> {
    state.traffic.inc_request();
    let mac_address = mac::resolve_persistent_mac(&headers, q.device_id.as_deref());
    let base = resolve_base_url(&headers, &state.config);
    let force_refresh = matches!(q.refresh.as_deref(), Some("1") | Some("true"));
    if force_refresh {
        state.auth_cache.invalidate(&mac_address).await;
        state.live_cache.invalidate(&mac_address).await;
        state.vod_cache.invalidate(&mac_address).await;
        state.series_cache.invalidate(&mac_address).await;
        state.sports_cache.invalidate("hoje").await;
    }
    let auth = resolve_auth(&state, &headers, &mac_address).await;
    let account = xtream::account_summary_from_auth(&auth);

    let sports_fut = async {
        match state.sports_cache.get("hoje").await {
            Some(c) => c,
            None => {
                let f = apifut::fetch_today_games(&state.http).await;
                state.sports_cache.insert("hoje".to_string(), f.clone()).await;
                f
            }
        }
    };

    let (live_cats, channels, vod_cats, vods, series_cats, series, games) = if auth.authenticated {
        let live_fut = async {
            match state.live_cache.get(&mac_address).await {
                Some(c) => c,
                None => {
                    let f = xtream::fetch_live_catalog(&state.http, &auth).await;
                    state.live_cache.insert(mac_address.clone(), f.clone()).await;
                    f
                }
            }
        };
        let vod_fut = async {
            match state.vod_cache.get(&mac_address).await {
                Some(c) => c,
                None => {
                    let f = xtream::fetch_vod_catalog(&state.http, &auth).await;
                    state.vod_cache.insert(mac_address.clone(), f.clone()).await;
                    f
                }
            }
        };
        let series_fut = async {
            match state.series_cache.get(&mac_address).await {
                Some(c) => c,
                None => {
                    let f = xtream::fetch_series_catalog(&state.http, &auth).await;
                    state.series_cache.insert(mac_address.clone(), f.clone()).await;
                    f
                }
            }
        };
        let ((lc, ch), (vc, vd), (sc, sr), gm) = tokio::join!(live_fut, vod_fut, series_fut, sports_fut);
        (lc, ch, vc, vd, sc, sr, gm)
    } else {
        (vec![], vec![], vec![], vec![], vec![], vec![], vec![])
    };

    Json(serde_json::json!({
        "mac": mac_address,
        "base_url": base,
        "painel_url": state.config.painel_url,
        "version": crate::config::APP_VERSION,
        "authenticated": auth.authenticated,
        "account": account,
        "live_categories": live_cats,
        "channels": channels,
        "vod_categories": vod_cats,
        "vods": vods,
        "series_categories": series_cats,
        "series": series,
        "games": games
    }))
}

#[cfg(test)]
mod tests {
    use super::is_bot_or_desktop_browser;

    #[test]
    fn allows_smart_tvs_and_blocks_bots_and_desktop() {
        assert!(!is_bot_or_desktop_browser(
            "Mozilla/5.0 (Web0S; Linux/SmartTV) AppleWebKit/537.36 WebAppManager",
            "Smart TV"
        ));
        assert!(!is_bot_or_desktop_browser(
            "Mozilla/5.0 (SMART-TV; LINUX; Tizen 6.5) AppleWebKit/537.36 QN55Q60A",
            "Smart TV"
        ));
        assert!(!is_bot_or_desktop_browser(
            "Mozilla/5.0 (Linux; VIDAA/6.0; Hisense) AppleWebKit/537.36",
            "Smart TV"
        ));
        assert!(is_bot_or_desktop_browser(
            "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
            "Desktop / Browser"
        ));
        assert!(is_bot_or_desktop_browser(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
            "Desktop / Browser"
        ));
    }
}
