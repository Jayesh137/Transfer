use bytes::Bytes;
use futures_util::stream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use transfer_lib::receiver::{self, ReceiverConfig, ReceiverEvent, ReceiverHandle, TextKind};

const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

type Events = Arc<Mutex<Vec<ReceiverEvent>>>;

thread_local! {
    /// Per-test pairing switch (tokio tests run on their own thread).
    static PAIRING: Arc<AtomicBool> = Arc::default();
    static OUTBOX: Arc<transfer_lib::outbox::Outbox> = Arc::default();
}

async fn start_in(dir: &Path) -> (ReceiverHandle, Events, String) {
    let events: Events = Arc::default();
    let sink = events.clone();
    let cfg = ReceiverConfig {
        name: "ThinkPad".into(),
        token: TOKEN.into(),
        port: 0,
        dir: dir.to_path_buf(),
        version: "1.0.0".into(),
        pairing: PAIRING.with(|p| p.clone()),
        named_url: "http://thinkpad-transfer.local:8765".into(),
        outbox: OUTBOX.with(|o| o.clone()),
    };
    let handle = receiver::start(cfg, Arc::new(move |e| sink.lock().unwrap().push(e)))
        .await
        .unwrap();
    let base = format!("http://127.0.0.1:{}", handle.port);
    (handle, events, base)
}

fn files_in(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| rd.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    v.sort();
    v
}

fn client() -> reqwest::Client {
    reqwest::Client::new()
}

#[tokio::test]
async fn ping_with_token_returns_identity() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    let r = client().get(format!("{base}/ping")).header("X-Transfer-Token", TOKEN).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let v: serde_json::Value = r.json().await.unwrap();
    assert_eq!(v["app"], "transfer");
    assert_eq!(v["name"], "ThinkPad");
    assert_eq!(v["version"], "1.0.0");
}

#[tokio::test]
async fn ping_without_or_wrong_token_is_401_with_json_error() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    let r = client().get(format!("{base}/ping")).send().await.unwrap();
    assert_eq!(r.status(), 401);
    let v: serde_json::Value = r.json().await.unwrap();
    assert_eq!(v["error"], "Wrong pairing code. Re-pair this phone.");
    let r = client().get(format!("{base}/ping")).header("X-Transfer-Token", "nope").send().await.unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn upload_saves_file_and_emits_events() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    let r = client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Filename", "Caf%C3%A9%20%F0%9F%8E%89.HEIC")
        .body(vec![7u8; 1000])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let v: serde_json::Value = r.json().await.unwrap();
    assert_eq!(v["saved"], "Café 🎉.HEIC");
    assert_eq!(std::fs::read(d.path().join("Café 🎉.HEIC")).unwrap(), vec![7u8; 1000]);

    let ev = events.lock().unwrap();
    assert!(matches!(&ev[0], ReceiverEvent::Started { name, expected: Some(1000), .. } if name == "Café 🎉.HEIC"));
    let saved: Vec<_> = ev.iter().filter(|e| matches!(e, ReceiverEvent::Saved { .. })).collect();
    assert_eq!(saved.len(), 1);
}

#[tokio::test]
async fn upload_same_name_twice_dedupes() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    for expected in ["a.png", "a (1).png"] {
        let r = client()
            .post(format!("{base}/upload"))
            .header("X-Transfer-Token", TOKEN)
            .header("X-Filename", "a.png")
            .body("x")
            .send()
            .await
            .unwrap();
        let v: serde_json::Value = r.json().await.unwrap();
        assert_eq!(v["saved"], expected);
    }
}

#[tokio::test]
async fn upload_without_filename_uses_fallback() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    let r = client().post(format!("{base}/upload")).header("X-Transfer-Token", TOKEN).body("x").send().await.unwrap();
    assert_eq!(r.status(), 201);
    let v: serde_json::Value = r.json().await.unwrap();
    assert!(v["saved"].as_str().unwrap().starts_with("file-"));
}

#[tokio::test]
async fn upload_large_streams() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    let chunk = Bytes::from(vec![1u8; 1 << 20]);
    let body = stream::iter((0..300).map(move |_| Ok::<_, std::io::Error>(chunk.clone())));
    let r = client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Filename", "big.bin")
        .body(reqwest::Body::wrap_stream(body))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    assert_eq!(std::fs::metadata(d.path().join("big.bin")).unwrap().len(), 300 << 20);
}

