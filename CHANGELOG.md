# Changelog

Todas as mudanças notáveis do projeto **PlayMax TVMSX** serão documentadas neste arquivo.

## [10.0.2] - 29/12/2026

### Corrigido
- **Ícones SVG na LG webOS / Smart TVs (`public/app/index.html`, `public/app/app.js`, `public/app/styles.css`)**: substituídos todos os emojis/glifo Unicode (`Séries`, `Configurações`, `Pausar`, `Continuar`, `Avançar/Retroceder`, `Voltar`) que apareciam como `□` na LG webOS por ícones SVG inline.
- **Botão Voltar na TV e Player (`public/app/app.js`)**: adicionado polyfill `Element.prototype.closest`, guarda de histórico (`history.pushState` + `popstate`) e suporte ampliado a teclas de retorno (`Backspace`, `Escape`, `461` LG, `10009` Samsung, `166`, `XF86Back`), evitando que o `Voltar` feche/reinicie o app MSX e garantindo retorno direto do player/telas ao Início.
- **Banner Superior no Início (`public/app/app.js`)**: ao navegar para cima até a primeira fileira da tela inicial, `view.scrollTop` é restaurado para `0` para o banner `Bem-vindo ao Play Max` reaparecer.
- **TV ao Vivo — Badges Únicas & Abertura Direta (`public/app/app.js`)**: deduplicados os badges de qualidade por canal (no máximo 1 de cada: `4K`, `FHD`, `HD`, `SD`), pré-visualização automática do EPG ao focar o canal e abertura imediata do stream ao clicar/`OK` no canal da lista.
- **Continuar Assistindo sem Cards Fantasmas (`public/app/app.js`)**: removida a exibição de cards placeholder `Série #...` sem título/capa.
- **Responsividade Mobile & Cache-Busting (`public/app/styles.css`, `src/main.rs`)**: barra de navegação horizontal no topo em telas `<= 768px` e header `Cache-Control: no-store` em `/app` para evitar HTML antigo em cache no celular e TVs.

### 📊 Métricas de Código
- **Total**: **7.790 linhas** de código em **29 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.css` · `1` `.js` · `1` `.toml` · `1` `.yml`).

## [10.0.1] - 28/12/2026

### Alterado
- **Atualização de Dependências Rust & Limpeza de Build (`Cargo.toml`, `Cargo.lock`, `Dockerfile`)**:
  - Alinhada a versão do pacote no `Cargo.toml` para `10.0.1` (eliminando o `v8.9.0` legado nos logs do Cargo).
  - Atualizadas 22 dependências no `Cargo.lock` via `cargo update` (`tokio 1.55.1`, `tracing 0.1.45`, `uuid 1.30.0`, `flate2 1.2.0`, `aws-lc-sys 0.48.0`, etc.).
  - Silenciados com `RUSTFLAGS="-Awarnings"` os falsos avisos `cargo::unused_dependencies` na etapa dummy do `cargo chef cook` no `Dockerfile` (mantendo avisos ativos na compilação real do projeto).

### 📊 Métricas de Código
- **Total**: **7.633 linhas** de código em **29 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.css` · `1` `.js` · `1` `.toml` · `1` `.yml`).

## [10.0.0] - 28/12/2026

### Adicionado
- **UI Unificada Cinema (`public/app/index.html`, `public/app/styles.css`, `public/app/app.js`)**:
  - Novo visual preto/dourado full-screen unificado com o `PlayMax_Roku`, sem simulador lateral e com foco D-Pad (`setas`, `OK`/`Enter`, `Voltar`/`Backspace`/`461`/`10009`).
  - Menu lateral exibido exclusivamente na tela **Início**, e tecla **Voltar** retornando diretamente ao Início sem empilhar telas anteriores.
  - **TV ao Vivo** em 3 colunas (Categorias com restauração automática da última categoria assistida + Lista de Canais com EPG, qualidade e badge `ÚLTIMO` + Painel de Detalhes e Programação EPG).
  - **Esportes · Jogos do Dia** com cards de partidas e abertura direta do canal transmissor.
  - **Configurações** em grid 2x2 (`Conta`, `Preferências`, `Rede & Diagnóstico` com Speedtest, e `Aplicativo`).

### Alterado
- **Compatibilidade Estrita com Smart TVs Antigas (Chrome 53 / LG webOS / Samsung Tizen)**:
  - Interface modularizada em `app.js` (**ES5 puro**, sem `async/await`, `=>`, `const`/`let` ou template literals) e `styles.css` (sem `flex gap` e sem `inset`), preservando reprodução direta (`hls.js` + failover `4K → FHD → HD → SD`), telemetria Aptabase (`cdn_proxy_blocked`) e sincronização real com o Painel Unificado.

### 📊 Métricas de Código
- **Total**: **7.633 linhas** de código em **29 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.css` · `1` `.js` · `1` `.toml` · `1` `.yml`).

## [9.0.5] - 27/12/2026

### Corrigido
- **IP Real do Cliente no CDN Proxy (`src/routes/proxy.rs`)**: `/proxy/stream` passa a responder com `HTTP 302 Found` direto para a origem (com upgrade automático `http://` → `https://` em requisições HTTPS sem porta explícita, preservando `mode=relay` como fallback), impedindo que conexões nativas MSX (`Play Max - Celular/Tablet` / Smart TV) passem pelo IP do `SRV01BR` (`82.38.28.209`) e garantindo `302 Direto` com o IP real do cliente no `pw-br.ricpro.top`.
- **Sincronização de Histórico e Continuar Assistindo (`public/app/index.html`)**:
  - Corrigido o parse de `updated_at` numérico (epoch ms retornado pelo `Painel Unificado`), que antes falhava com `Date.parse(...) -> NaN -> 0` e impedia a ordenação e sobrescrita por progresso de outros dispositivos.
  - Enviados `title` e `poster` em `savePlaybackProgress` e `pushHistory`, evitando sobrescrever `current_time` para `1` quando já existe progresso salvo (`> 5s`).
  - Adicionado fallback de título/pôster em `renderContinueWatchingStrip()`, `renderHistoryHub()` e carregamento lazy em `openMediaById()` quando o catálogo ainda estiver em modo parcial (`24` itens iniciais).

### Melhorado
- **Abertura Rápida de Filmes e Séries (`src/state.rs`, `src/routes/msx.rs`, `public/app/index.html`)**:
  - Adicionados caches Moka em memória (`vod_info_cache` e `series_info_cache`, TTL de 30 min) no backend para `/api/app/vod-info` e `/api/app/series-info`.
  - Adicionado cache em memória no frontend (`_vodDetailCache`, `_seriesDetailCache`) e `video.preload = "auto"` para streams MP4/MKV diretos.

### 📊 Métricas de Código
- **Total**: **8.137 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [9.0.4] - 26/12/2026

### Adicionado
- **Telemetria `Acesso Bloqueado pelo CDN Proxy` no Aptabase** (`src/routes/telemetry.rs`. `public/app/index.html`): captura automática de bloqueios HTTP `401`/`403`/`404`/`423`/`451` do CDN Proxy durante a reprodução e envio padronizado ao Aptabase.

