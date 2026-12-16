use serde::{Deserialize, Serialize};

/// Informações normalizadas de uma Smart TV / dispositivo não-Android conectado ao MSX.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DetectedDevice {
    pub brand: String,
    pub os_family: String,
    pub os_version: Option<String>,
    pub device_type: String,
    pub browser_engine: String,
    pub model_hint: Option<String>,
    pub is_smart_tv: bool,
}

/// Detecta marca, sistema operacional e engine a partir do `platform` do MSX e do `User-Agent`.
/// Focado especialmente em Smart TVs não-Android (Samsung Tizen, LG webOS, Hisense VIDAA, etc.) e iOS/Web.
pub fn detect_device(msx_platform: Option<&str>, user_agent: &str) -> DetectedDevice {
    let ua = user_agent;
    let ua_lower = ua.to_ascii_lowercase();
    let plat_lower = msx_platform.unwrap_or("").trim().to_ascii_lowercase();

    // 1. Samsung Smart TV (Tizen / Orsay)
    if ua_lower.contains("tizen") || plat_lower == "tizen" || ua_lower.contains("samsung") && ua_lower.contains("smart-tv") {
        let os_version = extract_version_after(&ua_lower, "tizen ");
        return DetectedDevice {
            brand: "Samsung".to_string(),
            os_family: "Tizen".to_string(),
            os_version,
            device_type: "Smart TV".to_string(),
            browser_engine: detect_browser_engine(&ua_lower),
            model_hint: extract_samsung_model(ua),
            is_smart_tv: true,
        };
    }

    // 2. LG Smart TV (webOS / NetCast)
    if ua_lower.contains("web0s") || ua_lower.contains("webos") || ua_lower.contains("netcast") || plat_lower == "webos" {
        let os_family = if ua_lower.contains("netcast") { "NetCast" } else { "webOS" };
        return DetectedDevice {
            brand: "LG".to_string(),
            os_family: os_family.to_string(),
            os_version: extract_version_after(&ua_lower, "webos/").or_else(|| extract_version_after(&ua_lower, "web0s;")),
            device_type: "Smart TV".to_string(),
            browser_engine: detect_browser_engine(&ua_lower),
            model_hint: None,
            is_smart_tv: true,
        };
    }

    // 3. Hisense / Toshiba (VIDAA OS)
    if ua_lower.contains("vidaa") || ua_lower.contains("hisense") {
        return DetectedDevice {
            brand: if ua_lower.contains("toshiba") { "Toshiba" } else { "Hisense" }.to_string(),
            os_family: "VIDAA".to_string(),
            os_version: extract_version_after(&ua_lower, "vidaa/"),
            device_type: "Smart TV".to_string(),
            browser_engine: detect_browser_engine(&ua_lower),
            model_hint: None,
            is_smart_tv: true,
        };
    }

    // 4. Philips / AOC / Panasonic / Sony Linux Smart TV (Vewd / Opera TV / HbbTV)
    if ua_lower.contains("philips") || ua_lower.contains("panasonic") || ua_lower.contains("viera") || ua_lower.contains("vewd") || ua_lower.contains("opr/") && ua_lower.contains("tv") {
        let brand = if ua_lower.contains("philips") {
            "Philips"
        } else if ua_lower.contains("panasonic") || ua_lower.contains("viera") {
            "Panasonic"
        } else if ua_lower.contains("aoc") {
            "AOC"
        } else {
            "Smart TV Linux"
        };
        return DetectedDevice {
            brand: brand.to_string(),
            os_family: "Smart TV OS".to_string(),
            os_version: None,
            device_type: "Smart TV".to_string(),
            browser_engine: detect_browser_engine(&ua_lower),
            model_hint: None,
            is_smart_tv: true,
        };
    }

    // 5. Apple (iPhone / iPad / Apple TV)
    if ua_lower.contains("iphone") || ua_lower.contains("ipad") || plat_lower == "ios" {
        let device_type = if ua_lower.contains("ipad") { "Tablet" } else { "Mobile" };
        return DetectedDevice {
            brand: "Apple".to_string(),
            os_family: if ua_lower.contains("ipad") { "iPadOS" } else { "iOS" }.to_string(),
            os_version: extract_version_after(&ua_lower, "os ").map(|v| v.replace('_', ".")),
            device_type: device_type.to_string(),
            browser_engine: "WebKit".to_string(),
            model_hint: None,
            is_smart_tv: false,
        };
    }

    // 6. PlayStation / Xbox / Consoles
    if ua_lower.contains("playstation") || ua_lower.contains("xbox") {
        let is_ps = ua_lower.contains("playstation");
        return DetectedDevice {
            brand: if is_ps { "Sony" } else { "Microsoft" }.to_string(),
            os_family: if is_ps { "PlayStation" } else { "Xbox" }.to_string(),
            os_version: None,
            device_type: "Console".to_string(),
            browser_engine: detect_browser_engine(&ua_lower),
            model_hint: None,
            is_smart_tv: true,
        };
    }

    // 7. Android fallback (caso algum usuário acesse via MSX Android)
    if ua_lower.contains("android") || plat_lower == "android" {
        let brand = if ua_lower.contains("aft") {
            "Amazon Fire TV"
        } else if ua_lower.contains("mibox") || ua_lower.contains("mitv") {
            "Xiaomi"
        } else if ua_lower.contains("bravia") {
            "Sony"
        } else if ua_lower.contains("tcl") {
            "TCL"
        } else if ua_lower.contains("philco") {
            "Philco"
        } else if ua_lower.contains("semp") {
            "Semp"
        } else {
            "Android"
        };
        return DetectedDevice {
            brand: brand.to_string(),
            os_family: "Android".to_string(),
            os_version: extract_version_after(&ua_lower, "android "),
            device_type: if ua_lower.contains("tv") || ua_lower.contains("aft") || ua_lower.contains("mibox") || ua_lower.contains("bravia") {
                "Smart TV / Box".to_string()
            } else {
                "Mobile".to_string()
            },
            browser_engine: detect_browser_engine(&ua_lower),
            model_hint: None,
            is_smart_tv: ua_lower.contains("tv") || ua_lower.contains("aft") || ua_lower.contains("mibox"),
        };
    }

    // 8. Navegadores Desktop (Windows / macOS / Linux)
    let os_family = if ua_lower.contains("windows") {
        "Windows"
    } else if ua_lower.contains("mac os x") || ua_lower.contains("macintosh") {
        "macOS"
    } else if ua_lower.contains("linux") {
        "Linux"
    } else {
        "Web"
    };

    let engine = detect_browser_engine(&ua_lower);
    DetectedDevice {
        brand: engine.clone(),
        os_family: os_family.to_string(),
        os_version: None,
        device_type: "Desktop / Browser".to_string(),
        browser_engine: engine.clone(),
        model_hint: Some(format!("{engine} ({os_family})")),
        is_smart_tv: false,
    }
}

