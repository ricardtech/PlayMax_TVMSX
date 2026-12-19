use serde_json::{json, Value};

use crate::config::AppConfig;
use crate::services::apifut::{channel_matches_broadcasters, ApiFutJogo};
use crate::services::xtream::{AccountSummary, CategoryItem, ChannelItem, SeriesItem, VodItem};

/// Constrói o `start.json` do Media Station X usando `content:` apontando para `/msx/entry.json`.
pub fn build_start_json(base: &str, mac_address: &str) -> Value {
    let mac_q = urlencoding::encode(mac_address);

    json!({
        "name": "PlayMax TV",
        "version": crate::config::APP_VERSION,
        "parameter": format!("content:{base}/msx/entry.json?device_id={mac_q}"),
        "welcome": "none",
        "dictionary": {
            "pt": "Português"
        },
        "plugin": {
            "interaction": format!("{base}/plugins/interaction.html?device_id={mac_q}")
        }
    })
}

/// Página de entrada `content:` que abre automaticamente o WebApp full-screen (`link:`) sem barra lateral cinza.
pub fn build_entry_json(base: &str, mac_address: &str) -> Value {
    let mac_q = urlencoding::encode(mac_address);
    let link_action = format!("link:{base}/app/index.html?device_id={mac_q}");
    json!({
        "type": "pages",
        "headline": "PlayMax TV",
        "ready": {
            "action": link_action
        },
        "pages": [
            {
                "items": [
                    {
                        "type": "button",
                        "layout": "1,2,4,2",
                        "icon": "live-tv",
                        "color": "msx-blue",
                        "label": "Entrar no PlayMax TV",
                        "action": format!("link:{base}/app/index.html?device_id={mac_q}")
                    }
                ]
            }
        ]
    })
}

/// Constrói o menu lateral principal do MSX com a logo oficial PlayMax e fundo cinematográfico.
pub fn build_menu_json(base: &str, mac_address: &str) -> Value {
    let mac_q = urlencoding::encode(mac_address);

    json!({
        "logo": format!("{base}/assets/logo.png"),
        "headline": "PlayMax TV",
        "extension": format!("{{col:msx-white}}MAC: {mac_address} • v{}", crate::config::APP_VERSION),
        "background": format!("{base}/assets/bg.svg"),
        "menu": [
            {
                "icon": "home",
                "label": "Início",
                "data": format!("{base}/msx/home.json?device_id={mac_q}")
            },
            {
                "icon": "live-tv",
                "label": "TV ao Vivo",
                "data": format!("{base}/msx/live.json?device_id={mac_q}")
            },
            {
                "icon": "movie",
                "label": "Filmes",
                "data": format!("{base}/msx/vod.json?device_id={mac_q}")
            },
            {
                "icon": "tv",
                "label": "Séries",
                "data": format!("{base}/msx/series.json?device_id={mac_q}")
            },
            {
                "icon": "sports-soccer",
                "label": "Esportes",
                "data": format!("{base}/msx/sports.json?device_id={mac_q}")
            },
            {
                "icon": "settings",
                "label": "Configurações",
                "data": format!("{base}/msx/account.json?device_id={mac_q}")
            }
        ]
    })
}

