//! A tiny HTTP server on 127.0.0.1 that receives links (and, for Facebook,
//! Instagram, TikTok and X, the browser's cookies) from the browser extension.
//!
//! Safety:
//! - Listens on the loopback address only, so other machines cannot reach it.
//! - Every request needs the pairing token shown in the app's settings.
//! - Requests from web pages are refused: browsers always send their Origin,
//!   and only extension origins are accepted. No CORS headers are sent, so a
//!   page could not read a response anyway.

use crate::queue::Core;
use crate::sites::{self, Cookie};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// The extension uses the same port (`extension/background.js`).
pub const PORT: u16 = 47813;
const MAX_HEADER: usize = 16 * 1024;
const MAX_BODY: usize = 2 * 1024 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct State {
    running: AtomicBool,
    error: Mutex<Option<String>>,
}

impl State {
    pub fn running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn error(&self) -> Option<String> {
        self.error.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// Starts listening unless it already is. A port in use is reported in the UI.
pub fn start(core: Arc<Core>) {
    if core.bridge.running.swap(true, Ordering::SeqCst) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        let listener = match TcpListener::bind(("127.0.0.1", PORT)).await {
            Ok(l) => l,
            Err(e) => {
                core.bridge.running.store(false, Ordering::SeqCst);
                *core.bridge.error.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(format!("port {PORT}: {e}"));
                return;
            }
        };
        *core.bridge.error.lock().unwrap_or_else(|e| e.into_inner()) = None;
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                continue;
            };
            let core = core.clone();
            tauri::async_runtime::spawn(async move {
                let _ = tokio::time::timeout(READ_TIMEOUT, serve(core, stream)).await;
            });
        }
    });
}

struct Request {
    method: String,
    path: String,
    origin: Option<String>,
    token: Option<String>,
    body: Vec<u8>,
}

async fn read_request(stream: &mut TcpStream) -> Result<Request, u16> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    let mut header_bytes = 0;
    reader.read_line(&mut line).await.map_err(|_| 400u16)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().ok_or(400u16)?.to_string();
    let path = parts.next().ok_or(400u16)?.to_string();
    let (mut origin, mut token, mut length) = (None, None, 0usize);
    loop {
        line.clear();
        let n = reader.read_line(&mut line).await.map_err(|_| 400u16)?;
        header_bytes += n;
        if n == 0 || header_bytes > MAX_HEADER {
            return Err(400);
        }
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        let Some((name, value)) = l.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "origin" => origin = Some(value.to_string()),
            "authorization" => token = value.strip_prefix("Bearer ").map(str::to_string),
            "content-length" => length = value.parse().map_err(|_| 400u16)?,
            _ => {}
        }
    }
    if length > MAX_BODY {
        return Err(413);
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).await.map_err(|_| 400u16)?;
    Ok(Request {
        method,
        path,
        origin,
        token,
        body,
    })
}

/// Browser extensions send their own origin; web pages send theirs.
fn origin_allowed(origin: Option<&str>) -> bool {
    match origin {
        None | Some("null") => true,
        Some(o) => ["chrome-extension://", "moz-extension://", "safari-web-extension://"]
            .iter()
            .any(|p| o.starts_with(p)),
    }
}

/// Compares without stopping at the first different byte.
fn same_token(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddRequest {
    url: String,
    #[serde(default)]
    cookies: Vec<Cookie>,
    #[serde(default)]
    user_agent: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AddResponse {
    ok: bool,
    /// The site whose login was saved, if any.
    login_saved: Option<&'static str>,
}

async fn serve(core: Arc<Core>, mut stream: TcpStream) {
    let (status, body) = match read_request(&mut stream).await {
        Ok(req) => handle(&core, req),
        Err(code) => (code, error_json("bad request")),
    };
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body.as_bytes()).await;
    let _ = stream.shutdown().await;
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "ok": false, "error": message }).to_string()
}

