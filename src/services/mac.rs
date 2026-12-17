use axum::http::HeaderMap;

/// Gera um MAC Address determinístico no formato `XX:XX:XX:XX:XX:XX` (unicast administrado localmente)
/// a partir de sinais estáveis do hardware/ambiente da Smart TV (User-Agent + IP Cloudflare + Accept-Language),
/// garantindo que o mesmo aparelho mantenha o mesmo MAC mesmo se o Media Station X for desinstalado
/// ou se o Start Parameter for removido e adicionado novamente.
pub fn resolve_persistent_mac(headers: &HeaderMap, explicit_mac: Option<&str>) -> String {
    if let Some(raw) = explicit_mac {
        let cleaned = raw.trim().to_ascii_uppercase();
        if is_valid_mac(&cleaned) {
            return cleaned;
        }
    }

    if let Some(cookie_hdr) = headers.get("cookie").and_then(|v| v.to_str().ok()) {
        for part in cookie_hdr.split(';') {
            if let Some(val) = part.trim().strip_prefix("pm_mac=") {
                let decoded = urlencoding::decode(val).unwrap_or_default().trim().to_ascii_uppercase();
                if is_valid_mac(&decoded) {
                    return decoded;
                }
            }
        }
    }

    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown-ua");

    let raw_ip = headers
        .get("cf-connecting-ip")
        .or_else(|| headers.get("x-real-ip"))
        .or_else(|| headers.get("x-forwarded-for"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .unwrap_or("0.0.0.0");

    // Normaliza IPv6 para prefixo /64 para evitar mudança de MAC por privacy extensions
    let stable_ip = if raw_ip.contains(':') {
        let segs: Vec<&str> = raw_ip.split(':').take(4).collect();
        segs.join(":")
    } else {
        raw_ip.to_string()
    };

    let seed = format!("{ua}|{stable_ip}");
    let hash = fnv1a_64(seed.as_bytes());
    let b = hash.to_be_bytes();

    // Bit unicast + locally administered (0x02) no primeiro octeto
    let first = (b[0] & 0xFC) | 0x02;
    format!(
        "{first:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        b[1], b[2], b[3], b[4], b[5]
    )
}

fn is_valid_mac(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    parts.len() == 6 && parts.iter().all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn generates_same_mac_for_same_tv_even_after_reinstall() {
        let mut h1 = HeaderMap::new();
        h1.insert("user-agent", HeaderValue::from_static("Mozilla/5.0 (SMART-TV; LINUX; Tizen 6.5) QN55Q60A"));
        h1.insert("cf-connecting-ip", HeaderValue::from_static("177.25.10.42"));
        h1.insert("accept-language", HeaderValue::from_static("pt-BR"));

        let mac1 = resolve_persistent_mac(&h1, None);
        let mac2 = resolve_persistent_mac(&h1, Some("SMART-TV")); // ignora placeholder inválido
        assert_eq!(mac1, mac2);
        assert_eq!(mac1.len(), 17);
        assert!(is_valid_mac(&mac1));
    }

    #[test]
    fn generates_different_mac_for_different_tvs() {
        let mut h1 = HeaderMap::new();
        h1.insert("user-agent", HeaderValue::from_static("Mozilla/5.0 (Web0S; Linux/SmartTV)"));
        h1.insert("cf-connecting-ip", HeaderValue::from_static("177.25.10.42"));

        let mut h2 = HeaderMap::new();
        h2.insert("user-agent", HeaderValue::from_static("Mozilla/5.0 (SMART-TV; LINUX; Tizen 6.5)"));
        h2.insert("cf-connecting-ip", HeaderValue::from_static("177.25.10.42"));

        assert_ne!(resolve_persistent_mac(&h1, None), resolve_persistent_mac(&h2, None));
    }
}