/// Constrói a Home Híbrida em grade 6x6 100% compatível com MSX nativo.
pub fn build_home_json(
    cfg: &AppConfig,
    base: &str,
    mac_address: &str,
    account: &AccountSummary,
    featured_vod: Option<&VodItem>,
    recent_vods: &[VodItem],
) -> Value {
    let mac_q = urlencoding::encode(mac_address);

    if !account.authenticated {
        return json!({
            "type": "pages",
            "headline": "PlayMax TV",
            "extension": format!("{{col:msx-yellow}}MAC: {mac_address}"),
            "pages": [
                {
                    "items": [
                        {
                            "type": "teaser",
                            "layout": "0,0,6,2",
                            "color": "msx-glass",
                            "title": format!("{{col:msx-yellow}}MAC: {{col:msx-white}}{mac_address}"),
                            "titleFooter": format!("Status: {{col:msx-red}}{}{{col:msx-white}}  •  {}", account.status, cfg.painel_url),
                            "text": "Informe este MAC no Painel Unificado para liberar seu acesso e clique em RECARREGAR."
                        },
                        {
                            "type": "button",
                            "layout": "0,2,3,2",
                            "icon": "refresh",
                            "color": "msx-green",
                            "label": "RECARREGAR",
                            "action": "reload"
                        },
                        {
                            "type": "button",
                            "layout": "3,2,3,2",
                            "icon": "settings",
                            "color": "msx-blue",
                            "label": "CONFIGURAÇÕES",
                            "action": format!("content:{base}/msx/account.json?device_id={mac_q}")
                        }
                    ]
                }
            ]
        });
    }

    let hero_title = featured_vod.map(|v| v.title.as_str()).unwrap_or("PlayMax TV 4K");
    let hero_plot = featured_vod
        .and_then(|v| v.plot.as_deref())
        .unwrap_or("Streaming inteligente com failover automático, detecção de qualidade e suporte para Smart TVs.");
    let hero_badge = featured_vod.map(|v| v.quality.label()).unwrap_or("4K");
    let hero_action = featured_vod
        .map(|v| build_proxy_play_action(base, &v.stream_url, &v.backup_urls, &v.title, mac_address))
        .unwrap_or_else(|| format!("content:{base}/msx/live.json?device_id={mac_q}"));

    let mut items = vec![
        json!({
            "type": "teaser",
            "layout": "0,0,6,2",
            "color": "msx-glass",
            "title": format!("{{col:msx-red}}DESTAQUE {{col:msx-white}}| {hero_title}"),
            "titleFooter": format!("{{col:msx-yellow}}{hero_badge}{{col:msx-white}}  •  {}  •  Venc: {}", account.status, account.expires_at),
            "text": hero_plot,
            "image": featured_vod.and_then(|v| v.backdrop.clone()).unwrap_or_default(),
            "imageFiller": "cover",
            "action": hero_action
        }),
        json!({
            "type": "button",
            "layout": "0,2,2,1",
            "icon": "live-tv",
            "color": "msx-red",
            "label": "TV AO VIVO",
            "action": format!("content:{base}/msx/live.json?device_id={mac_q}")
        }),
        json!({
            "type": "button",
            "layout": "2,2,2,1",
            "icon": "movie",
            "color": "msx-blue",
            "label": "FILMES",
            "action": format!("content:{base}/msx/vod.json?device_id={mac_q}")
        }),
        json!({
            "type": "button",
            "layout": "4,2,2,1",
            "icon": "tv",
            "color": "msx-purple",
            "label": "SÉRIES",
            "action": format!("content:{base}/msx/series.json?device_id={mac_q}")
        }),
        json!({
            "type": "button",
            "layout": "0,3,2,1",
            "icon": "sports-soccer",
            "color": "msx-green",
            "label": "ESPORTES",
            "action": format!("content:{base}/msx/sports.json?device_id={mac_q}")
        }),
        json!({
            "type": "button",
            "layout": "2,3,2,1",
            "icon": "settings",
            "color": "msx-glass",
            "label": "CONFIGURAÇÕES",
            "action": format!("content:{base}/msx/account.json?device_id={mac_q}")
        }),
        json!({
            "type": "button",
            "layout": "4,3,2,1",
            "icon": "refresh",
            "color": "msx-glass",
            "label": "ATUALIZAR",
            "action": "reload"
        }),
    ];

    for (idx, vod) in recent_vods.iter().take(3).enumerate() {
        let x = idx * 2;
        items.push(json!({
            "type": "default",
            "layout": format!("{x},4,2,2"),
            "title": vod.title,
            "titleFooter": format!("{{col:{}}}{}{{col:msx-white}} {}", vod.quality.badge_color(), vod.quality.label(), vod.year.as_deref().unwrap_or("")),
            "image": vod.poster.clone().unwrap_or_default(),
            "imageFiller": "cover",
            "action": build_proxy_play_action(base, &vod.stream_url, &vod.backup_urls, &vod.title, mac_address)
        }));
    }

    json!({
        "type": "pages",
        "headline": "PlayMax TV",
        "extension": format!("{{col:msx-white}}MAC: {mac_address}  |  Venc: {}", account.expires_at),
        "pages": [{ "items": items }]
    })
}

