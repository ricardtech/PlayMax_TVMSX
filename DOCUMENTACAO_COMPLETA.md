# Documentação Técnica Completa — PlayMax TVMSX (`v8.0.7`)

## 1. Visão Geral e Arquitetura do Ecossistema

O **PlayMax TVMSX** é o servidor oficial **Media Station X (MSX)** do ecossistema **PlayMax / RicardTech**, projetado especificamente para **Smart TVs não-Android** (Samsung Tizen/Orsay, LG webOS, Hisense VIDAA, Philips NetTV/Saphi, Panasonic Viera, Sony Bravia Linux, Toshiba, Sharp, AOC/Vestel, Apple iOS/iPadOS/tvOS), dispositivos móveis via MSX e navegadores Web. Dispositivos Android dedicados continuam utilizando o APK nativo **PlayMax_v7**.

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
- **Cache em Memória**: **Moka `0.12`** com TTL configurável para sessões de autenticação, catálogos Live/VOD/Séries e detalhes (`vod_info` / `series_info`), reduzindo latência e chamadas repetidas ao painel/Xtream.
- **Pegada de Memória**: ~15–40 MB em operação normal; limite de `128M` configurado no `docker-compose.yml`.
- **Rede e Exposição**: Sem exposição de porta direta no host em produção; todo o tráfego HTTPS entra pelo **Cloudflare Tunnel** apontando para o container na porta interna `3080` (ex.: `https://pmtv.top`).

---

## 2. Toolchain, Build, Docker e Infraestrutura

### 2.1 Dependências Principais (`Cargo.toml` — `v8.0.3`)
- `axum` (`0.7`), `tower` (`0.5`), `tower-http` (`0.6`, `fs`, `cors`, `trace`)
- `tokio` (`1`, `full`), `tokio-util` (`0.7`, `io`), `futures` (`0.3`)
- `reqwest` (`0.12`, `json`, `stream`, `rustls-tls`)
- `serde` (`1`), `serde_json` (`1`), `moka` (`0.12`, `future`)
- `sha2` (`0.10`), `hex` (`0.4`), `uuid` (`1`, `v4`), `chrono` (`0.4`)
- `url` (`2`), `urlencoding` (`2`), `rand` (`0.8`), `tracing` / `tracing-subscriber`

### 2.2 Containerização (`Dockerfile` e `docker-compose.yml`)
- **Multi-stage Build (`Dockerfile`)**:
  - Estágio `builder` (`rust:alpine`): instala `musl-dev`, copia `Cargo.toml`, `Cargo.lock` e `src/`, compila binário release otimizado (`playmax-tvmsx`).
  - Estágio final (`alpine:3.21`): instala `ca-certificates` e `tzdata` (`America/Sao_Paulo`), copia o binário e a pasta `public/`, expõe internamente a porta `3080`.
- **Variáveis de Ambiente (`.env` / `docker-compose.yml`)**:
  - `PORT`: Porta de escuta interna (padrão `3080`).
  - `PUBLIC_MSX_URL`: URL pública base (ex.: `https://pmtv.top`). Quando ausente ou sob proxy reverso Cloudflare, `resolve_base_url` detecta `X-Forwarded-Proto` / `CF-Visitor` + `Host`.
  - `PAINEL_URL`: Endpoint base do Painel Unificado (padrão `https://painel.ricardtv.top`).
  - `ADMIN_API_TOKEN`: Token Bearer para rotas administrativas do encurtador e listagem de telemetria (`/api/shortener`, `/api/telemetry/devices`).
  - `SHORTENER_STORAGE_PATH`: Caminho JSON persistente para links curtos (`/app/data/shortlinks.json`).
  - `STREAM_CONNECT_TIMEOUT_MS`, `STREAM_READ_TIMEOUT_MS`, `STREAM_MAX_RETRIES`: Parâmetros de resiliência do proxy de streaming.
  - **Segurança**: `APTABASE_APP_KEY` (`A-SH-3993755009`) e `APTABASE_ENDPOINT` (`https://telemetry.ricardtech.top`) são constantes compiladas no código-fonte (`src/services/aptabase.rs`), e credenciais IPTV nunca existem no `.env`.

### 2.3 Configuração Cloudflare Recomendada (`pmtv.top`)
- **SSL/TLS**: Modo `Completo (estrito)` com `Troca automática de chaves` habilitada (sem requisitos FIPS/Pós-quântico restritivos para manter compatibilidade com Smart TVs antigas em TLS 1.2).
- **Rede**: `Compatibilidade com IPv6` ativa, `WebSockets` ativo, `Geolocalização de IP` (`CF-IPCountry`) ativa e `Registro de erros de rede` ativo.

