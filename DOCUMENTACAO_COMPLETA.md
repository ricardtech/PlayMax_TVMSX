# Documentação Técnica Completa — PlayMax TVMSX (`v8.0.8`)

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
- **Framework Web**: **Axum `0.7`** sobre **Tokio** (async I/O multi-thread).
- **Cliente HTTP**: **Reqwest `0.12`** com pool de conexões persistente (`rustls-tls`).
- **Cache em Memória**: **Moka `0.12`** com TTL configurável para sessões de autenticação, catálogos Live/VOD/Séries e detalhes (`vod_info` / `series_info`).
- **Pegada de Memória**: ~15–40 MB em operação normal; limite de `128M` configurado no `docker-compose.yml`.
- **Rede e Exposição**: Sem exposição de porta direta no host em produção; todo o tráfego HTTPS entra pelo **Cloudflare Tunnel** apontando para o container na porta interna `3080` (ex.: `https://pmtv.top` / `https://msx.ricardtv.top`).
- **Deploy em Produção (`SRV01BR`)**: Serviço Swarm `play-max-msx-zvvyeh` rodando a imagem **`alaxricard/playmax-tvmsx:latest`** (sempre usar `:latest`, sem fixar tag de versão no serviço Swarm).

---

## 2. Esqueleto Completo do Projeto (`PlayMax_TVMSX/`)

```text
PlayMax_TVMSX/
├── Cargo.toml                     (26 linhas)   — Manifesto Rust (versão 8.0.8) e dependências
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

### 3.1 Dependências Principais (`Cargo.toml` — `v8.0.8`)
- `axum` (`0.7`), `tower` (`0.5`), `tower-http` (`0.6`, `fs`, `cors`, `compression-full`)
- `tokio` (`1`, `full`), `tokio-util` (`0.7`, `io`), `futures` (`0.3`)
- `reqwest` (`0.12`, `json`, `stream`, `rustls-tls`)
- `serde` (`1`), `serde_json` (`1`), `moka` (`0.12`, `future`)
- `sha2` (`0.10`), `hex` (`0.4`), `uuid` (`1`, `v4`), `chrono` (`0.4`)
- `url` (`2`), `urlencoding` (`2`), `rand` (`0.8`), `tracing` / `tracing-subscriber`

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
| `GET` | `/` | `root_handler` | HTML com links de teste ou `start.json` para clientes MSX. |
| `GET` | `/start.json`, `/msx/start.json` | `routes::msx::get_start_json` | Manifesto inicial MSX (`content:/msx/entry.json` + plugin `interaction.html`). |
| `GET` | `/msx/entry.json` | `routes::msx::get_entry_json` | Redireciona para o WebApp `/app/index.html?device_id={mac}`. |
| `GET` | `/msx/menu.json`, `home.json`, `live.json`, `vod.json`, `series.json`, `sports.json`, `account.json` | `routes::msx::*` | Endpoints JSON nativos MSX (protegidos por `resolve_auth` + anti-bot). |
| `GET` | `/api/app/bootstrap` | `routes::msx::get_app_bootstrap` | Carrega conta, Live, VOD, Séries e Esportes em paralelo (`version: "8.0.8"`). Suporta `?refresh=1`. |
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

## 7. Registro Técnico de Correções e Causa Raiz (`v8.0.2` → `v8.0.8`)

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
- Margens excessivas ajustadas (`padding: 20px 28px 18px 28px`), ícones SVG inline no menu lateral (corrigindo glifos ausentes na LG webOS), Flexbox wrap em 5 pôsteres/linha, guarda de histórico `popstate` para botão Voltar, `enableWorker: false` no `hls.js` e promoção para tela cheia ao clicar novamente no canal ativo ou na prévia.

### 7.3 Versão `8.0.6` (16/12/2026)
- Substituição de `max(clamp(...))` por padding compatível com Chromium legado da LG webOS, troca de `display: grid` por Flexbox horizontal e persistência de MAC via cookie `pm_mac` + `localStorage`.

### 7.4 Versão `8.0.5` (16/12/2026)
- Correção do breakpoint mobile (`@media (max-width: 720px)`) para impedir Smart TVs `960×540` de caírem no layout mobile.

### 7.5 Versão `8.0.4` (16/12/2026)
- Remoção do header manual `CF-Connecting-IP` em `painel_client.rs` (evitando erro Cloudflare `1000`).

### 7.6 Versão `8.0.3` (15/12/2026)
- Normalização IPv6 `/64` em `mac.rs`, encaminhamento do IP real do cliente em `painel_client.rs`, texto prático na tela de ativação e navegação espacial universal para controles remotos.

### 7.7 Versão `8.0.2` (14/12/2026)
- Injeção de `Origin: https://pmtv.top` em `proxy.rs` (WARP / `CDNProxy_Rust`), remoção de exposição de DNS/senha na UI, sincronização de favoritos/progresso e telemetria Aptabase unificada.

---

## 8. Métricas de Código (`v8.0.8`)

- **Total**: **6.117 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).
- **Distribuição por extensão**:
  - `.rs`: 20 arquivos (3.866 linhas)
  - `.html`: 4 arquivos (2.063 linhas)
  - `.toml`: 1 arquivo (26 linhas)
  - `.yml`: 1 arquivo (23 linhas)
