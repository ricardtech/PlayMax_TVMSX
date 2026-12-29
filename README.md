# PlayMax TVMSX

<!-- ricardtech-metrics:start -->
<p align="center">
  <a href="https://github.com/alaxricardsilva/ricardtech-metrics">
    <img src="https://raw.githubusercontent.com/alaxricardsilva/ricardtech-metrics/main/charts/playmax-tvmsx.svg" alt="Métricas do Repositório" />
  </a>
</p>
<!-- ricardtech-metrics:end -->

![Versão](https://img.shields.io/badge/vers%C3%A3o-10.0.1-e11d48?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-Axum%20%2B%20Tokio-orange?style=flat-square)
![MSX](https://img.shields.io/badge/Media%20Station%20X-Smart%20TVs%20%26%20Mobile-blue?style=flat-square)

Portal e backend oficial **Media Station X (MSX)** do ecossistema **PlayMax TV** para Smart TVs não-Android (**Samsung Tizen**, **LG webOS**, **Hisense VIDAA**, **Philips/AOC/Panasonic**, **iOS**), celulares via MSX e navegadores, construído em **Rust (Axum + Tokio)** para consumo mínimo de memória RAM sob alta concorrência (~15–40 MB).

## Recursos Principais

- **WebApp Full-Screen TV, PC & Mobile (`10.0.1` — UI Unificada)**: **Abertura instantânea (`< 1s`)** com Bootstrap Ultra-Leve (~35 KB), cache SWR (4h RAM + revalidação em background), snapshot local da Home e endpoints lazy (`/api/app/catalog/{live|vod|series|sports}`), **Tema Preto Puro Cinema** (`#050505`/`#0a0a0a`/`#121212`), 100% em Português (PT-BR) e 100% compatível com **Chrome 53 / LG webOS**, **detector de intermitência + downgrade automático de qualidade (`4K → FHD → HD → SD`)** por travamentos (`3x/20s`), watchdog de buffer (`5,5s`) e velocidade insuficiente (Mbps), proxy inteligente sem `Origin` para VOD/Séries, navegação D-Pad direta `Categoria → Lista`, faixa **Continuar Assistindo**, **Pesquisar** global, **Favoritos**, **Histórico**, **Player Moderno** e **EPG (Agora e A Seguir)**.
- **Autenticação por MAC Persistente + Painel Unificado**: Liberação remota via `painel.ricardtv.top/api/v2/auth`, sincronização de **Favoritos** e **Histórico** (`profile_id`) compatível com o **PlayMax_v7**, sem expor DNS ou credenciais ao cliente.
- **TV ao Vivo Inteligente**: Agrupamento de canais duplicados, seleção automática do último canal assistido no topo da lista, auto-failover transparente e escolha de formato (`HLS .m3u8` / `MPEG-TS .ts`).
- **Player HTML5 Customizado (`hls.js`)**: HUD com qualidade em tempo real, Mbps, seleção de áudio/legenda/velocidade, `-10s`/`+10s` e próximo episódio em séries.
- **Esportes ao Vivo (APIFut)**: Agenda de jogos do dia com chips individuais clicáveis por emissora.
- **Telemetria Unificada Aptabase (`Play Max`)**: Identificação de marca/modelo/navegador/SO e envio completo de eventos de reprodução e erros.
- **Cloudflare Tunnel Ready**: Detecção automática de HTTPS (`x-forwarded-proto` / `cf-visitor`) para `pmtv.top`, sem expor portas no host.

## Execução Local

```bash
cp .env.example .env
cargo run --release
```

## Docker Compose

```bash
docker compose up -d --build
```