### Alterado
- **Conexão direta prioritária ao CDN Proxy (`public/app/index.html`)**: `playStreamInElement` passa a conectar diretamente na URL do stream (promovendo `http://` → `https://` em páginas HTTPS) para preservar o IP real do cliente no CDN Proxy (`302 Direto`) sem rotear o tráfego de vídeo pelo `SRV01BR`.

### 📊 Métricas de Código
- **Total**: **7.969 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [9.0.3] - 20/12/2026

### Segurança
- **Filtro Anti-Bot na Telemetria Aptabase ([src/routes/msx.rs](src/routes/msx.rs), [src/routes/telemetry.rs](src/routes/telemetry.rs))**:
  - Centralizado `track_app_open_if_human()` (eliminando duplicação nos 4 endpoints MSX) para impedir o disparo de eventos ao Aptabase quando o acesso vier de crawlers/bots ou navegadores desktop não autenticados.
  - Adicionada guarda `is_automated_bot(&ua)` em `POST /api/telemetry/device`.
- **Blindagem WAF na Cloudflare (`pmtv.top`, `ricardtv.top`, `cdnproxy.top`)**:
  - Regras Custom WAF ativas na borda bloqueando tráfego fora de `BR` e `PT`, ASNs de Cloud/Datacenters (Google Cloud, AWS, Tencent, Meta, Hetzner, OVH, DigitalOcean, Oracle, Alibaba, etc.) e User-Agents de crawlers/headless, preservando `telemetry.ricardtech.top` e `webhook.cdnproxy.top`.

### 📊 Métricas de Código
- **Total**: **7.981 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [9.0.2] - 20/12/2026

### Corrigido
- **Autenticação de MACs já liberados em Navegadores Desktop ([src/routes/msx.rs](src/routes/msx.rs))**:
  - *Causa raiz*: `is_bot_or_desktop_browser()` bloqueava navegadores desktop *antes* de consultar `/api/v2/auth` no Painel Unificado, impedindo o login até de dispositivos desktop cujo MAC já havia sido liberado manualmente no Painel.
  - *Solução*: refinado para `is_automated_bot(ua)` — bloqueia imediatamente robôs, crawlers, scanners e ferramentas CLI no gateway, permitindo que navegadores desktop reais consultem o Painel Unificado (onde MACs já liberados autenticam na hora e MACs não cadastrados continuam bloqueados pelo `client_guard` sem gerar falsos `Aguardando Ativação`).

### 📊 Métricas de Código
- **Total**: **8.046 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [9.0.1] - 19/12/2026

### Alterado
- **Migração do Build Docker para `cargo-chef` ([Dockerfile](Dockerfile))**:
  - Substituído o pré-build com `fn main() {}` vazio pelos estágios oficiais `chef` (`lukemathwalker/cargo-chef:latest-rust-1-alpine`) → `planner` (`cargo chef prepare`) → `builder` (`cargo chef cook --release`), **eliminando 100% dos 8 avisos falsos `cargo::unused_dependencies`** nos logs de build.
  - Preserva o cache das ~220 crates compiladas mesmo quando `VERSION` ou `src/` são alterados, reduzindo drasticamente o tempo de build em deploys no `SRV01BR`.

### 📊 Métricas de Código
- **Total**: **8.051 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [9.0.0] - 19/12/2026

### Adicionado
- **Abertura Quase Instantânea (`< 1s`) — Arquitetura Bootstrap Ultra-Leve + Carregamento Lazy em Background ([src/routes/msx.rs](src/routes/msx.rs), [src/main.rs](src/main.rs), [public/app/index.html](public/app/index.html))**:
  - **`/api/app/bootstrap` Ultra-Leve (~35 KB em vez de vários MB)**: retorna apenas autenticação, conta, os **24 Filmes Recentes + 24 Séries Recentes** e categorias, eliminando o gargalo de download + `JSON.parse()` na CPU da Smart TV LG (webOS / Chrome 53) e reduzindo o tempo de abertura de ~5–8s para menos de 1 segundo (mantém `?full=1` para compatibilidade legada).
  - **4 Novos Endpoints Lazy de Catálogo**: `/api/app/catalog/live`, `/api/app/catalog/vod`, `/api/app/catalog/series` e `/api/app/catalog/sports`.
  - **Snapshot Instantâneo da Home (`pm_home_snapshot_v1` em `localStorage`) + Prefetch Escalonado em Background**: pinta a Home imediatamente ao abrir o MSX enquanto revalida silenciosamente com o servidor e pré-carrega TV ao Vivo (`250ms`), Filmes (`1,1s`), Séries (`2,2s`) e Esportes (`3,4s`) sem travar a interface. Se o usuário clicar em qualquer aba antes do prefetch concluir, `ensureCatalog()` prioriza e renderiza automaticamente.
- **Cache Compartilhado por DNS/Conta + `Stale-While-Revalidate` (SWR) no Backend ([src/state.rs](src/state.rs), [src/routes/msx.rs](src/routes/msx.rs))**:
  - Catálogos (`live_cache`, `vod_cache`, `series_cache`) indexados por `primary_dns|username` (compartilhados entre múltiplas TVs/dispositivos da mesma conta) com wrapper `CachedEntry<T>`, **TTL rígido de 4 horas** em RAM e renovação assíncrona em segundo plano (`tokio::spawn` deduplicado via `refreshing_keys`) após `soft_ttl` (`15m` Live, `30m` VOD/Séries, `5m` Esportes) — entrega em **0 ms** sem nunca fazer o usuário esperar o Xtream.
- **Suporte a Comunicação Interna Docker (`PAINEL_INTERNAL_URL`) ([src/config.rs](src/config.rs), [src/services/painel_client.rs](src/services/painel_client.rs), [src/routes/msx.rs](src/routes/msx.rs))**:
  - Permite autenticar e sincronizar favoritos/progresso diretamente pela rede interna `dokploy-network` com timeout rápido de 3s e fallback automático para `PAINEL_URL` (`https://painel.ricardtv.top`).

### Alterado
- **Build Docker Limpo ([Dockerfile](Dockerfile))**: adicionado `-q` na etapa de pré-compilação de cache (`fn main() {}`), zerando os 8 falsos avisos `cargo::unused_dependencies` nos logs de build enquanto mantém 100% dos avisos reais ativos na compilação do código-fonte.

### 📊 Métricas de Código
- **Total**: **8.051 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.9.0] - 19/12/2026

