use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::warn;

use crate::services::painel_client::PainelAuthSession;
use crate::services::quality::{detect_quality, VideoQuality};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryItem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelVariant {
    pub quality: VideoQuality,
    pub primary_url: String,
    pub backup_urls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelItem {
    pub id: String,
    pub name: String,
    pub category_id: String,
    pub logo: Option<String>,
    pub quality: VideoQuality,
    pub primary_url: String,
    pub backup_urls: Vec<String>,
    pub variants: Vec<ChannelVariant>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VodItem {
    pub id: String,
    pub title: String,
    pub category_id: String,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub quality: VideoQuality,
    pub stream_url: String,
    pub backup_urls: Vec<String>,
    pub added_ts: i64,
    pub year: Option<String>,
    pub plot: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesItem {
    pub id: String,
    pub title: String,
    pub category_id: String,
    pub cover: Option<String>,
    pub quality: VideoQuality,
    pub added_ts: i64,
    pub plot: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountSummary {
    pub authenticated: bool,
    pub username: String,
    pub status: String,
    pub expires_at: String,
}

#[derive(Debug, Deserialize)]
struct XtreamCatRaw {
    category_id: serde_json::Value,
    category_name: String,
}

#[derive(Debug, Deserialize)]
struct XtreamStreamRaw {
    stream_id: serde_json::Value,
    name: String,
    category_id: Option<serde_json::Value>,
    stream_icon: Option<String>,
}

#[derive(Debug, Deserialize)]
struct XtreamVodRaw {
    stream_id: serde_json::Value,
    name: String,
    category_id: Option<serde_json::Value>,
    stream_icon: Option<String>,
    container_extension: Option<String>,
    added: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct XtreamSeriesRaw {
    series_id: serde_json::Value,
    name: String,
    category_id: Option<serde_json::Value>,
    cover: Option<String>,
    plot: Option<String>,
    #[serde(rename = "last_modified")]
    last_modified: Option<serde_json::Value>,
}

/// Busca categorias e canais ao vivo usando DNS principal + backup e credenciais entregues pelo Painel Unificado.
/// Agrupa automaticamente canais repetidos (ex: Globo Bahia FHD/HD/SD/²) mantendo todas as variantes para failover.
pub async fn fetch_live_catalog(
    http: &Client,
    auth: &PainelAuthSession,
) -> (Vec<CategoryItem>, Vec<ChannelItem>) {
    if !auth.authenticated {
        return (vec![], vec![]);
    }

    let mut dns_candidates = vec![auth.primary_dns.as_str()];
    if let Some(b) = auth.backup_dns.as_deref() {
        dns_candidates.push(b);
    }

    for base in dns_candidates {
        let cat_url = format!(
            "{base}/player_api.php?username={}&password={}&action=get_live_categories",
            urlencoding::encode(&auth.username),
            urlencoding::encode(&auth.password)
        );
        let ch_url = format!(
            "{base}/player_api.php?username={}&password={}&action=get_live_streams",
            urlencoding::encode(&auth.username),
            urlencoding::encode(&auth.password)
        );

        if let (Ok(cr), Ok(sr)) = (http.get(&cat_url).send().await, http.get(&ch_url).send().await) {
            if cr.status().is_success() && sr.status().is_success() {
                if let (Ok(raw_cats), Ok(raw_streams)) = (
                    cr.json::<Vec<XtreamCatRaw>>().await,
                    sr.json::<Vec<XtreamStreamRaw>>().await,
                ) {
                    let categories = raw_cats
                        .into_iter()
                        .map(|c| CategoryItem {
                            id: json_val_to_string(&c.category_id),
                            name: c.category_name,
                        })
                        .collect();

                    let raw_channels: Vec<ChannelItem> = raw_streams
                        .into_iter()
                        .map(|s| {
                            let sid = json_val_to_string(&s.stream_id);
                            let cid = s
                                .category_id
                                .as_ref()
                                .map(json_val_to_string)
                                .unwrap_or_else(|| "0".to_string());
                            let primary = format!(
                                "{base}/live/{}/{}/{sid}.m3u8",
                                urlencoding::encode(&auth.username),
                                urlencoding::encode(&auth.password)
                            );
                            let backups: Vec<String> = auth
                                .backup_dns
                                .iter()
                                .filter(|b| b.as_str() != base)
                                .map(|b| {
                                    format!(
                                        "{b}/live/{}/{}/{sid}.m3u8",
                                        urlencoding::encode(&auth.username),
                                        urlencoding::encode(&auth.password)
                                    )
                                })
                                .collect();
                            let quality = detect_quality(&s.name);
                            ChannelItem {
                                id: sid,
                                quality,
                                name: s.name,
                                category_id: cid,
                                logo: s.stream_icon.filter(|i| !i.trim().is_empty()),
                                variants: vec![ChannelVariant {
                                    quality,
                                    primary_url: primary.clone(),
                                    backup_urls: backups.clone(),
                                }],
                                primary_url: primary,
                                backup_urls: backups,
                            }
                        })
                        .collect();

                    return (categories, group_channels(raw_channels));
                }
            }
        }
        warn!("Falha ao consultar Live API no DNS {base}; tentando próximo DNS se disponível.");
    }

    (vec![], vec![])
}

/// Normaliza o nome base do canal removendo tags de qualidade (`4K`, `FHD`, `HD`, `SD`, `²`, `³`, `[H265]`)
/// para agrupar canais duplicados mantendo todas as fontes para troca automática em instabilidade.
pub fn normalize_channel_base_name(name: &str) -> String {
    let cleaned = name
        .replace(['²', '³', '¹'], " ")
        .replace(['[', ']', '(', ')'], " ");
    let stop_words = [
        "4K", "UHD", "2160P", "FHD", "1080P", "FULL", "HD", "720P", "SD", "480P",
        "H265", "HEVC", "H264", "BACKUP", "ALT", "ALTERNATIVO", "OPCAO", "OPÇÃO",
    ];
    let tokens: Vec<&str> = cleaned
        .split_whitespace()
        .filter(|t| !stop_words.contains(&t.to_ascii_uppercase().as_str()))
        .collect();
    if tokens.is_empty() {
        name.trim().to_string()
    } else {
        tokens.join(" ")
    }
}

/// Agrupa canais com mesmo nome base dentro da mesma categoria em um único item com múltiplas fontes.
pub fn group_channels(channels: Vec<ChannelItem>) -> Vec<ChannelItem> {
    let mut order: Vec<(String, String)> = Vec::new();
    let mut groups: HashMap<(String, String), Vec<ChannelItem>> = HashMap::new();

    for ch in channels {
        let base = normalize_channel_base_name(&ch.name).to_ascii_uppercase();
        let key = (ch.category_id.clone(), base);
        if !groups.contains_key(&key) {
            order.push(key.clone());
        }
        groups.entry(key).or_default().push(ch);
    }

    order
        .into_iter()
        .filter_map(|key| {
            let mut items = groups.remove(&key)?;
            if items.len() == 1 {
                return items.into_iter().next();
            }

            // Ordena variantes por prioridade de qualidade (FHD > 4K > HD > SD > Unknown)
            items.sort_by_key(|c| match c.quality {
                VideoQuality::Fhd1080p => 0,
                VideoQuality::Uhd4K => 1,
                VideoQuality::Hd720p => 2,
                VideoQuality::Sd => 3,
                VideoQuality::Unknown => 4,
            });

            let first = &items[0];
            let base_display = normalize_channel_base_name(&first.name);
            let mut all_backups = Vec::new();
            let mut variants = Vec::new();

            for (idx, it) in items.iter().enumerate() {
                variants.push(ChannelVariant {
                    quality: it.quality,
                    primary_url: it.primary_url.clone(),
                    backup_urls: it.backup_urls.clone(),
                });
                if idx > 0 {
                    all_backups.push(it.primary_url.clone());
                }
                all_backups.extend(it.backup_urls.iter().cloned());
            }

            Some(ChannelItem {
                id: first.id.clone(),
                name: base_display,
                category_id: first.category_id.clone(),
                logo: items.iter().find_map(|i| i.logo.clone()),
                quality: first.quality,
                primary_url: first.primary_url.clone(),
                backup_urls: all_backups,
                variants,
            })
        })
        .collect()
}

/// Busca TODOS os filmes (VOD) ordenados dos mais recentes para os mais antigos.
pub async fn fetch_vod_catalog(
    http: &Client,
    auth: &PainelAuthSession,
) -> (Vec<CategoryItem>, Vec<VodItem>) {
    if !auth.authenticated {
        return (vec![], vec![]);
    }

    let mut dns_candidates = vec![auth.primary_dns.as_str()];
    if let Some(b) = auth.backup_dns.as_deref() {
        dns_candidates.push(b);
    }

    for base in dns_candidates {
        let cat_url = format!(
            "{base}/player_api.php?username={}&password={}&action=get_vod_categories",
            urlencoding::encode(&auth.username),
            urlencoding::encode(&auth.password)
        );
        let vod_url = format!(
            "{base}/player_api.php?username={}&password={}&action=get_vod_streams",
            urlencoding::encode(&auth.username),
            urlencoding::encode(&auth.password)
        );

        if let (Ok(cr), Ok(vr)) = (http.get(&cat_url).send().await, http.get(&vod_url).send().await) {
            if cr.status().is_success() && vr.status().is_success() {
                if let (Ok(raw_cats), Ok(raw_vods)) = (
                    cr.json::<Vec<XtreamCatRaw>>().await,
                    vr.json::<Vec<XtreamVodRaw>>().await,
                ) {
                    let categories = raw_cats
                        .into_iter()
                        .map(|c| CategoryItem {
                            id: json_val_to_string(&c.category_id),
                            name: c.category_name,
                        })
                        .collect();

                    let mut vods: Vec<VodItem> = raw_vods
                        .into_iter()
                        .map(|v| {
                            let sid = json_val_to_string(&v.stream_id);
                            let ext = v.container_extension.unwrap_or_else(|| "mp4".to_string());
                            let cid = v
                                .category_id
                                .as_ref()
                                .map(json_val_to_string)
                                .unwrap_or_else(|| "0".to_string());
                            let added_ts = v
                                .added
                                .as_ref()
                                .and_then(json_val_to_i64)
                                .unwrap_or_else(|| sid.parse::<i64>().unwrap_or(0));
                            let backup_urls = auth
                                .backup_dns
                                .iter()
                                .filter(|b| b.as_str() != base)
                                .map(|b| {
                                    format!(
                                        "{b}/movie/{}/{}/{sid}.{ext}",
                                        urlencoding::encode(&auth.username),
                                        urlencoding::encode(&auth.password)
                                    )
                                })
                                .collect();
                            VodItem {
                                id: sid.clone(),
                                quality: detect_quality(&v.name),
                                title: v.name,
                                category_id: cid,
                                poster: v.stream_icon.filter(|i| !i.trim().is_empty()),
                                backdrop: None,
                                stream_url: format!(
                                    "{base}/movie/{}/{}/{sid}.{ext}",
                                    urlencoding::encode(&auth.username),
                                    urlencoding::encode(&auth.password)
                                ),
                                backup_urls,
                                added_ts,
                                year: None,
                                plot: None,
                            }
                        })
                        .collect();

                    vods.sort_by(|a, b| b.added_ts.cmp(&a.added_ts));
                    return (categories, vods);
                }
            }
        }
    }

    (vec![], vec![])
}

/// Busca TODAS as séries ordenadas das mais recentes para as mais antigas.
pub async fn fetch_series_catalog(
    http: &Client,
    auth: &PainelAuthSession,
) -> (Vec<CategoryItem>, Vec<SeriesItem>) {
    if !auth.authenticated {
        return (vec![], vec![]);
    }

    let mut dns_candidates = vec![auth.primary_dns.as_str()];
    if let Some(b) = auth.backup_dns.as_deref() {
        dns_candidates.push(b);
    }

    for base in dns_candidates {
        let cat_url = format!(
            "{base}/player_api.php?username={}&password={}&action=get_series_categories",
            urlencoding::encode(&auth.username),
            urlencoding::encode(&auth.password)
        );
        let ser_url = format!(
            "{base}/player_api.php?username={}&password={}&action=get_series",
            urlencoding::encode(&auth.username),
            urlencoding::encode(&auth.password)
        );

        if let (Ok(cr), Ok(sr)) = (http.get(&cat_url).send().await, http.get(&ser_url).send().await) {
            if cr.status().is_success() && sr.status().is_success() {
                if let (Ok(raw_cats), Ok(raw_series)) = (
                    cr.json::<Vec<XtreamCatRaw>>().await,
                    sr.json::<Vec<XtreamSeriesRaw>>().await,
                ) {
                    let categories = raw_cats
                        .into_iter()
                        .map(|c| CategoryItem {
                            id: json_val_to_string(&c.category_id),
                            name: c.category_name,
                        })
                        .collect();

                    let mut series: Vec<SeriesItem> = raw_series
                        .into_iter()
                        .map(|s| {
                            let sid = json_val_to_string(&s.series_id);
                            let added_ts = s
                                .last_modified
                                .as_ref()
                                .and_then(json_val_to_i64)
                                .unwrap_or_else(|| sid.parse::<i64>().unwrap_or(0));
                            SeriesItem {
                                id: sid,
                                quality: detect_quality(&s.name),
                                title: s.name,
                                category_id: s
                                    .category_id
                                    .as_ref()
                                    .map(json_val_to_string)
                                    .unwrap_or_else(|| "0".to_string()),
                                cover: s.cover.filter(|i| !i.trim().is_empty()),
                                added_ts,
                                plot: s.plot.filter(|p| !p.trim().is_empty()),
                            }
                        })
                        .collect();

                    series.sort_by(|a, b| b.added_ts.cmp(&a.added_ts));
                    return (categories, series);
                }
            }
        }
    }

    (vec![], vec![])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VodDetail {
    pub id: String,
    pub title: String,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub plot: Option<String>,
    pub genre: Option<String>,
    pub duration: Option<String>,
    pub rating: Option<String>,
    pub release_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpisodeItem {
    pub id: String,
    pub season: String,
    pub episode_num: String,
    pub title: String,
    pub duration: Option<String>,
    pub thumb: Option<String>,
    pub stream_url: String,
    pub backup_urls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesDetail {
    pub id: String,
    pub title: String,
    pub cover: Option<String>,
    pub backdrop: Option<String>,
    pub plot: Option<String>,
    pub genre: Option<String>,
    pub rating: Option<String>,
    pub seasons: Vec<String>,
    pub episodes: Vec<EpisodeItem>,
}

/// Busca detalhes completos (sinopse, duração, nota, gênero) de um filme na Xtream API.
pub async fn fetch_vod_info(http: &Client, auth: &PainelAuthSession, vod_id: &str) -> Option<VodDetail> {
    if !auth.authenticated {
        return None;
    }
    let url = format!(
        "{}/player_api.php?username={}&password={}&action=get_vod_info&vod_id={}",
        auth.primary_dns,
        urlencoding::encode(&auth.username),
        urlencoding::encode(&auth.password),
        urlencoding::encode(vod_id)
    );
    let resp = http.get(&url).send().await.ok()?;
    let v: serde_json::Value = resp.json().await.ok()?;
    let info = v.get("info")?;
    let movie_data = v.get("movie_data");

    Some(VodDetail {
        id: vod_id.to_string(),
        title: movie_data
            .and_then(|m| m.get("name"))
            .and_then(|x| x.as_str())
            .or_else(|| info.get("name").and_then(|x| x.as_str()))
            .unwrap_or("Filme")
            .to_string(),
        poster: info.get("movie_image").and_then(|x| x.as_str()).map(str::to_string),
        backdrop: info
            .get("backdrop_path")
            .and_then(|x| x.as_array())
            .and_then(|a| a.first())
            .and_then(|x| x.as_str())
            .map(str::to_string),
        plot: info.get("plot").and_then(|x| x.as_str()).map(str::to_string),
        genre: info.get("genre").and_then(|x| x.as_str()).map(str::to_string),
        duration: info.get("duration").and_then(|x| x.as_str()).map(str::to_string),
        rating: info.get("rating").and_then(|x| x.as_str()).map(str::to_string),
        release_date: info.get("releasedate").and_then(|x| x.as_str()).map(str::to_string),
    })
}

/// Busca temporadas e todos os episódios de uma série na Xtream API.
pub async fn fetch_series_info(
    http: &Client,
    auth: &PainelAuthSession,
    series_id: &str,
) -> Option<SeriesDetail> {
    if !auth.authenticated {
        return None;
    }
    let url = format!(
        "{}/player_api.php?username={}&password={}&action=get_series_info&series_id={}",
        auth.primary_dns,
        urlencoding::encode(&auth.username),
        urlencoding::encode(&auth.password),
        urlencoding::encode(series_id)
    );
    let resp = http.get(&url).send().await.ok()?;
    let v: serde_json::Value = resp.json().await.ok()?;
    let info = v.get("info")?;

    let mut episodes = Vec::new();
    let mut seasons = Vec::new();

    if let Some(ep_map) = v.get("episodes").and_then(|e| e.as_object()) {
        let mut season_keys: Vec<String> = ep_map.keys().cloned().collect();
        season_keys.sort_by_key(|k| k.parse::<i32>().unwrap_or(999));

        for s_key in season_keys {
            seasons.push(s_key.clone());
            if let Some(arr) = ep_map.get(&s_key).and_then(|x| x.as_array()) {
                for ep in arr {
                    let eid = ep.get("id").map(json_val_to_string).unwrap_or_default();
                    let ext = ep
                        .get("container_extension")
                        .and_then(|x| x.as_str())
                        .unwrap_or("mp4");
                    let ep_num = ep.get("episode_num").map(json_val_to_string).unwrap_or_default();
                    let title = ep
                        .get("title")
                        .and_then(|x| x.as_str())
                        .unwrap_or("Episódio")
                        .to_string();
                    let ep_info = ep.get("info");
                    let duration = ep_info
                        .and_then(|i| i.get("duration"))
                        .and_then(|x| x.as_str())
                        .map(str::to_string);
                    let thumb = ep_info
                        .and_then(|i| i.get("movie_image"))
                        .and_then(|x| x.as_str())
                        .map(str::to_string);

                    let stream_url = format!(
                        "{}/series/{}/{}/{eid}.{ext}",
                        auth.primary_dns,
                        urlencoding::encode(&auth.username),
                        urlencoding::encode(&auth.password)
                    );
                    let backup_urls = auth
                        .backup_dns
                        .iter()
                        .map(|b| {
                            format!(
                                "{b}/series/{}/{}/{eid}.{ext}",
                                urlencoding::encode(&auth.username),
                                urlencoding::encode(&auth.password)
                            )
                        })
                        .collect();

                    episodes.push(EpisodeItem {
                        id: eid,
                        season: s_key.clone(),
                        episode_num: ep_num,
                        title,
                        duration,
                        thumb,
                        stream_url,
                        backup_urls,
                    });
                }
            }
        }
    }

    Some(SeriesDetail {
        id: series_id.to_string(),
        title: info
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or("Série")
            .to_string(),
        cover: info.get("cover").and_then(|x| x.as_str()).map(str::to_string),
        backdrop: info
            .get("backdrop_path")
            .and_then(|x| x.as_array())
            .and_then(|a| a.first())
            .and_then(|x| x.as_str())
            .map(str::to_string),
        plot: info.get("plot").and_then(|x| x.as_str()).map(str::to_string),
        genre: info.get("genre").and_then(|x| x.as_str()).map(str::to_string),
        rating: info.get("rating").and_then(|x| x.as_str()).map(str::to_string),
        seasons,
        episodes,
    })
}

/// Item simplificado de programação (EPG) retornado para o Mini-Player da TV ao Vivo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpgProgramItem {
    pub title: String,
    pub description: String,
    pub start_time: String,
    pub end_time: String,
}

/// Busca os próximos programas (EPG curto — Agora e A Seguir) de um canal na Xtream API.
pub async fn fetch_short_epg(
    http: &Client,
    auth: &PainelAuthSession,
    stream_id: &str,
) -> Vec<EpgProgramItem> {
    if !auth.authenticated || stream_id.trim().is_empty() {
        return vec![];
    }
    let url = format!(
        "{}/player_api.php?username={}&password={}&action=get_short_epg&stream_id={}&limit=4",
        auth.primary_dns,
        urlencoding::encode(&auth.username),
        urlencoding::encode(&auth.password),
        urlencoding::encode(stream_id.trim())
    );
    let resp = match http.get(&url).send().await {
        Ok(r) => r,
        Err(_) => return vec![],
    };
    let v: serde_json::Value = match resp.json().await {
        Ok(val) => val,
        Err(_) => return vec![],
    };
    let Some(arr) = v.get("epg_listings").and_then(|x| x.as_array()) else {
        return vec![];
    };
    arr.iter()
        .take(4)
        .filter_map(|item| {
            let raw_title = item.get("title").and_then(|x| x.as_str()).unwrap_or("").trim();
            if raw_title.is_empty() {
                return None;
            }
            let title = decode_base64_utf8(raw_title);
            let raw_desc = item.get("description").and_then(|x| x.as_str()).unwrap_or("").trim();
            let description = if raw_desc.is_empty() {
                String::new()
            } else {
                decode_base64_utf8(raw_desc)
            };
            let start_raw = item.get("start").and_then(|x| x.as_str()).unwrap_or("");
            let end_raw = item.get("end").and_then(|x| x.as_str()).unwrap_or("");
            Some(EpgProgramItem {
                title,
                description,
                start_time: extract_hhmm(start_raw),
                end_time: extract_hhmm(end_raw),
            })
        })
        .collect()
}

fn extract_hhmm(raw: &str) -> String {
    let s = raw.trim();
    if let Some(time_part) = s.split(|c| c == ' ' || c == 'T').nth(1) {
        let hm: Vec<&str> = time_part.trim_end_matches('Z').split(':').collect();
        if hm.len() >= 2 && hm[0].len() == 2 && hm[1].len() == 2 {
            return format!("{}:{}", hm[0], hm[1]);
        }
    }
    String::new()
}

fn decode_base64_utf8(input: &str) -> String {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.is_empty() || clean.len() % 4 != 0 {
        return input.to_string();
    }
    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    let val = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    for chunk in clean.chunks(4) {
        let a = match val(chunk[0]) { Some(v) => v, None => return input.to_string() };
        let b = match val(chunk[1]) { Some(v) => v, None => return input.to_string() };
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = match val(chunk[2]) { Some(v) => v, None => return input.to_string() };
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = match val(chunk[3]) { Some(v) => v, None => return input.to_string() };
                out.push((c << 6) | d);
            }
        }
    }
    match String::from_utf8(out) {
        Ok(decoded) if !decoded.trim().is_empty() && !decoded.chars().any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t') => decoded,
        _ => input.to_string(),
    }
}

/// Formata datas ISO (`YYYY-MM-DD`, `YYYY-MM-DDTHH:MM`, etc.) ou timestamps para o padrão brasileiro `DD/MM/AAAA HH:MM`.
pub fn format_br_date(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("null") || s.eq_ignore_ascii_case("none") {
        return "Não informado".to_string();
    }
    if s.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(ts) = s.parse::<i64>() {
            if let Ok(ts) = jiff::Timestamp::from_second(ts) {
                return ts.strftime("%d/%m/%Y %H:%M").to_string();
            }
        }
    }
    let parts: Vec<&str> = s.split(|c| c == 'T' || c == ' ').collect();
    let date_part = parts.first().copied().unwrap_or("");
    let ymd: Vec<&str> = date_part.split('-').collect();
    if ymd.len() == 3 && ymd[0].len() == 4 && ymd[1].len() == 2 && ymd[2].len() == 2 {
        let br_date = format!("{}/{}/{}", ymd[2], ymd[1], ymd[0]);
        if let Some(time_raw) = parts.get(1) {
            let hhmm: Vec<&str> = time_raw
                .trim_end_matches('Z')
                .split(':')
                .collect();
            if hhmm.len() >= 2 && hhmm[0].len() == 2 && hhmm[1].len() == 2 {
                return format!("{br_date} {}:{}", hhmm[0], hhmm[1]);
            }
        }
        return br_date;
    }
    s.to_string()
}

pub fn account_summary_from_auth(auth: &PainelAuthSession) -> AccountSummary {
    AccountSummary {
        authenticated: auth.authenticated,
        username: if auth.username.is_empty() {
            "Aguardando ativação".to_string()
        } else {
            auth.username.clone()
        },
        status: auth.status_label.clone(),
        expires_at: format_br_date(&auth.expire_date),
    }
}

fn json_val_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

fn json_val_to_i64(v: &serde_json::Value) -> Option<i64> {
    match v {
        serde_json::Value::Number(n) => n.as_i64(),
        serde_json::Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_duplicate_channels_by_base_name() {
        let mk = |id: &str, name: &str, q: VideoQuality| ChannelItem {
            id: id.into(),
            name: name.into(),
            category_id: "10".into(),
            logo: None,
            quality: q,
            primary_url: format!("http://dns/{id}.m3u8"),
            backup_urls: vec![],
            variants: vec![],
        };
        let grouped = group_channels(vec![
            mk("1", "GLOBO BAHIA HD", VideoQuality::Hd720p),
            mk("2", "GLOBO BAHIA FHD", VideoQuality::Fhd1080p),
            mk("3", "GLOBO BAHIA FHD²", VideoQuality::Fhd1080p),
            mk("4", "GLOBO BAHIA SD", VideoQuality::Sd),
        ]);
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].name, "GLOBO BAHIA");
        assert_eq!(grouped[0].variants.len(), 4);
        assert_eq!(grouped[0].backup_urls.len(), 3);
    }

    #[test]
    fn decodes_xtream_epg_base64_and_hhmm() {
        assert_eq!(decode_base64_utf8("Sm9ybmFsIE5hY2lvbmFs"), "Jornal Nacional");
        assert_eq!(decode_base64_utf8("Jornal Hoje"), "Jornal Hoje");
        assert_eq!(extract_hhmm("2026-12-19 20:30:00"), "20:30");
    }
}
