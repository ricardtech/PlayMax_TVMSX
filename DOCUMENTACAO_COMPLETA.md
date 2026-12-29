# Documentação Técnica Completa — PlayMax TVMSX (`v10.0.2`)

> **Coração Técnico Oficial do Projeto**: este documento concentra toda a arquitetura, esqueleto completo de arquivos, módulos, rotas, serviços, variáveis de ambiente, regras anti-bot, player, proporções Smart TV, controle remoto universal, causas raiz históricas e métricas do **PlayMax TVMSX**, permitindo diagnosticar e corrigir qualquer ponto em minutos sem vasculhar o código-fonte.

---

## 1. Visão Geral e Arquitetura do Ecossistema

O **PlayMax TVMSX** é o servidor oficial **Media Station X (MSX)** do ecossistema **PlayMax / RicardTech**, projetado especificamente para **Smart TVs não-Android** (Samsung Tizen/Orsay, LG webOS/NetCast, Hisense/Toshiba VIDAA, Philips NetTV/Saphi, Panasonic Viera, Sony Bravia Linux, Sharp, AOC/Vestel, Apple iOS/iPadOS/tvOS), dispositivos móveis via MSX e navegadores Web. Dispositivos Android dedicados continuam utilizando o APK nativo **PlayMax_v7**.

### 1.1 Papel no Ecossistema Cross-Project
- **Autenticação e Governança (`Painel Unificado` — `https://painel.ricardtv.top`)**: Todo dispositivo recebe um endereço MAC determinístico e persistente (`XX:XX:XX:XX:XX:XX`) e autentica via `POST /api/v2/auth`. O Painel Unificado retorna DNS principal, DNS de backup, credenciais Xtream, `profile_id` e data de vencimento. **Nenhuma credencial ou DNS de origem é exposta no frontend.**
- **Proxy de Streaming e Anti-Bloqueio (`CDNProxy_Rust` — `pw-br.ricpro.top` / `power-br.ricpro.top`)**: As requisições `.m3u8` e `.ts` passam pelo proxy interno (`/proxy/stream`) do PlayMax TVMSX, que injeta cabeçalhos compatíveis (`Origin: https://pmtv.top`, `User-Agent` real) para que o `CDNProxy_Rust` roteie via Cloudflare WARP sem expor o IP de origem nem retornar `302`/`404` por bloqueio de origem.
- **Sincronização Cross-Device (`PlayMax_v7` ↔ `PlayMax TVMSX`)**: Favoritos e histórico de reprodução são persistidos diretamente no Painel Unificado (`/api/v2/favorites` e `/api/v2/progress`) indexados pelo `profile_id` (`username`), garantindo sincronização entre TV, celular e APK Android.
- **Agenda Esportiva (`APIFut`)**: Consome a agenda diária de jogos (`/api/games?day=hoje`), exibe cards com horário/competição/times/emissoras e oferece chips clicáveis que abrem diretamente o canal correspondente na lista do cliente.
- **Observabilidade (`Aptabase` — `https://telemetry.ricardtech.top`)**: Telemetria unificada no projeto **Play Max** (`App-Key: A-SH-3993755009`, pacote `top.ricardtv.msx`) com eventos de uso e relatórios detalhados de erro (`/api/v0/error`).

### 1.2 Stack e Desempenho
- **Linguagem e Runtime**: **Rust** (`edition = "2021"`), sem garbage collector.
- **Framework Web**: **Axum `0.8.9`** sobre **Tokio `1.54.2`** (async I/O multi-thread).
- **Cliente HTTP**: **Reqwest `0.13.5`** com pool de conexões persistente (`rustls`).
- **Tempo / Timestamps**: **Jiff `1.1.1`** (`features = ["serde"]`) — substituiu `chrono` zerando `RUSTSEC-2026-0543`.
- **Cache em Memória**: **Moka `0.12`** com TTL configurável para sessões de autenticação, catálogos Live/VOD/Séries e detalhes (`vod_info` / `series_info`).
- **Pegada de Memória**: ~15–40 MB em operação normal; limite de `128M` configurado no `docker-compose.yml`.
- **Rede e Exposição**: Sem exposição de porta direta no host em produção; todo o tráfego HTTPS entra pelo **Cloudflare Tunnel** apontando para o container na porta interna `3080` (ex.: `https://pmtv.top` / `https://msx.ricardtv.top`).
- **Deploy em Produção (`SRV01BR`)**: Serviço Swarm `play-max-msx-zvvyeh` rodando a imagem **`alaxricard/playmax-tvmsx:latest`** (sempre usar `:latest`, sem fixar tag de versão no serviço Swarm).

---

## 2. Esqueleto Completo do Projeto (`PlayMax_TVMSX/`)

```text
PlayMax_TVMSX/
├── VERSION                         (1 linha)    — Fonte única de versão (lida por build.rs)
├── build.rs                       (20 linhas)   — Injeta APP_VERSION e APP_VERSION_CODE em tempo de compilação
├── Cargo.toml                     (26 linhas)   — Manifesto Rust e dependências
├── Cargo.lock                                   — Lockfile de dependências Cargo
├── Dockerfile                                   — Build multi-stage (rust:alpine -> alpine:3.21)
├── docker-compose.yml             (23 linhas)   — Compose com variáveis ${VAR} e porta interna 3080
├── .env.example                                 — Exemplo de variáveis de ambiente (sem segredos)
├── README.md                                    — Visão geral, badges e execução local/Docker
├── CHANGELOG.md                                 — Histórico Keep a Changelog com métricas por versão
├── DOCUMENTACAO_COMPLETA.md                     — Este documento (coração técnico do projeto)
├── public/
│   ├── app/
│   │   └── index.html           (1.808 linhas)  — WebApp Full-Screen TV & Mobile (HTML + CSS + JS)
│   ├── assets/
│   │   ├── bg.svg                  (17 linhas)  — Fundo vetorial escuro do app
│   │   └── logo.png                             — Logotipo oficial PlayMax TV
│   └── plugins/
│       ├── interaction.html        (48 linhas)  — Plugin MSX de telemetria/integração
│       ├── player.html             (84 linhas)  — Player HTML5 auxiliar (`hls.js`)
│       └── speedtest.html         (195 linhas)  — Interface HTML5 de teste de velocidade
└── src/
    ├── main.rs                    (144 linhas)  — Boot Axum, CORS, /robots.txt, rotas e static files
    ├── config.rs                   (63 linhas)  — AppConfig e leitura de variáveis de ambiente
    ├── state.rs                   (107 linhas)  — AppState, Reqwest pool, caches Moka, shortlinks
    ├── routes/
    │   ├── mod.rs                   (6 linhas)  — Registro dos módulos de rota
    │   ├── msx.rs                 (571 linhas)  — JSONs MSX, bootstrap, anti-bot e proxy de sync
    │   ├── proxy.rs               (298 linhas)  — /proxy/stream (HLS/TS, SSRF guard, WARP Origin)
    │   ├── shortener.rs           (185 linhas)  — Encurtador persistente (/s/:code, /api/shortener)
    │   ├── speedtest.rs            (55 linhas)  — Ping, download e upload HTML5
    │   ├── telemetry.rs           (221 linhas)  — Telemetria/erros WebApp -> Aptabase
    │   └── traffic.rs              (18 linhas)  — /api/traffic e /health
    └── services/
        ├── mod.rs                   (9 linhas)  — Registro dos serviços internos
        ├── apifut.rs               (81 linhas)  — Integração APIFut (jogos e emissoras)
        ├── aptabase.rs            (118 linhas)  — Envio assíncrono de eventos/erros Aptabase
        ├── device_detector.rs     (245 linhas)  — Detecção de Smart TV (Tizen/webOS/VIDAA/etc.)
        ├── mac.rs                 (105 linhas)  — MAC determinístico persistente (IPv6 /64 + UA)
        ├── msx_builder.rs         (579 linhas)  — Construtores JSON nativos MSX
        ├── painel_client.rs       (162 linhas)  — Cliente POST /api/v2/auth do Painel Unificado
        ├── quality.rs              (99 linhas)  — Classificação UHD 4K / FHD / HD / SD
        ├── traffic.rs             (141 linhas)  — Contadores atômicos de banda e sessões
        └── xtream.rs              (726 linhas)  — Cliente Xtream, agrupamento e sanitização
```

---

