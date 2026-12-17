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

/// The pairing link encoded in the "Pair a phone" QR code (PRD P8).
pub fn pairing_url(name: &str, slug: &str, address: &str, token: &str) -> String {
    use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
    let enc = |s: &str| utf8_percent_encode(s, NON_ALPHANUMERIC).to_string();
    format!(
        "transfer://pair?name={}&slug={}&url={}&token={}",
        enc(name),
        enc(slug),
        enc(address),
        enc(token)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_url_encodes_fields() {
        assert_eq!(
            pairing_url("Jay's Mac", "jays-mac", "http://10.0.0.2:8765", "ab12"),
            "transfer://pair?name=Jay%27s%20Mac&slug=jays%2Dmac&url=http%3A%2F%2F10%2E0%2E0%2E2%3A8765&token=ab12"
        );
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