#[tokio::test]
async fn upload_wrong_token_saves_nothing() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    let r = client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", "wrong")
        .header("X-Filename", "a.png")
        .body("x")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
    assert!(files_in(d.path()).is_empty());
    assert!(events.lock().unwrap().is_empty());
}

#[tokio::test]
async fn client_abort_leaves_no_partial_and_emits_failed() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    let body = stream::iter(vec![
        Ok(Bytes::from(vec![0u8; 1 << 20])),
        Err(std::io::Error::other("phone locked")),
    ]);
    let _ = client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Filename", "trip.mov")
        .body(reqwest::Body::wrap_stream(body))
        .send()
        .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(files_in(d.path()).is_empty(), "left: {:?}", files_in(d.path()));
    let ev = events.lock().unwrap();
    assert!(ev.iter().any(|e| matches!(e, ReceiverEvent::Failed { name, .. } if name == "trip.mov")));
}

#[tokio::test]
async fn progress_events_are_monotonic() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    let body = stream::iter(0..10).then(|_| async {
        tokio::time::sleep(Duration::from_millis(60)).await;
        Ok::<_, std::io::Error>(Bytes::from(vec![0u8; 512 * 1024]))
    });
    let r = client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Filename", "slow.bin")
        .body(reqwest::Body::wrap_stream(Box::pin(body)))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let ev = events.lock().unwrap();
    let progress: Vec<u64> = ev
        .iter()
        .filter_map(|e| match e {
            ReceiverEvent::Progress { bytes, .. } => Some(*bytes),
            _ => None,
        })
        .collect();
    assert!(progress.len() >= 2, "progress events: {progress:?}");
    assert!(progress.windows(2).all(|w| w[0] < w[1]));
    assert!(matches!(ev.last(), Some(ReceiverEvent::Saved { .. })));
}

#[tokio::test]
async fn text_endpoint_saves_txt_and_emits() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    let r = client()
        .post(format!("{base}/text"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Kind", "url")
        .body("https://apple.com")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let files = files_in(d.path());
    assert_eq!(files.len(), 1);
    assert!(files[0].ends_with(".txt"));
    assert_eq!(std::fs::read_to_string(d.path().join(&files[0])).unwrap(), "https://apple.com");
    let ev = events.lock().unwrap();
    assert!(ev.iter().any(|e| matches!(e, ReceiverEvent::Text { kind: TextKind::Url, text, .. } if text == "https://apple.com")));
}

#[tokio::test]
async fn upload_of_short_plain_text_becomes_text_item() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    for (name, body, want_url) in [
        (Some("Text"), "Door code 4821", false),
        (None, "https://apple.com/iphone", true),
        (Some("note.txt"), "line one\nline two", false),
    ] {
        let mut req = client().post(format!("{base}/upload")).header("X-Transfer-Token", TOKEN).body(body);
        if let Some(n) = name {
            req = req.header("X-Filename", n);
        }
        assert_eq!(req.send().await.unwrap().status(), 201);
        let ev = events.lock().unwrap();
        let last = ev.last().unwrap();
        match last {
            ReceiverEvent::Text { kind, text, .. } => {
                assert_eq!(text, body);
                assert_eq!(*kind == TextKind::Url, want_url, "{body}");
            }
            other => panic!("expected Text for {body:?}, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn binary_or_typed_files_stay_files() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    for (name, body) in [("photo.jpg", vec![b'h', b'i']), ("blob", vec![0xff, 0xfe, 0x00, 0x81])] {
        client()
            .post(format!("{base}/upload"))
            .header("X-Transfer-Token", TOKEN)
            .header("X-Filename", name)
            .body(body)
            .send()
            .await
            .unwrap();
        assert!(matches!(events.lock().unwrap().last(), Some(ReceiverEvent::Saved { .. })), "{name}");
    }
}

#[tokio::test]
async fn pair_page_hides_code_unless_pairing_is_open() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    let page = client().get(format!("{base}/pair")).send().await.unwrap();
    assert_eq!(page.status(), 200);
    let html = page.text().await.unwrap();
    assert!(!html.contains(TOKEN));
    assert!(html.contains("QR code button"));

    PAIRING.with(|p| p.store(true, Ordering::SeqCst));
    let html = client().get(format!("{base}/pair")).send().await.unwrap().text().await.unwrap();
    assert!(html.contains(TOKEN));
    assert!(html.contains("http://thinkpad-transfer.local:8765"));
    assert!(html.contains(&format!("data-ip=\"{base}\"")));
}

#[tokio::test]
async fn pair_json_shares_code_only_while_pairing_is_open() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    let r = client().get(format!("{base}/pair.json")).send().await.unwrap();
    assert_eq!(r.status(), 403);
    let v: serde_json::Value = r.json().await.unwrap();
    assert!(v["error"].as_str().unwrap().contains("QR"));

    PAIRING.with(|p| p.store(true, Ordering::SeqCst));
    let v: serde_json::Value = client().get(format!("{base}/pair.json")).send().await.unwrap().json().await.unwrap();
    assert_eq!(v["app"], "transfer");
    assert_eq!(v["name"], "ThinkPad");
    assert_eq!(v["token"], TOKEN);
}