## 3. Toolchain, Build, Docker e Infraestrutura

### 3.1 Dependências Principais (`Cargo.toml` — `v8.0.9`)
- `axum` (`0.8.9`), `tower-http` (`0.7.1`, `cors`, `fs`, `trace`, `compression-gzip`)
- `tokio` (`1.54.2`, `full`), `futures-core` (`0.3.34`)
- `reqwest` (`0.13.5`, `json`, `stream`, `rustls`)
- `serde` (`1.0.230`), `serde_json` (`1.0.157`), `moka` (`0.12.16`, `future`)
- `jiff` (`1.1.1`, `serde`), `rand` (`0.10.5`), `urlencoding` (`2.1.3`)
- `tracing` (`0.1.45`), `tracing-subscriber` (`0.3.24`, `env-filter`)

### 3.2 Build e Deploy Remoto (`SRV01BR`)
- **Regra operacional**: sempre compilar, testar, gerar a imagem Docker e publicar diretamente no **SRV01BR** (`ssh srv01br`), mantendo o serviço Swarm `play-max-msx-zvvyeh` na tag **`alaxricard/playmax-tvmsx:latest`** (nunca fixar tag de versão no Swarm).
- **Multi-stage Build (`Dockerfile`)**:
  - Estágio `builder` (`rust:alpine`): instala `musl-dev`, compila `playmax-tvmsx` em release.
  - Estágio final (`alpine:3.21`): instala `ca-certificates` e `tzdata`, copia o binário e `public/`, expõe `3080`.
- **Variáveis de Ambiente (`.env` / `docker-compose.yml`)**:
  - `PORT`: Porta de escuta interna (padrão `3080`).
  - `PUBLIC_MSX_URL`: URL pública base (ex.: `https://pmtv.top`). Sob proxy Cloudflare, `resolve_base_url` detecta `X-Forwarded-Proto` / `CF-Visitor` + `Host`.
  - `PAINEL_URL`: Endpoint base do Painel Unificado (padrão `https://painel.ricardtv.top`).
  - `ADMIN_API_TOKEN`: Token Bearer para `/api/shortener` e `/api/telemetry/devices`.
  - `SHORTENER_STORAGE_PATH`: Caminho JSON persistente (`/app/data/shortlinks.json`).
  - `STREAM_CONNECT_TIMEOUT_MS`, `STREAM_READ_TIMEOUT_MS`, `STREAM_MAX_RETRIES`: Resiliência do proxy de streaming.
  - **Segurança**: `APTABASE_APP_KEY` (`A-SH-3993755009`) e `APTABASE_ENDPOINT` (`https://telemetry.ricardtech.top`) ficam em `src/services/aptabase.rs`; credenciais IPTV nunca existem no `.env`.

### 3.3 Configuração Cloudflare Recomendada
- **SSL/TLS**: `Completo (estrito)` sem restrições pós-quânticas incompatíveis com Smart TVs TLS 1.2.
- **Rede**: IPv6 ativo, WebSockets ativo, `CF-IPCountry` ativo e registro de erros de rede ativo.

---

## 4. Arquitetura de Módulos, Segurança e Anti-Bot (`src/`)

### 4.1 Núcleo e Estado
- **`src/main.rs`**: Inicializa `tracing`, carrega `AppConfig::from_env()`, cria `AppState::new()`, aplica `CompressionLayer` e `CorsLayer`, expõe `GET /robots.txt` (`Disallow: /`), serve `public/` (`/app`, `/plugins`, `/assets`) e todas as rotas da API.
- **`src/config.rs`**: Define `AppConfig` e `AppConfig::from_env()`.
- **`src/state.rs`**: Define `ShortLink` e `AppState` com `http` (`User-Agent: PlayMax-TVMSX/8.0.8`), `auth_cache`, `catalog_cache`, `sports_cache`, `shortlinks` e `traffic`.

### 4.2 Proteção Anti-Bot na Origem (`src/routes/msx.rs` + `src/services/painel_client.rs`)
- **`GET /robots.txt`** (`robots_handler`): retorna `User-agent: *\nDisallow: /` impedindo crawlers respeitosos (Googlebot, Bingbot, etc.) de acessar `/msx/home.json` e gerar MACs falsos. Smart TVs ignoram completamente o `robots.txt`.
- **`is_bot_or_desktop_browser(user_agent, device_type) -> bool`**: executada em `resolve_auth` **antes** de qualquer `POST` para `painel.ricardtv.top/api/v2/auth`:
  - Bloqueia `device_type` igual a `Desktop / Browser`, `browser` ou `web`.
  - Bloqueia `User-Agent` vazio/curto (`< 5` chars).
  - Bloqueia tokens de bots/crawlers/scanners/headless (`googlebot`, `bingbot`, `ahrefs`, `semrush`, `gptbot`, `claudebot`, `headless`, `playwright`, `puppeteer`, `selenium`, `curl/`, `wget/`, `zgrab`, `censys`, `shodan`, etc.).
  - Quando bloqueado, retorna `painel_client::fallback_unauthenticated(mac, "...")` (sem poluir o banco do Painel Unificado).
  - **100% das Smart TVs continuam liberadas**: Samsung Tizen, LG webOS/NetCast, Hisense/Toshiba VIDAA, Philips/Panasonic/AOC/Vewd/HbbTV e Android TV/Fire TV recebem `device_type = "Smart TV"` em `device_detector.rs`.
- **Teste unitário**: `routes::msx::tests::allows_smart_tvs_and_blocks_bots_and_desktop` valida liberação de webOS/Tizen/VIDAA e bloqueio de Googlebot/macOS Desktop.

### 4.3 Serviços (`src/services/`)
- **`src/services/mac.rs`**: `resolve_persistent_mac(headers, explicit_mac)` — reutiliza MAC válido enviado pelo cliente (`localStorage`/cookie `pm_mac`); caso contrário gera SHA-256 determinístico com IPv6 truncado em `/64` + `User-Agent` e bit locally-administered (`b0 = (b0 & 0xFE) | 0x02`).
- **`src/services/painel_client.rs`**:
  - `PainelAuthSession`: `authenticated`, `blocked`, `expired`, `device_code`, `username`, `password`, `primary_dns`, `backup_dns`, `expire_date`, `status_label`, `error_message`.
  - `authenticate_device(...)`: envia `app_name: "PlayMax TVMSX"`, `app_version: "8.0.8"`, `version_code: 80008` + `X-Forwarded-For` / `X-Real-IP` (sem `CF-Connecting-IP` manual para evitar erro `1000` da Cloudflare).
  - `pub fn fallback_unauthenticated(device_code, msg)`: exposta para uso seguro pela guarda anti-bot em `routes/msx.rs`.
- **`src/services/xtream.rs`**: Consulta Live/VOD/Séries com failover automático (`primary_dns` → `backup_dns`), agrupa canais homônimos (`normalize_channel_base_name` / `group_channels`), formata datas (`format_br_date`) e sanitiza o resumo da conta (`account_summary_from_auth`) sem vazar DNS/senha.
- **`src/services/device_detector.rs`**: `detect_device(msx_platform, user_agent)` — identifica Samsung Tizen/Orsay, LG webOS/NetCast, Hisense/Toshiba VIDAA, Philips/Panasonic/AOC/Vewd/HbbTV, Apple iOS/iPadOS/tvOS, consoles e Android TV/Mobile. Qualquer navegador genérico não reconhecido cai no fallback `device_type: "Desktop / Browser"`.
- **`src/services/apifut.rs`**: Agenda esportiva do dia e matching inteligente de emissoras.
- **`src/services/aptabase.rs`**: Telemetria assíncrona (`appVersion: "8.0.8"`, `appBuildNumber: "80008"`, `sdkVersion: "playmax-tvmsx-rust@8.0.8"`).
- **`src/services/quality.rs`**: Classificação `UHD 4K`, `FHD`, `HD`, `SD`.
- **`src/services/traffic.rs`**: Métricas atômicas de banda e sessões ativas.
- **`src/services/msx_builder.rs`**: Gera JSONs nativos do MSX (`version: "8.0.8"`).

---

## 5. Rotas HTTP e Contratos de API

