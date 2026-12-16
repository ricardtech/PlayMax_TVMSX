use serde::{Deserialize, Serialize, Serializer};

/// Classificação padronizada de qualidade de vídeo para canais, filmes e séries.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub enum VideoQuality {
    Uhd4K,
    Fhd1080p,
    Hd720p,
    Sd,
    Unknown,
}

impl Serialize for VideoQuality {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.label())
    }
}

impl VideoQuality {
    /// Rótulo curto exibido nos cards e listas do MSX e WebApp.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Uhd4K => "4K",
            Self::Fhd1080p => "FHD",
            Self::Hd720p => "HD",
            Self::Sd => "SD",
            Self::Unknown => "",
        }
    }

    /// Cor em hex compatível com badges/destaques do MSX.
    pub fn badge_color(&self) -> &'static str {
        match self {
            Self::Uhd4K => "msx-yellow",
            Self::Fhd1080p => "msx-green",
            Self::Hd720p => "msx-blue",
            Self::Sd => "msx-white",
            Self::Unknown => "msx-white",
        }
    }
}

/// Detecta a qualidade a partir do título do canal, filme, série ou nome do arquivo.
pub fn detect_quality(title: &str) -> VideoQuality {
    let cleaned = title
        .replace(['²', '³', '¹'], " ")
        .to_ascii_uppercase();
    let padded = format!(" {cleaned} ");

    if padded.contains(" 4K ")
        || padded.contains(" UHD ")
        || padded.contains(" 2160P ")
        || padded.contains("[4K]")
        || padded.contains("(4K)")
    {
        return VideoQuality::Uhd4K;
    }

    if padded.contains(" FHD ")
        || padded.contains(" 1080P ")
        || padded.contains(" FULL HD ")
        || padded.contains("[FHD]")
        || padded.contains("(FHD)")
    {
        return VideoQuality::Fhd1080p;
    }

    if padded.contains(" HD ")
        || padded.contains(" 720P ")
        || padded.contains("[HD]")
        || padded.contains("(HD)")
    {
        return VideoQuality::Hd720p;
    }

    if padded.contains(" SD ")
        || padded.contains(" 480P ")
        || padded.contains(" 360P ")
        || padded.contains("[SD]")
    {
        return VideoQuality::Sd;
    }

    VideoQuality::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quality_tags() {
        assert_eq!(detect_quality("ESPN Brasil 4K"), VideoQuality::Uhd4K);
        assert_eq!(detect_quality("GLOBO BAHIA FHD²"), VideoQuality::Fhd1080p);
        assert_eq!(detect_quality("SporTV 2 [HD]"), VideoQuality::Hd720p);
        assert_eq!(detect_quality("Canal Teste SD"), VideoQuality::Sd);
        assert_eq!(detect_quality("Globo SP"), VideoQuality::Unknown);
    }
}
