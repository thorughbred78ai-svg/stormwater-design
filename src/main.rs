
// 全域記憶體分配器：mimalloc（Microsoft 維護，小體積、高效能；
// 可用 --no-default-features 關閉，改回系統分配器）。
#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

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



// ---- Batch A flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套尚未整合 PMTiles 單檔圖磚，明示 cannot_judge，不假造；既有圖層/格式維持原狀",
        "pmtiles_note_en": "PMTiles single-file tiles are not integrated in this package yet: declared cannot_judge, never fabricated; existing layers/formats unchanged",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/api/regulations", get(regulations))
        .route("/api/search", get(search_api))
        .route("/api/ask", post(ask));
    let addr = service_core::bind_from_env(8893);
    println!("stormwater-design listening on http://{addr}");
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}