| Método | Rota | Handler | Descrição |
| :--- | :--- | :--- | :--- |
| `GET` | `/robots.txt` | `robots_handler` | `User-agent: *\nDisallow: /` para impedir indexação por crawlers. |
| `GET` | `/version.json` | `version_handler` | Retorna `version` e `versionCode` unificados a partir do arquivo `VERSION`. |
| `GET` | `/` | `root_handler` | HTML com links de teste ou `start.json` para clientes MSX. |
| `GET` | `/start.json`, `/msx/start.json` | `routes::msx::get_start_json` | Manifesto inicial MSX (`content:/msx/entry.json` + plugin `interaction.html`). |
| `GET` | `/msx/entry.json` | `routes::msx::get_entry_json` | Redireciona para o WebApp `/app/index.html?device_id={mac}`. |
| `GET` | `/msx/menu.json`, `home.json`, `live.json`, `vod.json`, `series.json`, `sports.json`, `account.json` | `routes::msx::*` | Endpoints JSON nativos MSX (protegidos por `resolve_auth` + anti-bot). |
| `GET` | `/api/app/bootstrap` | `routes::msx::get_app_bootstrap` | Carrega conta, Live, VOD, Séries e Esportes em paralelo (`APP_VERSION`). Suporta `?refresh=1`. |
| `GET` | `/api/app/epg` | `routes::msx::get_channel_epg` | Retorna a programação atual e próxima (`Agora` / `A seguir`) de um canal via Xtream `get_short_epg` com cache Moka de 60s. |
| `GET` | `/api/app/vod-info`, `/api/app/series-info` | `routes::msx::*` | Detalhes de filmes, temporadas e episódios. |
| `GET`/`POST`/`DELETE` | `/api/app/favorites`, `/api/app/progress` | `routes::msx::proxy_painel_sync` | Sincronização de favoritos e progresso com o Painel Unificado. |
| `GET` | `/proxy/stream` | `routes::proxy::stream_proxy` | Proxy HLS/TS com reescrita `.m3u8`, `Range`, failover multi-DNS, SSRF guard e `Origin: https://pmtv.top`. |
| `POST` | `/api/telemetry/device`, `/api/telemetry/error` | `routes::telemetry::*` | Telemetria/erros do WebApp → Aptabase. |
| `GET` | `/api/telemetry/devices` | `routes::telemetry::list_devices` | Lista sessões ativas (Bearer `ADMIN_API_TOKEN`). |
| `GET`/`POST` | `/api/speedtest/ping`, `download`, `upload` | `routes::speedtest::*` | Teste de velocidade HTML5. |
| `GET`/`POST` | `/s/:code`, `/api/shortener` | `routes::shortener::*` | Encurtador persistente de links. |
| `GET` | `/api/traffic`, `/health` | `routes::traffic::*` | Snapshot de tráfego e healthcheck Docker. |

---

## 6. Frontend WebApp (`public/app/index.html`) — Proporções Smart TV & Mini-Player

### 6.1 Arquitetura da Tela `TV ao Vivo` (`.live-layout`)
- **3 colunas proporcionais (Flexbox)**:
  - `#liveCats`: categorias à esquerda (`180px` em 720p, `195px` padrão, `240px` em ≥ 1600px).
  - `.live-channels-box`: coluna central com `flex: 1; min-width: 0; min-height: 0; overflow: hidden;` (campo de busca fixo no topo + `#liveList` rolável).
  - `.live-preview-col`: coluna direita (`40%`, `min-width: 320px`, `max-width: 520px`; `41%` em 720p; `42% / max-width: 640px` em ≥ 1600px) contendo:
    - `.mini-player-card`:
      - `.mini-player-head`: nome do canal + badge de qualidade (`AUTO`/`FHD`/`HD`) **fora** do vídeo.
      - `.mini-video-stage`: palco **`16:9` real** via `height: 0; padding-top: 56.25%;` (compatível com WebViews legados webOS/Tizen sem `aspect-ratio`), **sem** `overflow: hidden`/`border-radius` direto sobre o plano de vídeo acelerado por hardware.
      - `<video id="liveVideo" autoplay playsinline webkit-playsinline preload="auto">`: `position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; background: transparent;`.
      - `.mini-player-foot`: status/Mbps + botões **Favorito** e **Tela Cheia** **abaixo** do vídeo.
    - `.mini-player-tip`: dica de uso (`1 clique: prévia • 2º clique ou clique no vídeo: tela cheia`).

### 6.2 Breakpoints de Tela
- **Smart TV `1280×720`** (`@media (min-width: 721px) and (max-height: 760px)`): padding compacto (`14px 22px 12px 22px`), sidebar `192px`, Hero `215px`, `#liveCats` `180px`, `.live-preview-col` `41%`, 5 pôsteres por linha.
- **Smart TV Full HD / 4K** (`@media (min-width: 1600px)`): padding amplo (`26px 38px 22px 38px`), sidebar `250px`, tipografia ampliada, `#liveCats` `240px`, `.live-preview-col` `42%` (`max-width: 640px`).
- **Mobile / Portrait** (`@media (max-width: 720px), (max-width: 900px) and (orientation: portrait)`): player `.live-preview-col` no topo (`order: -1`), categorias em carrossel horizontal, 3 pôsteres por linha e `safe-area-inset-*`.

### 6.3 Controle Remoto Universal para Smart TVs
Escuta `keydown` em fase de captura (`window.addEventListener("keydown", handleTvKeydown, true)`):

| Ação | Teclas (`e.key`) | Códigos (`keyCode`) | Plataformas |
| :--- | :--- | :--- | :--- |
| **Voltar / Return** | `Backspace`, `Escape`, `Back`, `Return`, `GoBack`, `BrowserBack`, `Exit` | `4`, `8`, `27`, `88`, `166`, `461`, `640`, `10009`, `10182` | LG webOS (`461`), Samsung Tizen (`10009`/`10182`), Orsay (`88`), Philips/AOC/Panasonic/Sony (`461`/`640`/`166`), Android TV (`4`) |
| **Direcional (D-Pad)** | `ArrowLeft/Right/Up/Down` | `37–40`, `19–22` | W3C, WebKit legado, HbbTV, Android WebView |
| **OK / Selecionar** | `Enter`, `Select`, `OK`, `Accept` | `13`, `23`, `66`, `10008`, `65385` | Todas as Smart TVs |
| **Play / Pause / Stop** | `MediaPlayPause`, `MediaPlay`, `MediaPause`, `MediaStop` | `179`, `415`, `250`, `413`, `178`, `10252`, `10253` | Controles multimídia |
| **Canal + / -** | `ChannelUp/Down`, `PageUp/Down` | `33`, `427`, `34`, `428` | Troca rápida de canal em `TV ao Vivo` |

---

## 7. Registro Técnico de Correções e Causa Raiz (`v8.0.2` → `v8.9.0`)

### 7.0.0.8 Versão `8.9.0` (19/12/2026)
- **Detector de Intermitência e Downgrade Automático de Qualidade (`4K → FHD → HD → SD`) ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: o failover anterior do `hls.js` só trocava de fonte em erro fatal (`data.fatal === true`), deixando o canal travado em `FHD` mesmo com `BUFFER_STALLED_ERROR` repetidos ou velocidade insuficiente.
  - *Solução*: `buildOrderedSources()` agora ordena variantes com metadado `{ url, quality }` via `qualityRank()` (`4K → FHD → HD → SD`); `playStreamInElement()` implementa três gatilhos proativos via `triggerSmartSwitch()` + `findNextDowngradeIndex()`: (1) 3 travamentos `BUFFER_STALLED_ERROR`/`BUFFER_NUDGE_ON_STALL` em janela móvel de 20s; (2) watchdog `onwaiting` de 5,5s contínuos; (3) velocidade `FRAG_LOADED` abaixo do mínimo da qualidade (`< 12 Mbps` em 4K, `< 4,5 Mbps` em FHD, `< 1,8 Mbps` em HD) por 3 fragmentos seguidos — com aviso imediato no HUD, toast e OSD central.
- **Alinhamento de contrato `/api/app/progress` com `PlayMax_v7` ([public/app/index.html](public/app/index.html))**:
  - *Solução*: `savePlaybackProgress()` envia `stream_id = series_id` para episódios de séries, mantendo 100% de compatibilidade com a remoção do histórico do APK `PlayMax_v7`.

