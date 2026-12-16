# Documentação Técnica Completa — PlayMax TVMSX (`v8.0.1`)

## 1. Visão Geral e Arquitetura
O **PlayMax TVMSX** é o servidor oficial **Media Station X (MSX)** do ecossistema PlayMax voltado para **Smart TVs não-Android** (Samsung Tizen, LG webOS, Hisense VIDAA, Philips/Panasonic/AOC Linux, Apple iOS/iPadOS), celulares via MSX e navegadores Web, enquanto dispositivos Android dedicados utilizam o APK nativo **PlayMax_v7**.

- **Runtime**: **Rust (`Axum 0.7` + `Tokio` + `Reqwest 0.12` + `Moka 0.12`)**, sem garbage collector, garantindo consumo mínimo de RAM (~15–40 MB) sob alta concorrência (`128M` no Docker Compose, sem exposição de porta no host — tráfego via Cloudflare Tunnel).
- **Autenticação e DNS dinâmicos**: Todo dispositivo recebe um **MAC persistente** (`src/services/mac.rs`, imutável mesmo após reinstalar ou remover o link no MSX) e é autenticado via `POST {PAINEL_URL}/api/v2/auth` (`https://painel.ricardtv.top/api/v2/auth`) com `version_code: 80000` e `app_version: "8.0.0"`. DNS principal, backup e credenciais ficam **apenas no backend** e nunca são serializados para a interface do cliente.
- **Sincronização Cross-Device (`/api/app/favorites` e `/api/app/progress`)**: Proxy direto para `/api/v2/favorites?profile_id=` e `/api/v2/progress?profile_id=` do Painel Unificado, compartilhando favoritos e histórico com o **PlayMax_v7**.
- **Telemetria Unificada Aptabase (`Play Max`)**: A chave `A-SH-3993755009` e o endpoint `https://telemetry.ricardtech.top` estão embutidos em `src/services/aptabase.rs`, enviando eventos (`Reproduzir Canal`, `Reproduzir Filme`, `Reproduzir Série`, `Teste de Velocidade`, `Abriu Aplicativo`) e erros (`/api/v0/error`) com `Usuário`, `ID de Instalação`, `Pacote` (`top.ricardtv.msx`), `Tipo`, `Categoria`, `Série`, `Episódio`, `Conexão` e `Servidor DNS` (injetado no backend).
- **Cloudflare Tunnel Auto-HTTPS**: `resolve_base_url` em `src/routes/msx.rs` detecta `x-forwarded-proto: https` e `cf-visitor` para responder `https://<host>` (`https://pmtv.top`) automaticamente.

## 2. Módulos Principais e Frontend
- `src/config.rs`: Configurações de runtime (`PORT`, `PUBLIC_MSX_URL`, `PAINEL_URL`, `ADMIN_API_TOKEN`, `SHORTENER_STORAGE_PATH`, `STREAM_*`).
- `src/services/mac.rs`: Geração determinística e persistente de MAC (`XX:XX:XX:XX:XX:XX`).
- `src/services/painel_client.rs`: Cliente da API v2 do Painel Unificado (`/api/v2/auth`) com cache Moka por `device_id`.
- `src/services/xtream.rs`: Consome catálogo Live/VOD/Séries (mais recentes primeiro), agrupa canais repetidos para failover, formata datas para o padrão brasileiro (`format_br_date` → `DD/MM/AAAA HH:MM`) e busca detalhes de filmes/séries (`fetch_vod_info`, `fetch_series_info`).
- `src/services/apifut.rs`: Integração com APIFut para agenda de jogos do dia e correspondência por emissora.
- `src/services/device_detector.rs`: Identifica marcas e SOs (`Samsung Tizen`, `LG webOS`, `Hisense VIDAA`, `Philips`, `Panasonic`, `Apple iOS`, `Android`, `Browsers`).
- `src/services/aptabase.rs`: Envio assíncrono não-bloqueante para `/api/v0/event` e `/api/v0/error` (`App-Key: A-SH-3993755009`).
- `src/services/quality.rs`: Classificação automática `4K`, `FHD`, `HD`, `SD`.
- `src/services/msx_builder.rs`: Endpoints JSON nativos do MSX (`/start.json`, `/msx/start.json`, `/msx/entry.json`, `/msx/menu.json`, `/msx/home.json`, etc.).
- `src/routes/msx.rs`: `/api/app/bootstrap` (paralelizado com `tokio::join!`, com invalidação via `?refresh=1`), `/api/app/vod-info`, `/api/app/series-info`, `/api/app/favorites`, `/api/app/progress`.
- `src/routes/proxy.rs`: Proxy streaming (`/proxy/stream`) com reescrita de `.m3u8`, suporte a `Range`, auto-failover entre DNS principal e backup, proteção SSRF (`is_safe_public_url`) e medição de bytes em tempo real.
- `src/routes/telemetry.rs`: `/api/telemetry/device`, `/api/telemetry/error` e `/api/telemetry/devices`.
- `src/routes/shortener.rs`: Encurtador `/s/:code` e API `/api/shortener`.
- `src/routes/speedtest.rs` & `public/plugins/`: Speedtest HTML5 (`/plugins/speedtest.html`), Interaction Plugin (`/plugins/interaction.html`) e Player HTML5 (`/plugins/player.html`).
- `public/app/index.html`: WebApp Full-Screen TV & Mobile MSX (menu lateral + Hero Banner + Filmes/Séries recentes, TV ao Vivo com último canal no topo, Player customizado `hls.js`, Esportes com chips clicáveis, safe-area mobile e auto-retry).

## 3. Métricas de Código (`v8.0.1`)
- **Total**: **5.730 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).
