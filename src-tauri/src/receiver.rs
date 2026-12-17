//! Authenticated HTTP receiver: GET /ping, POST /upload, POST /text.
//!
//! Every response to the phone that isn't a success carries `{"error": "<plain English>"}`,
//! because iOS Shortcuts can show a response body but can't branch on status codes.

use crate::auth::token_matches;
use crate::storage::{SavedFile, sanitize_filename, save_stream};
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, Path as UrlPath, Query, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

pub struct ReceiverConfig {
    pub name: String,
    pub token: String,
    /// 0 = any free port (tests).
    pub port: u16,
    pub dir: PathBuf,
    pub version: String,
    /// True only while the laptop's "Pair your iPhone" sheet is open: then GET /pair
    /// shows the pairing code to the phone that scanned the QR code.
    pub pairing: Arc<AtomicBool>,
    /// e.g. "http://thinkpad-transfer.local:8765"
    pub named_url: String,
    /// Files offered to the iPhone ("Send to iPhone"), served at /s/<id>.
    pub outbox: Arc<crate::outbox::Outbox>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TextKind {
    Text,
    Url,
}

#[derive(Serialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ReceiverEvent {
    Started { id: String, name: String, expected: Option<u64> },
    Progress { id: String, bytes: u64 },
    Saved { id: String, file: SavedFile },
    Failed { id: String, name: String, reason: String },
    Text { id: String, kind: TextKind, text: String, file: SavedFile },
    /// The iPhone opened a "Send to iPhone" link (share id).
    ShareOpened { id: String },
}

pub type OnEvent = Arc<dyn Fn(ReceiverEvent) + Send + Sync>;

pub struct ReceiverHandle {
    pub port: u16,
    shutdown: oneshot::Sender<()>,
    join: tokio::task::JoinHandle<()>,
}

impl ReceiverHandle {
    /// Stops accepting connections, lets in-flight requests finish, then returns.
    pub async fn stop(self) {
        let _ = self.shutdown.send(());
        let _ = self.join.await;
    }
}

struct Shared {
    cfg: ReceiverConfig,
    on_event: OnEvent,
}