### Adicionado
- **Detector Inteligente de Intermitência e Downgrade Automático de Qualidade (`4K → FHD → HD → SD`) ([public/app/index.html](public/app/index.html))**:
  - **Travamentos repetidos (`BUFFER_STALLED_ERROR` / `BUFFER_NUDGE_ON_STALL`)**: monitora uma janela móvel de 20s; ao atingir **3 travamentos em menos de 20s** (sem esperar erro fatal!), aciona automaticamente a próxima variante de qualidade inferior (`4K → FHD → HD → SD`) ou DNS backup, avisando no HUD, toast e OSD central (`Instabilidade detectada • Trocando para HD...`).
  - **Watchdog de buffer congelado (`onwaiting`)**: se o vídeo ficar travado em buffering contínuo por mais de **5,5 segundos**, dispara automaticamente a troca de variante/qualidade.
  - **Downgrade automático por velocidade insuficiente (`FRAG_LOADED`)**: monitora o Mbps real medido nos fragmentos HLS; se ficar abaixo do mínimo adequado para a qualidade atual (`< 12 Mbps` em `4K`, `< 4,5 Mbps` em `FHD`, `< 1,8 Mbps` em `HD`) por 3 fragmentos seguidos e houver variante inferior disponível, desce automaticamente (`Conexão lenta (X.X Mbps) • Trocando para HD...`).

### Corrigido
- **Alinhamento de contrato `/api/app/progress` com o `PlayMax_v7` ([public/app/index.html](public/app/index.html))**: episódios de séries agora enviam `stream_id = series_id` para a API do Painel Unificado, garantindo sincronização e remoção do histórico 100% compatíveis entre Smart TV (MSX) e APK Android.

### 📊 Métricas de Código
- **Total**: **7.638 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.8.0] - 19/12/2026

### Corrigido
- **HTTP `403 Forbidden` em Séries e Filmes (ex.: `Chicago Fire`, `Haikyu`) ([src/routes/proxy.rs](src/routes/proxy.rs))**:
  - *Causa raiz (comprovada via Dozzle + `curl`)*: ao enviar `Origin: https://pmtv.top`, o `CDNProxy_Rust` reescrevia o `302` para `https://pw-br.ricpro.top/...?_upstream=http%3A%2F%2Fhubby-dmca.com`, que era bloqueado pelo Cloudflare WAF com `HTTP/2 403`. Sem `Origin` (mesmo padrão do ExoPlayer no PlayMax Android), o `302` segue direto e retorna `HTTP 206 Partial Content (video/mp4)`.
  - *Solução*: `stream_proxy` agora detecta VOD/Séries (`/series/`, `/movie/`, `.mp4`, `.mkv`, `.avi`) e tenta primeiro **sem `Origin`** (com fallback automático com `Origin`), enquanto mantém **com `Origin`** primeiro para Canais ao Vivo (`.m3u8`/`.ts`) com fallback automático sem `Origin` caso retorne `403`/`404`.
- **Foco D-Pad em `TV ao Vivo` pulando para `← Voltar` ao selecionar categoria ([public/app/index.html](public/app/index.html))**:
  - *Causa raiz*: `selectCat()` reconstruía `#liveCats` destruindo o elemento focado, fazendo `moveSpatialFocus("right")` cair em `all[0]` (`← Voltar`).
  - *Solução*: preservado o foco na categoria `.active-cat` após `selectCat()`, salto direto de `#liveCats` → `#liveList`, `#vodCats` → `#vodGrid` e `#seriesCats` → `#seriesGrid` ao apertar `Seta Direita`, e proteção em `moveSpatialFocus` para nunca cair em `.back-btn` como fallback.

### 📊 Métricas de Código
- **Total**: **7.536 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.7.0] - 19/12/2026

### Alterado
- **Tema Preto Puro Cinema — Zero Azul (Padrão Imagem 1 / GRS Play) ([public/app/index.html](public/app/index.html))**: substituídas 100% das cores com viés azul (`#111827`, `#0b0f17`, `#101521`, `#0f172a`) por preto/grafite neutro puro (`#000000`, `#050505`, `#0a0a0a`, `#121212`, `#171717` — `R=G=B`), eliminando o aspecto azulado no painel IPS/LED da Smart TV LG e igualando o contraste escuro cinematográfico da referência.

### Corrigido
- **Clicar em `CONTINUAR T1 · E1` na tela de Detalhes de Série voltava para Home/Séries ([public/app/index.html](public/app/index.html))**: causa raiz — enquanto `/api/app/series-info` carregava, `#detailPlayBtn` ficava oculto e `focusFirstInView("detail")` caía no botão `← Voltar`; quando o fetch terminava, `#detailPlayBtn` aparecia branco sem receber foco, fazendo o clique de `OK` acionar `← Voltar`. Agora `openSeriesDetail()` foca explicitamente `#detailPlayBtn` assim que os episódios carregam, `focusFirstInView("detail")` evita cair em `.back-btn` e `.btn-primary:focus` destaca claramente o anel de foco.
- **Tráfego (Mbps) ausente no Player ao reproduzir Filmes e Séries `.mp4`/`.mkv` ([public/app/index.html](public/app/index.html))**: causa raiz — `hls.js` exibia Mbps apenas para streams `.m3u8` via `FRAG_LOADED`, enquanto Filmes/Séries em `<video>` nativo ficavam fixos em `REPRODUZINDO`. Adicionado `startNativeTrafficMeter()` consultando `GET /api/traffic` a cada 2s durante a reprodução nativa para exibir `REPRODUZINDO • X.X Mbps` no `#mainHud`.

### 📊 Métricas de Código
- **Total**: **7.494 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.6.0] - 19/12/2026

### Alterado
- **Tema Escuro Cinema (Padrão Referência) ([public/app/index.html](public/app/index.html))**: substituído o fundo azulado lavado por paleta obsidian/preto cinema (`#05070b` / `#0b0f17` na sidebar e `#101521` nos cards) com alto contraste nas capas e foco D-Pad, mantendo responsividade automática para todos os modelos de Smart TV (LG webOS, Samsung Tizen, Philips, TCL, Hisense, Android TV), PC e Mobile.
- **Remoção do ícone redundante de Usuário no topo ([public/app/index.html](public/app/index.html))**: removido `.icon-pill` da `.topbar-left` (já existe `Minha Conta` na sidebar), impedindo o foco D-Pad de fugir para o cabeçalho ao subir na Home.
- **Carregamento inicial mais rápido (`bootstrap`) ([src/routes/msx.rs](src/routes/msx.rs), [src/state.rs](src/state.rs))**: busca de Esportes (`sports_fut`) executada em paralelo no `tokio::join!` junto com Live, VOD e Séries; TTLs de cache Moka ampliados (`auth_cache` 5 min, `live_cache` 10 min, `vod_cache` e `series_cache` 30 min, `sports_cache` 5 min).

