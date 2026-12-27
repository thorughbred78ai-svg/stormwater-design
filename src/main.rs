
// 全域記憶體分配器：mimalloc（Microsoft 維護，小體積、高效能；
// 可用 --no-default-features 關閉，改回系統分配器）。
#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use axum::{extract::Query, http::StatusCode, response::{Html, IntoResponse, Json}, routing::{get, post}, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::net::SocketAddr;

const INDEX: &str = include_str!("index.html");
const REGULATIONS: &str = include_str!("../data/regulations.json");

#[derive(Deserialize)]
struct SearchQ { q: Option<String> }
#[derive(Deserialize)]
struct AskReq { q: String }
#[derive(Serialize)]
struct Hit { id: String, chapter: String, article: String, title: String, chapter_name: String, score: i64, snippet: String }

fn regs() -> Vec<Value> { serde_json::from_str(REGULATIONS).unwrap_or_default() }
fn strip_html(s: &str) -> String {
    let mut out = String::new(); let mut in_tag = false;
    for c in s.chars() {
        match c { '<' => in_tag = true, '>' => { in_tag = false; out.push(' '); }, _ if !in_tag => out.push(c), _ => {} }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn search(q: &str) -> Vec<Hit> {
    let q = q.trim(); if q.is_empty() { return vec![]; }
    let ql = q.to_lowercase();
    let terms: Vec<&str> = ql.split_whitespace().collect();
    let mut hits = Vec::new();
    for r in regs() {
        let title = r["title"].as_str().unwrap_or("");
        let chapter = r["chapter"].as_str().unwrap_or("");
        let chapter_name = r["chapterName"].as_str().unwrap_or("");
        let article = r["article"].as_str().unwrap_or("");
        let keywords: Vec<&str> = r["keywords"].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
        let plain = strip_html(r["content"].as_str().unwrap_or(""));
        let mut score: i64 = 0;
        for term in &terms {
            if title.to_lowercase().contains(term) { score += 10; }
            if chapter_name.to_lowercase().contains(term) { score += 5; }
            if keywords.iter().any(|k| k.to_lowercase().contains(term)) { score += 8; }
            if plain.to_lowercase().contains(term) { score += 2; }
        }
        // whole-phrase bonus (original frontend behaviour)
        if title.contains(q) || keywords.iter().any(|k| k.contains(q)) { score += 5; }
        if score > 0 {
            let snippet: String = plain.chars().take(250).collect();
            hits.push(Hit { id: r["id"].as_str().unwrap_or("").into(), chapter: chapter.into(), article: article.into(), title: title.into(), chapter_name: chapter_name.into(), score, snippet: if plain.chars().count() > 250 { format!("{snippet}…") } else { snippet } });
        }
    }
    hits.sort_by(|a, b| b.score.cmp(&a.score));
    hits
}
async fn health() -> impl IntoResponse { Json(json!({"status":"ok","regulations":regs().len()})) }
async fn regulations() -> impl IntoResponse { ([("content-type","application/json; charset=utf-8")], REGULATIONS) }
async fn search_api(Query(p): Query<SearchQ>) -> impl IntoResponse {
    let q = p.q.unwrap_or_default(); let hits = search(&q);
    Json(json!({"q":q,"count":hits.len(),"hits":hits}))
}
async fn ask(Json(req): Json<AskReq>) -> impl IntoResponse {
    if req.q.trim().is_empty() { return (StatusCode::BAD_REQUEST, Json(json!({"error":"q required"}))).into_response(); }
    let hits = search(&req.q);
    Json(json!({"q":req.q,"count":hits.len(),"hits":hits,"note":"本地規範檢索，非 AI 生成；規範內容僅供查詢參考，設計應以主管機關最新公告為準。"})).into_response()
}

// systemd socket activation + idle auto-exit (no extra dependencies).
static LAST_ACTIVITY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn idle_now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

async fn track_activity(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    next.run(req).await
}

fn spawn_idle_exit() {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    let timeout: u64 = std::env::var("IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    if timeout == 0 {
        return;
    }
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(timeout.min(5).max(1)));
        let last = LAST_ACTIVITY.load(std::sync::atomic::Ordering::Relaxed);
        if idle_now_secs().saturating_sub(last) >= timeout {
            println!("idle timeout ({timeout}s) reached, exiting");
            std::process::exit(0);
        }
    });
}

async fn make_listener(addr: &str) -> std::io::Result<tokio::net::TcpListener> {
    // systemd socket activation is Unix-only; on other platforms (e.g.
    // Windows CI) always bind the address ourselves.
    #[cfg(unix)]
    {
        let listen_fds: i32 = std::env::var("LISTEN_FDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if listen_fds >= 1 {
            use std::os::unix::io::FromRawFd;
            // SAFETY: systemd socket activation passes the listening socket as fd 3.
            let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
            std_listener.set_nonblocking(true)?;
            return tokio::net::TcpListener::from_std(std_listener);
        }
    }
    tokio::net::TcpListener::bind(&addr).await
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/api/regulations", get(regulations))
        .route("/api/search", get(search_api))
        .route("/api/ask", post(ask));
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| format!("127.0.0.1:{}", std::env::var("PORT").ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(8893)));
    println!("stormwater-design listening on http://{addr}");
    let listener = match make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    spawn_idle_exit();
    let app = app.layer(axum::middleware::from_fn(track_activity));
    if let Err(e) = axum::serve(listener, app).await { eprintln!("error: server failed: {e}"); std::process::exit(1); }
}