---

## 3. Arquitetura de Módulos, Structs e Funções (`src/`)

### 3.1 Núcleo e Estado
- **`src/main.rs`**: Inicializa `tracing`, carrega `AppConfig::from_env()`, cria `AppState::new()`, configura CORS permissivo para requisições do MSX, serve arquivos estáticos de `public/` (`/app/*`, `/plugins/*`, `/assets/*`) e registra todas as rotas HTTP na porta `PORT`.
- **`src/config.rs`**: Define `AppConfig` e `AppConfig::from_env()` com leitura segura de variáveis de ambiente e defaults operacionais.
- **`src/state.rs`**: Define `ShortLink` e `AppState` contendo:
  - `http: reqwest::Client` (pool compartilhado),
  - `auth_cache: Cache<String, PainelAuthSession>` (cache de sessão por MAC),
  - `catalog_cache: Cache<String, Arc<Value>>` (cache de bootstrap/catálogos),
  - `shortlinks: RwLock<HashMap<String, ShortLink>>` + `persist_shortlinks()`,
  - `traffic: Arc<TrafficTracker>`.

### 3.2 Serviços (`src/services/`)
- **`src/services/mac.rs`**:
  - `resolve_persistent_mac(headers: &HeaderMap, explicit_mac: Option<&str>) -> String`:
    1. Se `explicit_mac` válido (`XX:XX:XX:XX:XX:XX`) for enviado (ex.: `device_id` salvo no `localStorage` do cliente), normaliza para maiúsculo e reutiliza.
    2. Caso contrário, calcula hash SHA-256 determinístico combinando o **IP normalizado** (IPv6 truncado para o prefixo `/64` para evitar geração de MACs novos quando a TV rotaciona Privacy Extensions) + `User-Agent`, formatando os 6 primeiros bytes com bit locally-administered (`b0 = (b0 & 0xFE) | 0x02`).
    3. `Accept-Language` foi removido da semente para impedir variação de MAC entre requisições do MSX e do WebApp.
- **`src/services/painel_client.rs`**:
  - `PainelAuthSession`: Armazena `mac`, `allowed`, `message`, `username`, `password`, `primary_dns`, `backup_dns`, `expires_at`, `profile_id`.
  - `authenticate_device(http, cache, painel_url, mac, client_ip, user_agent, device_name, force_refresh) -> PainelAuthSession`:
    - Extrai o IP real do cliente (`CF-Connecting-IP` → `X-Real-IP` → primeiro IP de `X-Forwarded-For`) e encaminha nos headers `X-Forwarded-For`, `X-Real-IP`, `CF-Connecting-IP` além dos campos JSON `client_ip` e `ip` para o `Painel Unificado` (`/api/v2/auth`).
    - Envia `app_name: "Play Max"`, `app_version: "8.0.3"`, `version_code: 80003`, `package_name: "top.ricardtv.msx"`.
    - Cacheia o resultado no Moka; `?refresh=1` invalida o cache imediatamente ao clicar em **RECARREGAR**.
- **`src/services/xtream.rs`**:
  - Estruturas: `CategoryItem`, `ChannelVariant`, `ChannelItem`, `VodItem`, `SeriesItem`, `AccountSummary`, `VodDetail`, `EpisodeItem`, `SeriesDetail`.
  - `fetch_live_catalog`, `fetch_vod_catalog`, `fetch_series_catalog`: Consultam a API Xtream usando o DNS principal com fallback automático para `backup_dns` e ordenam VOD/Séries dos mais recentes para os mais antigos.
  - `normalize_channel_base_name` & `group_channels`: Agrupam canais homônimos (ex.: variações 4K/FHD/HD/SD ou múltiplas fontes) em um único `ChannelItem` com lista ordenada de `ChannelVariant`s para failover automático sem poluir a grade.
  - `fetch_vod_info` & `fetch_series_info`: Carregam sinopse, elenco, classificação, capa, temporadas e episódios (filtrando duplicidades no player).
  - `format_br_date`: Converte timestamps/datas ISO para o padrão brasileiro `DD/MM/AAAA HH:MM` (ex.: `31/12/2030 23:59`).
  - `account_summary_from_auth`: Constrói resumo seguro da conta **sem incluir `primary_dns`, `backup_dns` ou `password` na serialização JSON para o cliente**.
