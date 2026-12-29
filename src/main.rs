mod config;
mod routes;
mod services;
mod state;

use axum::{
    extract::State,
    http::HeaderMap,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    services::ServeDir,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::AppConfig;
use crate::state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "playmax_tvmsx=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = AppConfig::from_env();
    let port = cfg.port;
    let state = AppState::new(cfg).await;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(root_handler))
        .route("/robots.txt", get(robots_handler))
        .route("/version.json", get(version_handler))
        // MSX JSON endpoints (suporta /start.json e /msx/start.json)
        .route("/start.json", get(routes::msx::get_start_json))
        .route("/msx/start.json", get(routes::msx::get_start_json))
        .route("/msx/entry.json", get(routes::msx::get_entry_json))
        .route("/msx/menu.json", get(routes::msx::get_menu_json))
        .route("/msx/home.json", get(routes::msx::get_home_json))
        .route("/msx/live.json", get(routes::msx::get_live_json))
        .route("/msx/vod.json", get(routes::msx::get_vod_json))
        .route("/msx/series.json", get(routes::msx::get_series_json))
        .route("/msx/sports.json", get(routes::msx::get_sports_json))
        .route("/msx/account.json", get(routes::msx::get_account_json))
        .route("/api/app/bootstrap", get(routes::msx::get_app_bootstrap))
        .route("/api/app/catalog/live", get(routes::msx::get_catalog_live))
        .route("/api/app/catalog/vod", get(routes::msx::get_catalog_vod))
        .route("/api/app/catalog/series", get(routes::msx::get_catalog_series))
        .route("/api/app/catalog/sports", get(routes::msx::get_catalog_sports))
        .route("/api/app/epg", get(routes::msx::get_channel_epg))
        .route("/api/app/vod-info", get(routes::msx::get_vod_info))
        .route("/api/app/series-info", get(routes::msx::get_series_info))
        .route(
            "/api/app/favorites",
            get(routes::msx::proxy_painel_sync)
                .post(routes::msx::proxy_painel_sync)
                .delete(routes::msx::proxy_painel_sync),
        )
        .route(
            "/api/app/progress",
            get(routes::msx::proxy_painel_sync).post(routes::msx::proxy_painel_sync),
        )
        // Encurtador de links & redirector
        .route("/s/{code}", get(routes::shortener::resolve_short_link))
        .route(
            "/api/shortener",
            get(routes::shortener::list_short_links).post(routes::shortener::create_short_link),
        )
        // Teste de velocidade HTML5 real
        .route("/api/speedtest/ping", get(routes::speedtest::ping))
        .route("/api/speedtest/download", get(routes::speedtest::download))
        .route("/api/speedtest/upload", post(routes::speedtest::upload))
        // Telemetria Smart TV + Aptabase
        .route("/api/telemetry/device", post(routes::telemetry::report_device))
        .route("/api/telemetry/error", post(routes::telemetry::report_error))
        .route("/api/telemetry/devices", get(routes::telemetry::list_devices))
        // Proxy com Auto-Failover & Tráfego
        .route("/proxy/stream", get(routes::proxy::stream_proxy))
        .route("/api/traffic", get(routes::traffic::get_traffic))
        .route("/health", get(routes::traffic::health))
        // Arquivos estáticos (App TV, Interaction Plugin, Speedtest UI, Player HTML5, Logos)
        .nest_service(
            "/app",
            axum::Router::new()
                .fallback_service(ServeDir::new("public/app"))
                .layer(axum::middleware::from_fn(|req: axum::extract::Request, next: axum::middleware::Next| async move {
                    let mut res = next.run(req).await;
                    res.headers_mut().insert(
                        axum::http::header::CACHE_CONTROL,
                        axum::http::HeaderValue::from_static("no-store, no-cache, must-revalidate"),
                    );
                    res
                })),
        )
        .nest_service("/plugins", ServeDir::new("public/plugins"))
        .nest_service("/assets", ServeDir::new("public/assets"))
        .layer(CompressionLayer::new())
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("PlayMax TVMSX (Rust/Axum) rodando em http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Falha ao vincular porta TCP");

    axum::serve(listener, app)
        .await
        .expect("Erro no servidor HTTP");
}

async fn version_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "PlayMax TVMSX",
        "version": crate::config::APP_VERSION,
        "versionCode": crate::config::app_version_code()
    }))
}

async fn robots_handler() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "User-agent: *\nDisallow: /\n",
    )
}

async fn root_handler(State(state): State<Arc<AppState>>, headers: HeaderMap) -> impl IntoResponse {
    let accept = headers
        .get("accept")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if accept.contains("text/html") {
        let ver = crate::config::APP_VERSION;
        return Html(format!(
            r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="UTF-8"><title>PlayMax TVMSX</title>
<style>body{{background:#090d16;color:#f8fafc;font-family:system-ui,sans-serif;padding:40px;max-width:720px;margin:auto}}
a{{color:#38bdf8;text-decoration:none}}li{{margin:10px 0}}code{{background:#1e293b;padding:2px 8px;border-radius:6px}}</style></head>
<body><img src="/assets/logo.png" alt="PlayMax TV" style="height:54px;margin-bottom:16px"><h1>PlayMax TVMSX (Rust/Axum v{ver})</h1><p>Servidor ativo. Links de teste:</p><ul>
<li><a href="/app/index.html"><strong>Abrir Interface Smart TV (WebApp)</strong></a></li>
<li><a href="/start.json">/start.json</a> (Entrada Media Station X)</li>
<li><a href="/msx/home.json">/msx/home.json</a> (Home / MAC do aparelho)</li>
<li><a href="/msx/sports.json">/msx/sports.json</a> (Agenda APIFut)</li>
<li><a href="/plugins/speedtest.html">/plugins/speedtest.html</a> (Teste de Velocidade HTML5)</li>
<li><a href="/plugins/player.html">/plugins/player.html</a> (Player HTML5 hls.js)</li>
<li><a href="/api/traffic">/api/traffic</a> (Métricas em tempo real)</li>
<li><a href="/version.json">/version.json</a> (Versão unificada)</li>
</ul></body></html>"#
        ))
        .into_response();
    }

    let mac_address = services::mac::resolve_persistent_mac(&headers, None);
    let base = routes::msx::resolve_base_url(&headers, &state.config);
    Json(services::msx_builder::build_start_json(&base, &mac_address)).into_response()
}
