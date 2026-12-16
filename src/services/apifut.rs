use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::warn;

/// Endpoint oficial da APIFut no ecossistema RicardTech.
pub const APIFUT_URL: &str = "https://apifut.ricardtv.top/api/games?day=hoje";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiFutCanal {
    pub nome: String,
    #[serde(default)]
    pub img_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiFutJogo {
    #[serde(default)]
    pub canais: Vec<ApiFutCanal>,
    #[serde(default)]
    pub competicao: String,
    #[serde(default)]
    pub horario: String,
    #[serde(default)]
    pub placar_time1: String,
    #[serde(default)]
    pub placar_time2: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub time1: String,
    #[serde(default)]
    pub time2: String,
    #[serde(default)]
    pub img_competicao_url: String,
}

/// Busca a grade de jogos do dia na APIFut (`https://apifut.ricardtv.top/api/games?day=hoje`).
pub async fn fetch_today_games(http: &Client) -> Vec<ApiFutJogo> {
    match http.get(APIFUT_URL).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<Vec<ApiFutJogo>>().await {
            Ok(games) => games,
            Err(err) => {
                warn!("Erro ao decodificar resposta da APIFut: {err}");
                vec![]
            }
        },
        Ok(resp) => {
            warn!("APIFut retornou status HTTP {}", resp.status());
            vec![]
        }
        Err(err) => {
            warn!("Falha ao consultar APIFut ({APIFUT_URL}): {err}");
            vec![]
        }
    }
}

/// Verifica se o nome de um canal da playlist do usuário corresponde a alguma emissora do jogo.
pub fn channel_matches_broadcasters(channel_name: &str, broadcasters_csv: &str) -> bool {
    let ch_upper = channel_name.to_ascii_uppercase();
    broadcasters_csv
        .split(',')
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| !s.is_empty())
        .any(|b| {
            let core = b.replace('+', "").trim().to_string();
            ch_upper.contains(&b) || (!core.is_empty() && ch_upper.contains(&core))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_broadcaster_in_channel_name() {
        assert!(channel_matches_broadcasters("ESPN 2 FHD", "ESPN 2, Disney+"));
        assert!(channel_matches_broadcasters("Premiere Clubes 4K", "Premiere, SporTV"));
        assert!(!channel_matches_broadcasters("Discovery Kids HD", "ESPN, CazéTV"));
    }
}