### 7.0.0.7 Versão `8.8.0` (19/12/2026)
- **HTTP `403 Forbidden` em Séries e Filmes (ex.: `Chicago Fire`, `Haikyu`) ([src/routes/proxy.rs](src/routes/proxy.rs))**:
  - *Causa raiz (diagnosticada via Dozzle + `curl`)*: ao enviar `Origin: https://pmtv.top`, o `CDNProxy_Rust` (`pw-br.ricpro.top`) reescrevia o redirect `302` para `https://pw-br.ricpro.top/...?_upstream=http%3A%2F%2Fhubby-dmca.com`, acionando bloqueio `HTTP/2 403` no Cloudflare WAF; sem `Origin` (padrão ExoPlayer Android), o `302` segue direto para o servidor de mídia retornando `HTTP 206 Partial Content (video/mp4)`.
  - *Solução*: `stream_proxy` usa `origin_modes = [false, true]` para VOD/Séries (`/series/`, `/movie/`, `.mp4`, `.mkv`, `.avi`) e `[true, false]` para Live TV (`.m3u8`/`.ts`), com fallback automático em `403`/`404`.
- **Foco D-Pad em `TV ao Vivo` pulando para `← Voltar` ao selecionar categoria ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: `selectCat()` re-renderizava `#liveCats` destruindo o elemento focado, fazendo `moveSpatialFocus("right")` cair em `all[0]` (`← Voltar`).
  - *Solução*: `selectCat()` restaura foco na categoria `.active-cat` e `moveSpatialFocus("right")` salta diretamente de `#liveCats` → `#liveList`, `#vodCats` → `#vodGrid` e `#seriesCats` → `#seriesGrid`, evitando `.back-btn` no fallback.

### 7.0.0.6 Versão `8.7.0` (19/12/2026)
- **Tema Preto Puro Cinema — Zero Azul em Smart TVs LG/IPS ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: tons com componente azul maior que vermelho (`#111827`, `#0b0f17`, `#101521`) apareciam azul royal sob o backlight da Smart TV LG.
  - *Solução*: todas as superfícies migradas para preto/grafite neutro puro (`#000000`, `#050505`, `#0a0a0a`, `#121212`, `#171717`, `R=G=B`), igualando o visual preto cinema da referência.
- **Clicar em `CONTINUAR T1 · E1` em Séries voltava para Home/Séries ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: durante o carregamento assíncrono de `/api/app/series-info`, `#detailPlayBtn` estava oculto e `focusFirstInView("detail")` focava o botão `← Voltar`; quando `#detailPlayBtn` era exibido em branco, o foco continuava em `← Voltar`, fazendo o botão `OK` do controle acionar `closeDetail()`.
  - *Solução*: `openSeriesDetail()` foca explicitamente `#detailPlayBtn` após `refreshDetailActionButtons()`, `focusFirstInView("detail")` evita cair em `.back-btn` e `.btn-primary:focus` recebe anel azul-ciano claro para identificação inequívoca do foco.
- **Tráfego (Mbps) no Player de Filmes e Séries (`.mp4`/`.mkv`) ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: reprodução nativa `<video>` (VOD/Séries) não passa por `Hls.Events.FRAG_LOADED`.
  - *Solução*: adicionado `startNativeTrafficMeter()` / `stopNativeTrafficMeter()` consultando `GET /api/traffic` a cada 2s durante reprodução nativa para calcular e exibir `REPRODUZINDO • X.X Mbps` no `#mainHud`.

### 7.0.0.5 Versão `8.6.0` (19/12/2026)
- **Tema Escuro Cinema + Remoção de ícone redundante no topo ([public/app/index.html](public/app/index.html))**:
  - *Solução*: paleta obsidian/preto cinema (`--bg: #05070b`, `--surface: #0b0f17`, `--card: #101521`) substituindo o fundo azul lavado; removido `.icon-pill` redundante da `.topbar-left` (que roubava foco D-Pad ao subir na Home).
- **Banner principal cortado ao subir na Home ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: `scrollIntoView({ block: "nearest" })` parava no botão `Assistir Agora` na base do Hero, ocultando o topo do banner.
  - *Solução*: `moveSpatialFocus()` força `homeContent.scrollTop = 0` ao focar elementos em `#homeHero` (e `detailScrollBox.scrollTop = 0` em `.detail-hero`).
- **Tempo absurdo (`696:36:34`) e duplicatas em `Continuar Assistindo` ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: `PlayMax_v7` (ExoPlayer Android) salva `current_time`/`duration` em milissegundos no Painel Unificado; o TVMSX tratava como segundos.
  - *Solução*: `normalizeProgressSec()` converte automaticamente valores > 86400s/43200s para segundos na leitura e no `localStorage`, filtra itens `< 15s`, respeita `updated_at` real e deduplica estritamente por ID e título normalizado.
- **Sobreposição de Temporada/Episódios sobre o pôster em séries grandes ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: `.detail-hero` dentro de container flex vertical encolhia no Chrome 53 quando `#detailEpisodesList` crescia.
  - *Solução*: container convertido para `.detail-scroll-box` (`display: block; overflow-y: auto`), seletor `Temporada` (`#detailSeasonInlineRow`) fixo abaixo de `CONTINUAR`/`ASSISTIR` e grade de episódios em `#detailSeasonsBox` abaixo do pôster.
- **Esportes (APIFut) não encontrando canais com acento/espaço (`CazéTV` → `CAZE TV`) ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: filtro em `renderChannels()` não removia acentos nem espaços.
  - *Solução*: adicionados `normalizeSearchText()` e `compactSearchText()` (Chrome 53 safe) + sinônimos (`CazéTV`, `Prime Video`, `HBO Max`) e pré-seleção imediata em `openGameChannels()`.
- **Aceleração do carregamento inicial (`bootstrap`) ([src/routes/msx.rs](src/routes/msx.rs), [src/state.rs](src/state.rs))**:
  - *Solução*: `sports_fut` paralelizado dentro do `tokio::join!` junto com Live/VOD/Séries e TTLs Moka ampliados (`auth_cache` 5m, `live_cache` 10m, `vod_cache`/`series_cache` 30m, `sports_cache` 5m).

### 7.0.0.4 Versão `8.5.0` (19/12/2026)
- **Remoção do botão `RESTAURAR MAC` ([public/app/index.html](public/app/index.html))**:
  - *Solução*: removido da tela `#view-activation` e excluída a função `promptRestoreMac()`, garantindo que o cliente final nunca veja opção de alterar o MAC.
- **Interface 100% em Português (PT-BR) ([public/app/index.html](public/app/index.html))**:
  - *Solução*: eliminados todos os textos em inglês (`Play/Pause` → `Pausar`/`Reproduzir`, `Legenda: Off` → `Legenda: Desativada`, `AUTO` → `Automático`, `Auto-Failover Ativo` → `Troca Automática Ativa`, `Ativada (Auto-Failover)` → `Ativada (Troca Automática)`).
- **Botão `CONTINUAR` em Filmes e Séries ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: `openVodPlayer` fixava o texto `ASSISTIR` e `closeMainPlayer` não atualizava os botões de `#view-detail`; em Séries, `openSeriesDetail` ocultava `#detailPlayBtn`.
  - *Solução*: criada `refreshDetailActionButtons()` (invocada ao abrir detalhes e ao sair do player) exibindo `CONTINUAR (MM:SS)` + `RECOMEÇAR` em Filmes e `CONTINUAR T{s} · E{n} (MM:SS)` + `RECOMEÇAR` (ou `ASSISTIR T1 · E1`) em Séries.
- **Estado visual do botão Favorito ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: `toggleFavoriteCurrent()` persistia o estado sem atualizar a aparência dos botões.
  - *Solução*: adicionada classe `.btn-fav-active` (amarelo/dourado `#facc15` + estrela preenchida `Favoritado`) sincronizada via `syncFavoriteButtonsUI()` em `#detailFavBtn`, `#playerFavBtn` e `#liveFavBtn`.