### Corrigido
- **Banner principal da Home cortado ao subir com o controle remoto ([public/app/index.html](public/app/index.html))**: causa raiz — `scrollIntoView({ block: "nearest" })` parava assim que o botão `Assistir Agora` aparecia, deixando o topo do `#homeHero` escondido. Agora `moveSpatialFocus()` força `homeContent.scrollTop = 0` ao focar qualquer elemento dentro de `#homeHero` (e `detailScrollBox.scrollTop = 0` ao focar `.detail-hero`).
- **Minutos absurdos (`696:36:34`, `444:26:05`) e duplicatas em `Continuar Assistindo` ([public/app/index.html](public/app/index.html))**: causa raiz — o PlayMax Android (ExoPlayer) persiste `current_time` e `duration` no Painel Unificado em **milissegundos**, enquanto o TVMSX lia como segundos. Criado `normalizeProgressSec()` (converte automaticamente valores > 86400s / 43200s para segundos e saneia o `localStorage`), filtro mínimo `>= 15s`, ordenação pelo `updated_at` real e deduplicação estrita por ID e título normalizado.
- **Quebra de layout na tela de Detalhes de Séries com muitos episódios ([public/app/index.html](public/app/index.html))**: causa raiz — `.detail-hero` dentro de container flex vertical encolhia no Chrome 53 quando a lista de episódios crescia, fazendo `Temporada` e os episódios sobreporem o pôster e a sinopse. Container convertido para `.detail-scroll-box` (`display: block; overflow-y: auto;`), com seletor `Temporada` fixo logo abaixo dos botões `CONTINUAR`/`ASSISTIR` e grade de episódios abaixo do pôster sem sobreposição.
- **Canais vindos de Esportes (APIFut) retornando `"Nenhum canal encontrado"` ([public/app/index.html](public/app/index.html))**: causa raiz — `renderChannels()` comparava strings sem remover acentos nem espaços (`"CazéTV"` não casava com `"CAZE TV"`). Adicionados `normalizeSearchText()` e `compactSearchText()` (compatíveis com Chrome 53) + sinônimos (`CazéTV`, `Prime Video`, `HBO Max`) e pré-seleção automática do 1º canal encontrado em `openGameChannels()`.

### 📊 Métricas de Código
- **Total**: **7.447 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.5.0] - 19/12/2026

### Adicionado
- **Faixa `Continuar Assistindo` na tela inicial ([public/app/index.html](public/app/index.html))**: exibe filmes e séries em andamento logo abaixo do banner principal com barra de progresso em gradiente azul/ciano embaixo de cada capa e indicador de onde parou (`Parou em MM:SS` / `T1 E2 • MM:SS`), sincronizado bidirecionalmente com o Painel Unificado (`/api/app/progress`).
- **Menu lateral expandido com `Pesquisar`, `Favoritos` e `Histórico` ([public/app/index.html](public/app/index.html))**:
  - **Pesquisa Global (`#view-search`)**: busca simultânea em Canais ao Vivo, Filmes e Séries em tempo real.
  - **Hub de Favoritos (`#view-favorites`)**: reúne em uma única tela todos os canais, filmes e séries favoritados.
  - **Hub de Histórico (`#view-history`)**: lista os últimos filmes, séries e canais assistidos com retomada rápida.
- **Prévia da Programação (EPG — Agora e A Seguir) ([src/services/xtream.rs](src/services/xtream.rs), [src/routes/msx.rs](src/routes/msx.rs), [src/state.rs](src/state.rs), [src/main.rs](src/main.rs), [public/app/index.html](public/app/index.html))**: novo endpoint `GET /api/app/epg` com cache Moka de 60s e decodificação Base64 UTF-8 nativa (zero novas dependências), exibindo `Agora` e `A seguir` com horários no Mini-Player da TV ao Vivo.
- **Troca rápida de canal em tela cheia ([public/app/index.html](public/app/index.html))**: suporte a `CH+`/`CH-`, setas `Cima`/`Baixo` (quando HUD oculto) e botões `Canal Anterior` / `Próximo Canal` no player, com aviso central OSD (`#playerCenterOsd`) exibindo o nome do canal sem sair da tela cheia.
- **Redesign do Player Moderno 100% Chrome 53 / LG webOS safe ([public/app/index.html](public/app/index.html))**: degradês cinematográficos, barra de progresso gradiente com tempo restante (`-MM:SS`), botões em pílulas translúcidas, botão dinâmico `Pausar`/`Reproduzir` e feedback visual central (`Pausado`, `Reproduzindo`, `-10s`, `+10s`).

### Alterado
- **Interface 100% em Português (PT-BR) ([public/app/index.html](public/app/index.html))**: traduzidos todos os termos em inglês (`Play/Pause` → `Pausar`/`Reproduzir`, `Legenda: Off` → `Legenda: Desativada`, `AUTO` → `Automático`, `Auto-Failover Ativo` → `Troca Automática Ativa`, `Ativada (Auto-Failover)` → `Ativada (Troca Automática)`).
- **Remoção do botão `RESTAURAR MAC` ([public/app/index.html](public/app/index.html))**: removido da tela de ativação para que o cliente final nunca veja opção de alterar o MAC do aparelho.

### Corrigido
- **Botão `CONTINUAR` em Filmes e Séries ([public/app/index.html](public/app/index.html))**:
  - Ao voltar do player em um Filme, `#detailPlayBtn` atualiza imediatamente para **`CONTINUAR (MM:SS)`** acompanhado do botão **`RECOMEÇAR`**.
  - Em Séries, exibido o botão **`CONTINUAR T{temp} · E{ep} (MM:SS)`** (ou `ASSISTIR T1 · E1` se não iniciada) para retomar diretamente do ponto exato onde parou.
- **Estado visual do botão Favorito ([public/app/index.html](public/app/index.html))**: criada classe `.btn-fav-active` e função `syncFavoriteButtonsUI()`, destacando o botão em **amarelo/dourado (`#facc15`)** com estrela preenchida e texto `Favoritado` em Detalhes, Player e Mini-Player ao clicar e ao abrir qualquer mídia.

### 📊 Métricas de Código
- **Total**: **7.324 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.4.0] - 19/12/2026

### Adicionado
- **Botão `RESTAURAR MAC` na tela de ativação ([public/app/index.html](public/app/index.html))**: permite restaurar instantaneamente um MAC já liberado (ex.: `36:4B:5D:F5:E4:A2`) no `localStorage` e cookie `pm_mac`.
- **Fingerprint determinístico de hardware sem IP (`computeHardwareMac`) ([public/app/index.html](public/app/index.html))**: combina `User-Agent`, `platform`, resolução de tela, `colorDepth`, `devicePixelRatio`, `hardwareConcurrency`, fuso horário e GPU WebGL (sem IP volátil), mantendo o mesmo MAC mesmo após reinstalação do MSX ou troca de Wi-Fi ↔ 4G/5G.

### Corrigido
- **Troca indevida de MAC ao mudar de rede/IP ([public/app/index.html](public/app/index.html))**: causa raiz — `index.html` priorizava `params.get("device_id")` (gerado no servidor com o novo IP) antes do `localStorage`, sobrescrevendo o MAC salvo no aparelho. Ordem corrigida para `localStorage (pm_device_mac) → cookie (pm_mac) → computeHardwareMac() → ?device_id=`.
- **Botão Voltar no celular Android fechando o aplicativo ([public/app/index.html](public/app/index.html))**: causa raiz — `history.pushState` executado apenas na carga inicial sem gesto do usuário era ignorado pela proteção de histórico do Android Chrome/WebView. Agora `showView(id, fromPopstate)` empilha `#<view>` dentro do toque do usuário e `popstate` retorna à tela anterior (Player → Detalhes → Catálogo → Home) sem fechar o app.
- **Layout da Home alinhado à referência circulada ([public/app/index.html](public/app/index.html))**: logotipo PlayMax integrado ao topo da sidebar escura (`.sidebar-brand`) na TV/PC, liberando espaço vertical para o Hero Banner cinematográfico e mantendo MAC/Vencimento/Versão no canto superior direito.