- **`src/services/apifut.rs`**:
  - `ApiFutCanal`, `ApiFutJogo`, `fetch_today_games`, `channel_matches_broadcasters`: Busca os jogos do dia e faz correspondência inteligente entre emissoras e canais ativos do usuário.
- **`src/services/device_detector.rs`**:
  - `DetectedDevice`, `detect_device(msx_platform, user_agent)`: Identifica marca, modelo, plataforma e SO a partir de `TVXSettings.PLATFORM` + `User-Agent` (Samsung Tizen, LG webOS, Hisense VIDAA, Philips, Panasonic, Sony Bravia, Amazon Fire TV, Apple iOS/tvOS, Android TV, Navegadores).
- **`src/services/aptabase.rs`**:
  - `track_event_async` & `track_error_async`: Disparam de forma assíncrona (`tokio::spawn`, não-bloqueante) para `https://telemetry.ricardtech.top/api/v0/event` e `/api/v0/error` com header `App-Key: A-SH-3993755009`.
  - Eventos reais em português (`Abriu Aplicativo`, `Reproduzir Canal`, `Reproduzir Filme`, `Reproduzir Série`, `Teste de Velocidade`) com metadados completos (`Usuário`, `ID de Instalação`, `Pacote`, `Tipo`, `Categoria`, `Série`, `Episódio`, `Conexão`, `Servidor DNS`).
- **`src/services/quality.rs`**: `VideoQuality` (`UHD 4K`, `FHD`, `HD`, `SD`) e `detect_quality`.
- **`src/services/traffic.rs`**: `DeviceSession`, `TrafficSnapshot`, `TrafficTracker` (contadores atômicos de bytes transferidos, requisições, failovers e streams ativos).
- **`src/services/msx_builder.rs`**: Gera os JSONs nativos do MSX (`/start.json`, `/msx/entry.json`, `/msx/menu.json`, `/msx/home.json`, `/msx/live.json`, `/msx/vod.json`, `/msx/series.json`, `/msx/sports.json`, `/msx/account.json`), onde `/msx/entry.json` redireciona automaticamente via `link:` para o WebApp Full-Screen `/app/index.html?device_id={mac}`.

---

## 4. Rotas HTTP e Contratos de API

| Método | Rota | Handler | Descrição |
| :--- | :--- | :--- | :--- |
| `GET` | `/` | `root_handler` | Redireciona para `/app/index.html` ou entrega `start.json` para clientes MSX. |
| `GET` | `/start.json`, `/msx/start.json` | `routes::msx::get_start_json` | Manifesto inicial do MSX com `content:/msx/entry.json` e plugin `interaction.html`. |
| `GET` | `/msx/entry.json` | `routes::msx::get_entry_json` | Abre o WebApp Full-Screen (`link:{base}/app/index.html?device_id={mac}`). |
| `GET` | `/msx/menu.json`, `home.json`, `live.json`, `vod.json`, `series.json`, `sports.json`, `account.json` | `routes::msx::*` | Endpoints JSON nativos de fallback para clientes MSX clássicos. |
| `GET` | `/api/app/bootstrap` | `routes::msx::get_app_bootstrap` | Carrega conta, Live, VOD, Séries e Jogos do Dia em paralelo (`tokio::join!`). Suporta `?refresh=1` para reautenticar no Painel Unificado. |
| `GET` | `/api/app/vod-info` | `routes::msx::get_vod_info` | Metadados completos de um filme (`?id=`). |
| `GET` | `/api/app/series-info` | `routes::msx::get_series_info` | Temporadas e episódios completos de uma série (`?id=`). |
| `GET`/`POST`/`DELETE` | `/api/app/favorites`, `/api/app/progress` | `routes::msx::proxy_painel_sync` | Proxy autenticado para sincronizar favoritos e progresso com o Painel Unificado (`?profile_id=`). |
| `GET` | `/proxy/stream` | `routes::proxy::stream_proxy` | Proxy HTTP de vídeo/HLS com reescrita de `.m3u8`, suporte a `Range`, failover multi-DNS, validação SSRF (`is_safe_public_url`), header `Origin: https://pmtv.top` (WARP) e contagem de banda. |
| `POST` | `/api/telemetry/device`, `/api/telemetry/error` | `routes::telemetry::*` | Recebe telemetria/erros do WebApp, enriquece com `Servidor DNS` e `IP`, e envia ao Aptabase. |
| `GET` | `/api/telemetry/devices` | `routes::telemetry::list_devices` | Lista sessões ativas (protegida por Bearer `ADMIN_API_TOKEN`). |
| `GET`/`POST` | `/api/speedtest/ping`, `download`, `upload` | `routes::speedtest::*` | Endpoints HTML5 para medição real de latência, download e upload nas Configurações. |
| `GET`/`POST` | `/s/:code`, `/api/shortener` | `routes::shortener::*` | Encurtador persistente de links. |
| `GET` | `/api/traffic`, `/health` | `routes::traffic::*` | Snapshot de tráfego em tempo real e healthcheck Docker. |