- **Player Moderno, Troca Rápida de Canal, Continuar Assistindo, Hubs e EPG ([src/services/xtream.rs](src/services/xtream.rs), [src/routes/msx.rs](src/routes/msx.rs), [src/state.rs](src/state.rs), [src/main.rs](src/main.rs), [public/app/index.html](public/app/index.html))**:
  - Novo endpoint `GET /api/app/epg` (`fetch_short_epg` com decodificação Base64 UTF-8 nativa sem novas crates + `epg_cache` Moka 60s) exibindo `Agora` e `A seguir` em `#liveEpgBox`.
  - Redesign cinematográfico do player (Chrome 53 safe): trilha gradiente `#seekFill`, tempo restante (`-MM:SS`), botões pílulas, botão dinâmico `Pausar`/`Reproduzir`, OSD central `#playerCenterOsd`, botões `#btnPrevCh`/`#btnNextCh` e zapping via `CH+`/`CH-` e `UP`/`DOWN` em tela cheia.
  - Faixa `#homeContinueWrap` (`Continuar Assistindo`) na Home sincronizada com `/api/app/progress`, além das novas views `#view-search` (busca global), `#view-favorites` e `#view-history` no menu lateral.

### 7.0.0.3 Versão `8.4.0` (19/12/2026)
- **MAC mudando ao trocar Wi-Fi/4G ou rotacionar IP**:
  - *Causa raiz*: `index.html` lia `params.get("device_id") || savedMac`, fazendo com que um `?device_id=` gerado pelo servidor com o novo IP sobrescrevesse o MAC já salvo em `localStorage` e cookie `pm_mac`.
  - *Solução*: prioridade invertida para `savedMac → cookieMac → computeHardwareMac() → urlMac` (onde `computeHardwareMac` usa apenas sinais estáveis do hardware — UA, tela, CPU cores, timezone e WebGL GPU — **sem IP**), além do botão **`RESTAURAR MAC`** (`promptRestoreMac`) na tela de ativação.
- **Botão Voltar no celular Android fechando o app**:
  - *Causa raiz*: `history.pushState` executado só no carregamento (sem gesto do usuário) era ignorado pela proteção de histórico do Android Chrome/WebView.
  - *Solução*: `showView(id, fromPopstate)` empilha `#<view>` dentro do toque do usuário e `popstate` chama `handleBackNavigation(true)` retornando à tela anterior sem fechar o app.
- **Logo integrada à sidebar escura na Home (layout referência)**:
  - *Solução*: adicionada `.sidebar-brand` com `/assets/logo.png` no topo da `.home-sidebar` em TV/PC (`body.in-home` oculta a logo duplicada da topbar, mantendo MAC/Vencimento/Versão no topo direito).

### 7.0.0.2 Versão `8.3.0` (19/12/2026)
- **Compatibilidade total Chrome 53 / LG webOS (`Chrome/53.0.2785.34`)**:
  - *Causa raiz*: `.hero-grad` ainda usava `inset: 0` (ignorado pelo Chrome 53, quebrando o gradiente do Hero Banner) e 14 containers inline (incluindo o HUD do player) ainda usavam `gap:`, fazendo os botões do player sobreporem a barra de progresso.
  - *Solução*: substituído `inset: 0` por `top/right/bottom/left: 0`, removidos 100% dos `gap:` inline e adicionados fallbacks explícitos antes de `max()`/`clamp()`.
- **Botões do Player travados no `-10s`, ordem de botões, seletor de Temporada/Episódio e leitura à distância**:
  - *Causa raiz*: `handleTvKeydown` em `#view-player` interceptava `LEFT`/`RIGHT` para chamar `seekRelative(-10)`/`seekRelative(10)`, impedindo o controle remoto de mover o foco para os demais botões do HUD; além disso, `stepLiveChannel` referenciava `state.liveVisibleChannels` inexistente.
  - *Solução*: `Play/Pause` (`#btnPlayPause`) movido para 1º lugar e focado ao abrir; D-Pad `LEFT`/`RIGHT`/`UP`/`DOWN` navega livremente por todos os botões e `<select>` do HUD; adicionados `#selPlayerSeason` e `#selPlayerEp` para trocar Temporada/Episódio sem sair do player; qualidade (`#mainQualityPill`/`#liveQualityPill`) e tráfego Mbps (`#mainHud`/`#liveHud`) ampliados (`17px` / `15px`).
- **Ícones ausentes (`□`) na LG webOS**:
  - *Solução*: todos os emojis de seções (`Filmes Recentes`, `Séries Recentes`, `TV ao Vivo`, `Filmes`, `Séries`, `Esportes`, `Configurações`, `Minha Conta`) e botões do Player substituídos por SVGs inline universais.

### 7.0.0.1 Versão `8.2.0` (19/12/2026)
- **Fonte única de versão (`VERSION` + `build.rs` + `GET /version.json`)**:
  - *Solução*: criado arquivo raiz `VERSION` lido em tempo de compilação por `build.rs` (`APP_VERSION` e `APP_VERSION_CODE` calculado automaticamente como `major*10000 + minor*100 + patch`). Todos os módulos Rust (`config.rs`, `main.rs`, `state.rs`, `aptabase.rs`, `msx_builder.rs`, `painel_client.rs`, `msx.rs`, `telemetry.rs`, `proxy.rs`) e HTML (`index.html`, `interaction.html`) consomem dinamicamente essa fonte única.
- **Espaçamento zero na LG webOS (ícones colados, cards colados, colunas coladas, sobreposição de `← Voltar`)**:
  - *Causa raiz*: LG webOS 5/6 usa Chromium 68/79, que **ignora completamente `gap` em Flexbox** (introduzido apenas no Chromium 84).
  - *Arquivo alterado*: `public/app/index.html` (CSS inteiro refatorado sem `flex gap`, usando `margin` universal, paleta dark cinema padrão GRS Play e ocultação das scrollbars brancas nos carrosséis).
- **Foco inicial na `TV ao Vivo` caindo em `← Voltar`**:
  - *Causa raiz*: `focusFirstInView` fazia `view.querySelector(".focusable")`, acertando `← Voltar` no topo da view.
  - *Solução*: `focusFirstInView("live")` foca diretamente `#liveList .list-item.active-cat` (último canal assistido) ou o primeiro canal da lista, pronto para 1× OK = prévia e 2× OK = tela cheia.

### 7.0.0 Versão `8.1.0` (19/12/2026)
- **MAC cortado no celular (`Minha Conta` / `Ativação`)**:
  - *Causa raiz*: `.mac-hero` com `font-size: 26px; letter-spacing: 3px;` ultrapassava a largura interna do card em telas estreitas.
  - *Arquivo alterado*: `public/app/index.html` (`.activation-card` e `.mac-hero` no breakpoint mobile).
  - *Solução*: `font-size: clamp(18px, 5.4vw, 22px); letter-spacing: 1px; word-break: break-all;` e `padding: 22px 16px`.
- **Cards de `Filmes Recentes` na `Home` não abriam ao clicar**:
  - *Causa raiz*: `renderHomeView()` chamava `openVodDetail(i)`, função inexistente (`ReferenceError`), enquanto o catálogo usava `openVodPlayer(i)`. Além disso, `openVodPlayer` sobrescrevia `state.catalogView = "vod"`.
  - *Arquivo alterado*: `public/app/index.html` (`openVodDetail` alias para `openVodPlayer` + preservação de `view-home`/`view-vod`).
- **Aptabase exibindo IP do servidor (`82.38.28.209`) em vez do IP real do cliente (IPv4/IPv6)**:
  - *Causa raiz*: `track_event_async` e `track_error_async` em `src/services/aptabase.rs` disparavam `POST` de saída pelo SRV01BR sem encaminhar os headers `X-Forwarded-For` / `X-Real-IP` do cliente.
  - *Arquivos alterados*: `src/services/aptabase.rs` (`extract_client_ip`, `pick_client_ip`, headers `X-Forwarded-For`/`X-Real-IP`), `src/routes/msx.rs`, `src/routes/telemetry.rs` (corrigida também string residual `"8.0.7"`), `src/routes/proxy.rs`.
- **Versionamento semântico (`8.1.0` / `80100`)**: após `8.0.9`, incrementado o *minor* (proibido `.10`).

### 7.0 Versão `8.0.9` (19/12/2026)
- **Migração dos 5 majors Rust (zero CVEs / zero advisories)**:
  - *Causa*: `axum 0.7`, `tower-http 0.6`, `reqwest 0.12`, `rand 0.8` estavam em majors antigas e `chrono` disparava o aviso informacional `RUSTSEC-2026-0543` (`unmaintained`).
  - *Arquivos alterados*: `Cargo.toml`, `Cargo.lock`, `src/main.rs` (`"/s/:code"` → `"/s/{code}"`), `src/routes/shortener.rs` (`jiff::Timestamp`, `rand::distr::Alphanumeric`, `rand::rng()`), `src/services/aptabase.rs` (`jiff::Timestamp::now().to_string()`), `src/services/traffic.rs` (`jiff::Timestamp`, `duration_since`), `src/services/xtream.rs` (`jiff::Timestamp::from_second`, `strftime`).
  - *Validação*: `cargo test` **11 passed; 0 failed** e scan OSV/RustSec sobre **220 crates** com **0 vulnerabilidades e 0 advisories**.