fn detect_browser_engine(ua_lower: &str) -> String {
    if ua_lower.contains("edg/") {
        "Edge".to_string()
    } else if ua_lower.contains("firefox/") {
        "Firefox".to_string()
    } else if ua_lower.contains("chrome/") || ua_lower.contains("chromium") {
        "Chromium".to_string()
    } else if ua_lower.contains("safari/") {
        "Safari/WebKit".to_string()
    } else {
        "WebView".to_string()
    }
}

fn extract_version_after(text: &str, prefix: &str) -> Option<String> {
    let idx = text.find(prefix)?;
    let rest = &text[idx + prefix.len()..];
    let ver: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '_')
        .collect();
    if ver.is_empty() { None } else { Some(ver) }
}

fn extract_samsung_model(ua: &str) -> Option<String> {
    for token in ua.split(|c: char| c == ';' || c == ')' || c == ' ') {
        let t = token.trim();
        if t.starts_with("UN") || t.starts_with("QN") || t.starts_with("UE") || t.starts_with("QE") {
            if t.len() >= 5 {
                return Some(t.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_samsung_tizen() {
        let ua = "Mozilla/5.0 (SMART-TV; LINUX; Tizen 6.5) AppleWebKit/537.36 (KHTML, like Gecko) 85.0.4183.93/6.5 TV Safari/537.36 QN55Q60A";
        let d = detect_device(Some("tizen"), ua);
        assert_eq!(d.brand, "Samsung");
        assert_eq!(d.os_family, "Tizen");
        assert_eq!(d.os_version.as_deref(), Some("6.5"));
        assert_eq!(d.model_hint.as_deref(), Some("QN55Q60A"));
        assert!(d.is_smart_tv);
    }

    #[test]
    fn detects_lg_webos() {
        let ua = "Mozilla/5.0 (Web0S; Linux/SmartTV) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/79.0.3945.79 Safari/537.36 WebAppManager";
        let d = detect_device(Some("webos"), ua);
        assert_eq!(d.brand, "LG");
        assert_eq!(d.os_family, "webOS");
        assert!(d.is_smart_tv);
    }

    #[test]
    fn detects_hisense_vidaa() {
        let ua = "Mozilla/5.0 (Linux; VIDAA/6.0; Hisense) AppleWebKit/537.36 Chrome/88.0 Safari/537.36";
        let d = detect_device(None, ua);
        assert_eq!(d.brand, "Hisense");
        assert_eq!(d.os_family, "VIDAA");
        assert_eq!(d.os_version.as_deref(), Some("6.0"));
    }

    #[test]
    fn detects_ios_device() {
        let ua = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15";
        let d = detect_device(Some("ios"), ua);
        assert_eq!(d.brand, "Apple");
        assert_eq!(d.os_family, "iOS");
        assert_eq!(d.os_version.as_deref(), Some("17.4"));
    }
}