---

## 5. Frontend WebApp (`public/app/index.html`) e Controle Remoto Universal

### 5.1 Interface TV & Mobile Adaptativa
- **Overscan Safe Area**: `.app` aplica padding mínimo de `30px` vertical e `46px` horizontal (`max(30px, env(safe-area-inset-*))`) garantindo que **MAC do aparelho**, **Vencimento**, **Versão** e menus nunca sejam cortados pelas bordas de Smart TVs (LG/Samsung/Philips/Hisense) nem pelo entalhe/câmera de celulares.
- **Tela de Ativação Prática**: Quando o MAC ainda não foi liberado, exibe o MAC em destaque (`pm_device_mac` persistido em `localStorage`), instrução direta para o cliente informar o código ou enviar foto ao **Suporte**, e botões **RECARREGAR** (`bootstrap(true)` com `?refresh=1`) e **CONFIGURAÇÕES**.
- **Home Estilo Streaming TV**: Menu lateral à esquerda (`Início`, `TV ao Vivo`, `Filmes`, `Séries`, `Esportes`, `Favoritos`, `Histórico`, `Pesquisar`, `Configurações`, `Atualizar`), **Hero Banner** (`265px`, imagem sem vão superior) com destaque clicável e faixas horizontais de **Filmes Recentes** e **Séries Recentes**.
- **TV ao Vivo**: Último canal assistido fixado no topo da lista (`pm_last_live`), agrupamento inteligente por nome base, preview integrado, duplo clique para tela cheia, troca automática de origem em caso de travamento/erro e seleção de formato (`M3U8`/`TS`) e qualidade preferida nas Configurações.
- **VOD & Séries**: Cards com capa, categorias, ordenação dos mais recentes aos mais antigos, ficha técnica completa, seleção de temporada/episódio, controles de áudio/legenda/velocidade (`1.0x`–`2.0x`), avanço automático para o próximo episódio ao terminar (ignorando episódios duplicados) e marcação de concluído.
- **Limpeza de Player**: `stopLivePreview()` e `closeMainPlayer()` destroem instâncias `hls.js`, limpam `src` e chamam `video.load()` para impedir áudio residual em segundo plano ao trocar para filmes ou séries.

### 5.2 Controle Remoto Universal para TODAS as Smart TVs
O módulo de navegação espacial (`normalizeTvKey`, `handleTvKeydown`, `moveSpatialFocus`, `syncFocusables`, `focusFirstInView`, `stepLiveChannel`) escuta eventos `keydown` na fase de captura em `window` (`window.addEventListener("keydown", handleTvKeydown, true)`) e garante `window.focus()` no carregamento e em toda troca de tela (`showView`), cobrindo todos os fabricantes:

| Ação | Teclas (`e.key`) | Códigos (`keyCode` / `which`) | Fabricantes / Plataformas Cobertas |
| :--- | :--- | :--- | :--- |
| **Voltar / Return / Exit** | `Backspace`, `Escape`, `Back`, `Return`, `GoBack`, `BrowserBack`, `Exit`, `XF86Back` | `4`, `8`, `27`, `88`, `166`, `461`, `640`, `10009`, `10182` | LG webOS (`461`), Samsung Tizen (`10009`/`10182`), Samsung Orsay (`88`), Philips/Saphi/NetTV/Vestel/AOC/Panasonic/Sony Linux/Opera TV (`461`/`640`/`166`), Android TV/Fire TV (`4`), Browser/Apple (`8`/`27`) |
| **Direcional (D-Pad)** | `ArrowLeft`/`Left`, `ArrowRight`/`Right`, `ArrowUp`/`Up`, `ArrowDown`/`Down` | `37`/`39`/`38`/`40` e `21`/`22`/`19`/`20` | Padrão W3C, WebKit legado, HbbTV/CE-HTML, Opera TV e Android WebView (`19` tratado como Pause somente quando `e.key` é `Pause`/`MediaPause`) |
| **OK / Selecionar** | `Enter`, `Select`, `OK`, `Accept`, `Execute` | `13`, `23`, `66`, `10008`, `65385` | Todas as Smart TVs, controle Samsung (`10008`), Android DPAD_CENTER (`23`/`66`) e IME |
| **Play / Pause** | `MediaPlayPause`, `PlayPause`, `MediaPlay`, `Play`, `MediaPause`, `Pause`, `" "` (no player) | `179`, `415`, `250`, `10252`, `32` | Controles multimídia de LG, Samsung, Philips, Sony, Panasonic, Hisense e teclado |
| **Stop** | `MediaStop`, `Stop` | `413`, `178`, `10253` | Fecha o player e retorna à tela anterior |
| **Avançar / Retroceder** | `MediaFastForward`, `FastForward`, `MediaTrackNext`, `MediaRewind`, `Rewind`, `MediaTrackPrevious` | `417`, `228`, `176`, `425`, `10233`, `412`, `227`, `177`, `424`, `10232` | Seek `-10s` / `+10s` no player |
| **Canal + / Canal -** | `ChannelUp`, `PageUp`, `ChannelDown`, `PageDown` | `33`, `427`, `34`, `428` | Troca imediata para o canal anterior/próximo na tela `TV ao Vivo` |

---

## 6. Registro Técnico de Correções e Causa Raiz (`v8.0.1` → `v8.0.7`)

### 6.0 Versão `8.0.7`
1. **Margens externas excessivas, ícones faltando em `Séries`/`Configurações`, pôster gigante em `Filmes`, áudio sem imagem na `TV ao Vivo` e botão Voltar reiniciando o MSX**:
   - *Causas raiz*:
     - Padding lateral de `68px` deixava bordas vazias ao redor de toda a interface na TV;
     - Emojis `🎞️` e `⚙️` não possuíam glifos na fonte da LG webOS;
     - `.grid-cards` e `.sports-grid` ainda usavam `display: grid` (`repeat(auto-fill, minmax(...))`), colapsando para 1 coluna gigante na TV;
     - O botão `Voltar` (`461`) disparava `popstate`/navegação do MSX para `start.json` por falta de guarda em `history.pushState` + `popstate` + `keyup`;
     - `hls.js` com `enableWorker: true` falhava na decodificação de vídeo MSE em webOS (reproduzindo só áudio), e clicar novamente no canal recarregava a prévia em vez de abrir tela cheia.
   - *Arquivo alterado*: `public/app/index.html` (`.app`, `.grid-cards`, `.poster-card`, `.sports-grid`, `.sport-card`, `.home-sidebar` SVGs, `stopLivePreview`, `renderHomeView`, `playChannel`, `playStreamInElement`, `handleBackNavigation`, `popstate`).
   - *Solução*: Padding ajustado para `20px 28px 18px 28px`, SVGs inline em todo o menu lateral, Flexbox wrap em 5 colunas para pôsteres (3 no mobile), guarda completa de histórico (`popstate`), `enableWorker: false` / HLS nativo e promoção automática para tela cheia ao clicar novamente no canal ativo ou na prévia.

### 6.0.1 Versão `8.0.6`
1. **Menu lateral ainda empilhado acima do Hero Banner e MAC/Versão ainda colados na borda da TV LG**:
   - *Causa raiz*: (a) O motor Chromium embarcado no MSX da LG webOS não suporta `clamp()` dentro de `max()` no `padding` de `.app`, descartando toda a regra de padding (`padding: 0`) e colando o topo/direita na zona de overscan; (b) `display: grid` com `minmax(...)` em `.home-layout` e `.live-layout` colapsava em coluna única no mesmo motor WebView.
   - *Arquivos alterados*: `public/app/index.html` (`.app`, `.topbar-right`, `.home-layout`, `.live-layout`, `.catalog-layout`, `bootstrap`), `src/services/mac.rs` (`resolve_persistent_mac`).
   - *Solução*: Substituído `padding` por `38px 68px 34px 68px` universal com `font-size: 15px`; substituído `display: grid` por `display: flex; flex-direction: row` nos layouts principais (garantindo menu lateral à esquerda e preview de TV à direita em qualquer Smart TV); adicionado cookie `pm_mac` em conjunto com `localStorage` para manter o MAC após reset de link no MSX.