#[tokio::test]
async fn raw_utf8_filename_header_is_kept() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _e, base) = start_in(d.path()).await;
    let name = reqwest::header::HeaderValue::from_bytes("Café 🌅.jpg".as_bytes()).unwrap();
    let r = client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Filename", name)
        .body("x")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    assert_eq!(files_in(d.path()), vec!["Café 🌅.jpg".to_string()]);
}

#[tokio::test]
async fn stop_refuses_new_connections() {
    let d = tempfile::tempdir().unwrap();
    let (h, _e, base) = start_in(d.path()).await;
    h.stop().await;
    let r = client().get(format!("{base}/ping")).header("X-Transfer-Token", TOKEN).send().await;
    assert!(r.is_err());
}

#[tokio::test]
async fn stop_during_upload_completes_it() {
    let d = tempfile::tempdir().unwrap();
    let (h, _e, base) = start_in(d.path()).await;
    let body = stream::iter(0..50).then(|_| async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        Ok::<_, std::io::Error>(Bytes::from(vec![0u8; 1 << 20]))
    });
    let upload = tokio::spawn(
        client()
            .post(format!("{base}/upload"))
            .header("X-Transfer-Token", TOKEN)
            .header("X-Filename", "video.mov")
            .body(reqwest::Body::wrap_stream(Box::pin(body)))
            .send(),
    );
    tokio::time::sleep(Duration::from_millis(150)).await;
    h.stop().await;
    let r = upload.await.unwrap().unwrap();
    assert_eq!(r.status(), 201);
    assert_eq!(std::fs::metadata(d.path().join("video.mov")).unwrap().len(), 50 << 20);
}

#[tokio::test]
async fn port_in_use_is_addr_in_use() {
    let taken = std::net::TcpListener::bind("0.0.0.0:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let d = tempfile::tempdir().unwrap();
    let cfg = ReceiverConfig {
        name: "x".into(),
        token: TOKEN.into(),
        port,
        dir: d.path().to_path_buf(),
        version: "1".into(),
        pairing: Arc::default(),
        named_url: String::new(),
        outbox: Arc::default(),
    };
    let err = receiver::start(cfg, Arc::new(|_| {})).await.err().unwrap();
    assert_eq!(err.kind(), std::io::ErrorKind::AddrInUse);
}

use futures_util::StreamExt;

#[test]
fn page_link_prefers_og_url_then_canonical() {
    let x = r#"<!DOCTYPE html><html><head><title>Nico on X</title>
<meta property="og:url" content="https://x.com/Nicolo_Tognoni/status/2132485026151334164"/>
<link rel="canonical" href="https://x.com/other"/></head><body></body></html>"#;
    assert_eq!(receiver::page_link(x).as_deref(), Some("https://x.com/Nicolo_Tognoni/status/2132485026151334164"));
    let article = r#"<html><head><link href='https://news.example/a?id=1&amp;s=2' rel='canonical'></head>"#;
    assert_eq!(receiver::page_link(article).as_deref(), Some("https://news.example/a?id=1&s=2"));
    let none = r#"<html><head><meta property="og:url" content="/relative"></head><body><link rel="canonical" href="https://late"></body>"#;
    assert_eq!(receiver::page_link(none), None);
}

#[tokio::test]
async fn shared_link_that_arrives_as_web_page_becomes_link() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    let page = format!(
        "<!DOCTYPE html><html lang=\"en-gb\"><head><style>{}</style><meta property=\"og:url\" content=\"https://x.com/BookNoteApp/status/2132830542512943392\"/></head><body>{}</body></html>",
        "x".repeat(100_000),
        "y".repeat(100_000)
    );
    let res = client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Filename", "2132830542512943392_s=12")
        .body(page)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
    let saved = res.json::<serde_json::Value>().await.unwrap()["saved"].as_str().unwrap().to_string();
    assert!(saved.starts_with("Link "), "{saved}");
    match events.lock().unwrap().last().unwrap() {
        ReceiverEvent::Text { kind, text, file, .. } => {
            assert_eq!(*kind, TextKind::Url);
            assert_eq!(text, "https://x.com/BookNoteApp/status/2132830542512943392");
            assert_eq!(std::fs::read_to_string(&file.path).unwrap(), *text);
        }
        other => panic!("expected a link, got {other:?}"),
    }
    let names = files_in(d.path());
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].starts_with("Link "), "{names:?}");
}