### 📊 Métricas de Código
- **Total**: **6.487 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.3.0] - 19/12/2026

### Adicionado
- **Seletor de Temporada e Episódio dentro do Player ([public/app/index.html](public/app/index.html))**: ao assistir Séries, os seletores `#selPlayerSeason` e `#selPlayerEp` (`syncPlayerSeriesSelectors`, `onPlayerSeasonChange`, `onPlayerEpisodeChange`) permitem trocar de temporada e episódio diretamente pelo HUD sem sair do player.

### Corrigido
- **Compatibilidade 100% Chrome 53 / LG webOS (`Chrome/53.0.2785.34`) ([public/app/index.html](public/app/index.html))**:
  - Eliminados **100%** dos resquícios de `inset: 0` (corrigindo o gradiente do Hero Banner que não renderizava no Chrome 53) e todos os `gap:` inline restantes em `#view-player`, `#view-vod`, `#view-series`, `#view-detail`, `#view-settings` e `#view-account`.
  - Adicionados fallbacks explícitos para `padding` e `font-size` antes de `max()`/`clamp()`.
- **Player completo (TV ao Vivo, Filmes e Séries) ([public/app/index.html](public/app/index.html))**:
  - Barra de progresso (`#seekRow`) separada acima dos botões (`margin-bottom: 14px`) sem sobreposição.
  - Botão **`Play/Pause`** (`#btnPlayPause`) movido para **1º lugar** e focado automaticamente ao abrir o player.
  - Corrigida causa raiz que travava a navegação D-Pad no primeiro botão (`-10s`): `handleTvKeydown` agora navega com `LEFT`/`RIGHT`/`UP`/`DOWN` entre **todos** os botões e seletores do HUD quando visível (mantendo `REWIND`/`FFWD` para `-10s`/`+10s`), e `stepLiveChannel` corrigido para `window._filteredChannels`.
  - **Qualidade e Tráfego (Mbps) ampliados** (`hud-pill-lg`: `17px`, `padding: 8px 16px`; `live-metrics-pill`: `15px`) para leitura nítida à distância na Smart TV.
- **Ícones SVG universais em toda a interface ([public/app/index.html](public/app/index.html))**: substituídos todos os emojis ausentes no Chrome 53 da LG webOS (`Séries Recentes`, `Filmes Recentes`, `TV ao Vivo`, `Filmes`, `Séries`, `Esportes`, `Configurações`, `Minha Conta` e todos os botões do Player) por SVGs inline.
- **Texto de fallback em `GET /` ([src/main.rs](src/main.rs))**: removida menção desnecessária a "Gestão administrativa", mantendo apenas o fluxo MAC → Painel Unificado.

### 📊 Métricas de Código
- **Total**: **6.380 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.2.0] - 19/12/2026

### Adicionado
- **Fonte única de versão ([VERSION](VERSION), [build.rs](build.rs), [src/config.rs](src/config.rs), `GET /version.json`)**: basta alterar o número em `VERSION` para atualizar automaticamente todo o backend Rust (`APP_VERSION` / `APP_VERSION_CODE`), rotas MSX, `User-Agent`, Aptabase, Painel Unificado, `GET /version.json` e o frontend HTML (`index.html` e `interaction.html`) — zero versões hardcoded espalhadas no código.

### Corrigido
- **Espaçamento zero na Smart TV LG webOS — causa raiz `flex gap` ([public/app/index.html](public/app/index.html))**: LG webOS (Chromium 68/79) não suporta a propriedade CSS `gap` em containers Flexbox, deixando ícones colados ao texto no menu lateral, pôsteres de `Filmes Recentes` / `Séries Recentes` colados, colunas da `TV ao Vivo` coladas e botão `← Voltar` sem respiro. Removidos **100% dos `flex gap`** e substituídos por `margin` universal compatível com qualquer Smart TV, PC ou celular.
- **Visual dark cinema padrão GRS Play + remoção de barra horizontal branca ([public/app/index.html](public/app/index.html))**: paleta obsidian escura (`#060911`), botão primário branco limpo no Hero Banner, ocultação das scrollbars horizontais brancas feias nos carrosséis (`.strip-row`) e ajuste automático de tela cheia (`100% × 100vh`) com margens equilibradas para qualquer Smart TV, monitor ou celular.
- **Foco inicial ao abrir `TV ao Vivo` ([public/app/index.html](public/app/index.html))**: `focusFirstInView` agora foca diretamente o **último canal assistido** em `#liveList` (pronto para 1× OK = prévia no mini-player e 2× OK = tela cheia) em vez de cair no botão `← Voltar`. Também foca diretamente os pôsteres em `Filmes`/`Séries` e `▶ ASSISTIR`/Episódio 1 em `Detalhes`.

### 📊 Métricas de Código
- **Total**: **6.300 linhas** de código em **27 arquivos-fonte** (`21` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.1.0] - 19/12/2026

### Corrigido
- **MAC cortado no celular na tela `Minha Conta` / `Ativação` ([public/app/index.html](public/app/index.html))**: reduzido `.mac-hero` no mobile de `26px` com `letter-spacing: 3px` para `clamp(18px, 5.4vw, 22px)` com `letter-spacing: 1px` e `word-break: break-all`, além de `.activation-card { padding: 22px 16px; }`, garantindo exibição integral do MAC (`XX:XX:XX:XX:XX:XX`) em qualquer celular.
- **Cliques nos cards de `Filmes Recentes` na `Home` não abriam o filme ([public/app/index.html](public/app/index.html))**: a `Home` invocava `openVodDetail(i)`, função inexistente (`ReferenceError`), enquanto o catálogo usava `openVodPlayer(i)`. Criado alias `openVodDetail(idx) -> openVodPlayer(idx)` e ajustado `openVodPlayer` para preservar `state.catalogView` (`view-home` vs `view-vod`) ao voltar.
- **Aptabase exibindo IP do servidor (`82.38.28.209`) em vez do IP real do cliente IPv4/IPv6 ([src/services/aptabase.rs](src/services/aptabase.rs), [src/routes/msx.rs](src/routes/msx.rs), [src/routes/telemetry.rs](src/routes/telemetry.rs), [src/routes/proxy.rs](src/routes/proxy.rs))**: adicionados `extract_client_ip(headers)` e `pick_client_ip(props)`. Todas as chamadas `track_event_async` / `track_error_async` agora incluem `"IP": client_ip` e enviam `X-Forwarded-For` + `X-Real-IP` (IPv4 ou IPv6) sem `CF-Connecting-IP` manual (evitando erro Cloudflare `1000`).
- **Versão residual em erro de telemetria ([src/routes/telemetry.rs](src/routes/telemetry.rs))**: corrigida string residual `"8.0.7 (80009)"` para `"8.1.0 (80100)"` e sincronizada versão **`8.1.0` (`80100`)** em todo o projeto (seguindo regra semântica sem `.10`).