- **Voltar de uma série aberta na `Home` caía em tela de `Séries` vazia** (vídeos `11-48-27.mp4` e `11-48-30.mp4`):
  - *Causa raiz*: `openSeriesDetail` sobrescrevia `state.catalogView = "series"` mesmo quando aberta da `Home`.
  - *Solução*: `openSeriesDetail` detecta a view ativa (`view-home` → `"home"`, `view-series` → `"series"`) e `closeDetail()` auto-renderiza `renderSeriesView()`/`renderVodView()` se a grade estiver vazia.
- **Página de detalhes de filme/série cortada no celular** (`video_11-48-27.mp4`):
  - *Causa raiz*: `grid-template-columns: 190px 1fr` inline comprimia título e sinopse em telas estreitas.
  - *Solução*: classe `.detail-hero` responsiva (lado a lado na TV, coluna centralizada no celular) e `#detailEpisodesList` em Flexbox.
- **Ícone cinza gigante do Android WebView e aba `Início` cortada à esquerda no celular** (`video_11-48-27.mp4`):
  - *Solução*: `poster` SVG escuro transparente em `#liveVideo` e `#mainVideo`, e `padding: 6px 10px` em `.home-sidebar` no mobile.
- **Mini-player preto na LG webOS** (`video_11-48-30.mp4`):
  - *Causa raiz*: `height: 0; padding-top: 56.25%` com `background: #000` colapsava o plano de vídeo acelerado por hardware em WebViews antigos da LG.
  - *Solução*: `resizeMiniVideoStage()` define altura explícita real (`16:9`, mínimo `180px`) e fundo `transparent` em `.mini-video-stage`.

### 7.1 Versão `8.0.8` (19/12/2026)
- **Crawlers poluindo `Aguardando Ativação` no Painel Unificado**:
  - *Causa raiz*: `GET /` expunha `/msx/home.json` sem `robots.txt`; crawlers acionavam `resolve_auth` que enviava `device_type = "Desktop / Browser"` com MAC sintético para `/api/v2/auth`.
  - *Arquivos alterados*: `src/main.rs` (`GET /robots.txt`), `src/routes/msx.rs` (`is_bot_or_desktop_browser` + teste unitário), `src/services/painel_client.rs` (`pub fn fallback_unauthenticated`).
- **Mini-player de TV ao Vivo com áudio sem vídeo**:
  - *Causa raiz*: `<video id="liveVideo">` em `.player-wrap` vertical (`height: 100%`) com `flex: 1; min-height: 0; background: #000`, `overflow: hidden`/`border-radius` direto sobre a superfície acelerada por hardware e overlays HUD (`z-index: 5`) cobrindo topo e base; em WebViews de Smart TV o vídeo só aparecia em `#mainVideo` (tela cheia).
  - *Arquivo alterado*: `public/app/index.html` (`.mini-player-card`, `.mini-video-stage`, `.mini-player-head`, `.mini-player-foot`, `playStreamInElement`).
- **Proporção incorreta na Smart TV**:
  - *Causa raiz*: a coluna central da lista de canais (`.panel-box`) não possuía `flex: 1; min-width: 0;`, distorcendo as 3 colunas em TVs 720p/1080p.
  - *Arquivo alterado*: `public/app/index.html` (`.live-channels-box` + media queries `1280×720` e `≥ 1600px`).
- **Versionamento `8.0.8` (`80008`)**: sincronizado em `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/state.rs`, `src/services/*`, `src/routes/*`, `public/plugins/interaction.html` e `public/app/index.html`.

### 7.2 Versão `8.0.7` (17/12/2026)
1. **Margens externas excessivas, ícones faltando em `Séries`/`Configurações`, pôster gigante em `Filmes`, áudio sem imagem na `TV ao Vivo` e botão Voltar reiniciando o MSX**:
   - *Causas raiz*:
     - Padding lateral de `68px` deixava bordas vazias ao redor de toda a interface na TV;
     - Emojis `🎞️` e `⚙️` não possuíam glifos na fonte da LG webOS;
     - `.grid-cards` e `.sports-grid` ainda usavam `display: grid` (`repeat(auto-fill, minmax(...))`), colapsando para 1 coluna gigante na TV;
     - O botão `Voltar` (`461`) disparava `popstate`/navegação do MSX para `start.json` por falta de guarda em `history.pushState` + `popstate` + `keyup`;
     - `hls.js` com `enableWorker: true` falhava na decodificação de vídeo MSE em webOS (reproduzindo só áudio), e clicar novamente no canal recarregava a prévia em vez de abrir tela cheia.
   - *Arquivo alterado*: `public/app/index.html` (`.app`, `.grid-cards`, `.poster-card`, `.sports-grid`, `.sport-card`, `.home-sidebar` SVGs, `stopLivePreview`, `renderHomeView`, `playChannel`, `playStreamInElement`, `handleBackNavigation`, `popstate`).
   - *Solução*: Padding ajustado para `20px 28px 18px 28px`, SVGs inline em todo o menu lateral, Flexbox wrap em 5 colunas para pôsteres (3 no mobile), guarda completa de histórico (`popstate`), `enableWorker: false` / HLS nativo e promoção automática para tela cheia ao clicar novamente no canal ativo ou na prévia.

### 7.3 Versão `8.0.6` (16/12/2026)
1. **Menu lateral ainda empilhado acima do Hero Banner e MAC/Versão ainda colados na borda da TV LG**:
   - *Causa raiz*: (a) O motor Chromium embarcado no MSX da LG webOS não suporta `clamp()` dentro de `max()` no `padding` de `.app`, descartando toda a regra de padding (`padding: 0`) e colando o topo/direita na zona de overscan; (b) `display: grid` com `minmax(...)` em `.home-layout` e `.live-layout` colapsava em coluna única no mesmo motor WebView.
   - *Arquivos alterados*: `public/app/index.html` (`.app`, `.topbar-right`, `.home-layout`, `.live-layout`, `.catalog-layout`, `bootstrap`), `src/services/mac.rs` (`resolve_persistent_mac`).
   - *Solução*: Substituído `padding` por `38px 68px 34px 68px` universal com `font-size: 15px`; substituído `display: grid` por `display: flex; flex-direction: row` nos layouts principais (garantindo menu lateral à esquerda e preview de TV à direita em qualquer Smart TV); adicionado cookie `pm_mac` em conjunto com `localStorage` para manter o MAC após reset de link no MSX.

### 7.4 Versão `8.0.5` (16/12/2026)
1. **Menu lateral empilhado acima do Hero Banner, TV ao Vivo em coluna única e corte de MAC/Versão em Smart TVs**:
   - *Causa raiz*: Smart TVs LG webOS/MSX operam frequentemente com largura CSS de `960px` (`960x540` landscape). A media query `@media (max-width: 960px)` era acionada na TV, aplicando o layout mobile (`grid-template-columns: 1fr`), movendo o player para `order: -1` e sobrescrevendo o padding de overscan de `5vw`/`4.5vh` para `14px 16px`.
   - *Arquivo alterado*: `public/app/index.html` (`@media`, `.home-layout`, `.home-sidebar`, `.side-btn`, `.live-layout`, `.catalog-layout`, `.focusable:focus`, `body`).
   - *Solução*: Restringido o breakpoint mobile para `@media (max-width: 720px), (max-width: 900px) and (orientation: portrait)`, aplicadas colunas proporcionais (`minmax(...)`) para que menu lateral, lista e player coexistam lado a lado em qualquer TV (`960px`, `720p`, `1080p`, `4K`), foco interno sem corte em listas roláveis e remoção de `background-attachment: fixed`.

