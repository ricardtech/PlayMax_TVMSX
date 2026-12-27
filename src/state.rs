use moka::future::Cache;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, RwLock};

use crate::config::AppConfig;
use crate::services::apifut::ApiFutJogo;
use crate::services::painel_client::PainelAuthSession;
use crate::services::traffic::TrafficTracker;
use crate::services::xtream::{CategoryItem, ChannelItem, EpgProgramItem, SeriesDetail, SeriesItem, VodDetail, VodItem};

/// Wrapper para suporte a Stale-While-Revalidate (SWR): mantém o dado disponível
/// em RAM por até 4h e renova em segundo plano quando ultrapassa o `soft_ttl`.
#[derive(Debug, Clone)]
pub struct CachedEntry<T> {
    pub data: T,
    pub fetched_at: Instant,
}

impl<T> CachedEntry<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            fetched_at: Instant::now(),
        }
    }

    pub fn is_stale(&self, soft_ttl: Duration) -> bool {
        self.fetched_at.elapsed() >= soft_ttl
    }
}

pub const LIVE_SOFT_TTL: Duration = Duration::from_secs(900);    // 15 min
pub const VOD_SOFT_TTL: Duration = Duration::from_secs(1800);    // 30 min
pub const SERIES_SOFT_TTL: Duration = Duration::from_secs(1800); // 30 min
pub const SPORTS_SOFT_TTL: Duration = Duration::from_secs(300);  // 5 min

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortLink {
    pub code: String,
    pub target_url: String,
    pub created_at: String,
    pub clicks: u64,
    pub isgd_url: Option<String>,
}

/// Estado compartilhado da aplicação com caches Moka (SWR + compartilhado por DNS/conta) e rastreador atômico de tráfego.
pub struct AppState {
    pub config: AppConfig,
    pub http: Client,
    pub traffic: TrafficTracker,
    pub auth_cache: Cache<String, PainelAuthSession>,
    pub live_cache: Cache<String, CachedEntry<(Vec<CategoryItem>, Vec<ChannelItem>)>>,
    pub vod_cache: Cache<String, CachedEntry<(Vec<CategoryItem>, Vec<VodItem>)>>,
    pub series_cache: Cache<String, CachedEntry<(Vec<CategoryItem>, Vec<SeriesItem>)>>,
    pub sports_cache: Cache<String, CachedEntry<Vec<ApiFutJogo>>>,
    pub epg_cache: Cache<String, Vec<EpgProgramItem>>,
    pub vod_info_cache: Cache<String, Option<VodDetail>>,
    pub series_info_cache: Cache<String, Option<SeriesDetail>>,
    pub refreshing_keys: Mutex<HashSet<String>>,
    pub shortlinks: RwLock<HashMap<String, ShortLink>>,
}

impl AppState {
    pub async fn new(config: AppConfig) -> Arc<Self> {
        let http = Client::builder()
            .connect_timeout(Duration::from_millis(config.stream_connect_timeout_ms.max(12_000)))
            .pool_max_idle_per_host(64)
            .user_agent(format!("PlayMax-TVMSX/{}", crate::config::APP_VERSION))
            .build()
            .expect("Falha ao inicializar reqwest Client");

        let auth_cache = Cache::builder()
            .max_capacity(10_000)
            .time_to_live(Duration::from_secs(300))
            .build();

        // Hard TTL de 4h para SWR: entrega imediata em 0ms enquanto revalida em background
        let live_cache = Cache::builder()
            .max_capacity(500)
            .time_to_live(Duration::from_secs(14_400))
            .build();

        let vod_cache = Cache::builder()
            .max_capacity(500)
            .time_to_live(Duration::from_secs(14_400))
            .build();

        let series_cache = Cache::builder()
            .max_capacity(500)
            .time_to_live(Duration::from_secs(14_400))
            .build();

        let sports_cache = Cache::builder()
            .max_capacity(4)
            .time_to_live(Duration::from_secs(3_600))
            .build();

        let epg_cache = Cache::builder()
            .max_capacity(2_000)
            .time_to_live(Duration::from_secs(60))
            .build();

        let vod_info_cache = Cache::builder()
            .max_capacity(2_000)
            .time_to_live(Duration::from_secs(1_800))
            .build();

        let series_info_cache = Cache::builder()
            .max_capacity(2_000)
            .time_to_live(Duration::from_secs(1_800))
            .build();

        let initial_links = load_shortlinks(&config.shortener_storage_path).await;

        Arc::new(Self {
            config,
            http,
            traffic: TrafficTracker::new(),
            auth_cache,
            live_cache,
            vod_cache,
            series_cache,
            sports_cache,
            epg_cache,
            vod_info_cache,
            series_info_cache,
            refreshing_keys: Mutex::new(HashSet::new()),
            shortlinks: RwLock::new(initial_links),
        })
    }

    pub async fn persist_shortlinks(&self) {
        let map = self.shortlinks.read().await;
        let path = Path::new(&self.config.shortener_storage_path);
        if let Some(parent) = path.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        if let Ok(json) = serde_json::to_string_pretty(&*map) {
            let _ = tokio::fs::write(path, json).await;
        }
    }
}

async fn load_shortlinks(path_str: &str) -> HashMap<String, ShortLink> {
    let path = Path::new(path_str);
    if let Ok(raw) = tokio::fs::read_to_string(path).await {
        if let Ok(parsed) = serde_json::from_str::<HashMap<String, ShortLink>>(&raw) {
            return parsed;
        }
    }
    HashMap::new()
}