#[tokio::test]
async fn web_page_without_its_address_is_kept_as_html() {
    let d = tempfile::tempdir().unwrap();
    let (_h, events, base) = start_in(d.path()).await;
    client()
        .post(format!("{base}/upload"))
        .header("X-Transfer-Token", TOKEN)
        .header("X-Filename", "article")
        .body("<!doctype html><html><head><title>Hi</title></head><body>text</body></html>")
        .send()
        .await
        .unwrap();
    match events.lock().unwrap().last().unwrap() {
        ReceiverEvent::Saved { file, .. } => assert_eq!(file.name, "article.html"),
        other => panic!("expected a saved page, got {other:?}"),
    }
    assert_eq!(files_in(d.path()), vec!["article.html".to_string()]);
}

#[test]
fn range_parsing() {
    assert_eq!(receiver::parse_range("bytes=0-1", 10), Some((0, 1)));
    assert_eq!(receiver::parse_range("bytes=5-", 10), Some((5, 9)));
    assert_eq!(receiver::parse_range("bytes=-3", 10), Some((7, 9)));
    assert_eq!(receiver::parse_range("bytes=8-99", 10), Some((8, 9)));
    assert_eq!(receiver::parse_range("bytes=10-", 10), None);
    assert_eq!(receiver::parse_range("bytes=0-1,4-5", 10), None);
    assert_eq!(receiver::parse_range("items=0-1", 10), None);
}

#[tokio::test]
async fn shared_files_are_served_only_while_offered() {
    let d = tempfile::tempdir().unwrap();
    let (_h, _events, base) = start_in(d.path()).await;
    let src = tempfile::tempdir().unwrap();
    let photo = src.path().join("Café photo.jpg");
    std::fs::write(&photo, b"0123456789").unwrap();
    let outbox = OUTBOX.with(|o| o.clone());
    let (id, _) = outbox.offer(&[photo], transfer_lib::outbox::SHARE_TTL).unwrap();

    // No pairing code needed: the secret id is the credential.
    let page = client().get(format!("{base}/s/{id}")).send().await.unwrap();
    assert_eq!(page.status(), 200);
    let html = page.text().await.unwrap();
    assert!(html.contains("From ThinkPad") && html.contains("Café photo.jpg"), "{html}");

    let full = client().get(format!("{base}/s/{id}/0?download=1")).send().await.unwrap();
    assert_eq!(full.status(), 200);
    assert_eq!(full.headers()["content-type"], "image/jpeg");
    let cd = full.headers()["content-disposition"].to_str().unwrap().to_string();
    assert!(cd.starts_with("attachment;") && cd.contains("UTF-8''Caf%C3%A9%20photo%2Ejpg"), "{cd}");
    assert_eq!(full.bytes().await.unwrap().as_ref(), b"0123456789");

    let part = client().get(format!("{base}/s/{id}/0")).header("Range", "bytes=2-5").send().await.unwrap();
    assert_eq!(part.status(), 206);
    assert_eq!(part.headers()["content-range"], "bytes 2-5/10");
    assert_eq!(part.bytes().await.unwrap().as_ref(), b"2345");

    assert_eq!(client().get(format!("{base}/s/{id}/1")).send().await.unwrap().status(), 404);
    assert_eq!(client().get(format!("{base}/s/wrong")).send().await.unwrap().status(), 404);
    outbox.clear();
    let gone = client().get(format!("{base}/s/{id}")).send().await.unwrap();
    assert_eq!(gone.status(), 404);
    assert!(gone.text().await.unwrap().contains("This link has ended"));
}
