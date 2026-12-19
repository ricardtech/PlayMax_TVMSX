# PlayMax TVMSX

![Versão](https://img.shields.io/badge/vers%C3%A3o-8.6.0-e11d48?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-Axum%20%2B%20Tokio-orange?style=flat-square)
![MSX](https://img.shields.io/badge/Media%20Station%20X-Smart%20TVs%20%26%20Mobile-blue?style=flat-square)

Portal e backend oficial **Media Station X (MSX)** do ecossistema **PlayMax TV** para Smart TVs não-Android (**Samsung Tizen**, **LG webOS**, **Hisense VIDAA**, **Philips/AOC/Panasonic**, **iOS**), celulares via MSX e navegadores, construído em **Rust (Axum + Tokio)** para consumo mínimo de memória RAM sob alta concorrência (~15–40 MB).

## Recursos Principais

- **WebApp Full-Screen TV, PC & Mobile (`8.6.0`)**: **Tema Escuro Cinema** (obsidian/preto fosco de alto contraste), 100% em Português (PT-BR) e 100% compatível com **Chrome 53 / LG webOS**, faixa **Continuar Assistindo** sincronizada (com normalização automática ms↔seg entre Android/TVMSX), menu lateral com **Pesquisar** (busca global sem acento), **Favoritos** (amarelo/dourado) e **Histórico**, detalhes de Séries sem sobreposição mesmo com centenas de episódios, **Player Moderno** com OSD central e **troca rápida de canal em tela cheia**, **EPG (Agora e A Seguir)** no Mini-Player (`/api/app/epg`), busca inteligente de canais em **Esportes** (`CazéTV` → `CAZE TV`) e `bootstrap` paralelo com cache Moka estendido.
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