fn handle(core: &Arc<Core>, req: Request) -> (u16, String) {
    if !origin_allowed(req.origin.as_deref()) {
        return (403, error_json("not allowed"));
    }
    let settings = core.settings();
    if !settings.bridge_enabled {
        return (403, error_json("disabled"));
    }
    let paired = settings.bridge_token.len() >= 16
        && req
            .token
            .as_deref()
            .is_some_and(|t| same_token(t, &settings.bridge_token));
    if !paired {
        return (401, error_json("wrong token"));
    }
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/ping") => (
            200,
            serde_json::json!({ "ok": true, "app": "yt-dlp-gui", "version": env!("CARGO_PKG_VERSION") })
                .to_string(),
        ),
        ("POST", "/add") => add(core, &req.body),
        _ => (404, error_json("not found")),
    }
}

fn add(core: &Arc<Core>, body: &[u8]) -> (u16, String) {
    let Ok(req) = serde_json::from_slice::<AddRequest>(body) else {
        return (400, error_json("invalid JSON"));
    };
    let url = req.url.trim();
    if url.len() > 4096 || sites::host_of(url).is_none() {
        return (400, error_json("not an http(s) link"));
    }
    let mut login_saved = None;
    if let Some(site) = sites::site_of(url) {
        if !req.cookies.is_empty() {
            if let Err(e) = core.jar.save(site, &req.cookies, req.user_agent.as_deref()) {
                return (500, error_json(&e.to_string()));
            }
            login_saved = Some(site.key());
        }
    }
    core.add_from_browser(url.to_string());
    (
        200,
        serde_json::to_string(&AddResponse {
            ok: true,
            login_saved,
        })
        .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_extensions_may_call() {
        assert!(origin_allowed(None));
        assert!(origin_allowed(Some("chrome-extension://abcdef")));
        assert!(origin_allowed(Some("moz-extension://1234-5678")));
        assert!(!origin_allowed(Some("https://evil.example")));
        assert!(!origin_allowed(Some("http://127.0.0.1:47813")));
    }

    #[test]
    fn compares_tokens() {
        assert!(same_token("abc123", "abc123"));
        assert!(!same_token("abc123", "abc124"));
        assert!(!same_token("abc", "abc123"));
        assert!(!same_token("", "x"));
    }

    async fn parse(raw: &'static [u8]) -> Result<Request, u16> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::spawn(async move {
            let mut c = TcpStream::connect(addr).await.unwrap();
            c.write_all(raw).await.unwrap();
            // End of input, so a request cut short fails instead of waiting.
            c.shutdown().await.unwrap();
            c
        });
        let (mut server, _) = listener.accept().await.unwrap();
        let req = read_request(&mut server).await;
        drop(client.await);
        req
    }

    #[tokio::test]
    async fn parses_http_requests() {
        let req = parse(
            b"POST /add HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: chrome-extension://abc\r\nAuthorization: Bearer tok123\r\nContent-Type: application/json\r\nContent-Length: 11\r\n\r\n{\"url\":\"x\"}",
        )
        .await
        .unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/add");
        assert_eq!(req.origin.as_deref(), Some("chrome-extension://abc"));
        assert_eq!(req.token.as_deref(), Some("tok123"));
        assert_eq!(req.body, b"{\"url\":\"x\"}");

        let get = parse(b"GET /ping HTTP/1.1\r\nauthorization: Bearer t\r\n\r\n").await.unwrap();
        assert_eq!((get.method.as_str(), get.body.len()), ("GET", 0));
        assert!(parse(b"POST /add HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n").await.is_err());
        assert!(parse(b"garbage").await.is_err());
    }

    #[test]
    fn reads_extension_payload() {
        let body = br#"{"url":"https://www.instagram.com/reel/C1/","userAgent":"UA",
            "cookies":[{"domain":".instagram.com","name":"sessionid","value":"v","path":"/",
            "secure":true,"httpOnly":true,"hostOnly":false,"session":false,
            "expirationDate":1900000000.1,"sameSite":"lax","storeId":"0"}]}"#;
        let req: AddRequest = serde_json::from_slice(body).unwrap();
        assert_eq!(req.cookies.len(), 1);
        assert_eq!(req.cookies[0].name, "sessionid");
        assert_eq!(req.user_agent.as_deref(), Some("UA"));
        let plain: AddRequest = serde_json::from_slice(br#"{"url":"https://youtu.be/x"}"#).unwrap();
        assert!(plain.cookies.is_empty());
    }
}