### 7.5 Versão `8.0.4` (16/12/2026)
1. **MAC já liberado no Painel Unificado retornando "Aguardando Liberação"**:
   - *Causa raiz*: Ao encaminhar `CF-Connecting-IP` manualmente no `reqwest` para `https://painel.ricardtv.top/api/v2/auth` (domínio protegido pela Cloudflare), a Cloudflare rejeitava a requisição com `HTTP 403` e corpo `error code: 1000` (proibição de spoofing de `CF-Connecting-IP` entre origens Cloudflare). O parser JSON falhava e caía no fallback `Aguardando Liberação`.
   - *Arquivo alterado*: `src/services/painel_client.rs` (`authenticate_device`).
   - *Solução*: Removido o header `CF-Connecting-IP` da requisição de saída, mantendo `X-Forwarded-For`, `X-Real-IP`, `client_ip` e `ip` no JSON, além de adicionar `warn!` com o status HTTP e corpo bruto caso ocorra resposta não-JSON.
2. **Corte de MAC e Versão na borda direita/superior da Smart TV LG webOS**:
   - *Causa raiz*: Padding fixo de `46px` lateral e `30px` superior em `.app` ainda ficava dentro da zona de overscan de ~5% de TVs 720p/1080p (`64px`/`96px` horizontais).
   - *Arquivo alterado*: `public/app/index.html` (`.app`, `.topbar`, `.topbar-right`).
   - *Solução*: Padding responsivo proporcional à tela (`clamp(32px, 4.5vh, 64px)` vertical e `clamp(48px, 5vw, 96px)` horizontal em TV/Desktop, mantendo `14px/16px` no mobile `<= 960px`) e tipografia fluida `clamp(12px, 1.15vw, 15px)` no cabeçalho.

### 7.6 Versão `8.0.3` (15/12/2026)
1. **Corte de MAC/Versão por Overscan em Smart TVs**:
   - *Causa raiz*: Padding superior/lateral insuficiente (`.app` com `20px 32px`) fazia a área útil encostar na zona de overscan de TVs LG/Samsung.
   - *Arquivos alterados*: `public/app/index.html` (`.app`).
   - *Solução*: Padding ampliado para `max(30px, env(safe-area-inset-top))` vertical e `max(46px, env(safe-area-inset-right/left))` horizontal.
2. **Texto da Tela de Ativação**:
   - *Causa raiz*: Exibia a URL administrativa `https://painel.ricardtv.top` para o cliente final.
   - *Arquivos alterados*: `public/app/index.html` (`renderActivation`).
   - *Solução*: Substituído por instrução prática para o cliente informar o MAC ou enviar foto ao Suporte para liberação.
3. **Duplicação de MACs e IP do Servidor (`82.38.28.209`) no Painel Unificado**:
   - *Causa raiz*: (a) `src/services/mac.rs` incluía `Accept-Language` e o IPv6 completo na semente SHA-256, gerando novos MACs a cada rotação de IPv6 ou diferença de headers; (b) `src/services/painel_client.rs` fazia `POST` do backend Rust para o Painel Unificado sem encaminhar o IP real do cliente (`CF-Connecting-IP`/`X-Forwarded-For`), fazendo o Painel registrar o IP da VPS; (c) `public/app/index.html` não persistia o MAC no `localStorage`.
   - *Arquivos alterados*: `src/services/mac.rs` (`resolve_persistent_mac`), `src/services/painel_client.rs` (`authenticate_device`), `src/routes/msx.rs` (`extract_client_ip`, `get_app_bootstrap`), `public/app/index.html` (`pm_device_mac`).
   - *Solução*: Normalização IPv6 `/64`, remoção de `Accept-Language` da semente, persistência de `pm_device_mac` no `localStorage` e encaminhamento explícito do IP real do cliente nos headers e no JSON para `/api/v2/auth`.
4. **Espaço Vazio no Hero Banner e Controle Remoto em Todas as Smart TVs**:
   - *Causa raiz*: (a) `.hero-bg` sem `height: 100%` e `.hero-banner` com altura flexível gerava vão acima da imagem de destaque; (b) listener `keydown` em `document` (fase bubble) e lista restrita de keyCodes (`461` e `10009`) falhavam em WebViews/iframes do MSX e em outras marcas de Smart TV.
   - *Arquivos alterados*: `public/app/index.html` (`.hero-banner`, `.hero-bg`, `focusFirstInView`, `normalizeTvKey`, `stepLiveChannel`, `handleTvKeydown`, `window.addEventListener("keydown", ..., true)`).
   - *Solução*: Altura fixa `265px` com `.hero-bg` `height: 100%`, foco automático na janela e em toda troca de view, navegação espacial D-Pad e suporte universal a keyCodes de LG, Samsung, Philips, Panasonic, Sony, Hisense, Toshiba, Android TV, Fire TV e teclas de mídia/canal.

### 7.7 Versão `8.0.2` (14/12/2026)
- **Proxy `CDNProxy_Rust` (`404`/`302` em `.m3u8` e `.ts`)**:
  - *Causa raiz*: O proxy enviava requisições sem `Origin: https://pmtv.top`, fazendo o `CDNProxy_Rust` redirecionar (`302`) para o servidor IPTV sem passar pelo túnel WARP.
  - *Arquivo alterado*: `src/routes/proxy.rs` (`stream_proxy`).
  - *Solução*: Injeção obrigatória de `Origin: https://pmtv.top` e headers compatíveis, restaurando o fluxo pelo WARP.
- **Privacidade, Agrupamento, Sincronização e Mobile**:
  - Remoção de exposição de DNS/origem na UI (`src/services/xtream.rs`, `src/routes/msx.rs`, `public/app/index.html`).
  - Último canal no topo da lista de TV ao Vivo, limpeza do player ao sair de canais para séries (`stopLivePreview`), sincronização de favoritos/histórico via `/api/app/favorites` e `/api/app/progress`, auto-play para o próximo episódio sem repetição, layout responsivo mobile e telemetria Aptabase unificada (`A-SH-3993755009`).

---

## 8. Métricas de Código (`v8.9.0`)

- **Total**: **8.051 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).
- **Distribuição por extensão**:
  - `.rs`: 21 arquivos (**4.458 linhas**)
  - `.html`: 4 arquivos (**3.542 linhas**)
  - `.toml`: 1 arquivo (**27 linhas**)
  - `.yml`: 1 arquivo (**24 linhas**)

### 8.1 Resumo Técnico da Versão `v9.0.0` (`versionCode: 90000`) — Abertura Instantânea (`< 1s`)
- **Causa Raiz da Lentidão na Tela "Conectando ao PlayMax TV..."**: o `/api/app/bootstrap` aguardava o download síncrono completo de Live + VOD + Séries + APIFut e serializava um único JSON gigante (~8–15 MB descomprimidos), travando a CPU da Smart TV LG (webOS / Chrome 53) durante download + `JSON.parse()` por 3–8 segundos, além de expirar o cache Moka de forma bloqueante por `mac_address`.
- **Arquivos e Funções Alterados**:
  - `src/state.rs`: adicionado wrapper `CachedEntry<T>` (`fetched_at`, `is_stale()`), constantes `LIVE_SOFT_TTL` (15m), `VOD_SOFT_TTL` (30m), `SERIES_SOFT_TTL` (30m), `SPORTS_SOFT_TTL` (5m), TTL rígido de 4h em RAM e `refreshing_keys: Mutex<HashSet<String>>` para deduplicação de revalidações em background.
  - `src/routes/msx.rs` + `src/main.rs`: chave de cache compartilhada `catalog_cache_key(auth)` (`primary_dns|username`), fetchers SWR (`get_live_swr`, `get_vod_swr`, `get_series_swr`, `get_sports_swr`), `/api/app/bootstrap` ultra-leve (~35 KB com top 24 Filmes + top 24 Séries e warm-up assíncrono de Live/Sports; `?full=1` legado preservado) e 4 novas rotas lazy (`/api/app/catalog/live`, `/api/app/catalog/vod`, `/api/app/catalog/series`, `/api/app/catalog/sports`).
  - `src/config.rs` + `src/services/painel_client.rs` + `src/routes/msx.rs`: suporte opcional a `PAINEL_INTERNAL_URL` (rede interna `dokploy-network`, timeout 3s) com fallback automático para `PAINEL_URL`.
  - `public/app/index.html`: snapshot leve da Home em `localStorage` (`pm_home_snapshot_v1`), `ensureCatalog(kind)`, `scheduleBackgroundPrefetch()` escalonado (`250ms`→`1100ms`→`2200ms`→`3400ms`) e carregamento sob demanda transparente em `openView()`.
  - `Dockerfile`: migrado para `cargo-chef` (`lukemathwalker/cargo-chef:latest-rust-1-alpine`, estágios `chef` → `planner` → `builder` → `alpine:3.25`), eliminando 100% dos 8 avisos falsos de `cargo::unused_dependencies` e mantendo o cache das crates mesmo ao alterar `VERSION` (`v9.0.1` / `90001`).
  - `src/routes/msx.rs` (`v9.0.2` / `90002`): substituído `is_bot_or_desktop_browser` por `is_automated_bot(ua)`, mantendo o bloqueio de crawlers/bots/CLI no gateway e permitindo que navegadores desktop com MAC já liberado manualmente no Painel Unificado autentiquem normalmente (enquanto MACs não cadastrados seguem bloqueados pelo `client_guard` do Painel sem poluir `Aguardando Ativação`).
  - `src/routes/msx.rs` + `src/routes/telemetry.rs` (`v9.0.3` / `90003`): extraído helper `track_app_open_if_human()` e guarda `is_automated_bot(&ua)` na telemetria para nunca enviar eventos de robôs/crawlers ao Aptabase, em conjunto com as Custom Rules WAF da Cloudflare em `pmtv.top`, `ricardtv.top` e `cdnproxy.top` (`BR` + `PT` + bloqueio de ASNs de Cloud/Datacenters).

