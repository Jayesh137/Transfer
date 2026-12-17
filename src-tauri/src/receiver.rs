//! Authenticated HTTP receiver: GET /ping, POST /upload, POST /text.
//!
//! Every response to the phone that isn't a success carries `{"error": "<plain English>"}`,
//! because iOS Shortcuts can show a response body but can't branch on status codes.

use crate::auth::token_matches;
use crate::storage::{SavedFile, sanitize_filename, save_stream};
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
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
    let raw = header(&headers, "x-filename")
        .map(|v| percent_encoding::percent_decode_str(v).decode_utf8_lossy().into_owned())
        .unwrap_or_default();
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
            let saved = file.name.clone();
            match sniff_text(&file).await {
                Some((kind, text)) => (s.on_event)(ReceiverEvent::Text { id, kind, text, file }),
                None => (s.on_event)(ReceiverEvent::Saved { id, file }),
            }
            (StatusCode::CREATED, Json(json!({ "saved": saved }))).into_response()
        }
        Err(e) => {
            (s.on_event)(ReceiverEvent::Failed { id, name: name.clone(), reason: e.to_string() });
            save_error(&name, &e)
        }
    }
}

const MAX_SNIFF_BYTES: u64 = 64 * 1024;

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