### 📊 Métricas de Código
- **Total**: **6.211 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.9] - 19/12/2026

### Alterado
- **Migração completa dos 5 majors Rust ([Cargo.toml](Cargo.toml), [Cargo.lock](Cargo.lock), [src/main.rs](src/main.rs), [src/routes/shortener.rs](src/routes/shortener.rs), [src/services/aptabase.rs](src/services/aptabase.rs), [src/services/traffic.rs](src/services/traffic.rs), [src/services/xtream.rs](src/services/xtream.rs))**:
  - `axum 0.7.9 → 0.8.9` (`"/s/:code"` migrado para `"/s/{code}"`).
  - `tower-http 0.6.11 → 0.7.1`.
  - `reqwest 0.12.28 → 0.13.5` (`rustls`).
  - `rand 0.8.8 → 0.10.5` (`rand::distr::Alphanumeric` + `rand::rng()`).
  - **`chrono 0.4.46` → `jiff 1.1.1`** (`features = ["serde"]`), eliminando o advisory **`RUSTSEC-2026-0543`**.
- **Atualização de versão para `8.0.9` (`80009`)**: sincronizada em `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/state.rs`, `src/services/*`, `src/routes/*`, `public/plugins/interaction.html` e `public/app/index.html`.
- **Segurança — Zero Advisories / Zero CVEs**: scan OSV/RustSec sobre **220 crates** do `Cargo.lock` resultou em **`0` vulnerabilidades e `0` advisories** (`hls.js@1.7.5` e `alpine:3.25` igualmente limpos).

### Corrigido
- **Voltar de uma série aberta na `Home` caía em tela de `Séries` vazia ([public/app/index.html](public/app/index.html))**: `openSeriesDetail` sobrescrevia `state.catalogView = "series"` mesmo quando aberta da `Home`. Agora preserva a tela de origem (`view-home` vs `view-series`) e `closeDetail()` auto-renderiza `renderSeriesView()`/`renderVodView()` se a grade estiver vazia.
- **Página de detalhes de filme/série cortada no celular ([public/app/index.html](public/app/index.html))**: substituído `grid-template-columns: 190px 1fr` inline por `.detail-hero` responsivo (lado a lado na TV, empilhado e centralizado no celular) e `#detailEpisodesList` em Flexbox.
- **Ícone cinza padrão do WebView no player e aba `Início` cortada no celular ([public/app/index.html](public/app/index.html))**: adicionado `poster` SVG escuro transparente em `#liveVideo` e `#mainVideo`, e `padding: 6px 10px` em `.home-sidebar` no mobile.
- **Mini-player preto na LG webOS ([public/app/index.html](public/app/index.html))**: substituído `height: 0; padding-top: 56.25%` + `background: #000` em `.mini-video-stage` por altura explícita real calculada via `resizeMiniVideoStage()` (`16:9`, mínimo `180px`) e fundo `transparent`, eliminando o colapso do plano de vídeo acelerado por hardware.

### 📊 Métricas de Código
- **Total**: **6.158 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.8] - 19/12/2026

### Adicionado
- **Proteção contra crawlers na origem ([src/main.rs](src/main.rs), [src/routes/msx.rs](src/routes/msx.rs))**: Nova rota `GET /robots.txt` (`Disallow: /`) e função `is_bot_or_desktop_browser` em `resolve_auth` bloqueando robôs de busca, scanners, navegadores headless e `Desktop / Browser` antes de chamar `painel.ricardtv.top/api/v2/auth`, preservando 100% das Smart TVs (LG webOS/NetCast, Samsung Tizen, Hisense/Toshiba VIDAA, Philips/Panasonic/AOC/Vewd/HbbTV e Android TV).
- **Teste unitário de filtro Smart TV vs Bot/Desktop ([src/routes/msx.rs](src/routes/msx.rs))**: Garante liberação de Smart TVs e bloqueio de crawlers e navegadores genéricos de computador.

### Corrigido
- **Mini-player de TV ao Vivo reproduzindo apenas áudio sem vídeo ([public/app/index.html](public/app/index.html))**: Refatorada a prévia de TV ao Vivo para um cartão dedicado `.mini-player-card` com palco `16:9` (`.mini-video-stage` via `padding-top: 56.25%` compatível com motores legados webOS/Tizen), `<video id="liveVideo">` em `position: absolute` com `background: transparent` (sem `overflow: hidden`/`border-radius` direto sobre a superfície acelerada por hardware), cabeçalho (título/qualidade) acima do vídeo e controles (status/Mbps, Favorito e Tela Cheia) abaixo — eliminando obstruções e tela preta no mini-player.
- **Proporções da Smart TV e coluna de canais ([public/app/index.html](public/app/index.html))**: Adicionada classe `.live-channels-box` (`flex: 1; min-width: 0; min-height: 0; overflow: hidden`) ao container da coluna central (antes apenas `#liveList` interno tinha `flex: 1`, distorcendo o layout de 3 colunas). Incluídas media queries dedicadas para Smart TVs **1280×720** (`min-width: 721px and max-height: 760px`) e **Full HD/4K** (`min-width: 1600px`).
- **Atualização de versão para `8.0.8` (`80008`)**: Sincronizada em `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/state.rs`, `src/services/*`, `src/routes/*`, `public/plugins/interaction.html` e `public/app/index.html`.

### 📊 Métricas de Código
- **Total**: **6.117 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.7] - 17/12/2026

### Corrigido
- **Proporção de tela inteira na Smart TV ([public/app/index.html](public/app/index.html))**: Ajustado `.app` para `padding: 20px 28px 18px 28px`, eliminando as margens excessivas ao redor da interface e aproveitando toda a área útil da TV sem cortar MAC/Versão.
- **Ícones SVG universais no Menu Lateral ([public/app/index.html](public/app/index.html))**: Substituídos todos os emojis do menu lateral por ícones SVG inline (`Início`, `TV ao Vivo`, `Filmes`, `Séries`, `Esportes`, `Minha Conta`, `Atualizar`, `Configurações`), corrigindo os ícones ausentes em `Séries` e `Configurações` na LG webOS.
- **Grade de Filmes, Séries e Esportes com Flexbox ([public/app/index.html](public/app/index.html))**: Substituído `display: grid` (`repeat(auto-fill, minmax(...))`) por `display: flex; flex-wrap: wrap` com 5 pôsteres por linha na TV (3 no mobile) e 2 cards de esportes por linha, eliminando o bug do pôster gigante único em tela cheia.
- **Botão Voltar sem sair para o MSX ([public/app/index.html](public/app/index.html))**: Adicionados `history.pushState` + listener `popstate` + bloqueio em `keydown`/`keyup` (`handleBackNavigation`), garantindo que o botão Voltar da TV retorne sempre para o card/tela anterior dentro do app sem reiniciar o MSX.
- **TV ao Vivo: Vídeo + Promoção para Tela Cheia ([public/app/index.html](public/app/index.html))**: Desativado `enableWorker: false` no `hls.js` + suporte nativo HLS em webOS/Tizen/Safari para evitar tela preta com áudio; segundo clique/OK no canal ativo ou clique na prévia abre diretamente em tela cheia (`openFull = true`), além de `syncFocusables(document)` após renderizar a Home.