---

## 9. Auditoria de Dependências, Versões e CVEs (`19/12/2026` — Pós-Migração `v8.0.9`)

Varredura realizada sobre todos os **220 crates** do `Cargo.lock` via **OSV / RustSec / CVE API**, além do **`hls.js`** (CDN jsDelivr) e da imagem base **Docker Alpine**.

### 9.1 Resultado de Segurança (CVEs)
- **CVEs exploráveis encontrados**: **0 (zero)** em `Cargo.lock` (220 crates) e `hls.js`.
- **Advisories informacionais (RustSec)**: **0 (zero)** — **`RUSTSEC-2026-0543` (`chrono`) eliminado** com a migração para **`jiff 1.1.1`**.

### 9.2 Estado Final das Dependências (`v8.0.9`)

| Dependência | Antes (`v8.0.8`) | Atual (`v8.0.9`) | Status |
| :--- | :--- | :--- | :--- |
| **`axum`** | `0.7.9` | **`0.8.9`** | ✅ Latest (0 CVEs) |
| **`tower-http`** | `0.6.11` | **`0.7.1`** | ✅ Latest (0 CVEs) |
| **`reqwest`** | `0.12.28` | **`0.13.5`** | ✅ Latest (0 CVEs) |
| **`rand`** | `0.8.8` | **`0.10.5`** | ✅ Latest (0 CVEs) |
| **`jiff`** (substituiu `chrono`) | `chrono 0.4.46` | **`jiff 1.1.1`** | ✅ Latest (0 CVEs / 0 advisories) |
| **`tokio`** | `1.54.1` | **`1.54.2`** | ✅ Latest (0 CVEs) |
| **`serde` / `serde_json` / `moka`** | `1.0.230` / `1.0.157` / `0.12.16` | Latest | ✅ Latest (0 CVEs) |
| **`rustls` / `hyper-rustls`** | `0.23.48` / `0.27.10` | **`0.23.49` / `0.27.11`** | ✅ Latest (0 CVEs) |
| **`tracing` / `tracing-subscriber`** | `0.1.44` / `0.3.23` | **`0.1.45` / `0.3.24`** | ✅ Latest (0 CVEs) |
| **`hls.js` (`index.html`, `player.html`)** | `1.5.15` | **`1.7.5`** | ✅ Latest (0 CVEs) |
| **`alpine` (`Dockerfile`)** | `3.21.10` | **`3.25.1`** (`alpine:3.25`) | ✅ Latest |

> **Observação de runtime**: o projeto utiliza exclusivamente **Bun** (zero uso de `npm`/`node`/`npx` em código, build ou scripts). O `hls.js` é carregado diretamente via CDN jsDelivr.

## Release 9.0.4 (26/12/2026)

- **Conexão direta ao CDN Proxy (`public/app/index.html`)**: `playStreamInElement` prioriza a URL direta do stream (promovendo `http://` → `https://` em HTTPS) para preservar o IP real do cliente no CDN Proxy (`302 Direto`) sem trafegar vídeo pelo `SRV01BR`.
- **Telemetria Aptabase (`src/routes/telemetry.rs`, `public/app/index.html`)**: mapeamento e disparo do evento `Acesso Bloqueado pelo CDN Proxy` em respostas `401`/`403`/`404`/`423`/`451`.

---

## Atualização Técnica `v9.0.5` (27/12/2026)

### 1. Causa Raiz e Correção — IP do `SRV01BR` no CDN Proxy (`src/routes/proxy.rs`)
- **Causa Raiz**: Ações nativas MSX geradas por `msx_builder.rs` (`build_proxy_play_action`) apontavam para `/proxy/stream`, e `stream_proxy` realizava `state.http.get(candidate)` a partir do `SRV01BR` (`82.38.28.209`) antes de transmitir bytes, fazendo o `CDNProxy_Rust` enxergar o IP do servidor e adicionando latência na abertura de VOD/Séries.
- **Solução**: `stream_proxy` agora retorna imediatamente `HTTP 302 Found` (`Location` apontando para o stream direto, com upgrade `http://` → `https://` quando a requisição chega via HTTPS e sem porta explícita), sem realizar `GET` prévio no `SRV01BR` (mantendo `?mode=relay` apenas para fallback explícito).

### 2. Causa Raiz e Correção — Sincronização de Histórico e Continuar Assistindo (`public/app/index.html`)
- **Causa Raiz**: O `Painel Unificado` (`/api/v2/progress`) retorna `updated_at` em milissegundos Unix (número), mas `bootstrap()` usava `Date.parse(it.updated_at)` que retornava `NaN` (`0`). Além disso, `pushHistory` enviava `current_time: 1` sobrescrevendo progresso ativo, e itens fora dos 24 iniciais (`partial: true`) eram ignorados até o prefetch concluir.
- **Solução**: Parser numérico/ISO unificado (`parseTs`), envio de `title` e `poster` no POST de progresso, guarda em `pushHistory` para não zerar `current_time > 5s`, fallback visual com metadados salvos em `renderContinueWatchingStrip` / `renderHistoryHub` e carregamento sob demanda em `openMediaById`.

### 3. Performance — Cache de Detalhes VOD/Séries (`src/state.rs`, `src/routes/msx.rs`, `public/app/index.html`)
- **Backend**: Adicionados `vod_info_cache` e `series_info_cache` (`Moka`, capacidade `2.000`, TTL `1.800s`) em `AppState`, consultados por `get_vod_info` e `get_series_info`.
- **Frontend**: Cache em sessão (`_vodDetailCache`, `_seriesDetailCache`) e `video.preload = "auto"` em `playStreamInElement`.

---

## Atualização Major `v10.0.0` (28/12/2026) — UI Unificada Cinema

### 1. Arquitetura Modular do Frontend (`public/app/`)
- `public/app/index.html`: Shell full-screen sem simuladores, player HTML5/HLS com mini-HUD (`qualidade` + `Mbps`), gaveta de episódios e overlay de ativação por MAC.
- `public/app/styles.css`: Tema preto/dourado (`#050505` / `#e5a00d`) escrito sem `flex gap` e sem `inset` para compatibilidade com **Chrome 53 / LG webOS / Samsung Tizen**.
- `public/app/app.js`: Código 100% **ES5**, conectado às rotas reais `/api/app/bootstrap`, `/api/app/catalog/{live|vod|series|sports}`, `/api/app/favorites`, `/api/app/progress`, `/api/app/vod-info`, `/api/app/series-info`, `/api/app/epg` e `/api/telemetry/{device|error}`.

### 2. Comportamento de Navegação e Sincronização
- Sidebar exibida apenas em `home` (`.tv-inner.compact` nas demais telas).
- `Voltar` fecha gaveta -> fecha modal -> fecha player -> retorna direto para `home`.
- `TV ao Vivo` restaura automaticamente a categoria do último canal assistido e mantém o último canal no topo da lista.
- Sincronização de Favoritos e Histórico/Continuar Assistindo usa `parseTs()` para timestamps numéricos (epoch ms) do Painel Unificado e agrupa séries pelo título da série.
