//! "Link laptops": copy another open Transfer laptop's pairing code, so one iPhone
//! Shortcut (sending to `transfer.local`) works with whichever laptop is open.

use serde::Deserialize;
use std::net::Ipv4Addr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Deserialize, Debug, PartialEq)]
pub struct PeerCode {
    pub name: String,
    pub token: String,
}

/// Splits a raw HTTP/1.x response into (status, body).
pub fn parse_response(raw: &[u8]) -> Option<(u16, &[u8])> {
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&raw[..split]).ok()?;
    let status = head.split_whitespace().nth(1)?.parse().ok()?;
    Some((status, &raw[split + 4..]))
}

/// Reads a peer's pairing code from `GET /pair.json`, if its pairing sheet is open.
pub fn parse_peer_code(raw: &[u8]) -> Option<PeerCode> {
    let (status, body) = parse_response(raw)?;
    if status != 200 {
        return None;
    }
    let code: PeerCode = serde_json::from_slice(body).ok()?;
    let valid = code.token.len() == 64 && code.token.bytes().all(|b| b.is_ascii_hexdigit());
    valid.then_some(code)
}

/// Asks one laptop for its pairing code. `None` if it's unreachable, slow, or its sheet is closed.
pub async fn fetch_peer_code(ip: Ipv4Addr, port: u16) -> Option<PeerCode> {
    let work = async {
        let mut s = tokio::net::TcpStream::connect((ip, port)).await.ok()?;
        let req = format!("GET /pair.json HTTP/1.1\r\nHost: {ip}:{port}\r\nConnection: close\r\n\r\n");
        s.write_all(req.as_bytes()).await.ok()?;
        let mut buf = Vec::new();
        s.take(64 * 1024).read_to_end(&mut buf).await.ok()?;
        parse_peer_code(&buf)
    };
    tokio::time::timeout(Duration::from_secs(3), work).await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn reads_code_from_ok_response() {
        let raw = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\r\n{{\"app\":\"transfer\",\"name\":\"ThinkPad\",\"token\":\"{T}\"}}"
        );
        assert_eq!(parse_peer_code(raw.as_bytes()), Some(PeerCode { name: "ThinkPad".into(), token: T.into() }));
    }

    #[test]
    fn ignores_closed_sheet_and_junk() {
        assert_eq!(parse_peer_code(b"HTTP/1.1 403 Forbidden\r\n\r\n{\"error\":\"x\"}"), None);
        assert_eq!(parse_peer_code(b"HTTP/1.1 200 OK\r\n\r\n{\"name\":\"x\",\"token\":\"short\"}"), None);
        assert_eq!(parse_peer_code(b"garbage"), None);
    }

    #[tokio::test]
    async fn fetches_from_a_live_receiver() {
        let dir = tempfile::tempdir().unwrap();
        let pairing = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let cfg = crate::receiver::ReceiverConfig {
            name: "ThinkPad".into(),
            token: T.into(),
            port: 0,
            dir: dir.path().into(),
            version: "1".into(),
            pairing,
            named_url: String::new(),
            outbox: Default::default(),
        };
        let h = crate::receiver::start(cfg, std::sync::Arc::new(|_| {})).await.unwrap();
        let got = fetch_peer_code(Ipv4Addr::LOCALHOST, h.port).await.unwrap();
        assert_eq!(got.token, T);
        h.stop().await;
    }
}