/// Constrói a tela de TV ao Vivo com agrupamentos inteligentes em grade 6x6.
pub fn build_live_json(
    base: &str,
    mac_address: &str,
    categories: &[CategoryItem],
    channels: &[ChannelItem],
    selected_category: Option<&str>,
    broadcasters: Option<&str>,
) -> Value {
    let mac_q = urlencoding::encode(mac_address);

    if channels.is_empty() {
        return build_unactivated_notice(mac_address);
    }

    let filtered: Vec<&ChannelItem> = if let Some(b_csv) = broadcasters.filter(|s| !s.trim().is_empty()) {
        let matched: Vec<&ChannelItem> = channels
            .iter()
            .filter(|c| channel_matches_broadcasters(&c.name, b_csv))
            .collect();
        if matched.is_empty() {
            channels.iter().collect()
        } else {
            matched
        }
    } else {
        match selected_category {
            Some("jogos") => channels
                .iter()
                .filter(|c| {
                    let u = c.name.to_ascii_uppercase();
                    u.contains("ESPORT") || u.contains("SPORT") || u.contains("PREMIERE") || u.contains("ESPN") || u.contains("CAZÉ") || u.contains("JOGO")
                })
                .collect(),
            Some(cat_id) if cat_id != "all" && cat_id != "watched" && cat_id != "favorites" => {
                channels.iter().filter(|c| c.category_id == cat_id).collect()
            }
            _ => channels.iter().collect(),
        }
    };

    let mut pages = Vec::new();
    let mut cat_items = vec![
        json!({
            "type": "button",
            "layout": "0,0,3,1",
            "icon": "apps",
            "label": "Todos",
            "action": format!("content:{base}/msx/live.json?device_id={mac_q}&cat=all")
        }),
        json!({
            "type": "button",
            "layout": "3,0,3,1",
            "icon": "sports-soccer",
            "color": "msx-green",
            "label": "JOGOS DO DIA",
            "action": format!("content:{base}/msx/live.json?device_id={mac_q}&cat=jogos")
        }),
        json!({
            "type": "button",
            "layout": "0,1,3,1",
            "icon": "history",
            "label": "Assistidos",
            "action": format!("content:{base}/msx/live.json?device_id={mac_q}&cat=watched")
        }),
        json!({
            "type": "button",
            "layout": "3,1,3,1",
            "icon": "star",
            "label": "Favoritos",
            "action": format!("content:{base}/msx/live.json?device_id={mac_q}&cat=favorites")
        }),
    ];

    for (i, cat) in categories.iter().take(4).enumerate() {
        let col = (i % 2) * 3;
        let row = 2 + (i / 2);
        cat_items.push(json!({
            "type": "button",
            "layout": format!("{col},{row},3,1"),
            "icon": "folder",
            "label": cat.name,
            "action": format!("content:{base}/msx/live.json?device_id={mac_q}&cat={}", urlencoding::encode(&cat.id))
        }));
    }
    pages.push(json!({ "headline": "Grupos de Canais", "items": cat_items }));

    for chunk in filtered.chunks(8) {
        let mut ch_items = Vec::new();
        for (idx, ch) in chunk.iter().enumerate() {
            let x = (idx % 2) * 3;
            let y = idx / 2;
            let q_label = ch.quality.label();
            let q_color = ch.quality.badge_color();
            ch_items.push(json!({
                "type": "default",
                "layout": format!("{x},{y},3,1"),
                "title": ch.name,
                "titleFooter": format!("{{col:{q_color}}}[{q_label}]{{col:msx-white}} Auto-Failover"),
                "icon": "live-tv",
                "image": ch.logo.clone().unwrap_or_default(),
                "action": build_proxy_play_action(base, &ch.primary_url, &ch.backup_urls, &ch.name, mac_address)
            }));
        }
        pages.push(json!({ "headline": "Canais ao Vivo", "items": ch_items }));
    }

    json!({
        "type": "pages",
        "headline": "TV ao Vivo",
        "pages": pages
    })
}

