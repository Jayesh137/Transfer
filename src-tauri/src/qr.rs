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

#[cfg(test)]
mod tests {
    use super::*;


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