### 6.0.1 Versão `8.0.5`
1. **Menu lateral empilhado acima do Hero Banner, TV ao Vivo em coluna única e corte de MAC/Versão em Smart TVs**:
   - *Causa raiz*: Smart TVs LG webOS/MSX operam frequentemente com largura CSS de `960px` (`960x540` landscape). A media query `@media (max-width: 960px)` era acionada na TV, aplicando o layout mobile (`grid-template-columns: 1fr`), movendo o player para `order: -1` e sobrescrevendo o padding de overscan de `5vw`/`4.5vh` para `14px 16px`.
   - *Arquivo alterado*: `public/app/index.html` (`@media`, `.home-layout`, `.home-sidebar`, `.side-btn`, `.live-layout`, `.catalog-layout`, `.focusable:focus`, `body`).
   - *Solução*: Restringido o breakpoint mobile para `@media (max-width: 720px), (max-width: 900px) and (orientation: portrait)`, aplicadas colunas proporcionais (`minmax(...)`) para que menu lateral, lista e player coexistam lado a lado em qualquer TV (`960px`, `720p`, `1080p`, `4K`), foco interno sem corte em listas roláveis e remoção de `background-attachment: fixed`.

### 6.0.1 Versão `8.0.4`
1. **MAC já liberado no Painel Unificado retornando "Aguardando Liberação"**:
   - *Causa raiz*: Ao encaminhar `CF-Connecting-IP` manualmente no `reqwest` para `https://painel.ricardtv.top/api/v2/auth` (domínio protegido pela Cloudflare), a Cloudflare rejeitava a requisição com `HTTP 403` e corpo `error code: 1000` (proibição de spoofing de `CF-Connecting-IP` entre origens Cloudflare). O parser JSON falhava e caía no fallback `Aguardando Liberação`.
   - *Arquivo alterado*: `src/services/painel_client.rs` (`authenticate_device`).
   - *Solução*: Removido o header `CF-Connecting-IP` da requisição de saída, mantendo `X-Forwarded-For`, `X-Real-IP`, `client_ip` e `ip` no JSON, além de adicionar `warn!` com o status HTTP e corpo bruto caso ocorra resposta não-JSON.
2. **Corte de MAC e Versão na borda direita/superior da Smart TV LG webOS**:
   - *Causa raiz*: Padding fixo de `46px` lateral e `30px` superior em `.app` ainda ficava dentro da zona de overscan de ~5% de TVs 720p/1080p (`64px`/`96px` horizontais).
   - *Arquivo alterado*: `public/app/index.html` (`.app`, `.topbar`, `.topbar-right`).
   - *Solução*: Padding responsivo proporcional à tela (`clamp(32px, 4.5vh, 64px)` vertical e `clamp(48px, 5vw, 96px)` horizontal em TV/Desktop, mantendo `14px/16px` no mobile `<= 960px`) e tipografia fluida `clamp(12px, 1.15vw, 15px)` no cabeçalho.

### 6.1 Versão `8.0.3`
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

### 6.2 Versão `8.0.2`
- **Proxy `CDNProxy_Rust` (`404`/`302` em `.m3u8` e `.ts`)**:
  - *Causa raiz*: O proxy enviava requisições sem `Origin: https://pmtv.top`, fazendo o `CDNProxy_Rust` redirecionar (`302`) para o servidor IPTV sem passar pelo túnel WARP.
  - *Arquivo alterado*: `src/routes/proxy.rs` (`stream_proxy`).
  - *Solução*: Injeção obrigatória de `Origin: https://pmtv.top` e headers compatíveis, restaurando o fluxo pelo WARP.
- **Privacidade, Agrupamento, Sincronização e Mobile**:
  - Remoção de exposição de DNS/origem na UI (`src/services/xtream.rs`, `src/routes/msx.rs`, `public/app/index.html`).
  - Último canal no topo da lista de TV ao Vivo, limpeza do player ao sair de canais para séries (`stopLivePreview`), sincronização de favoritos/histórico via `/api/app/favorites` e `/api/app/progress`, auto-play para o próximo episódio sem repetição, layout responsivo mobile e telemetria Aptabase unificada (`A-SH-3993755009`).

---

## 7. Métricas de Código (`v8.0.7`)

- **Total**: **5.978 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).
- **Distribuição por extensão**:
  - `.rs`: 20 arquivos (3.866 linhas)
  - `.html`: 4 arquivos (2.063 linhas)
  - `.toml`: 1 arquivo (26 linhas)
  - `.yml`: 1 arquivo (23 linhas)