### 📊 Métricas de Código
- **Total**: **5.978 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.6] - 16/12/2026

### Corrigido
- **Overscan real em WebViews antigos de Smart TV ([public/app/index.html](public/app/index.html))**: Removido `max(clamp(...), env(...))` do padding de `.app` (que era ignorado pelo motor Chromium legado da LG webOS, zerando o padding e cortando **MAC** e **Versão** na borda da tela) e substituído por `padding: 38px 68px 34px 68px` universal com `font-size: 15px` legível à distância.
- **Menu lateral à esquerda definitivo com Flexbox ([public/app/index.html](public/app/index.html))**: Substituído `display: grid` + `minmax(...)` por `display: flex; flex-direction: row` em `.home-layout`, `.live-layout` e `.catalog-layout`, garantindo que o menu lateral fique sempre à esquerda do Hero Banner, a TV ao Vivo exiba Categorias | Canais | Preview lado a lado e o catálogo exiba Categorias | Grade em qualquer Smart TV.
- **Persistência de MAC via Cookie + localStorage ([src/services/mac.rs](src/services/mac.rs), [public/app/index.html](public/app/index.html))**: Cookie `pm_mac` de longa duração aliado ao `localStorage` (`pm_device_mac`) para preservar o MAC mesmo após reset de link no MSX.

### 📊 Métricas de Código
- **Total**: **5.952 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.5] - 16/12/2026

### Corrigido
- **Media query mobile quebrando Smart TVs `960x540` ([public/app/index.html](public/app/index.html))**: Alterado `@media (max-width: 960px)` para `@media (max-width: 720px), (max-width: 900px) and (orientation: portrait)`. Smart TVs LG/Samsung com viewport CSS de `960px` estavam caindo no modo mobile, empilhando o menu lateral acima do Hero Banner, escondendo o player da TV ao Vivo e sobrescrevendo o padding de overscan (cortando MAC e Versão).
- **Layout TV estilo GRS Play + Foco Limpo ([public/app/index.html](public/app/index.html))**:
  - `.home-layout`, `.live-layout` e `.catalog-layout` agora usam colunas proporcionais (`minmax(175px, 210px) 1fr` e `minmax(165px, 210px) 1fr minmax(280px, 36%)`), mantendo menu lateral à esquerda e preview de TV sempre visível à direita.
  - `.home-sidebar` e `.side-btn` refinados com vidro escuro (`rgba(8, 13, 28, 0.88)`), foco interno limpo (`inset 0 0 0 2px #ffffff`) sem salto/corte dentro de listas roláveis e remoção de `background-attachment: fixed` para rolagem fluida na TV.

### 📊 Métricas de Código
- **Total**: **5.932 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.4] - 16/12/2026

### Corrigido
- **Autenticação de MAC bloqueada pela Cloudflare (`HTTP 403 error code: 1000`) ([src/services/painel_client.rs](src/services/painel_client.rs))**: Removido o envio do cabeçalho `CF-Connecting-IP` na requisição de saída para `painel.ricardtv.top/api/v2/auth` (mantendo `X-Forwarded-For`, `X-Real-IP`, `client_ip` e `ip` no payload JSON), eliminando o bloqueio da Cloudflare que fazia dispositivos já liberados no Painel Unificado permanecerem em "Aguardando Liberação". Adicionado log explícito (`warn!`) quando o painel retorna HTTP não-JSON.
- **Responsividade e Overscan Real em Smart TVs ([public/app/index.html](public/app/index.html))**: Ajustado o padding seguro de `.app` para `5vw` horizontal (`clamp(48px, 5vw, 96px)`) e `4.5vh` vertical (`clamp(32px, 4.5vh, 64px)`), além de fonte escalável (`clamp(12px, 1.15vw, 15px)`) em `.topbar-right`, garantindo que **MAC do aparelho**, **Vencimento** e **Versão** nunca sejam cortados em Smart TVs LG/Samsung/Philips com overscan ativo.

### 📊 Métricas de Código
- **Total**: **5.922 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.3] - 16/12/2026

### Corrigido
- **Controle Remoto Universal para TODAS as Smart TVs ([public/app/index.html](public/app/index.html))**: Motor completo de navegação espacial (`normalizeTvKey`, `handleTvKeydown`, `moveSpatialFocus`, `stepLiveChannel`) na fase de captura em `window`, com suporte a **LG webOS (`461`)**, **Samsung Tizen/Orsay (`10009`/`88`/`10182`/`10008`/`10252`)**, **Philips/Saphi/NetTV/Vestel/AOC/Panasonic/Sony Linux/Opera TV (`461`/`640`/`166`)**, **Hisense VIDAA**, **Android TV/Fire TV (`4`/`19-23`/`66`)**, **Apple TV/iOS** e teclas dedicadas de mídia (`Play/Pause`, `Stop`, `Rewind`, `FastForward`, `ChannelUp/Down`).
- **Overscan e Hero Banner na Smart TV**: Ajustado padding seguro (`30px` vertical / `46px` horizontal) para não cortar o MAC nem a versão nas bordas da TV; corrigida a altura fixa do **Hero Banner** (`265px`) e `hero-bg` (`height: 100%`) eliminando o espaço azul vazio acima do destaque.
- **Tela de Ativação sem URL do Painel**: Texto prático orientando o cliente a informar o MAC ou enviar foto para o **Suporte** liberar o acesso.
- **MAC único e IP real do cliente ([src/services/mac.rs](src/services/mac.rs), [src/services/painel_client.rs](src/services/painel_client.rs), [src/routes/msx.rs](src/routes/msx.rs))**:
  - MAC persistido em `localStorage` (`pm_device_mac`) e normalização de prefixo IPv6 (`/64`) + remoção de `Accept-Language` da semente, impedindo geração de múltiplos MACs para a mesma TV.
  - Encaminhamento explícito do IP real do cliente (`X-Forwarded-For`, `X-Real-IP`, `CF-Connecting-IP` e `client_ip` no payload) para `painel.ricardtv.top/api/v2/auth`, eliminando o registro do IP da VPS Dokploy.

### 📊 Métricas de Código
- **Total**: **5.921 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.2] - 16/12/2026