/// Constrói a tela de Filmes (VOD) com badges de qualidade em grade 6x6.
pub fn build_vod_json(
    base: &str,
    mac_address: &str,
    _categories: &[CategoryItem],
    vods: &[VodItem],
) -> Value {
    if vods.is_empty() {
        return build_unactivated_notice(mac_address);
    }

    let mut pages = Vec::new();
    for chunk in vods.chunks(6) {
        let mut items = Vec::new();
        for (idx, vod) in chunk.iter().enumerate() {
            let x = (idx % 3) * 2;
            let y = (idx / 3) * 3;
            items.push(json!({
                "type": "default",
                "layout": format!("{x},{y},2,3"),
                "title": vod.title,
                "titleFooter": format!("{{col:{}}}{}{{col:msx-white}} {}", vod.quality.badge_color(), vod.quality.label(), vod.year.as_deref().unwrap_or("")),
                "image": vod.poster.clone().unwrap_or_default(),
                "imageFiller": "cover",
                "action": build_proxy_play_action(base, &vod.stream_url, &vod.backup_urls, &vod.title, mac_address)
            }));
        }
        pages.push(json!({ "items": items }));
    }

    json!({
        "type": "pages",
        "headline": "Filmes",
        "pages": pages
    })
}

/// Constrói a tela de Séries com badges de qualidade em grade 6x6.
pub fn build_series_json(
    mac_address: &str,
    _categories: &[CategoryItem],
    series: &[SeriesItem],
) -> Value {
    if series.is_empty() {
        return build_unactivated_notice(mac_address);
    }

    let mut pages = Vec::new();
    for chunk in series.chunks(6) {
        let mut items = Vec::new();
        for (idx, s) in chunk.iter().enumerate() {
            let x = (idx % 3) * 2;
            let y = (idx / 3) * 3;
            items.push(json!({
                "type": "default",
                "layout": format!("{x},{y},2,3"),
                "title": s.title,
                "titleFooter": format!("{{col:{}}}{}{{col:msx-white}}", s.quality.badge_color(), s.quality.label()),
                "text": s.plot.clone().unwrap_or_default(),
                "image": s.cover.clone().unwrap_or_default(),
                "imageFiller": "cover"
            }));
        }
        pages.push(json!({ "items": items }));
    }

    json!({
        "type": "pages",
        "headline": "Séries",
        "pages": pages
    })
}

/// Constrói a tela Configurações & Minha Conta (com Teste de Velocidade via `link:` HTML5).
pub fn build_account_json(cfg: &AppConfig, base: &str, mac_address: &str, account: &AccountSummary) -> Value {
    let mac_q = urlencoding::encode(mac_address);

    json!({
        "type": "pages",
        "headline": "Configurações & Conta",
        "pages": [
            {
                "items": [
                    {
                        "type": "teaser",
                        "layout": "0,0,6,2",
                        "color": "msx-glass",
                        "title": format!("MAC: {mac_address}"),
                        "titleFooter": format!("Usuário: {}  •  Status: {}  •  Venc: {}", account.username, account.status, account.expires_at),
                        "text": format!("Painel: {}  •  Acesso exclusivo por MAC", cfg.painel_url)
                    },
                    {
                        "type": "button",
                        "layout": "0,2,3,2",
                        "icon": "speed",
                        "color": "msx-green",
                        "label": "TESTE DE VELOCIDADE",
                        "action": format!("link:{base}/plugins/speedtest.html?device_id={mac_q}")
                    },
                    {
                        "type": "button",
                        "layout": "3,2,3,2",
                        "icon": "refresh",
                        "color": "msx-blue",
                        "label": "RECARREGAR",
                        "action": "reload"
                    }
                ]
            }
        ]
    })
}