fn error(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

/// Shortcuts may send a raw UTF-8 file name ("Café.jpg") rather than a percent-encoded one.
fn filename_header(headers: &HeaderMap) -> String {
    headers
        .get("x-filename")
        .map(|v| {
            let raw = String::from_utf8_lossy(v.as_bytes());
            percent_encoding::percent_decode_str(&raw).decode_utf8_lossy().into_owned()
        })
        .unwrap_or_default()
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

const PAIR_PAGE: &str = include_str!("pair_page.html");

/// Lets another laptop adopt this pairing code ("Link laptops"), so one iPhone Shortcut
/// works with both. Same rule as the setup page: only while the pairing sheet is open.
async fn pair_json(State(s): State<Arc<Shared>>) -> Response {
    if s.cfg.pairing.load(Ordering::SeqCst) {
        Json(json!({ "app": "transfer", "name": s.cfg.name, "token": s.cfg.token })).into_response()
    } else {
        error(StatusCode::FORBIDDEN, "Open the QR code sheet on that laptop first.")
    }
}

/// The page the "Send to iPhone" QR code opens.
async fn share_page(State(s): State<Arc<Shared>>, UrlPath(id): UrlPath<String>) -> Response {
    match s.cfg.outbox.files(&id) {
        Some(files) => {
            (s.on_event)(ReceiverEvent::ShareOpened { id: id.clone() });
            Html(crate::outbox::page(&s.cfg.name, &id, &files)).into_response()
        }
        None => (StatusCode::NOT_FOUND, Html(crate::outbox::EXPIRED_PAGE)).into_response(),
    }
}

/// One shared file. Supports a single byte range, which Safari needs to play video.
async fn share_file(
    State(s): State<Arc<Shared>>,
    UrlPath((id, n)): UrlPath<(String, usize)>,
    Query(q): Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    use tokio::io::{AsyncReadExt, AsyncSeekExt};
    let Some(f) = s.cfg.outbox.files(&id).and_then(|f| f.into_iter().nth(n)) else {
        return (StatusCode::NOT_FOUND, Html(crate::outbox::EXPIRED_PAGE)).into_response();
    };
    let Ok(mut file) = tokio::fs::File::open(&f.path).await else {
        return (StatusCode::NOT_FOUND, "That file is no longer on the laptop.").into_response();
    };
    let len = file.metadata().await.map(|m| m.len()).unwrap_or(f.size);
    let range = header(&headers, "range").and_then(|r| parse_range(&r, len));
    let (status, start, end) = match range {
        Some((a, b)) => (StatusCode::PARTIAL_CONTENT, a, b),
        None => (StatusCode::OK, 0, len.saturating_sub(1)),
    };
    if start > 0 && file.seek(std::io::SeekFrom::Start(start)).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    let count = if len == 0 { 0 } else { end - start + 1 };
    let body = Body::from_stream(tokio_util::io::ReaderStream::new(file.take(count)));
    let ascii: String = f.name.chars().map(|c| if c.is_ascii_graphic() && c != '"' || c == ' ' { c } else { '_' }).collect();
    let encoded = percent_encoding::utf8_percent_encode(&f.name, percent_encoding::NON_ALPHANUMERIC);
    let disposition = if q.contains_key("download") { "attachment" } else { "inline" };
    let mut res = Response::builder()
        .status(status)
        .header("content-type", crate::outbox::content_type(&f.name))
        .header("content-length", count)
        .header("accept-ranges", "bytes")
        .header("cache-control", "no-store")
        .header("content-disposition", format!("{disposition}; filename=\"{ascii}\"; filename*=UTF-8''{encoded}"));
    if status == StatusCode::PARTIAL_CONTENT {
        res = res.header("content-range", format!("bytes {start}-{end}/{len}"));
    }
    res.body(body).unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// `bytes=a-b`, `bytes=a-` or `bytes=-n` within a file of `len` bytes -> inclusive (a, b).
pub fn parse_range(value: &str, len: u64) -> Option<(u64, u64)> {
    let spec = value.trim().strip_prefix("bytes=")?;
    if spec.contains(',') || len == 0 {
        return None;
    }
    let (a, b) = spec.split_once('-')?;
    let (start, end) = match (a.trim(), b.trim()) {
        ("", n) => {
            let n: u64 = n.parse().ok()?;
            (len.saturating_sub(n), len - 1)
        }
        (a, "") => (a.parse().ok()?, len - 1),
        (a, b) => (a.parse().ok()?, b.parse::<u64>().ok()?.min(len - 1)),
    };
    (start <= end && start < len).then_some((start, end))
}

/// The page the iPhone camera opens from the pairing QR code.
async fn pair_page(State(s): State<Arc<Shared>>, req: Request) -> Response {
    let body = if s.cfg.pairing.load(Ordering::SeqCst) {
        let host = req.headers().get("host").and_then(|h| h.to_str().ok()).unwrap_or("");
        let ip_url = format!("http://{host}");
        format!(
            r#"<h1>Set up Transfer</h1>
<p class="sub">Pairing with <b>{name}</b>. Copy these two things into your Shortcut.</p>
<div class="card"><p class="label">1 · Address</p>
<p class="value" id="url" data-named="{named}" data-ip="{ip}">Checking…</p>
<button onclick="copy('url', this)">Copy address</button>
<p class="hint" id="url-hint">Paste it into the URL box of <b>Get Contents of URL</b>.</p></div>
<div class="card"><p class="label">2 · Pairing code</p>
<p class="value" id="code">{token}</p>
<button onclick="copy('code', this)">Copy pairing code</button>
<p class="hint">Paste it as the value of the <b>X-Transfer-Token</b> header. Keep it to yourself.</p></div>"#,
            name = html_escape(&s.cfg.name),
            named = html_escape(&s.cfg.named_url),
            ip = html_escape(&ip_url),
            token = html_escape(&s.cfg.token),
        )
    } else {
        r#"<div class="closed"><h1>Almost there</h1>
<p class="sub">On your laptop, open <b>Transfer</b> and click the <b>QR code button</b> at the top, then scan the code again.</p></div>"#
            .to_string()
    };
    (
        [("content-type", "text/html; charset=utf-8"), ("cache-control", "no-store")],
        PAIR_PAGE.replace("{{BODY}}", &body),
    )
        .into_response()
}

async fn require_token(State(s): State<Arc<Shared>>, req: Request, next: Next) -> Response {
    if !token_matches(&s.cfg.token, header(req.headers(), "x-transfer-token")) {
        return error(StatusCode::UNAUTHORIZED, "Wrong pairing code. Re-pair this phone.");
    }
    next.run(req).await
}

async fn ping(State(s): State<Arc<Shared>>) -> Json<serde_json::Value> {
    Json(json!({ "app": "transfer", "name": s.cfg.name, "version": s.cfg.version }))
}

fn save_error(name: &str, e: &std::io::Error) -> Response {
    if e.kind() == std::io::ErrorKind::StorageFull {
        error(StatusCode::INSUFFICIENT_STORAGE, "The laptop's disk is full.")
    } else {
        error(StatusCode::INTERNAL_SERVER_ERROR, format!("Couldn't save {name}. Try again."))
    }
}

async fn upload(State(s): State<Arc<Shared>>, headers: HeaderMap, body: Body) -> Response {
    let id = uuid::Uuid::new_v4().to_string();
    let raw = filename_header(&headers);
    let name = sanitize_filename(&raw, &format!("file-{}", now_ms()));
    let expected = header(&headers, "content-length").and_then(|v| v.parse().ok());
    (s.on_event)(ReceiverEvent::Started { id: id.clone(), name: name.clone(), expected });

    let on_event = s.on_event.clone();
    let progress_id = id.clone();
    let mut received = 0u64;
    let mut last = Instant::now();
    let stream = body.into_data_stream().map(move |chunk| {
        if let Ok(bytes) = &chunk {
            received += bytes.len() as u64;
            if last.elapsed() >= PROGRESS_INTERVAL {
                last = Instant::now();
                on_event(ReceiverEvent::Progress { id: progress_id.clone(), bytes: received });
            }
        }
        chunk
    });

    // Run the save on its own task so it always completes (and cleans up) even if the
    // connection drops and this handler future is abandoned.
    let dir = s.cfg.dir.clone();
    let save_name = name.clone();
    let result = tokio::spawn(async move { save_stream(&dir, &save_name, stream).await })
        .await
        .unwrap_or_else(|e| Err(std::io::Error::other(e)));

    match result {
        Ok(file) => {
            // Name of what was finally kept (a web page becomes a "Link …" file).
            let saved = match sniff_page(file).await {
                Page::Link { url, file } => {
                    let name = file.name.clone();
                    (s.on_event)(ReceiverEvent::Text { id, kind: TextKind::Url, text: url, file });
                    name
                }
                Page::NotPage(file) => {
                    let name = file.name.clone();
                    match sniff_text(&file).await {
                        Some((kind, text)) => (s.on_event)(ReceiverEvent::Text { id, kind, text, file }),
                        None => (s.on_event)(ReceiverEvent::Saved { id, file }),
                    }
                    name
                }
            };
            (StatusCode::CREATED, Json(json!({ "saved": saved }))).into_response()
        }
        Err(e) => {
            (s.on_event)(ReceiverEvent::Failed { id, name: name.clone(), reason: e.to_string() });
            save_error(&name, &e)
        }
    }
}

const MAX_SNIFF_BYTES: u64 = 64 * 1024;
const MAX_PAGE_BYTES: u64 = 16 * 1024 * 1024;

enum Page {
    /// A web page that names its own address: replaced by a small "Link …" file.
    Link { url: String, file: SavedFile },
    NotPage(SavedFile),
}

/// Sharing a link through the Shortcut makes iOS download the page and upload its
/// HTML instead of the link. Recognise that and turn it back into the link the user
/// shared (the page's og:url or canonical address). A page without one is kept as .html.
async fn sniff_page(file: SavedFile) -> Page {
    let ext = file.name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    let untyped = matches!(ext.as_deref(), None | Some("txt") | Some("html") | Some("htm"));
    if !untyped || file.size == 0 || file.size > MAX_PAGE_BYTES {
        return Page::NotPage(file);
    }
    let Ok(bytes) = tokio::fs::read(&file.path).await else { return Page::NotPage(file) };
    let html = String::from_utf8_lossy(&bytes);
    if !looks_like_html(&html) {
        return Page::NotPage(file);
    }
    let dir = file.path.parent().map(PathBuf::from).unwrap_or_default();
    match page_link(&html) {
        Some(url) => {
            let name = format!("Link {}.txt", now_ms());
            let one = futures_util::stream::iter([Ok::<_, std::io::Error>(Bytes::from(url.clone()))]);
            match save_stream(&dir, &name, one).await {
                Ok(link_file) => {
                    let _ = tokio::fs::remove_file(&file.path).await;
                    Page::Link { url, file: link_file }
                }
                Err(_) => Page::NotPage(file),
            }
        }
        None if ext.as_deref() != Some("html") && ext.as_deref() != Some("htm") => {
            // Keep it, but as a page that opens in the browser rather than as text.
            let stem = file.name.rsplit_once('.').map_or(file.name.as_str(), |(s, _)| s);
            match crate::storage::claim_unique_path(&dir, &format!("{stem}.html")) {
                Ok(dest) if tokio::fs::rename(&file.path, &dest).await.is_ok() => {
                    let name = dest.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    Page::NotPage(SavedFile { name, path: dest, ..file })
                }
                _ => Page::NotPage(file),
            }
        }
        None => Page::NotPage(file),
    }
}

fn looks_like_html(text: &str) -> bool {
    let head: String = text.trim_start_matches('\u{feff}').trim_start().chars().take(15).collect();
    let head = head.to_ascii_lowercase();
    head.starts_with("<!doctype html") || head.starts_with("<html")
}

/// The address a page gives for itself: `og:url`, else `<link rel="canonical">`.
pub fn page_link(html: &str) -> Option<String> {
    let mut canonical = None;
    for tag in html.split('<').skip(1).map(|t| t.split('>').next().unwrap_or("")) {
        let lower = tag.to_ascii_lowercase();
        if lower.starts_with("meta") {
            let key = attr(tag, "property").or_else(|| attr(tag, "name")).unwrap_or_default();
            if key.eq_ignore_ascii_case("og:url") {
                if let Some(url) = attr(tag, "content").filter(|u| is_web_url(u)) {
                    return Some(url);
                }
            }
        } else if lower.starts_with("link") && canonical.is_none() {
            let rel = attr(tag, "rel").unwrap_or_default();
            if rel.split_whitespace().any(|r| r.eq_ignore_ascii_case("canonical")) {
                canonical = attr(tag, "href").filter(|u| is_web_url(u));
            }
        } else if lower.starts_with("/head") || lower.starts_with("body") {
            break;
        }
    }
    canonical
}

fn is_web_url(u: &str) -> bool {
    (u.starts_with("https://") || u.starts_with("http://")) && !u.contains(char::is_whitespace)
}

/// Value of `name="…"` (or '…') in a tag, HTML entities decoded.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name).map(|i| i + from) {
        from = i + name.len();
        let before_ok = i == 0 || lower.as_bytes()[i - 1].is_ascii_whitespace();
        let rest = lower[from..].trim_start();
        if !before_ok || !rest.starts_with('=') {
            continue;
        }
        let start = tag.len() - rest.len() + 1;
        let value = tag[start..].trim_start();
        let quote = value.chars().next()?;
        let raw = if quote == '"' || quote == '\'' {
            value[1..].split(quote).next()?
        } else {
            value.split(|c: char| c.is_whitespace() || c == '/').next()?
        };
        return Some(decode_entities(raw.trim()));
    }
    None
}

fn decode_entities(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#x2F;", "/")
        .replace("&#47;", "/")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// The Shortcut sends shared text and links as plain uploads. A small, untyped
/// (no extension or .txt) UTF-8 upload is shown as a text or link item instead of a file.
async fn sniff_text(file: &SavedFile) -> Option<(TextKind, String)> {
    let ext = file.name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    if !(ext.is_none() || ext.as_deref() == Some("txt")) || file.size == 0 || file.size > MAX_SNIFF_BYTES {
        return None;
    }
    let bytes = tokio::fs::read(&file.path).await.ok()?;
    let text = String::from_utf8(bytes).ok()?;
    if text.contains('\0') {
        return None;
    }
    let trimmed = text.trim();
    let is_url = !trimmed.contains(char::is_whitespace)
        && (trimmed.starts_with("https://") || trimmed.starts_with("http://"));
    Some((if is_url { TextKind::Url } else { TextKind::Text }, text))
}

async fn text(State(s): State<Arc<Shared>>, headers: HeaderMap, body: Bytes) -> Response {
    let kind = match header(&headers, "x-kind") {
        Some(k) if k.eq_ignore_ascii_case("url") => TextKind::Url,
        _ => TextKind::Text,
    };
    let text = String::from_utf8_lossy(&body).into_owned();
    let prefix = if kind == TextKind::Url { "Link" } else { "Text" };
    let name = format!("{prefix} {}.txt", now_ms());
    let one = futures_util::stream::iter([Ok::<_, std::io::Error>(body)]);
    match save_stream(&s.cfg.dir, &name, one).await {
        Ok(file) => {
            let saved = file.name.clone();
            (s.on_event)(ReceiverEvent::Text { id: uuid::Uuid::new_v4().to_string(), kind, text, file });
            (StatusCode::CREATED, Json(json!({ "saved": saved }))).into_response()
        }
        Err(e) => save_error(&name, &e),
    }
}

/// Binds `0.0.0.0:<port>` and serves until `stop()`. A busy port returns `AddrInUse`.
pub async fn start(cfg: ReceiverConfig, on_event: OnEvent) -> std::io::Result<ReceiverHandle> {
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", cfg.port)).await?;
    let port = listener.local_addr()?.port();
    let shared = Arc::new(Shared { cfg, on_event });

    let app = Router::new()
        .route("/ping", get(ping))
        .route("/upload", post(upload))
        .route("/text", post(text))
        .route_layer(middleware::from_fn_with_state(shared.clone(), require_token))
        // Added after the token layer: no code needed, but only answer while pairing is open.
        .route("/pair", get(pair_page))
        .route("/pair.json", get(pair_json))
        // Laptop -> iPhone: the secret share id in the URL is the credential.
        .route("/s/{id}", get(share_page))
        .route("/s/{id}/{n}", get(share_file))

        .layer(DefaultBodyLimit::disable())
        .with_state(shared);

    let (tx, rx) = oneshot::channel::<()>();
    let join = tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = rx.await;
            })
            .await;
    });
    Ok(ReceiverHandle { port, shutdown: tx, join })
}
