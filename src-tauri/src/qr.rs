//! QR codes rendered as SVG strings for the UI.

use qrcode::{QrCode, render::svg};

/// Always dark-on-light (even in dark mode) so phone cameras can read it.
pub fn qr_svg(text: &str) -> String {
    QrCode::new(text.as_bytes())
        .map(|code| {
            code.render::<svg::Color>()
                .min_dimensions(200, 200)
                .quiet_zone(true)
                .dark_color(svg::Color("#111111"))
                .light_color(svg::Color("#ffffff"))
                .build()
        })
        .unwrap_or_default()
}

/// The pairing payload in the "Pair your iPhone" QR code (PRD P8). JSON, because
/// iOS Shortcuts turns it into a dictionary with a single "Get Dictionary from Input".
pub fn pairing_json(name: &str, slug: &str, address: &str, port: u16, token: &str) -> String {
    serde_json::json!({
        "app": "transfer",
        "name": name,
        "host": format!("http://{}.local:{port}", crate::discovery::host_label(slug)),
        "url": address,
        "token": token,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_json_has_all_fields() {
        let v: serde_json::Value =
            serde_json::from_str(&pairing_json("Jay's Mac", "jays-mac", "http://10.0.0.2:8765", 8765, "ab12")).unwrap();
        assert_eq!(v["app"], "transfer");
        assert_eq!(v["name"], "Jay's Mac");
        assert_eq!(v["host"], "http://jays-mac-transfer.local:8765");
        assert_eq!(v["url"], "http://10.0.0.2:8765");
        assert_eq!(v["token"], "ab12");
    }

    #[test]
    fn qr_svg_is_svg() {
        let s = qr_svg("http://192.168.1.23:8765");
        assert!(s.starts_with("<svg") || s.starts_with("<?xml"), "{}", &s[..40.min(s.len())]);
        assert!(s.contains("</svg>"));
    }

    #[test]
    fn qr_svg_handles_long_pairing_url() {
        let url = format!("transfer://pair?name=ThinkPad&slug=thinkpad&url=http://192.168.1.23:8765&token={}", "a".repeat(64));
        assert!(qr_svg(&url).contains("</svg>"));
    }
}