/// Constrói a tela de Esportes / Agenda de Jogos do Dia via APIFut em grade 6x6.
pub fn build_sports_json(base: &str, mac_address: &str, games: &[ApiFutJogo]) -> Value {
    let mac_q = urlencoding::encode(mac_address);

    if games.is_empty() {
        return json!({
            "type": "pages",
            "headline": "Esportes • Jogos do Dia",
            "pages": [{
                "items": [{
                    "type": "teaser",
                    "layout": "0,0,6,2",
                    "color": "msx-glass",
                    "title": "Nenhum jogo encontrado hoje",
                    "titleFooter": "APIFut",
                    "text": "Verifique novamente mais tarde ou acesse os canais esportivos em TV ao Vivo.",
                    "action": format!("content:{base}/msx/live.json?device_id={mac_q}&cat=jogos")
                }]
            }]
        });
    }

    let mut pages = Vec::new();
    for chunk in games.chunks(8) {
        let mut items = Vec::new();
        for (idx, g) in chunk.iter().enumerate() {
            let x = (idx % 2) * 3;
            let y = idx / 2;
            let broadcasters_csv = g
                .canais
                .iter()
                .map(|c| c.nome.as_str())
                .collect::<Vec<_>>()
                .join(", ");

            let score_or_time = if !g.placar_time1.is_empty() || !g.placar_time2.is_empty() {
                format!("{} {} x {} {}", g.time1, g.placar_time1, g.placar_time2, g.time2)
            } else {
                format!("{} x {}", g.time1, g.time2)
            };

            let status_color = if g.status.to_ascii_uppercase().contains("VIVO") {
                "msx-red"
            } else {
                "msx-green"
            };

            items.push(json!({
                "type": "default",
                "layout": format!("{x},{y},3,1"),
                "title": format!("{} • {score_or_time}", g.horario),
                "titleFooter": format!("{{col:{status_color}}}{}{{col:msx-white}} {} | {}", if g.status.is_empty() { "HOJE" } else { &g.status }, g.competicao, if broadcasters_csv.is_empty() { "Ver canais" } else { &broadcasters_csv }),
                "icon": "sports-soccer",
                "image": g.img_competicao_url,
                "action": format!("content:{base}/msx/live.json?device_id={mac_q}&broadcasters={}", urlencoding::encode(&broadcasters_csv))
            }));
        }
        pages.push(json!({ "headline": "Jogos de Hoje (APIFut)", "items": items }));
    }

    json!({
        "type": "pages",
        "headline": "Esportes • Jogos do Dia",
        "pages": pages
    })
}

fn build_unactivated_notice(mac_address: &str) -> Value {
    json!({
        "type": "pages",
        "headline": "Dispositivo não ativado",
        "pages": [
            {
                "items": [
                    {
                        "type": "teaser",
                        "layout": "0,0,6,2",
                        "color": "msx-glass",
                        "title": format!("MAC: {mac_address}"),
                        "titleFooter": "Aguardando liberação no Painel Unificado",
                        "text": "Libere este MAC em painel.ricardtv.top e clique em RECARREGAR."
                    },
                    {
                        "type": "button",
                        "layout": "0,2,3,2",
                        "icon": "refresh",
                        "color": "msx-green",
                        "label": "RECARREGAR",
                        "action": "reload"
                    }
                ]
            }
        ]
    })
}

fn build_proxy_play_action(
    base_url: &str,
    primary_url: &str,
    backups: &[String],
    title: &str,
    mac_address: &str,
) -> String {
    let mut url = format!(
        "{base_url}/proxy/stream?url={}&title={}&device_id={}",
        urlencoding::encode(primary_url),
        urlencoding::encode(title),
        urlencoding::encode(mac_address)
    );
    if !backups.is_empty() {
        let joined = backups.join("|");
        url.push_str("&backups=");
        url.push_str(&urlencoding::encode(&joined));
    }
    format!("video:{url}")
}
