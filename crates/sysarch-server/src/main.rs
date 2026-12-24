use anyhow::Result;
use axum::{
    extract::{Query, State},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::{net::SocketAddr, sync::Arc};
use sysarch_core::{Database, MusicTrack, NowPlaying};
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

#[derive(Clone)]
struct AppState {
    db: Arc<Database>,
    http: reqwest::Client,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "sysarch_server=info,axum=info".into()))
        .init();

    let db = Arc::new(Database::open_default()?);
    // record activity on server start (daemon heartbeat)
    let _ = db.record_activity_today();

    // seed gitea token from settings/env if present
    if let Ok(tok) = std::env::var("SYSARCHX_GITEA_TOKEN") {
        if !tok.is_empty() {
            let p = db.get_profile()?;
            if p.gitea_token.is_empty() {
                let _ = db.set_gitea(&p.gitea_url, &tok);
                info!("Seeded gitea token from env");
            }
        }
    }

    let state = AppState { db: db.clone(), http: reqwest::Client::builder().user_agent("SysArchX/0.1").build()? };

    // background sync loops
    {
        let st = state.clone();
        tokio::spawn(async move { music_sync_loop(st).await; });
    }
    {
        let st = state.clone();
        tokio::spawn(async move { heartbeat_loop(st).await; });
    }

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/profile", get(get_profile))
        .route("/api/stats", get(get_stats))
        .route("/api/activity", get(get_activity))
        .route("/api/now", get(get_now))
        .route("/api/music/recent", get(get_music_recent))
        .route("/api/music/top", get(get_music_top))
        .route("/api/music/ingest", post(ingest_music))
        .route("/api/notes", get(get_notes).post(post_note))
        .route("/api/notes/delete", post(delete_note))
        .route("/api/tasks", get(get_tasks).post(post_task))
        .route("/api/tasks/done", post(task_done))
        .route("/api/tasks/delete", post(delete_task))
        .route("/api/diary", get(get_diary).post(post_diary))
        .route("/api/diary/delete", post(delete_diary))
        .route("/api/memories", get(get_memories).post(post_memory))
        .route("/api/context", get(get_context))
        .route("/api/gitea/repos", get(gitea_repos))
        .route("/api/gitea/commits", get(gitea_commits))
        .route("/api/gitea/issues", get(gitea_issues))
        .route("/api/gitea/create_issue", post(gitea_create_issue))
        .route("/api/gitea/close_issue", post(gitea_close_issue))
        .route("/api/gitea/sync", post(gitea_sync))
        .with_state(state)
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any));

    let port: u16 = std::env::var("SYSARCHX_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8096);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    info!("SysArchX server listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"ok": true, "service": "sysarchx-server"}))
}