### Corrigido
- **Integração nativa com `CDNProxy_Rust` ([src/routes/proxy.rs](src/routes/proxy.rs))**: O `/proxy/stream` agora envia o header `Origin` (`PUBLIC_MSX_URL`, ex.: `https://pmtv.top`) para o `CDNProxy_Rust`, ativando o modo proxy HLS (`is_browser_https`) e o pool WARP/Residencial do `CDNProxy_Rust` em vez do `302 Found` direto para a borda (`SingularCDN` que bloqueava o IP do servidor Dokploy com **HTTP 404 Not Found**).
- **Timeout HTTP para catálogos IPTV ([src/state.rs](src/state.rs))**: `connect_timeout` elevado para no mínimo `12.000 ms` (12s, padrão do `PlayMax_v7`) para evitar falhas prematuras em DNS diretos (`pwrtp.cyou` / `ppconect.cfd`).
- **Observabilidade de redirect**: Logs de erro no proxy passam a registrar também a URL final após redirects (`resp.url()`).

### 📊 Métricas de Código
- **Total**: **5.734 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.1] - 16/12/2026

### Alterado
- Atualizada a versão oficial do **PlayMax TVMSX** para **`8.0.1`** (`version_code: 80001`) em todos os módulos Rust, WebApp, Painel Unificado e Aptabase.

### Corrigido
- **User-Agent IPTV no Proxy ([src/routes/proxy.rs](src/routes/proxy.rs))**: Substituído o encaminhamento do `User-Agent` cru de navegador (`Mozilla/5.0...`) pelo padrão oficial `PlayMax-SmartTV/8.0.1 (MSX; <SO>; <Modelo>)` / `PlayMax-Mobile/8.0.1 (MSX; <SO>; <Modelo>)` equivalente ao `PlayMax_v7`, eliminando bloqueios **HTTP 404 Not Found** nos servidores IPTV (`pw-br.ricpro.top` / `power-br.ricpro.top`).

### 📊 Métricas de Código
- **Total**: **5.730 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [8.0.0] - 15/12/2026

### Adicionado
- **WebApp Full-Screen TV & Mobile MSX** ([public/app/index.html](public/app/index.html)):
  - Layout estilo streaming moderno na Home com menu lateral fixo, **Hero Banner** dinâmico em destaque e faixas horizontais de **Filmes Recentes** e **Séries Recentes**.
  - Totalmente responsivo para celulares no MSX (`viewport-fit=cover`, `safe-area-inset-*` para câmera/notch, categorias em pílulas horizontais e grade 3x para capas).
  - Tela de ativação com **MAC persistente** (inalterável mesmo após reinstalar/remover link) e botão **RECARREGAR** com invalidação de cache (`?refresh=1`).
  - **TV ao Vivo** com agrupamento inteligente de canais duplicados, seleção automática do último canal assistido no topo da lista, prévia e tela cheia por duplo clique.
  - **Player HTML5 Customizado (`hls.js`)** com barra de progresso (`-10s` / `+10s`), seleção de áudio, legenda, velocidade, qualidade ao vivo, medidor de Mbps em tempo real e próximo episódio automático.
  - **Esportes (APIFut)**: cards de jogos do dia com chips individuais clicáveis por emissora (`SPORTV`, `ESPN`, `DISNEY+`, etc.) filtrando direto na TV ao Vivo.
- **Sincronização Completa com Painel Unificado (`/api/v2/auth`, `/api/v2/favorites`, `/api/v2/progress`)** usando `profile_id`, compatível com o **PlayMax_v7** (Favoritos e Histórico sincronizados entre dispositivos).
- **Telemetria Unificada no Aptabase (`A-SH-3993755009`)** enviando `Usuário`, `ID de Instalação`, `Tipo`, `Categoria`, `Série`, `Episódio`, `Pacote` (`top.ricardtv.msx`), `Conexão`, `Marca`, `Modelo`, `Sistema`, `Navegador`, `Versão App: 8.0.0 (80000)` e `Servidor DNS` (injetado exclusivamente no backend).

### Alterado
- Detecção automática de URL pública HTTPS (`https://<host>`) via `x-forwarded-proto` / `cf-visitor` para operação transparente atrás do Cloudflare Tunnel (`pmtv.top`).
- Vencimento do plano formatado automaticamente para o padrão brasileiro (`DD/MM/AAAA HH:MM`).
- Removida exposição de DNS Principal/Backup da interface **Minha Conta** e removida exibição de `Origem #N` no HUD do player.

### Corrigido
- Parada imediata de áudio/vídeo do mini-player em segundo plano (`stopLivePreview()`) ao sair da TV ao Vivo ou abrir tela cheia.
- Correção das capas na faixa **Séries Recentes** (`s.cover || s.poster`).
- Auto-reconexão automática via `visibilitychange` e `online` ao retornar ao MSX em segundo plano no celular.
- Prevenção de travamento e repetição ("loop-back") em canais ao vivo no `hls.js` com `backBufferLength: 12`, `liveSyncDurationCount: 3`, salto automático para `liveSyncPosition` em stalls e `recoverMediaError()`.
- Modo Cinema no player (`body.in-player`): oculta barra superior, ocupa 100% da tela, auto-oculta controles após 4s de inatividade e avança automaticamente para o próximo episódio único em séries (pulando duplicados e disparando via `ended` + `timeupdate`).
- Persistência completa de progresso de filmes e episódios (`pm_progress` + `/api/app/progress`): retoma automaticamente de onde parou e marca episódios concluídos com badge `✅ Assistido` (sem reiniciar do zero).
- Limpeza de campos não utilizados em `AccountSummary` (build Rust com 0 warnings) e atualização do `Dockerfile` para `rust:alpine`.

### 📊 Métricas de Código
- **Total**: **5.715 linhas** de código em **26 arquivos-fonte** (`20` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).

## [1.0.0] - 14/12/2026

### Adicionado
- Servidor **Rust (Axum + Tokio)** de baixíssimo consumo de RAM (`memory: 128M` no Docker Compose) com endpoints nativos para Media Station X (`/start.json`, `/msx/start.json`, `/msx/menu.json`, `/msx/home.json`, `/msx/live.json`, `/msx/vod.json`, `/msx/account.json`).
- Layout híbrido MSX combinando Hero Banner de destaque com grid rápido para controle remoto e status de conta visível.
- Encurtador de links interno (`/s/:code`, `/api/shortener`) com persistência em JSON e suporte opcional à geração de atalho `id:igd:<code>` via `is.gd`.
- Teste de velocidade HTML5 real (`/plugins/speedtest.html` + `/api/speedtest/ping|download|upload`).
- Detector de Smart TVs não-Android (`Samsung Tizen`, `LG webOS`, `Hisense VIDAA`, `Philips`, `Panasonic`, `Apple iOS`, `Browsers`) via Interaction Plugin (`/plugins/interaction.html`) + envio assíncrono opcional ao Aptabase.
- Agrupamento de canais, detecção automática de qualidade (`4K`, `FHD`, `HD`, `SD`), proxy com auto-failover (`/proxy/stream`) + proteção SSRF, player HTML5 alternativo (`/plugins/player.html`) e painel de tráfego em tempo real (`/dashboard` e `/api/traffic`).

### 📊 Métricas de Código
- **Total**: **1.425 linhas** de código em **19 arquivos-fonte** (`13` `.rs` · `4` `.html` · `1` `.toml` · `1` `.yml`).