async fn get_profile(State(st): State<AppState>) -> Json<serde_json::Value> {
    match st.db.get_profile() {
        Ok(p) => Json(serde_json::json!({"ok": true, "profile": p})),
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}

async fn get_stats(State(st): State<AppState>) -> Json<serde_json::Value> {
    match st.db.stats() {
        Ok(s) => Json(serde_json::json!({"ok": true, "stats": s})),
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}

#[derive(Deserialize)]
struct YearQ { year: Option<i32> }
async fn get_activity(State(st): State<AppState>, Query(q): Query<YearQ>) -> Json<serde_json::Value> {
    let year = q.year.unwrap_or_else(|| chrono::Utc::now().format("%Y").to_string().parse().unwrap_or(2026));
    match st.db.activity_map_for_year(year) {
        Ok(map) => Json(serde_json::json!({"ok": true, "year": year, "days": map})),
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}

async fn get_now(State(st): State<AppState>) -> Json<serde_json::Value> {
    let track = st.db.latest_music().ok().flatten();
    let now = track.map(|t| NowPlaying {
        title: t.title, artist: t.artist, album: t.album, cover_url: t.cover_url,
        video_id: t.video_id, played_at: t.played_at, synced: t.synced,
    }).unwrap_or_default();
    Json(serde_json::json!({"ok": true, "now": now}))
}

#[derive(Deserialize)]
struct LimitQ { limit: Option<i64> }
async fn get_music_recent(State(st): State<AppState>, Query(q): Query<LimitQ>) -> Json<serde_json::Value> {
    let limit = q.limit.unwrap_or(20).clamp(1, 200);
    match st.db.recent_music(limit) {
        Ok(items) => Json(serde_json::json!({"ok": true, "items": items})),
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
async fn get_music_top(State(st): State<AppState>, Query(q): Query<LimitQ>) -> Json<serde_json::Value> {
    let limit = q.limit.unwrap_or(10).clamp(1, 50);
    let artists = st.db.top_artists(limit).unwrap_or_default();
    let tracks = st.db.top_tracks(limit).unwrap_or_default();
    Json(serde_json::json!({"ok": true, "artists": artists, "tracks": tracks}))
}

#[derive(Deserialize)]
struct IngestBody { items: Vec<MusicTrack> }
async fn ingest_music(State(st): State<AppState>, Json(body): Json<IngestBody>) -> Json<serde_json::Value> {
    let mut n = 0i64;
    for t in &body.items {
        if st.db.upsert_music(t).is_ok() { n += 1; }
    }
    if n > 0 { let _ = st.db.record_activity_today(); }
    Json(serde_json::json!({"ok": true, "ingested": n}))
}

#[derive(Deserialize)]
struct NotesQ { q: Option<String> }
async fn get_notes(State(st): State<AppState>, Query(q): Query<NotesQ>) -> Json<serde_json::Value> {
    match st.db.list_notes(q.q.as_deref().unwrap_or("")) {
        Ok(items) => Json(serde_json::json!({"ok": true, "items": items})),
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
#[derive(Deserialize)]
struct NoteBody { id: Option<i64>, title: String, content: String, folder: Option<String>, tags: Option<String> }
async fn post_note(State(st): State<AppState>, Json(b): Json<NoteBody>) -> Json<serde_json::Value> {
    let res = st.db.upsert_note(b.id, &b.title, &b.content, b.folder.as_deref().unwrap_or(""), b.tags.as_deref().unwrap_or(""));
    match res {
        Ok(id) => { let _ = st.db.record_activity_today(); let _ = st.db.add_xp(sysarch_core::xp::note_xp()); Json(serde_json::json!({"ok": true, "id": id})) },
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
#[derive(Deserialize)] struct IdBody { id: i64 }
async fn delete_note(State(st): State<AppState>, Json(b): Json<IdBody>) -> Json<serde_json::Value> {
    match st.db.delete_note(b.id) { Ok(_) => Json(serde_json::json!({"ok": true})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}

async fn get_tasks(State(st): State<AppState>) -> Json<serde_json::Value> {
    match st.db.list_tasks() { Ok(items) => Json(serde_json::json!({"ok": true, "items": items})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}
#[derive(Deserialize)] struct TaskBody { title: String, project: Option<String>, source: Option<String>, xp_reward: Option<i64> }
async fn post_task(State(st): State<AppState>, Json(b): Json<TaskBody>) -> Json<serde_json::Value> {
    match st.db.add_task(&b.title, b.project.as_deref().unwrap_or(""), b.source.as_deref().unwrap_or("manual"), b.xp_reward.unwrap_or(15)) {
        Ok(id) => { let _ = st.db.record_activity_today(); Json(serde_json::json!({"ok": true, "id": id})) },
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
#[derive(Deserialize)] struct TaskDoneBody { id: i64, done: bool }
async fn task_done(State(st): State<AppState>, Json(b): Json<TaskDoneBody>) -> Json<serde_json::Value> {
    match st.db.set_task_done(b.id, b.done) {
        Ok(Some(xp)) => { let _ = st.db.add_xp(xp); let _ = st.db.record_activity_today(); Json(serde_json::json!({"ok": true, "xp_awarded": xp})) },
        Ok(None) => Json(serde_json::json!({"ok": true, "xp_awarded": 0})),
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
async fn delete_task(State(st): State<AppState>, Json(b): Json<IdBody>) -> Json<serde_json::Value> {
    match st.db.delete_task(b.id) { Ok(_) => Json(serde_json::json!({"ok": true})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}

#[derive(Deserialize)] struct DiaryQ { kind: Option<String> }
async fn get_diary(State(st): State<AppState>, Query(q): Query<DiaryQ>) -> Json<serde_json::Value> {
    match st.db.list_diary(q.kind.as_deref()) { Ok(items) => Json(serde_json::json!({"ok": true, "items": items})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}
#[derive(Deserialize)] struct DiaryBody { id: Option<i64>, kind: String, title: String, rating: i64, status: String, comment: String, cover: Option<String> }
async fn post_diary(State(st): State<AppState>, Json(b): Json<DiaryBody>) -> Json<serde_json::Value> {
    match st.db.upsert_diary(b.id, &b.kind, &b.title, b.rating, &b.status, &b.comment, b.cover.as_deref().unwrap_or("")) {
        Ok(id) => { let _ = st.db.record_activity_today(); let _ = st.db.add_xp(sysarch_core::xp::diary_xp()); Json(serde_json::json!({"ok": true, "id": id})) },
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
async fn delete_diary(State(st): State<AppState>, Json(b): Json<IdBody>) -> Json<serde_json::Value> {
    match st.db.delete_diary(b.id) { Ok(_) => Json(serde_json::json!({"ok": true})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}

async fn get_memories(State(st): State<AppState>) -> Json<serde_json::Value> {
    match st.db.list_memories(100) { Ok(items) => Json(serde_json::json!({"ok": true, "items": items})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}
#[derive(Deserialize)] struct MemBody { fact: String }
async fn post_memory(State(st): State<AppState>, Json(b): Json<MemBody>) -> Json<serde_json::Value> {
    match st.db.add_memory(&b.fact) { Ok(id) => Json(serde_json::json!({"ok": true, "id": id})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}

async fn get_context(State(st): State<AppState>) -> Json<serde_json::Value> {
    match st.db.context_summary() { Ok(s) => Json(serde_json::json!({"ok": true, "summary": s})), Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})) }
}

// ---------- Gitea proxy ----------
async fn gitea_cfg(st: &AppState) -> (String, String) {
    let p = st.db.get_profile().ok();
    let url = p.as_ref().map(|x| x.gitea_url.clone()).unwrap_or_else(|| "http://127.0.0.1:3000".into());
    let tok = p.as_ref().map(|x| x.gitea_token.clone()).unwrap_or_default();
    let tok = if tok.is_empty() { std::env::var("SYSARCHX_GITEA_TOKEN").unwrap_or_default() } else { tok };
    (url.trim_end_matches('/').to_string(), tok)
}

async fn gitea_repos(State(st): State<AppState>) -> Json<serde_json::Value> {
    let (url, tok) = gitea_cfg(&st).await;
    let req = st.http.get(format!("{}/api/v1/user/repos?limit=100", url));
    let req = if tok.is_empty() { req } else { req.header("Authorization", format!("token {}", tok)) };
    match req.send().await {
        Ok(r) => {
            let status = r.status();
            let v: serde_json::Value = r.json().await.unwrap_or(serde_json::json!([]));
            let repos = if let Some(arr) = v.as_array() {
                arr.iter().map(|x| serde_json::json!({
                    "name": x.get("name").and_then(|v|v.as_str()).unwrap_or(""),
                    "full_name": x.get("full_name").and_then(|v|v.as_str()).unwrap_or(""),
                    "description": x.get("description").and_then(|v|v.as_str()).unwrap_or(""),
                    "html_url": x.get("html_url").and_then(|v|v.as_str()).unwrap_or(""),
                    "clone_url": x.get("clone_url").and_then(|v|v.as_str()).unwrap_or(""),
                    "stars": x.get("stars_count").and_then(|v|v.as_i64()).unwrap_or(0),
                    "open_issues": x.get("open_issues_count").and_then(|v|v.as_i64()).unwrap_or(0),
                    "updated_at": x.get("updated_at").and_then(|v|v.as_str()).unwrap_or(""),
                    "owner": x.get("owner").and_then(|o|o.get("login")).and_then(|v|v.as_str()).unwrap_or(""),
                })).collect::<Vec<_>>()
            } else { vec![] };
            Json(serde_json::json!({"ok": status.is_success(), "status": status.as_u16(), "repos": repos}))
        }
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string(), "repos": []})),
    }
}

#[derive(Deserialize)] struct RepoQ { owner: String, repo: String, limit: Option<i64> }
async fn gitea_commits(State(st): State<AppState>, Query(q): Query<RepoQ>) -> Json<serde_json::Value> {
    let (url, tok) = gitea_cfg(&st).await;
    let limit = q.limit.unwrap_or(20);
    let req = st.http.get(format!("{}/api/v1/repos/{}/{}/commits?limit={}", url, q.owner, q.repo, limit));
    let req = if tok.is_empty() { req } else { req.header("Authorization", format!("token {}", tok)) };
    match req.send().await {
        Ok(r) => {
            let v: serde_json::Value = r.json().await.unwrap_or(serde_json::json!([]));
            let commits = if let Some(arr) = v.as_array() {
                arr.iter().map(|x| {
                    let c = x.get("commit");
                    serde_json::json!({
                        "sha": x.get("sha").and_then(|v|v.as_str()).unwrap_or(""),
                        "message": c.and_then(|c|c.get("message")).and_then(|v|v.as_str()).unwrap_or(""),
                        "author": c.and_then(|c|c.get("author")).and_then(|a|a.get("name")).and_then(|v|v.as_str()).unwrap_or(""),
                        "date": c.and_then(|c|c.get("author")).and_then(|a|a.get("date")).and_then(|v|v.as_str()).unwrap_or(""),
                        "repo": format!("{}/{}", q.owner, q.repo),
                    })
                }).collect::<Vec<_>>()
            } else { vec![] };
            Json(serde_json::json!({"ok": true, "commits": commits}))
        }
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string(), "commits": []})),
    }
}

async fn gitea_issues(State(st): State<AppState>, Query(q): Query<RepoQ>) -> Json<serde_json::Value> {
    let (url, tok) = gitea_cfg(&st).await;
    let req = st.http.get(format!("{}/api/v1/repos/{}/{}/issues?state=all&limit=50", url, q.owner, q.repo));
    let req = if tok.is_empty() { req } else { req.header("Authorization", format!("token {}", tok)) };
    match req.send().await {
        Ok(r) => {
            let v: serde_json::Value = r.json().await.unwrap_or(serde_json::json!([]));
            let issues = if let Some(arr) = v.as_array() {
                arr.iter().map(|x| serde_json::json!({
                    "number": x.get("number").and_then(|v|v.as_i64()).unwrap_or(0),
                    "title": x.get("title").and_then(|v|v.as_str()).unwrap_or(""),
                    "state": x.get("state").and_then(|v|v.as_str()).unwrap_or(""),
                    "body": x.get("body").and_then(|v|v.as_str()).unwrap_or(""),
                    "created_at": x.get("created_at").and_then(|v|v.as_str()).unwrap_or(""),
                })).collect::<Vec<_>>()
            } else { vec![] };
            Json(serde_json::json!({"ok": true, "issues": issues}))
        }
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string(), "issues": []})),
    }
}

#[derive(Deserialize)] struct CreateIssueBody { owner: String, repo: String, title: String, body: Option<String> }
async fn gitea_create_issue(State(st): State<AppState>, Json(b): Json<CreateIssueBody>) -> Json<serde_json::Value> {
    let (url, tok) = gitea_cfg(&st).await;
    let body = serde_json::json!({"title": b.title, "body": b.body.unwrap_or_default()});
    let req = st.http.post(format!("{}/api/v1/repos/{}/{}/issues", url, b.owner, b.repo)).json(&body);
    let req = if tok.is_empty() { req } else { req.header("Authorization", format!("token {}", tok)) };
    match req.send().await {
        Ok(r) => { let status = r.status().as_u16(); let v: serde_json::Value = r.json().await.unwrap_or_default(); Json(serde_json::json!({"ok": status < 300, "status": status, "issue": v})) }
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
#[derive(Deserialize)] struct CloseIssueBody { owner: String, repo: String, number: i64 }
async fn gitea_close_issue(State(st): State<AppState>, Json(b): Json<CloseIssueBody>) -> Json<serde_json::Value> {
    let (url, tok) = gitea_cfg(&st).await;
    let body = serde_json::json!({"state": "closed"});
    let req = st.http.patch(format!("{}/api/v1/repos/{}/{}/issues/{}", url, b.owner, b.repo, b.number)).json(&body);
    let req = if tok.is_empty() { req } else { req.header("Authorization", format!("token {}", tok)) };
    match req.send().await {
        Ok(r) => { let status = r.status().as_u16(); let v: serde_json::Value = r.json().await.unwrap_or_default(); Json(serde_json::json!({"ok": status < 300, "status": status, "issue": v})) }
        Err(e) => Json(serde_json::json!({"ok": false, "error": e.to_string()})),
    }
}
async fn gitea_sync(State(_st): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"ok": true, "message": "sync is on-demand via repos/commits/issues endpoints"}))
}

// ---------- Background loops ----------
async fn music_sync_loop(st: AppState) {
    // reads from the ytmusic collector output file if present
    let path = std::env::var("SYSARCHX_YTMUSIC_HISTORY").unwrap_or_else(|_| "/home/lazaro/.local/share/sysarchx/ytmusic_history.json".into());
    loop {
        if let Ok(data) = tokio::fs::read_to_string(&path).await {
            if let Ok(items) = serde_json::from_str::<Vec<MusicTrack>>(&data) {
                let mut n = 0;
                for t in items.iter().take(200) {
                    if st.db.upsert_music(t).is_ok() { n += 1; }
                }
                if n > 0 { let _ = st.db.record_activity_today(); info!("synced {} music entries from collector", n); }
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}

async fn heartbeat_loop(st: AppState) {
    loop {
        let _ = st.db.record_activity_today();
        tokio::time::sleep(std::time::Duration::from_secs(600)).await;
    }
}
