use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Vec2};
use sysarch_core::{
    all_themes, Database, DiaryEntry, Note, NowPlaying, Task, ThemeId,
};
use sysarch_core::theme::{is_unlocked, unlock_progress};
use sysarch_core::theme::ParticleKind;

use crate::ui::{apply_theme, badge, card_frame, draw_nav_icon, muted, paint_contribution_graph, section_title, soft_frame, Palette, Tab};

pub struct SysArchXApp {
    db: Arc<Database>,
    tab: Tab,
    palette: Palette,
    theme_id: ThemeId,
    animations_enabled: bool,

    // profile/cache
    profile_name: String,
    xp: i64,
    level: i64,
    streak: i64,
    longest_streak: i64,
    selected_theme: String,

    // inicio
    capture_text: String,
    now_playing: NowPlaying,
    last_now_poll: Instant,
    activity_year: i32,
    activity_days: HashMap<String, i64>,
    stats_active_days: i64,
    stats_done_tasks: i64,

    // notas
    notes: Vec<Note>,
    note_query: String,
    selected_note: Option<i64>,
    note_title: String,
    note_content: String,
    note_folder: String,
    note_tags: String,
    note_status: String,

    // projetos/tarefas/gitea
    tasks: Vec<Task>,
    new_task: String,
    task_project: String,
    repos: Vec<serde_json::Value>,
    commits: Vec<serde_json::Value>,
    issues: Vec<serde_json::Value>,
    selected_repo_owner: String,
    selected_repo_name: String,
    gitea_status: String,
    new_issue_title: String,
    new_issue_body: String,
    project_tab: ProjectTab,
    // git course
    course_module: usize,
    course_lesson: usize,
    lab_input: String,
    lab_output: String,
    lab_cwd: std::path::PathBuf,

    // diario
    diary_entries: Vec<DiaryEntry>,
    diary_filter: String,
    diary_kind: String,
    diary_title: String,
    diary_rating: i64,
    diary_status: String,
    diary_comment: String,

    // studio
    ascii_source: Option<image::DynamicImage>,
    ascii_output: String,
    ascii_width: u32,
    ascii_contrast: f32,
    ascii_invert: bool,
    ascii_color: bool,
    pixel_canvas: PixelCanvas,
    ascii_title: String,
    art_status: String,

    // explorar
    explore_category: String,
    explore_status: String,

    // mapa
    map_zoom: f32,
    map_pan: Vec2,

    // assistente
    chat_input: String,
    chat_messages: Vec<(String, String)>, // role, content
    chat_loading: bool,
    chat_error: String,
    openrouter_key_input: String,
    openrouter_model_input: String,
    model_query: String,
    models: Vec<sysarch_core::OpenRouterModel>,
    models_status: String,
    show_model_picker: bool,
    chat_rx: Option<std::sync::mpsc::Receiver<ChatEvent>>,
    pending_send: bool,

    // recap
    recap_year: i32,
    top_tracks: Vec<(String, String, i64)>,
    top_artists: Vec<(String, i64)>,
    art_gallery: Vec<sysarch_core::ArtPiece>,

    // particles
    particles: Vec<Particle>,
    last_frame: Instant,

    // misc
    status_line: String,
    server_base: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProjectTab { Repos, CursoGit, Tarefas }

#[derive(Clone)]
struct Particle {
    x: f32, y: f32, vx: f32, vy: f32, size: f32, alpha: f32, life: f32, rot: f32,
}

enum ChatEvent { Token(String), Done(String), Error(String) }

impl SysArchXApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let db = Arc::new(Database::open_default().expect("db"));
        let profile = db.get_profile().unwrap_or_default();
        let theme_id = ThemeId::from_key(&profile.selected_theme);
        let def = all_themes().into_iter().find(|t| t.id == theme_id).unwrap_or_else(|| all_themes()[0].clone());
        let palette = Palette::from_theme(&def);
        let year = chrono::Utc::now().format("%Y").to_string().parse().unwrap_or(2026);

        let mut app = Self {
            db: db.clone(),
            tab: Tab::Inicio,
            palette,
            theme_id,
            animations_enabled: true,
            profile_name: profile.name.clone(),
            xp: profile.xp,
            level: profile.level,
            streak: profile.current_streak,
            longest_streak: profile.longest_streak,
            selected_theme: profile.selected_theme.clone(),
            capture_text: String::new(),
            now_playing: NowPlaying::default(),
            last_now_poll: Instant::now() - Duration::from_secs(100),
            activity_year: year,
            activity_days: HashMap::new(),
            stats_active_days: 0,
            stats_done_tasks: 0,
            notes: Vec::new(),
            note_query: String::new(),
            selected_note: None,
            note_title: String::new(),
            note_content: String::new(),
            note_folder: String::new(),
            note_tags: String::new(),
            note_status: String::new(),
            tasks: Vec::new(),
            new_task: String::new(),
            task_project: String::new(),
            repos: Vec::new(),
            commits: Vec::new(),
            issues: Vec::new(),
            selected_repo_owner: String::new(),
            selected_repo_name: String::new(),
            gitea_status: String::new(),
            new_issue_title: String::new(),
            new_issue_body: String::new(),
            project_tab: ProjectTab::Repos,
            course_module: 0,
            course_lesson: 0,
            lab_input: String::new(),
            lab_output: String::from("Laboratório pronto. Digite um comando git abaixo (ex: git init).\n"),
            lab_cwd: std::env::temp_dir().join("sysarchx-git-lab"),
            diary_entries: Vec::new(),
            diary_filter: "todos".into(),
            diary_kind: "jogo".into(),
            diary_title: String::new(),
            diary_rating: 7,
            diary_status: "concluido".into(),
            diary_comment: String::new(),
            ascii_source: None,
            ascii_output: String::new(),
            ascii_width: 100,
            ascii_contrast: 1.0,
            ascii_invert: false,
            ascii_color: false,
            pixel_canvas: PixelCanvas::new(32, 32),
            ascii_title: "arte-ascii".into(),
            art_status: String::new(),
            explore_category: "distros".into(),
            explore_status: String::new(),
            map_zoom: 1.0,
            map_pan: Vec2::ZERO,
            chat_input: String::new(),
            chat_messages: Vec::new(),
            chat_loading: false,
            chat_error: String::new(),
            openrouter_key_input: profile.openrouter_key.clone(),
            openrouter_model_input: profile.openrouter_model.clone(),
            model_query: "free".into(),
            models: Vec::new(),
            models_status: String::new(),
            show_model_picker: false,
            chat_rx: None,
            pending_send: false,
            recap_year: year,
            top_tracks: Vec::new(),
            top_artists: Vec::new(),
            art_gallery: Vec::new(),
            particles: Vec::new(),
            last_frame: Instant::now(),
            status_line: String::new(),
            server_base: std::env::var("SYSARCHX_SERVER").unwrap_or_else(|_| "http://127.0.0.1:8096".into()),
        };
        app.refresh_all();
        app.ensure_lab();
        app
    }

    fn refresh_all(&mut self) {
        if let Ok(p) = self.db.get_profile() {
            self.profile_name = p.name.clone();
            self.xp = p.xp; self.level = p.level; self.streak = p.current_streak; self.longest_streak = p.longest_streak;
            self.selected_theme = p.selected_theme.clone();
            if self.openrouter_key_input.is_empty() { self.openrouter_key_input = p.openrouter_key; }
            if self.openrouter_model_input.is_empty() { self.openrouter_model_input = p.openrouter_model; }
        }
        let _ = self.db.record_activity_today();
        if let Ok(s) = self.db.stats() { self.stats_active_days = s.active_days; self.stats_done_tasks = s.total_tasks_done; }
        if let Ok(days) = self.db.activity_map_for_year(self.activity_year) { self.activity_days = days; }
        if let Ok(notes) = self.db.list_notes(&self.note_query) { self.notes = notes; }
        if let Ok(tasks) = self.db.list_tasks() { self.tasks = tasks; }
        if let Ok(d) = self.db.list_diary(Some(&self.diary_filter)) { self.diary_entries = d; }
        if let Ok(mem) = self.db.list_memories(100) { let _ = mem; }
        if let Ok(arts) = self.db.list_art(50) { self.art_gallery = arts; }
        if let Ok(t) = self.db.top_tracks(10) { self.top_tracks = t; }
        if let Ok(a) = self.db.top_artists(10) { self.top_artists = a; }
        if let Ok(Some(m)) = self.db.latest_music() {
            self.now_playing = NowPlaying { title:m.title, artist:m.artist, album:m.album, cover_url:m.cover_url, video_id:m.video_id, played_at:m.played_at, synced:m.synced };
        }
        self.refresh_chat_from_db();
    }

    fn refresh_chat_from_db(&mut self) {
        if let Ok(msgs) = self.db.list_chat(200) {
            self.chat_messages = msgs.into_iter().map(|m| (m.role, m.content)).collect();
        }
    }

    fn apply_current_theme(&mut self, ctx: &egui::Context) {
        let def = all_themes().into_iter().find(|t| t.id == self.theme_id).unwrap_or_else(|| all_themes()[0].clone());
        self.palette = Palette::from_theme(&def);
        apply_theme(ctx, self.palette);
    }

    fn ensure_lab(&mut self) {
        if !self.lab_cwd.exists() {
            let _ = std::fs::create_dir_all(&self.lab_cwd);
        }
    }

    fn poll_chat(&mut self) {
        let mut done: Option<String> = None;
        let mut err: Option<String> = None;
        if let Some(rx) = &self.chat_rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    ChatEvent::Token(tok) => {
                        if let Some(last) = self.chat_messages.last_mut() {
                            if last.0 == "assistant" { last.1.push_str(&tok); }
                        }
                    }
                    ChatEvent::Done(full) => { done = Some(full); }
                    ChatEvent::Error(e) => { err = Some(e); }
                }
            }
        }
        if let Some(full) = done {
            self.chat_loading = false;
            self.chat_rx = None;
            let _ = self.db.add_chat("assistant", &full);
            // auto-extract memories: very simple heuristic
            self.extract_memories(&full);
        }
        if let Some(e) = err {
            self.chat_loading = false;
            self.chat_rx = None;
            self.chat_error = e.clone();
            if let Some(last) = self.chat_messages.last_mut() {
                if last.0 == "assistant" && last.1.trim().is_empty() { last.1 = format!("Erro: {}", e); }
            }
            let _ = self.db.add_chat("assistant", &format!("Erro: {}", e));
        }
    }

    fn extract_memories(&self, assistant_text: &str) {
        // store a compact memory when assistant echoes user facts is unreliable;
        // instead we store key facts from user messages periodically (handled on send).
        let _ = assistant_text;
    }

    fn maybe_store_user_memory(&self, text: &str) {
        let lower = text.to_lowercase();
        let triggers = ["meu nome", "eu gosto", "eu uso", "eu trabalho", "prefiro", "moro", "me chamo", "sou ", "minha "];
        if triggers.iter().any(|t| lower.contains(t)) {
            let fact = text.trim();
            if fact.len() >= 6 && fact.len() <= 240 {
                let _ = self.db.add_memory(fact);
            }
        }
    }

    fn send_chat(&mut self) {
        let text = self.chat_input.trim().to_string();
        if text.is_empty() || self.chat_loading { return; }
        let key = self.openrouter_key_input.trim().to_string();
        let model = self.openrouter_model_input.trim().to_string();
        if key.is_empty() { self.chat_error = "Cole sua chave OpenRouter (sk-or-v1-...)".into(); return; }
        if model.is_empty() { self.chat_error = "Selecione ou digite um modelo OpenRouter.".into(); return; }

        let _ = self.db.set_openrouter(&key, &model);
        let _ = self.db.add_chat("user", &text);
        self.maybe_store_user_memory(&text);
        self.chat_messages.push(("user".into(), text.clone()));
        self.chat_messages.push(("assistant".into(), String::new()));
        self.chat_input.clear();
        self.chat_loading = true;
        self.chat_error.clear();

        // build context
        let context = self.db.context_summary().unwrap_or_default();
        let profile = self.db.get_profile().ok();
        let mut sys = String::from("Você é o Assistente do SysArchX, um assistente pessoal técnico e direto. Responda em português quando o usuário falar português. Seja útil, claro e objetivo. Use o contexto fornecido sobre o usuário/projetos/músicas/notas para personalizar respostas. Se não souber algo, diga claramente.\n\nCONTEXTO DO USUÁRIO:\n");
        sys.push_str(&context);
        if let Some(p) = profile {
            sys.push_str(&format!("\nModelo atual: {}\n", p.openrouter_model));
        }
        // include recent chat history (last 20 messages) excluding the empty assistant placeholder
        let mut msgs: Vec<serde_json::Value> = Vec::new();
        msgs.push(serde_json::json!({"role":"system","content": sys}));
        let hist = self.db.list_chat(40).unwrap_or_default();
        let start = hist.len().saturating_sub(20);
        for m in hist.iter().skip(start) {
            if m.role == "user" || m.role == "assistant" {
                msgs.push(serde_json::json!({"role": m.role, "content": m.content}));
            }
        }
        // ensure last is the user message we just added
        if msgs.last().and_then(|v| v.get("role")).and_then(|r| r.as_str()) != Some("user") {
            msgs.push(serde_json::json!({"role":"user","content": text}));
        }

        let (tx, rx) = std::sync::mpsc::channel::<ChatEvent>();
        self.chat_rx = Some(rx);
        std::thread::spawn(move || {
            let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(120)).build();
            let client = match client { Ok(c) => c, Err(e) => { let _ = tx.send(ChatEvent::Error(e.to_string())); return; } };
            let body = serde_json::json!({
                "model": model,
                "messages": msgs,
                "stream": true
            });
            let resp = client.post("https://openrouter.ai/api/v1/chat/completions")
                .header("Authorization", format!("Bearer {}", key))
                .header("Content-Type", "application/json")
                .header("HTTP-Referer", "https://sysarchx.local")
                .header("X-Title", "SysArchX")
                .json(&body)
                .send();
            let mut resp = match resp { Ok(r) => r, Err(e) => { let _ = tx.send(ChatEvent::Error(format!("Falha de rede: {}", e))); return; } };
            let status = resp.status();
            if !status.is_success() {
                let txt = resp.text().unwrap_or_default();
                let _ = tx.send(ChatEvent::Error(format!("HTTP {}: {}", status.as_u16(), txt.chars().take(500).collect::<String>())));
                return;
            }
            use std::io::BufRead;
            let mut reader = std::io::BufReader::new(resp);
            let mut line = String::new();
            let mut full = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        let l = line.trim_end_matches(['\n','\r']).trim();
                        if l.is_empty() || !l.starts_with("data:") { continue; }
                        let data = l.trim_start_matches("data:").trim();
                        if data == "[DONE]" { break; }
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
                            if let Some(delta) = v.pointer("/choices/0/delta/content").and_then(|x| x.as_str()) {
                                full.push_str(delta);
                                let _ = tx.send(ChatEvent::Token(delta.to_string()));
                            } else if let Some(msg) = v.pointer("/choices/0/message/content").and_then(|x| x.as_str()) {
                                if full.is_empty() { full.push_str(msg); let _ = tx.send(ChatEvent::Token(msg.to_string())); }
                            }
                            // error in stream
                            if let Some(err) = v.get("error") {
                                let _ = tx.send(ChatEvent::Error(err.to_string()));
                                return;
                            }
                        }
                    }
                    Err(e) => { let _ = tx.send(ChatEvent::Error(format!("Stream error: {}", e))); return; }
                }
            }
            let _ = tx.send(ChatEvent::Done(full));
        });
    }

    fn fetch_models(&mut self) {
        self.models_status = "Buscando modelos no OpenRouter...".into();
        let key = self.openrouter_key_input.trim().to_string();
        let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<sysarch_core::OpenRouterModel>, String>>();
        std::thread::spawn(move || {
            let client = match reqwest::blocking::Client::builder().timeout(Duration::from_secs(30)).user_agent("SysArchX/0.1").build() {
                Ok(c) => c, Err(e) => { let _ = tx.send(Err(e.to_string())); return; }
            };
            let mut req = client.get("https://openrouter.ai/api/v1/models");
            if !key.is_empty() { req = req.header("Authorization", format!("Bearer {}", key)); }
            let resp = req.send();
            match resp {
                Ok(r) => {
                    let status = r.status();
                    let text = r.text().unwrap_or_default();
                    if !status.is_success() { let _ = tx.send(Err(format!("HTTP {}: {}", status.as_u16(), text.chars().take(300).collect::<String>()))); return; }
                    let v: serde_json::Value = match serde_json::from_str(&text) { Ok(v)=>v, Err(e)=>{ let _ = tx.send(Err(e.to_string())); return; } };
                    let mut out = Vec::new();
                    if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                        for m in arr {
                            let id = m.get("id").and_then(|x|x.as_str()).unwrap_or("").to_string();
                            if id.is_empty() { continue; }
                            let name = m.get("name").and_then(|x|x.as_str()).unwrap_or(&id).to_string();
                            let ctx = m.get("context_length").and_then(|x|x.as_i64());
                            let pricing = m.get("pricing");
                            let prompt = pricing.and_then(|p|p.get("prompt")).and_then(|x|x.as_str()).unwrap_or("?").to_string();
                            let completion = pricing.and_then(|p|p.get("completion")).and_then(|x|x.as_str()).unwrap_or("?").to_string();
                            let is_free = id.ends_with(":free") || (prompt == "0" && completion == "0");
                            out.push(sysarch_core::OpenRouterModel { id, name, context_length: ctx, is_free, prompt_price: prompt, completion_price: completion });
                        }
                    }
                    out.sort_by(|a,b| b.is_free.cmp(&a.is_free).then(a.id.cmp(&b.id)));
                    let _ = tx.send(Ok(out));
                }
                Err(e) => { let _ = tx.send(Err(e.to_string())); }
            }
        });
        // blocky wait in a tiny polling thread to keep UI simple
        let (tx2, rx2) = std::sync::mpsc::channel::<Result<Vec<sysarch_core::OpenRouterModel>, String>>();
        std::thread::spawn(move || { if let Ok(r) = rx.recv_timeout(Duration::from_secs(35)) { let _ = tx2.send(r); } else { let _ = tx2.send(Err("timeout".into())); } });
        // store receiver in status via busy wait pattern simplified: just try_recv later; but easier do blocking with short timeout
        // We'll use a simpler approach: poll once now with small sleep loop
        let start = Instant::now();
        loop {
            if let Ok(r) = rx2.try_recv() {
                match r {
                    Ok(models) => { self.models_status = format!("{} modelos carregados.", models.len()); self.models = models; }
                    Err(e) => { self.models_status = format!("Erro ao buscar modelos: {}", e); }
                }
                break;
            }
            if start.elapsed() > Duration::from_secs(35) { self.models_status = "Timeout ao buscar modelos.".into(); break; }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl eframe::App for SysArchXApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_chat();
        self.apply_current_theme(ctx);

        // periodic now-playing refresh (from local server/db)
        if self.last_now_poll.elapsed() > Duration::from_secs(10) {
            self.last_now_poll = Instant::now();
            if let Ok(Some(m)) = self.db.latest_music() {
                self.now_playing = NowPlaying { title:m.title, artist:m.artist, album:m.album, cover_url:m.cover_url, video_id:m.video_id, played_at:m.played_at, synced:m.synced };
            }
            // also refresh profile stats lightly
            if let Ok(p) = self.db.get_profile() { self.xp = p.xp; self.level = p.level; self.streak = p.current_streak; self.longest_streak = p.longest_streak; }
        }

        let p = self.palette;
        // background particles
        self.paint_particles(ctx, p);

        let width = ctx.screen_rect().width();
        let is_narrow = width < 700.0;

        egui::TopBottomPanel::top("top_bar").frame(egui::Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.border)).inner_margin(Margin::symmetric(16, 10))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                // logo mark
                let (r, _) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(8), p.accent.linear_multiply(0.2));
                ui.painter().rect_stroke(r, CornerRadius::same(8), Stroke::new(1.0, p.accent), StrokeKind::Inside);
                ui.painter().rect_filled(Rect::from_center_size(r.center(), Vec2::new(10.0, 10.0)), CornerRadius::same(3), p.accent);
                ui.label(RichText::new("SysArchX").size(16.0).color(p.text).strong());
                ui.add_space(8.0);
                badge(ui, &format!("Nível {}", self.level), p.accent.linear_multiply(0.2), p.accent2);
                ui.add_space(4.0);
                badge(ui, &format!("{} XP", self.xp), p.surface2, p.text_muted);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("Sequência: {} dias", self.streak)).size(12.5).color(p.text_muted));
                    ui.add_space(8.0);
                    badge(ui, "Sincronizado", p.green.linear_multiply(0.18), p.green);
                });
            });
        });

        if is_narrow {
            egui::TopBottomPanel::bottom("bottom_nav").frame(egui::Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.border)).inner_margin(Margin::symmetric(6, 6))).show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for tab in Tab::all() {
                        let active = self.tab == *tab;
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(58.0, 44.0), Sense::click());
                        if resp.clicked() { self.tab = *tab; }
                        let fg = if active { p.accent } else { p.text_muted };
                        if active {
                            ui.painter().rect_filled(rect, CornerRadius::same(8), p.accent.linear_multiply(0.15));
                        }
                        let icon_rect = Rect::from_center_size(Pos2::new(rect.center().x, rect.center().y - 6.0), Vec2::new(18.0, 18.0));
                        draw_nav_icon(ui, icon_rect, *tab, fg);
                        ui.painter().text(Pos2::new(rect.center().x, rect.center().y + 12.0), egui::Align2::CENTER_CENTER, tab.label(), FontId::proportional(9.0), fg);
                    }
                });
            });
        } else {
            egui::SidePanel::left("side_nav").exact_width(220.0).frame(egui::Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.border)).inner_margin(Margin::symmetric(10, 14))).show(ctx, |ui| {
                ui.label(RichText::new("NAVEGAÇÃO").size(11.0).color(p.text_muted));
                ui.add_space(8.0);
                for tab in Tab::all() {
                    let active = self.tab == *tab;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
                    if resp.clicked() { self.tab = *tab; }
                    let bg = if active { p.accent.linear_multiply(0.18) } else if resp.hovered() { p.surface2 } else { Color32::TRANSPARENT };
                    ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
                    if active {
                        ui.painter().rect_filled(Rect::from_min_size(Pos2::new(rect.left(), rect.top()+7.0), Vec2::new(3.0, rect.height()-14.0)), CornerRadius::same(2), p.accent);
                    }
                    let icon_rect = Rect::from_center_size(Pos2::new(rect.left() + 22.0, rect.center().y), Vec2::new(18.0, 18.0));
                    let fg = if active { p.accent } else { p.text_muted };
                    draw_nav_icon(ui, icon_rect, *tab, fg);
                    ui.painter().text(Pos2::new(rect.left() + 42.0, rect.center().y), egui::Align2::LEFT_CENTER, tab.label(), FontId::proportional(14.0), if active { p.text } else { p.text_muted });
                }
                ui.add_space(20.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(RichText::new(&self.profile_name).size(13.0).color(p.text));
                ui.label(RichText::new(format!("Nível {} • {} XP", self.level, self.xp)).size(11.0).color(p.text_muted));
            });
        }

        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::same(16))).show(ctx, |ui| {
            ScrollArea::vertical().auto_shrink([false,false]).show(ui, |ui| {
                match self.tab {
                    Tab::Inicio => self.tab_inicio(ui),
                    Tab::Notas => self.tab_notas(ui),
                    Tab::Projetos => self.tab_projetos(ui),
                    Tab::Diario => self.tab_diario(ui),
                    Tab::Estudio => self.tab_estudio(ui),
                    Tab::Explorar => self.tab_explorar(ui),
                    Tab::Mapa => self.tab_mapa(ui),
                    Tab::Temas => self.tab_temas(ui),
                    Tab::Assistente => self.tab_assistente(ui),
                    Tab::Recap => self.tab_recap(ui),
                }
            });
        });

        // gentle repaint for animations
        let has_anim = self.animations_enabled && matches!(all_themes().into_iter().find(|t| t.id==self.theme_id).map(|t| t.particles).unwrap_or(ParticleKind::None), ParticleKind::Snow|ParticleKind::Embers|ParticleKind::Aurora|ParticleKind::MatrixRain);
        if has_anim || self.chat_loading {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
    }
}

impl SysArchXApp {
    fn tab_inicio(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Inicio").color(p.text));
        });
        ui.add_space(8.0);

        // Now Playing card
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Ouvindo Agora").size(13.0).color(p.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.now_playing.synced || !self.now_playing.title.is_empty() {
                        badge(ui, "Sincronizado", p.green.linear_multiply(0.18), p.green);
                    } else {
                        badge(ui, "Aguardando", p.surface2, p.text_muted);
                    }
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                // cover placeholder
                let (rect, _) = ui.allocate_exact_size(Vec2::new(56.0, 56.0), Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(8), p.surface2);
                ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, p.border), StrokeKind::Inside);
                // draw music note icon
                let c = rect.center();
                ui.painter().circle_stroke(Pos2::new(c.x-4.0, c.y+6.0), 4.0, Stroke::new(1.5, p.accent));
                ui.painter().line_segment([Pos2::new(c.x, c.y+6.0), Pos2::new(c.x, c.y-8.0)], Stroke::new(1.5, p.accent));
                ui.painter().line_segment([Pos2::new(c.x, c.y-8.0), Pos2::new(c.x+8.0, c.y-5.0)], Stroke::new(1.5, p.accent));
                ui.vertical(|ui| {
                    let title = if self.now_playing.title.is_empty() { "Nenhuma faixa recente" } else { &self.now_playing.title };
                    let artist = if self.now_playing.artist.is_empty() { "Conecte o coletor YouTube Music na VPS" } else { &self.now_playing.artist };
                    ui.label(RichText::new(title).size(16.0).color(p.text).strong());
                    ui.label(RichText::new(artist).size(13.0).color(p.text_muted));
                    if !self.now_playing.album.is_empty() {
                        ui.label(RichText::new(&self.now_playing.album).size(11.5).color(p.text_muted));
                    }
                });
            });
        });

        ui.add_space(12.0);

        // Quick capture
        card_frame(p).show(ui, |ui| {
            section_title(ui, "Captura Rápida", p);
            ui.add_space(4.0);
            muted(ui, "Salve uma nota, ideia ou tarefa instantaneamente.", p);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::singleline(&mut self.capture_text).hint_text("Digite e pressione Enter...").desired_width(ui.available_width() - 90.0));
                let submit = ui.button("Salvar").clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                if submit {
                    let text = self.capture_text.trim().to_string();
                    if !text.is_empty() {
                        if text.to_lowercase().starts_with("tarefa:") || text.to_lowercase().starts_with("todo:") {
                            let title = text.splitn(2, ':').nth(1).unwrap_or(&text).trim();
                            let _ = self.db.add_task(title, "", "captura", 15);
                            self.status_line = "Tarefa criada.".into();
                        } else {
                            let title = if text.len() > 48 { format!("{}...", &text[..48]) } else { text.clone() };
                            let _ = self.db.upsert_note(None, &title, &text, "Capturas", "inbox");
                            let _ = self.db.add_xp(sysarch_core::xp::note_xp());
                            self.status_line = "Nota salva.".into();
                        }
                        let _ = self.db.record_activity_today();
                        self.capture_text.clear();
                        self.refresh_all();
                    }
                }
            });
        });

        ui.add_space(12.0);

        // Contribution graph
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "Frequência Anual", p);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(">").clicked() { self.activity_year += 1; if let Ok(days)=self.db.activity_map_for_year(self.activity_year){ self.activity_days=days; } }
                    ui.label(RichText::new(format!("{}", self.activity_year)).size(12.0).color(p.text_muted));
                    if ui.small_button("<").clicked() { self.activity_year -= 1; if let Ok(days)=self.db.activity_map_for_year(self.activity_year){ self.activity_days=days; } }
                });
            });
            ui.add_space(4.0);
            muted(ui, "Dias de uso e registros no SysArchX (separado do Gitea).", p);
            ui.add_space(8.0);
            paint_contribution_graph(ui, &self.activity_days, self.activity_year, p);
        });

        ui.add_space(12.0);

        // Stats cards
        ui.horizontal_wrapped(|ui| {
            let cards = [
                ("Dias Ativos", format!("{}", self.stats_active_days)),
                ("Sequência Atual", format!("{} dias", self.streak)),
                ("Maior Sequência", format!("{} dias", self.longest_streak)),
                ("Nível & XP", format!("Nv {} • {} XP", self.level, self.xp)),
            ];
            for (label, value) in cards {
                let w = ((ui.available_width() - 12.0) / 2.0).max(160.0).min(260.0);
                ui.allocate_ui(Vec2::new(w, 78.0), |ui| {
                    card_frame(p).show(ui, |ui| {
                        ui.label(RichText::new(label).size(12.0).color(p.text_muted));
                        ui.add_space(4.0);
                        ui.label(RichText::new(value).size(22.0).color(p.text).strong());
                    });
                });
            }
        });
    }

    fn tab_notas(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Notas").color(p.text));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.note_query).hint_text("Buscar notas...").desired_width(260.0));
            if ui.button("Buscar").clicked() { if let Ok(n)=self.db.list_notes(&self.note_query) { self.notes=n; } }
            if ui.button("Nova nota").clicked() {
                self.selected_note = None; self.note_title.clear(); self.note_content.clear(); self.note_folder.clear(); self.note_tags.clear(); self.note_status="Nova nota".into();
            }
        });
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            let list_w = (ui.available_width() * 0.35).clamp(180.0, 320.0);
            ui.allocate_ui_with_layout(Vec2::new(list_w, ui.available_height().max(400.0)), egui::Layout::top_down(egui::Align::Min), |ui| {
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Lista", p);
                    ui.add_space(6.0);
                    ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                        let notes = self.notes.clone();
                        for n in &notes {
                            let active = self.selected_note == Some(n.id);
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::click());
                            let bg = if active { p.accent.linear_multiply(0.18) } else if resp.hovered() { p.surface2 } else { Color32::TRANSPARENT };
                            ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
                            ui.painter().text(Pos2::new(rect.left()+8.0, rect.top()+8.0), egui::Align2::LEFT_TOP, &n.title, FontId::proportional(13.0), p.text);
                            let meta = format!("{}  {}", n.folder, n.updated_at.get(..10).unwrap_or(""));
                            ui.painter().text(Pos2::new(rect.left()+8.0, rect.top()+28.0), egui::Align2::LEFT_TOP, meta, FontId::proportional(10.5), p.text_muted);
                            if resp.clicked() {
                                self.selected_note = Some(n.id);
                                self.note_title = n.title.clone();
                                self.note_content = n.content.clone();
                                self.note_folder = n.folder.clone();
                                self.note_tags = n.tags.clone();
                                self.note_status = "Editando".into();
                            }
                        }
                    });
                });
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Editor Markdown", p);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Título").color(p.text_muted));
                        ui.add(egui::TextEdit::singleline(&mut self.note_title).desired_width(220.0));
                        ui.label(RichText::new("Pasta").color(p.text_muted));
                        ui.add(egui::TextEdit::singleline(&mut self.note_folder).desired_width(120.0));
                        ui.label(RichText::new("Tags").color(p.text_muted));
                        ui.add(egui::TextEdit::singleline(&mut self.note_tags).desired_width(120.0));
                    });
                    ui.add_space(6.0);
                    ui.add(egui::TextEdit::multiline(&mut self.note_content).desired_rows(18).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("Escreva em Markdown... Use [[Título]] para links internos e - [ ] para checklists."));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Salvar").clicked() {
                            let title = if self.note_title.trim().is_empty() { "Sem título".into() } else { self.note_title.trim().to_string() };
                            match self.db.upsert_note(self.selected_note, &title, &self.note_content, &self.note_folder, &self.note_tags) {
                                Ok(id) => { self.selected_note = Some(id); self.note_status = "Nota salva.".into(); let _ = self.db.record_activity_today(); let _ = self.db.add_xp(sysarch_core::xp::note_xp()); self.refresh_all(); }
                                Err(e) => { self.note_status = format!("Erro: {}", e); }
                            }
                        }
                        if ui.button("Excluir").clicked() {
                            if let Some(id) = self.selected_note { let _ = self.db.delete_note(id); self.selected_note=None; self.note_title.clear(); self.note_content.clear(); self.refresh_all(); self.note_status="Nota excluída.".into(); }
                        }
                        if ui.button("Inserir checklist").clicked() { self.note_content.push_str("\n- [ ] Item\n"); }
                        ui.label(RichText::new(&self.note_status).size(11.5).color(p.text_muted));
                    });
                });

                ui.add_space(8.0);
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Pré-visualização", p);
                    ui.add_space(6.0);
                    ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        render_markdown_preview(ui, &self.note_content, p);
                    });
                });
            });
        });
    }

    fn tab_projetos(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Projetos").color(p.text));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.selectable_label(self.project_tab == ProjectTab::Repos, "Gitea / Repositórios").clicked() { self.project_tab = ProjectTab::Repos; }
            if ui.selectable_label(self.project_tab == ProjectTab::CursoGit, "Curso Git").clicked() { self.project_tab = ProjectTab::CursoGit; }
            if ui.selectable_label(self.project_tab == ProjectTab::Tarefas, "Tarefas").clicked() { self.project_tab = ProjectTab::Tarefas; }
        });
        ui.add_space(8.0);
        match self.project_tab {
            ProjectTab::Repos => self.tab_projetos_repos(ui),
            ProjectTab::CursoGit => self.tab_curso_git(ui),
            ProjectTab::Tarefas => self.tab_tarefas(ui),
        }
    }

    fn tab_projetos_repos(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "Gitea local (VPS)", p);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Atualizar").clicked() { self.fetch_gitea_repos(); }
                });
            });
            muted(ui, "Integração via API REST do Gitea em http://127.0.0.1:3000 (configurável no perfil).", p);
            if !self.gitea_status.is_empty() { ui.label(RichText::new(&self.gitea_status).size(11.5).color(p.text_muted)); }
            ui.add_space(8.0);
            ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                if self.repos.is_empty() {
                    muted(ui, "Nenhum repositório carregado. Clique em Atualizar.", p);
                }
                for repo in self.repos.clone() {
                    let name = repo.get("full_name").and_then(|v|v.as_str()).unwrap_or("").to_string();
                    let desc = repo.get("description").and_then(|v|v.as_str()).unwrap_or("").to_string();
                    let stars = repo.get("stars").and_then(|v|v.as_i64()).unwrap_or(0);
                    let issues = repo.get("open_issues").and_then(|v|v.as_i64()).unwrap_or(0);
                    let owner = repo.get("owner").and_then(|v|v.as_str()).unwrap_or("").to_string();
                    let rname = repo.get("name").and_then(|v|v.as_str()).unwrap_or("").to_string();
                    let selected = self.selected_repo_owner == owner && self.selected_repo_name == rname;
                    soft_frame(p).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&name).color(p.accent).strong());
                                if !desc.is_empty() { ui.label(RichText::new(&desc).size(12.0).color(p.text_muted)); }
                                ui.label(RichText::new(format!("★ {}  •  issues abertas: {}", stars, issues)).size(11.0).color(p.text_muted));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(if selected { "Selecionado" } else { "Abrir" }).clicked() {
                                    self.selected_repo_owner = owner.clone();
                                    self.selected_repo_name = rname.clone();
                                    self.fetch_gitea_commits();
                                    self.fetch_gitea_issues();
                                }
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            });
        });

        ui.add_space(10.0);
        if !self.selected_repo_name.is_empty() {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    card_frame(p).show(ui, |ui| {
                        section_title(ui, &format!("Commits recentes — {}/{}", self.selected_repo_owner, self.selected_repo_name), p);
                        ui.add_space(6.0);
                        ScrollArea::vertical().max_height(220.0).id_salt("commits").show(ui, |ui| {
                            for c in &self.commits {
                                let sha = c.get("sha").and_then(|v|v.as_str()).unwrap_or("").chars().take(7).collect::<String>();
                                let msg = c.get("message").and_then(|v|v.as_str()).unwrap_or("").lines().next().unwrap_or("");
                                let author = c.get("author").and_then(|v|v.as_str()).unwrap_or("");
                                let date = c.get("date").and_then(|v|v.as_str()).unwrap_or("");
                                ui.horizontal(|ui| {
                                    badge(ui, &sha, p.surface2, p.accent2);
                                    ui.label(RichText::new(msg).size(12.5).color(p.text));
                                });
                                ui.label(RichText::new(format!("{} • {}", author, date.get(..10).unwrap_or(date))).size(10.5).color(p.text_muted));
                                ui.add_space(4.0);
                            }
                        });
                    });
                });
            });
            ui.add_space(10.0);
            card_frame(p).show(ui, |ui| {
                section_title(ui, "Issues", p);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_issue_title).hint_text("Título da issue").desired_width(220.0));
                    ui.add(egui::TextEdit::singleline(&mut self.new_issue_body).hint_text("Descrição (opcional)").desired_width(220.0));
                    if ui.button("Criar issue").clicked() { self.create_gitea_issue(); }
                });
                ui.add_space(8.0);
                for issue in self.issues.clone() {
                    let number = issue.get("number").and_then(|v|v.as_i64()).unwrap_or(0);
                    let title = issue.get("title").and_then(|v|v.as_str()).unwrap_or("").to_string();
                    let state = issue.get("state").and_then(|v|v.as_str()).unwrap_or("").to_string();
                    ui.horizontal(|ui| {
                        let (bg, fg) = if state == "open" { (p.green.linear_multiply(0.18), p.green) } else { (p.surface2, p.text_muted) };
                        badge(ui, &state, bg, fg);
                        ui.label(RichText::new(format!("#{} {}", number, title)).color(p.text));
                        if state == "open" {
                            if ui.small_button("Fechar").clicked() { self.close_gitea_issue(number); }
                        }
                    });
                    ui.add_space(2.0);
                }
            });
        }
    }

    fn fetch_gitea_repos(&mut self) {
        let (url, tok) = self.gitea_cfg();
        let client = match reqwest::blocking::Client::builder().timeout(Duration::from_secs(10)).build() { Ok(c)=>c, Err(e)=>{ self.gitea_status=e.to_string(); return; } };
        let mut req = client.get(format!("{}/api/v1/user/repos?limit=100", url));
        if !tok.is_empty() { req = req.header("Authorization", format!("token {}", tok)); }
        match req.send() {
            Ok(r) => {
                let status = r.status();
                let body = r.text().unwrap_or_default();
                if !status.is_success() { self.gitea_status = format!("Erro Gitea HTTP {}: {}", status.as_u16(), body.chars().take(200).collect::<String>()); return; }
                let v: serde_json::Value = serde_json::from_str(&body).unwrap_or(serde_json::json!([]));
                self.repos = v.as_array().cloned().unwrap_or_default().into_iter().map(|x| serde_json::json!({
                    "name": x.get("name").and_then(|v|v.as_str()).unwrap_or(""),
                    "full_name": x.get("full_name").and_then(|v|v.as_str()).unwrap_or(""),
                    "description": x.get("description").and_then(|v|v.as_str()).unwrap_or(""),
                    "html_url": x.get("html_url").and_then(|v|v.as_str()).unwrap_or(""),
                    "clone_url": x.get("clone_url").and_then(|v|v.as_str()).unwrap_or(""),
                    "stars": x.get("stars_count").and_then(|v|v.as_i64()).unwrap_or(0),
                    "open_issues": x.get("open_issues_count").and_then(|v|v.as_i64()).unwrap_or(0),
                    "updated_at": x.get("updated_at").and_then(|v|v.as_str()).unwrap_or(""),
                    "owner": x.get("owner").and_then(|o|o.get("login")).and_then(|v|v.as_str()).unwrap_or(""),
                })).collect();
                self.gitea_status = format!("{} repositórios carregados.", self.repos.len());
            }
            Err(e) => { self.gitea_status = format!("Falha ao conectar no Gitea: {}", e); }
        }
    }
    fn gitea_cfg(&self) -> (String, String) {
        let p = self.db.get_profile().ok();
        let url = p.as_ref().map(|x| x.gitea_url.clone()).unwrap_or_else(|| "http://127.0.0.1:3000".into());
        let mut tok = p.as_ref().map(|x| x.gitea_token.clone()).unwrap_or_default();
        if tok.is_empty() { tok = std::env::var("SYSARCHX_GITEA_TOKEN").unwrap_or_default(); }
        (url.trim_end_matches('/').to_string(), tok)
    }
    fn fetch_gitea_commits(&mut self) {
        let (url, tok) = self.gitea_cfg();
        if self.selected_repo_owner.is_empty() { return; }
        let client = match reqwest::blocking::Client::builder().timeout(Duration::from_secs(10)).build() { Ok(c)=>c, Err(_)=>return };
        let mut req = client.get(format!("{}/api/v1/repos/{}/{}/commits?limit=20", url, self.selected_repo_owner, self.selected_repo_name));
        if !tok.is_empty() { req = req.header("Authorization", format!("token {}", tok)); }
        if let Ok(r) = req.send() {
            let v: serde_json::Value = r.json().unwrap_or(serde_json::json!([]));
            self.commits = v.as_array().cloned().unwrap_or_default().into_iter().map(|x| {
                let c = x.get("commit");
                serde_json::json!({
                    "sha": x.get("sha").and_then(|v|v.as_str()).unwrap_or(""),
                    "message": c.and_then(|c|c.get("message")).and_then(|v|v.as_str()).unwrap_or(""),
                    "author": c.and_then(|c|c.get("author")).and_then(|a|a.get("name")).and_then(|v|v.as_str()).unwrap_or(""),
                    "date": c.and_then(|c|c.get("author")).and_then(|a|a.get("date")).and_then(|v|v.as_str()).unwrap_or(""),
                })
            }).collect();
        }
    }
    fn fetch_gitea_issues(&mut self) {
        let (url, tok) = self.gitea_cfg();
        if self.selected_repo_owner.is_empty() { return; }
        let client = match reqwest::blocking::Client::builder().timeout(Duration::from_secs(10)).build() { Ok(c)=>c, Err(_)=>return };
        let mut req = client.get(format!("{}/api/v1/repos/{}/{}/issues?state=all&limit=30", url, self.selected_repo_owner, self.selected_repo_name));
        if !tok.is_empty() { req = req.header("Authorization", format!("token {}", tok)); }
        if let Ok(r) = req.send() {
            let v: serde_json::Value = r.json().unwrap_or(serde_json::json!([]));
            self.issues = v.as_array().cloned().unwrap_or_default();
        }
    }
    fn create_gitea_issue(&mut self) {
        let (url, tok) = self.gitea_cfg();
        if self.selected_repo_owner.is_empty() || self.new_issue_title.trim().is_empty() { return; }
        let client = match reqwest::blocking::Client::builder().timeout(Duration::from_secs(10)).build() { Ok(c)=>c, Err(_)=>return };
        let body = serde_json::json!({"title": self.new_issue_title.trim(), "body": self.new_issue_body.trim()});
        let mut req = client.post(format!("{}/api/v1/repos/{}/{}/issues", url, self.selected_repo_owner, self.selected_repo_name)).json(&body);
        if !tok.is_empty() { req = req.header("Authorization", format!("token {}", tok)); }
        if let Ok(r) = req.send() {
            if r.status().is_success() { self.new_issue_title.clear(); self.new_issue_body.clear(); self.fetch_gitea_issues(); let _ = self.db.record_activity_today(); }
            else { self.gitea_status = format!("Erro ao criar issue: HTTP {}", r.status().as_u16()); }
        }
    }
    fn close_gitea_issue(&mut self, number: i64) {
        let (url, tok) = self.gitea_cfg();
        if self.selected_repo_owner.is_empty() { return; }
        let client = match reqwest::blocking::Client::builder().timeout(Duration::from_secs(10)).build() { Ok(c)=>c, Err(_)=>return };
        let body = serde_json::json!({"state": "closed"});
        let mut req = client.patch(format!("{}/api/v1/repos/{}/{}/issues/{}", url, self.selected_repo_owner, self.selected_repo_name, number)).json(&body);
        if !tok.is_empty() { req = req.header("Authorization", format!("token {}", tok)); }
        if let Ok(r) = req.send() { if r.status().is_success() { self.fetch_gitea_issues(); let _ = self.db.record_activity_today(); } }
    }

    fn tab_tarefas(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        card_frame(p).show(ui, |ui| {
            section_title(ui, "Tarefas & XP", p);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_task).hint_text("Nova tarefa...").desired_width(260.0));
                ui.add(egui::TextEdit::singleline(&mut self.task_project).hint_text("Projeto (opcional)").desired_width(160.0));
                if ui.button("Adicionar").clicked() {
                    let t = self.new_task.trim().to_string();
                    if !t.is_empty() {
                        let _ = self.db.add_task(&t, &self.task_project.trim(), "manual", 15);
                        self.new_task.clear();
                        let _ = self.db.record_activity_today();
                        self.refresh_all();
                    }
                }
            });
            ui.add_space(8.0);
            let (done, total) = self.db.task_counts().unwrap_or((0,0));
            muted(ui, &format!("Concluídas: {}/{} • Cada tarefa concluída concede XP.", done, total), p);
            ui.add_space(8.0);
            let tasks = self.tasks.clone();
            ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                for t in &tasks {
                    ui.horizontal(|ui| {
                        let mut checked = t.done;
                        if ui.checkbox(&mut checked, "").changed() {
                            if let Ok(Some(xp)) = self.db.set_task_done(t.id, checked) {
                                let _ = self.db.add_xp(xp);
                                let _ = self.db.record_activity_today();
                                self.status_line = format!("+{} XP", xp);
                            } else if !checked {
                                let _ = self.db.set_task_done(t.id, false);
                            }
                            self.refresh_all();
                        }
                        let label = if t.done { RichText::new(&t.title).color(p.text_muted).strikethrough() } else { RichText::new(&t.title).color(p.text) };
                        ui.label(label);
                        if !t.project.is_empty() { badge(ui, &t.project, p.surface2, p.text_muted); }
                        badge(ui, &format!("+{} XP", t.xp_reward), p.accent.linear_multiply(0.15), p.accent2);
                        if ui.small_button("x").clicked() { let _ = self.db.delete_task(t.id); self.refresh_all(); }
                    });
                }
            });
        });
    }

    fn tab_diario(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Diario").color(p.text));
        ui.add_space(8.0);
        card_frame(p).show(ui, |ui| {
            section_title(ui, "Novo registro", p);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("diary_kind").selected_text(&self.diary_kind).show_ui(ui, |ui| {
                    for k in ["jogo","serie","anime","musica","sistema"] { ui.selectable_value(&mut self.diary_kind, k.to_string(), k); }
                });
                ui.add(egui::TextEdit::singleline(&mut self.diary_title).hint_text("Título").desired_width(200.0));
                ui.add(egui::Slider::new(&mut self.diary_rating, 1..=10).text("Nota"));
                egui::ComboBox::from_id_salt("diary_status").selected_text(&self.diary_status).show_ui(ui, |ui| {
                    for s in ["concluido","em_andamento","abandonado","planejado"] { ui.selectable_value(&mut self.diary_status, s.to_string(), s); }
                });
            });
            ui.add(egui::TextEdit::multiline(&mut self.diary_comment).hint_text("Comentário").desired_rows(2).desired_width(f32::INFINITY));
            if ui.button("Salvar registro").clicked() && !self.diary_title.trim().is_empty() {
                let _ = self.db.upsert_diary(None, &self.diary_kind, &self.diary_title.trim(), self.diary_rating, &self.diary_status, &self.diary_comment, "");
                let _ = self.db.add_xp(sysarch_core::xp::diary_xp());
                let _ = self.db.record_activity_today();
                self.diary_title.clear(); self.diary_comment.clear();
                self.refresh_all();
            }
        });
        ui.add_space(10.0);
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "Registros", p);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("diary_filter").selected_text(&self.diary_filter).show_ui(ui, |ui| {
                        for k in ["todos","jogo","serie","anime","musica","sistema"] { if ui.selectable_value(&mut self.diary_filter, k.to_string(), k).changed() { self.refresh_all(); } }
                    });
                });
            });
            ui.add_space(6.0);
            ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                let entries = self.diary_entries.clone();
                for e in &entries {
                    soft_frame(p).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            badge(ui, &e.kind, p.accent.linear_multiply(0.18), p.accent2);
                            ui.label(RichText::new(&e.title).color(p.text).strong());
                            ui.label(RichText::new(format!("{}/10", e.rating)).color(p.green));
                            badge(ui, &e.status, p.surface2, p.text_muted);
                            if ui.small_button("x").clicked() { let _ = self.db.delete_diary(e.id); self.refresh_all(); }
                        });
                        if !e.comment.is_empty() { ui.label(RichText::new(&e.comment).size(12.0).color(p.text_muted)); }
                    });
                    ui.add_space(4.0);
                }
            });
        });
    }

    fn tab_estudio(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Estudio").color(p.text));
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Imagem → ASCII / Blocos", p);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("Abrir imagem").clicked() {
                            #[cfg(not(target_os = "android"))]
                            if let Some(path) = rfd::FileDialog::new().add_filter("Imagem", &["png","jpg","jpeg","bmp","gif"]).pick_file() {
                                if let Ok(img) = image::open(&path) { self.ascii_source = Some(img); self.art_status = format!("Imagem carregada: {}", path.display()); }
                            }
                            #[cfg(target_os = "android")]
                            { self.art_status = "No Android, use a galeria de arte ou cole texto ASCII.".into(); }
                        }
                        if ui.button("Converter").clicked() { self.convert_ascii(); }
                        if ui.button("Salvar como nota/arte").clicked() {
                            if !self.ascii_output.is_empty() {
                                let _ = self.db.add_art(&self.ascii_title, "ascii", &self.ascii_output);
                                let _ = self.db.add_xp(10);
                                let _ = self.db.record_activity_today();
                                self.art_status = "Arte ASCII salva.".into();
                                if let Ok(arts)=self.db.list_art(50){ self.art_gallery=arts; }
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Largura").color(p.text_muted));
                        ui.add(egui::Slider::new(&mut self.ascii_width, 40..=180));
                        ui.label(RichText::new("Contraste").color(p.text_muted));
                        ui.add(egui::Slider::new(&mut self.ascii_contrast, 0.5..=2.0));
                        ui.checkbox(&mut self.ascii_invert, "Inverter");
                        ui.checkbox(&mut self.ascii_color, "Colorido");
                    });
                    ui.add(egui::TextEdit::singleline(&mut self.ascii_title).hint_text("Título da arte").desired_width(220.0));
                    if !self.art_status.is_empty() { muted(ui, &self.art_status, p); }
                    ui.add_space(6.0);
                    ScrollArea::both().max_height(260.0).show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut self.ascii_output).font(egui::TextStyle::Monospace).desired_rows(14).desired_width(f32::INFINITY).code_editor());
                    });
                });
            });
        });

        ui.add_space(10.0);
        card_frame(p).show(ui, |ui| {
            section_title(ui, "Canvas Pixel Art", p);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Limpar").clicked() { self.pixel_canvas.clear(); }
                if ui.button("Salvar pixel art").clicked() {
                    let content = serde_json::to_string(&self.pixel_canvas.pixels).unwrap_or_default();
                    let _ = self.db.add_art("Pixel Art", "pixel", &content);
                    let _ = self.db.add_xp(10);
                    let _ = self.db.record_activity_today();
                    self.art_status = "Pixel art salva.".into();
                    if let Ok(arts)=self.db.list_art(50){ self.art_gallery=arts; }
                }
                ui.label(RichText::new("Cor:").color(p.text_muted));
                let mut c = self.pixel_canvas.color;
                let mut arr = [c[0] as f32/255.0, c[1] as f32/255.0, c[2] as f32/255.0];
                if ui.color_edit_button_rgb(&mut arr).changed() {
                    self.pixel_canvas.color = [(arr[0]*255.0) as u8, (arr[1]*255.0) as u8, (arr[2]*255.0) as u8];
                }
                ui.label(RichText::new("Clique e arraste para desenhar. Botão direito apaga.").size(11.0).color(p.text_muted));
            });
            ui.add_space(6.0);
            self.pixel_canvas.ui(ui, p);
        });
    }

    fn convert_ascii(&mut self) {
        let Some(img) = &self.ascii_source else { self.art_status = "Abra uma imagem primeiro.".into(); return; };
        let charset: Vec<char> = " .:-=+*#%@".chars().collect();
        let blocks: Vec<char> = " ░▒▓█".chars().collect();
        let w = self.ascii_width.max(20);
        let aspect = img.height() as f32 / img.width().max(1) as f32;
        let h = ((w as f32 * aspect) * 0.52).max(10.0) as u32;
        let resized = img.resize_exact(w, h, image::imageops::FilterType::Triangle).to_rgba8();
        let mut out = String::new();
        for y in 0..h {
            for x in 0..w {
                let px = resized.get_pixel(x,y);
                let mut luma = (0.299*px[0] as f32 + 0.587*px[1] as f32 + 0.114*px[2] as f32) / 255.0;
                luma = ((luma - 0.5) * self.ascii_contrast + 0.5).clamp(0.0, 1.0);
                if self.ascii_invert { luma = 1.0 - luma; }
                let idx = ((luma * (charset.len()-1) as f32).round() as usize).min(charset.len()-1);
                let ch = if self.ascii_color { blocks[(luma * (blocks.len()-1) as f32).round() as usize] } else { charset[idx] };
                out.push(ch);
            }
            out.push('\n');
        }
        self.ascii_output = out;
        self.art_status = "Conversão concluída.".into();
    }

    fn tab_explorar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Explorar").color(p.text));
        ui.add_space(8.0);
        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (k, label) in [("distros","Distros Linux para Testar"),("terminal","Ferramentas de Terminal"),("apps","Ideias de Apps"),("ascii","Desafios de Arte ASCII")] {
                    if ui.selectable_label(self.explore_category == k, label).clicked() { self.explore_category = k.to_string(); }
                }
            });
        });
        ui.add_space(10.0);
        let items = explore_items(&self.explore_category);
        for item in items {
            card_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(item.title).size(15.0).color(p.text).strong());
                        ui.label(RichText::new(item.description).size(12.5).color(p.text_muted));
                        ui.horizontal(|ui| {
                            badge(ui, item.difficulty, p.surface2, p.text_muted);
                            badge(ui, &format!("+{} XP", item.xp), p.green.linear_multiply(0.18), p.green);
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Aceitar desafio").clicked() {
                            let _ = self.db.add_task(&format!("[Desafio] {}", item.title), "Explorar", "challenge", item.xp);
                            let _ = self.db.record_activity_today();
                            self.explore_status = format!("Desafio adicionado às tarefas: {}", item.title);
                            self.refresh_all();
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
        if !self.explore_status.is_empty() { muted(ui, &self.explore_status, p); }
    }

    fn tab_mapa(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Mapa").color(p.text));
        ui.add_space(8.0);
        card_frame(p).show(ui, |ui| {
            muted(ui, "Grafo 2D conectando notas por links [[Título]] e projetos vinculados.", p);
            ui.add_space(6.0);
            let notes = self.notes.clone();
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 460.0), Sense::drag());
            if resp.dragged() { self.map_pan += resp.drag_delta(); }
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(8), p.surface2);
            painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, p.border), StrokeKind::Inside);

            if notes.is_empty() {
                painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Crie notas com links [[...]] para ver o grafo.", FontId::proportional(14.0), p.text_muted);
                return;
            }

            // node positions in a circle
            let center = rect.center() + self.map_pan;
            let radius = (rect.height().min(rect.width()) * 0.32).max(80.0) * self.map_zoom;
            let n = notes.len().max(1);
            let mut positions: HashMap<i64, Pos2> = HashMap::new();
            for (i, note) in notes.iter().enumerate() {
                let ang = (i as f32) * std::f32::consts::TAU / (n as f32) - std::f32::consts::FRAC_PI_2;
                positions.insert(note.id, Pos2::new(center.x + ang.cos()*radius, center.y + ang.sin()*radius));
            }

            // edges from [[Title]]
            for note in &notes {
                let from = match positions.get(&note.id) { Some(p)=>*p, None=>continue };
                for target in &notes {
                    if target.id == note.id { continue; }
                    let needle = format!("[[{}]]", target.title);
                    if note.content.contains(&needle) || note.content.to_lowercase().contains(&target.title.to_lowercase()) && note.content.contains("[[") {
                        if let Some(to) = positions.get(&target.id) {
                            painter.line_segment([from, *to], Stroke::new(1.2, p.accent.linear_multiply(0.5)));
                        }
                    }
                }
            }

            // draw nodes
            for note in &notes {
                if let Some(pos) = positions.get(&note.id) {
                    let r = 18.0;
                    painter.circle_filled(*pos, r, p.accent.linear_multiply(0.25));
                    painter.circle_stroke(*pos, r, Stroke::new(1.2, p.accent));
                    let short = if note.title.chars().count() > 14 { format!("{}…", note.title.chars().take(14).collect::<String>()) } else { note.title.clone() };
                    painter.text(Pos2::new(pos.x, pos.y + r + 10.0), egui::Align2::CENTER_TOP, short, FontId::proportional(11.0), p.text);
                }
            }
        });
    }

    fn tab_temas(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Temas").color(p.text));
        ui.add_space(8.0);
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "Temas desbloqueáveis", p);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut self.animations_enabled, "Animações de fundo");
                });
            });
            muted(ui, "Desbloqueie temas por sequência de dias ou por nível/XP. Pré-visualize antes de desbloquear.", p);
        });
        ui.add_space(10.0);

        let themes = all_themes();
        for def in &themes {
            let unlocked = is_unlocked(def, self.streak, self.level);
            let (cur, total) = unlock_progress(def, self.streak, self.level);
            let selected = self.theme_id == def.id;
            card_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    // preview swatches
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(86.0, 44.0), Sense::hover());
                    let painter = ui.painter();
                    painter.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(def.bg[0], def.bg[1], def.bg[2]));
                    painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, Color32::from_rgb(def.border[0], def.border[1], def.border[2])), StrokeKind::Inside);
                    let s1 = Rect::from_min_size(Pos2::new(rect.left()+6.0, rect.top()+8.0), Vec2::new(30.0, 28.0));
                    painter.rect_filled(s1, CornerRadius::same(4), Color32::from_rgb(def.surface[0], def.surface[1], def.surface[2]));
                    painter.rect_filled(Rect::from_min_size(Pos2::new(rect.left()+42.0, rect.top()+10.0), Vec2::new(14.0, 6.0)), CornerRadius::same(2), Color32::from_rgb(def.accent[0], def.accent[1], def.accent[2]));
                    painter.rect_filled(Rect::from_min_size(Pos2::new(rect.left()+42.0, rect.top()+22.0), Vec2::new(20.0, 6.0)), CornerRadius::same(2), Color32::from_rgb(def.green[0], def.green[1], def.green[2]));

                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(def.name).size(15.0).color(p.text).strong());
                            if selected { badge(ui, "Ativo", p.green.linear_multiply(0.18), p.green); }
                            if !unlocked { badge(ui, "Bloqueado", p.surface2, p.text_muted); }
                            if def.particles as u8 != 0 { badge(ui, "Animado", p.accent.linear_multiply(0.18), p.accent2); }
                        });
                        ui.label(RichText::new(format!("Desbloqueio: {}", def.unlock_label)).size(12.0).color(p.text_muted));
                        // progress bar
                        let frac = if total <= 0 { 1.0 } else { (cur as f32 / total as f32).clamp(0.0, 1.0) };
                        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 8.0), Sense::hover());
                        ui.painter().rect_filled(bar_rect, CornerRadius::same(4), p.surface2);
                        let mut fill = bar_rect;
                        fill.set_right(bar_rect.left() + bar_rect.width() * frac);
                        let fill_color = if unlocked { p.green } else { p.accent };
                        ui.painter().rect_filled(fill, CornerRadius::same(4), fill_color);
                        ui.label(RichText::new(format!("{}/{}", cur, total)).size(10.5).color(p.text_muted));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if unlocked {
                            if ui.button(if selected { "Selecionado" } else { "Aplicar" }).clicked() {
                                self.theme_id = def.id;
                                let _ = self.db.set_theme(def.id.key());
                                self.selected_theme = def.id.key().to_string();
                                self.apply_current_theme(ui.ctx());
                            }
                        } else {
                            if ui.button("Pré-visualizar").clicked() {
                                self.theme_id = def.id;
                                self.apply_current_theme(ui.ctx());
                                self.status_line = format!("Pré-visualizando {} (bloqueado).", def.name);
                            }
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
    }

    fn tab_assistente(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Assistente").color(p.text));
        ui.add_space(8.0);

        card_frame(p).show(ui, |ui| {
            section_title(ui, "Configuração OpenRouter", p);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("API Key").color(p.text_muted));
                ui.add(egui::TextEdit::singleline(&mut self.openrouter_key_input).password(true).hint_text("sk-or-v1-...").desired_width(260.0));
                ui.label(RichText::new("Modelo").color(p.text_muted));
                ui.add(egui::TextEdit::singleline(&mut self.openrouter_model_input).hint_text("ex: openai/gpt-4o-mini").desired_width(260.0));
                if ui.button("Salvar").clicked() {
                    let _ = self.db.set_openrouter(&self.openrouter_key_input.trim(), &self.openrouter_model_input.trim());
                    self.status_line = "Configuração OpenRouter salva.".into();
                }
                if ui.button("Atualizar modelos").clicked() {
                    let _ = self.db.set_openrouter(&self.openrouter_key_input.trim(), &self.openrouter_model_input.trim());
                    self.fetch_models();
                    self.show_model_picker = true;
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Filtro").color(p.text_muted));
                ui.add(egui::TextEdit::singleline(&mut self.model_query).hint_text("free, gpt, gemini, llama...").desired_width(180.0));
                ui.checkbox(&mut self.show_model_picker, "Mostrar lista de modelos");
            });
            if !self.models_status.is_empty() { muted(ui, &self.models_status, p); }
            if self.show_model_picker {
                ui.add_space(6.0);
                ScrollArea::vertical().max_height(180.0).id_salt("models_list").show(ui, |ui| {
                    let q = self.model_query.to_lowercase();
                    let mut shown = 0;
                    for m in &self.models {
                        let hay = format!("{} {}", m.id, m.name).to_lowercase();
                        let is_free = m.is_free || m.id.ends_with(":free");
                        let matches = q.is_empty() || hay.contains(&q) || (q == "free" && is_free) || (q == ":free" && is_free);
                        if !matches { continue; }
                        ui.horizontal(|ui| {
                            let label = if is_free { format!("{} (free)", m.id) } else { m.id.clone() };
                            if ui.selectable_label(self.openrouter_model_input == m.id, &label).clicked() {
                                self.openrouter_model_input = m.id.clone();
                                let _ = self.db.set_openrouter(&self.openrouter_key_input.trim(), &self.openrouter_model_input.trim());
                            }
                            ui.label(RichText::new(&m.name).size(11.0).color(p.text_muted));
                        });
                        shown += 1;
                        if shown > 200 { ui.label("... filtre para ver mais"); break; }
                    }
                    if self.models.is_empty() {
                        muted(ui, "Nenhum modelo carregado. Clique em 'Atualizar modelos' (consulta openrouter.ai/api/v1/models).", p);
                    }
                });
            }
        });

        ui.add_space(10.0);
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "Chat", p);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Limpar conversa").clicked() {
                        let _ = self.db.clear_chat();
                        self.chat_messages.clear();
                    }
                });
            });
            muted(ui, "Conectado via OpenRouter. O contexto do SysArchX (perfil, notas, tarefas, músicas, memórias) é injetado automaticamente.", p);
            ui.add_space(8.0);
            ScrollArea::vertical().max_height(340.0).id_salt("chat_scroll").stick_to_bottom(true).show(ui, |ui| {
                let msgs = self.chat_messages.clone();
                for (role, content) in &msgs {
                    let is_user = role == "user";
                    let (bg, _fg) = if is_user { (p.accent.linear_multiply(0.18), p.text) } else { (p.surface2, p.text) };
                    ui.horizontal(|ui| {
                        let avail = ui.available_width();
                        if is_user { ui.add_space((avail * 0.15).min(120.0)); }
                        ui.allocate_ui_with_layout(Vec2::new(avail * 0.85, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                            egui::Frame::none().fill(bg).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                                ui.label(RichText::new(if is_user { "Você" } else { "Assistente" }).size(10.5).color(p.text_muted));
                                ui.add_space(2.0);
                                render_chat_content(ui, content, p);
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
                if self.chat_loading {
                    ui.label(RichText::new("Gerando resposta...").size(12.0).color(p.text_muted));
                }
            });
            if !self.chat_error.is_empty() {
                ui.label(RichText::new(&self.chat_error).size(12.0).color(p.danger));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::multiline(&mut self.chat_input).hint_text("Mensagem para o assistente...").desired_rows(3).desired_width(ui.available_width()-90.0));
                let send = ui.button("Enviar").clicked() || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.ctrl));
                if send { self.send_chat(); }
            });
            muted(ui, "Dica: Ctrl+Enter para enviar. A memória persistente salva fatos automaticamente (ex: \"eu gosto de...\", \"meu nome é...\").", p);
        });
    }

    fn tab_recap(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading(RichText::new("Recap").color(p.text));
        ui.add_space(8.0);
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "Retrospectiva", p);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Atualizar").clicked() { self.refresh_all(); }
                    ui.label(RichText::new(format!("{}", self.recap_year)).color(p.text_muted));
                });
            });
            muted(ui, "Resumo visual do seu ano no SysArchX (dados locais).", p);
        });
        ui.add_space(10.0);

        // highlight cards
        ui.horizontal_wrapped(|ui| {
            let cards = vec![
                ("Dias ativos no app", format!("{}", self.stats_active_days)),
                ("Maior sequência", format!("{} dias", self.longest_streak)),
                ("Tarefas concluídas", format!("{}", self.stats_done_tasks)),
                ("Nível atual", format!("Nv {} ({} XP)", self.level, self.xp)),
            ];
            for (label, value) in cards {
                let w = ((ui.available_width() - 12.0) / 2.0).max(160.0).min(280.0);
                ui.allocate_ui(Vec2::new(w, 84.0), |ui| {
                    card_frame(p).show(ui, |ui| {
                        ui.label(RichText::new(label).size(12.0).color(p.text_muted));
                        ui.add_space(6.0);
                        ui.label(RichText::new(value).size(24.0).color(p.accent).strong());
                    });
                });
            }
        });

        ui.add_space(10.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Top músicas (YouTube Music)", p);
                    ui.add_space(6.0);
                    if self.top_tracks.is_empty() { muted(ui, "Sem dados ainda. Rode o coletor ytmusic_collector.py.", p); }
                    for (i, (title, artist, count)) in self.top_tracks.iter().take(8).enumerate() {
                        ui.horizontal(|ui| {
                            badge(ui, &format!("#{}", i+1), p.accent.linear_multiply(0.18), p.accent2);
                            ui.label(RichText::new(format!("{} — {}", title, artist)).color(p.text));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("{}x", count)).size(11.0).color(p.text_muted));
                            });
                        });
                        ui.add_space(2.0);
                    }
                });
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Top artistas", p);
                    ui.add_space(6.0);
                    if self.top_artists.is_empty() { muted(ui, "Sem dados ainda.", p); }
                    for (i, (artist, count)) in self.top_artists.iter().take(8).enumerate() {
                        ui.horizontal(|ui| {
                            badge(ui, &format!("#{}", i+1), p.green.linear_multiply(0.18), p.green);
                            ui.label(RichText::new(artist).color(p.text));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("{}x", count)).size(11.0).color(p.text_muted));
                            });
                        });
                        ui.add_space(2.0);
                    }
                });
            });
        });

        ui.add_space(10.0);
        card_frame(p).show(ui, |ui| {
            section_title(ui, "Galeria do Estúdio", p);
            ui.add_space(6.0);
            if self.art_gallery.is_empty() { muted(ui, "Nenhuma arte salva ainda.", p); }
            ScrollArea::horizontal().max_height(160.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for art in self.art_gallery.iter().take(10) {
                        soft_frame(p).show(ui, |ui| {
                            ui.set_min_width(160.0);
                            ui.label(RichText::new(&art.title).color(p.text).strong());
                            ui.label(RichText::new(&art.kind).size(11.0).color(p.text_muted));
                            let preview: String = art.content.lines().take(4).collect::<Vec<_>>().join("\n");
                            ui.label(RichText::new(preview.chars().take(120).collect::<String>()).size(10.0).color(p.text_muted).monospace());
                        });
                    }
                });
            });
        });

        ui.add_space(10.0);
        card_frame(p).show(ui, |ui| {
            section_title(ui, "Maiores notas do Diário", p);
            ui.add_space(6.0);
            let mut entries = self.diary_entries.clone();
            entries.sort_by(|a,b| b.rating.cmp(&a.rating).then(b.updated_at.cmp(&a.updated_at)));
            for e in entries.iter().take(6) {
                ui.horizontal(|ui| {
                    badge(ui, &format!("{}/10", e.rating), p.green.linear_multiply(0.18), p.green);
                    ui.label(RichText::new(format!("{} ({})", e.title, e.kind)).color(p.text));
                });
            }
            if entries.is_empty() { muted(ui, "Sem registros no diário ainda.", p); }
        });
    }

    fn paint_particles(&mut self, ctx: &egui::Context, _p: Palette) {
        let def = all_themes().into_iter().find(|t| t.id==self.theme_id).unwrap_or_else(|| all_themes()[0].clone());
        if !self.animations_enabled || def.particles == ParticleKind::None { self.particles.clear(); return; }
        let rect = ctx.screen_rect();
        let dt = self.last_frame.elapsed().as_secs_f32().min(0.05);
        self.last_frame = Instant::now();

        let target = match def.particles { ParticleKind::Snow => 80, ParticleKind::Embers => 60, ParticleKind::Aurora => 0, ParticleKind::MatrixRain => 90, ParticleKind::None => 0 };
        if self.particles.len() < target {
            let mut rng = rand::thread_rng();
            use rand::Rng;
            for _ in 0..(target - self.particles.len()) {
                self.particles.push(match def.particles {
                    ParticleKind::Snow => Particle { x: rng.gen_range(0.0..rect.width()), y: rng.gen_range(-rect.height()..0.0), vx: rng.gen_range(-8.0..8.0), vy: rng.gen_range(18.0..40.0), size: rng.gen_range(1.5..3.5), alpha: rng.gen_range(0.25..0.7), life: 1.0, rot: 0.0 },
                    ParticleKind::Embers => Particle { x: rng.gen_range(0.0..rect.width()), y: rng.gen_range(rect.height()*0.5..rect.height()+20.0), vx: rng.gen_range(-10.0..10.0), vy: rng.gen_range(-35.0..-12.0), size: rng.gen_range(1.5..3.0), alpha: rng.gen_range(0.25..0.8), life: rng.gen_range(0.4..1.0), rot: 0.0 },
                    ParticleKind::MatrixRain => Particle { x: rng.gen_range(0.0..rect.width()), y: rng.gen_range(-rect.height()..0.0), vx: 0.0, vy: rng.gen_range(40.0..110.0), size: rng.gen_range(10.0..14.0), alpha: rng.gen_range(0.08..0.25), life: 1.0, rot: rng.gen_range(0.0..1.0) },
                    _ => Particle { x:0.0,y:0.0,vx:0.0,vy:0.0,size:1.0,alpha:0.0,life:0.0, rot:0.0 },
                });
            }
        }

        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("particles")));

        if def.particles == ParticleKind::Aurora {
            // soft aurora bands at top
            let t = ctx.input(|i| i.time) as f32;
            for i in 0..3 {
                let y = rect.top() + 40.0 + i as f32 * 28.0 + (t*0.3 + i as f32).sin() * 18.0;
                let col = match i { 0 => Color32::from_rgba_unmultiplied(52,211,153,28), 1 => Color32::from_rgba_unmultiplied(167,139,250,22), _ => Color32::from_rgba_unmultiplied(56,189,248,18) };
                let pts = (0..=40).map(|k| {
                    let x = rect.left() + (k as f32/40.0)*rect.width();
                    let yy = y + ((k as f32*0.25) + t*0.6 + i as f32).sin() * 16.0;
                    Pos2::new(x, yy)
                }).collect::<Vec<_>>();
                painter.add(egui::Shape::line(pts, Stroke::new(22.0 - i as f32*4.0, col)));
            }
            return;
        }

        let mut rng = rand::thread_rng();
        use rand::Rng;
        for ptl in &mut self.particles {
            ptl.x += ptl.vx * dt;
            ptl.y += ptl.vy * dt;
            match def.particles {
                ParticleKind::Snow => {
                    ptl.x += (ptl.y * 0.02).sin() * 6.0 * dt;
                    if ptl.y > rect.bottom() + 10.0 { ptl.y = -10.0; ptl.x = rng.gen_range(0.0..rect.width()); }
                    if ptl.x < -10.0 { ptl.x = rect.width()+10.0; }
                    if ptl.x > rect.width()+10.0 { ptl.x = -10.0; }
                    painter.circle_filled(Pos2::new(rect.left()+ptl.x, rect.top()+ptl.y), ptl.size, Color32::from_rgba_unmultiplied(220,240,255,(ptl.alpha*255.0) as u8));
                }
                ParticleKind::Embers => {
                    ptl.life -= dt * 0.15;
                    if ptl.y < rect.top() - 10.0 || ptl.life <= 0.0 { ptl.y = rect.bottom()+10.0; ptl.x = rng.gen_range(0.0..rect.width()); ptl.life = rng.gen_range(0.4..1.0); }
                    let col = if ptl.size > 2.2 { Color32::from_rgba_unmultiplied(251,146,60,(ptl.alpha*ptl.life*255.0) as u8) } else { Color32::from_rgba_unmultiplied(239,68,68,(ptl.alpha*ptl.life*255.0) as u8) };
                    painter.circle_filled(Pos2::new(rect.left()+ptl.x, rect.top()+ptl.y), ptl.size, col);
                }
                ParticleKind::MatrixRain => {
                    if ptl.y > rect.bottom() + 20.0 { ptl.y = -20.0; ptl.x = rng.gen_range(0.0..rect.width()); }
                    let ch = if ptl.rot > 0.5 { "1" } else { "0" };
                    painter.text(Pos2::new(rect.left()+ptl.x, rect.top()+ptl.y), egui::Align2::LEFT_TOP, ch, FontId::monospace(ptl.size), Color32::from_rgba_unmultiplied(34,197,94,(ptl.alpha*255.0) as u8));
                }
                _ => {}
            }
        }
    }
}

fn render_markdown_preview(ui: &mut egui::Ui, text: &str, p: Palette) {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() { ui.add_space(4.0); continue; }
        if let Some(h) = trimmed.strip_prefix("### ") {
            ui.label(RichText::new(h).size(15.0).color(p.text).strong());
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            ui.label(RichText::new(h).size(17.0).color(p.text).strong());
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            ui.label(RichText::new(h).size(20.0).color(p.text).strong());
        } else if trimmed.starts_with("- [ ] ") {
            ui.horizontal(|ui| { ui.label(RichText::new("☐").color(p.text_muted)); ui.label(RichText::new(&trimmed[6..]).color(p.text)); });
        } else if trimmed.starts_with("- [x] ") || trimmed.starts_with("- [X] ") {
            ui.horizontal(|ui| { ui.label(RichText::new("☑").color(p.green)); ui.label(RichText::new(&trimmed[6..]).color(p.text_muted)); });
        } else if let Some(item) = trimmed.strip_prefix("- ") {
            ui.horizontal(|ui| { ui.label(RichText::new("•").color(p.accent)); ui.label(RichText::new(item).color(p.text)); });
        } else {
            // render [[links]]
            ui.label(RichText::new(line.to_string()).color(p.text));
        }
    }
}

fn render_chat_content(ui: &mut egui::Ui, content: &str, p: Palette) {
    // split by code fences
    let mut in_code = false;
    let mut code_buf = String::new();
    for line in content.lines() {
        if line.trim_start().starts_with("```") {
            if in_code {
                // render code block
                let code = code_buf.clone();
                egui::Frame::none().fill(p.bg).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(6)).inner_margin(Margin::same(8)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if ui.small_button("Copiar").clicked() {
                                ui.ctx().copy_text(code.clone());
                            }
                        });
                    });
                    ui.add(egui::Label::new(RichText::new(&code).font(FontId::monospace(12.5)).color(p.text)).selectable(true));
                });
                code_buf.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            code_buf.push_str(line);
            code_buf.push('\n');
        } else {
            if line.trim().is_empty() { ui.add_space(4.0); }
            else { ui.add(egui::Label::new(RichText::new(line).color(p.text).size(13.5)).selectable(true).wrap()); }
        }
    }
    if in_code && !code_buf.is_empty() {
        ui.add(egui::Label::new(RichText::new(&code_buf).font(FontId::monospace(12.5)).color(p.text)).selectable(true));
    }
}

struct ExploreItem { title: &'static str, description: &'static str, difficulty: &'static str, xp: i64 }

fn explore_items(category: &str) -> Vec<ExploreItem> {
    match category {
        "distros" => vec![
            ExploreItem { title: "Arch Linux", description: "Instale e configure um sistema minimalista do zero para entender o Linux por dentro.", difficulty: "dificil", xp: 40 },
            ExploreItem { title: "NixOS", description: "Teste configuração declarativa e reprodutível com Nix.", difficulty: "dificil", xp: 40 },
            ExploreItem { title: "Fedora Workstation", description: "Experimente um desktop Linux moderno com GNOME e pacotes atualizados.", difficulty: "facil", xp: 20 },
            ExploreItem { title: "Debian Stable", description: "Monte um ambiente estável e confiável para servidor ou desktop.", difficulty: "facil", xp: 20 },
            ExploreItem { title: "Void Linux", description: "Conheça um sistema independente com runit e filosofia simples.", difficulty: "medio", xp: 30 },
        ],
        "terminal" => vec![
            ExploreItem { title: "tmux", description: "Aprenda multiplexação de terminal com sessões, janelas e painéis.", difficulty: "facil", xp: 20 },
            ExploreItem { title: "ripgrep + fd", description: "Substitua grep/find por buscas rápidas no terminal.", difficulty: "facil", xp: 20 },
            ExploreItem { title: "neovim", description: "Configure um editor modal poderoso para fluxo no terminal.", difficulty: "medio", xp: 30 },
            ExploreItem { title: "lazygit", description: "Use uma TUI para git e acelere seu fluxo de commits e branches.", difficulty: "facil", xp: 20 },
            ExploreItem { title: "btop", description: "Monitore CPU, memória e processos com uma TUI moderna.", difficulty: "facil", xp: 15 },
        ],
        "apps" => vec![
            ExploreItem { title: "App de hábitos offline", description: "Crie um app local-first de hábitos com banco SQLite e gráficos.", difficulty: "medio", xp: 30 },
            ExploreItem { title: "Launcher de projetos", description: "Construa um painel que abre seus projetos, repos e comandos favoritos.", difficulty: "medio", xp: 30 },
            ExploreItem { title: "Dashboard de servidor", description: "Faça um dashboard nativo para monitorar sua VPS (CPU, RAM, serviços).", difficulty: "dificil", xp: 40 },
            ExploreItem { title: "Diário com criptografia", description: "Implemente um diário local com criptografia de ponta a ponta.", difficulty: "dificil", xp: 40 },
        ],
        "ascii" => vec![
            ExploreItem { title: "Retrato em ASCII", description: "Converta uma foto sua em ASCII com bom contraste.", difficulty: "facil", xp: 15 },
            ExploreItem { title: "Logo do projeto em ASCII", description: "Desenhe o logo do SysArchX usando apenas caracteres.", difficulty: "medio", xp: 25 },
            ExploreItem { title: "Animação ASCII no terminal", description: "Crie uma animação em quadros usando scripts no terminal.", difficulty: "medio", xp: 30 },
            ExploreItem { title: "Pixel art 32x32", description: "Crie um ícone pixel art no Estúdio e salve na galeria.", difficulty: "facil", xp: 15 },
        ],
        _ => vec![],
    }
}

struct PixelCanvas {
    w: usize,
    h: usize,
    pixels: Vec<[u8; 4]>, // rgba
    color: [u8; 3],
}

impl PixelCanvas {
    fn new(w: usize, h: usize) -> Self {
        Self { w, h, pixels: vec![[13,17,23,255]; w*h], color: [47, 129, 247] }
    }
    fn clear(&mut self) {
        for p in &mut self.pixels { *p = [13,17,23,255]; }
    }
    fn ui(&mut self, ui: &mut egui::Ui, pal: Palette) {
        let cell = 14.0;
        let size = Vec2::new(self.w as f32 * cell, self.h as f32 * cell);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::same(4), pal.surface2);
        // handle drawing
        if resp.clicked() || resp.dragged() {
            let pos = resp.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.hover_pos()));
            if let Some(pos) = pos {
                let x = ((pos.x - rect.left()) / cell).floor() as isize;
                let y = ((pos.y - rect.top()) / cell).floor() as isize;
                if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
                    let idx = (y as usize) * self.w + (x as usize);
                    let erase = ui.input(|i| i.pointer.secondary_down());
                    if erase { self.pixels[idx] = [13,17,23,255]; }
                    else { self.pixels[idx] = [self.color[0], self.color[1], self.color[2], 255]; }
                }
            }
        }
        // draw pixels
        for y in 0..self.h {
            for x in 0..self.w {
                let px = self.pixels[y*self.w + x];
                let r = Rect::from_min_size(Pos2::new(rect.left() + x as f32*cell, rect.top()+y as f32*cell), Vec2::new(cell-1.0, cell-1.0));
                painter.rect_filled(r, CornerRadius::same(1), Color32::from_rgba_unmultiplied(px[0], px[1], px[2], px[3]));
            }
        }
        painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }
}

impl SysArchXApp {
    fn tab_curso_git(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.horizontal_top(|ui| {
            // left: modules
            ui.allocate_ui_with_layout(Vec2::new(240.0, ui.available_height().max(400.0)), egui::Layout::top_down(egui::Align::Min), |ui| {
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Módulos", p);
                    ui.add_space(6.0);
                    let modules = git_course_modules();
                    for (mi, m) in modules.iter().enumerate() {
                        let selected = self.course_module == mi;
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
                        if resp.clicked() { self.course_module = mi; self.course_lesson = 0; }
                        let bg = if selected { p.accent.linear_multiply(0.18) } else if resp.hovered() { p.surface2 } else { Color32::TRANSPARENT };
                        ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
                        ui.painter().text(Pos2::new(rect.left()+8.0, rect.center().y), egui::Align2::LEFT_CENTER, format!("{}. {}", mi+1, m.title), FontId::proportional(12.5), if selected { p.text } else { p.text_muted });
                    }
                });
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                let modules = git_course_modules();
                let module = &modules[self.course_module.min(modules.len()-1)];
                card_frame(p).show(ui, |ui| {
                    section_title(ui, module.title, p);
                    ui.add_space(4.0);
                    muted(ui, module.description, p);
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for (li, l) in module.lessons.iter().enumerate() {
                            if ui.selectable_label(self.course_lesson == li, l.title).clicked() { self.course_lesson = li; }
                        }
                    });
                    ui.add_space(8.0);
                    let lesson = &module.lessons[self.course_lesson.min(module.lessons.len()-1)];
                    ui.label(RichText::new(lesson.title).size(16.0).color(p.text).strong());
                    ui.add_space(4.0);
                    ui.label(RichText::new(lesson.content).size(13.0).color(p.text));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Comandos").size(13.0).color(p.text_muted));
                    for cmd in lesson.commands {
                        egui::Frame::none().fill(p.bg).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(10,6)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(*cmd).font(FontId::monospace(12.5)).color(p.accent2));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Copiar").clicked() { ui.ctx().copy_text(cmd.to_string()); }
                                    if ui.small_button("Testar no lab").clicked() { self.lab_input = cmd.to_string(); self.run_lab_command(); }
                                });
                            });
                        });
                        ui.add_space(4.0);
                    }
                });

                ui.add_space(8.0);
                card_frame(p).show(ui, |ui| {
                    section_title(ui, "Laboratório Git (sandbox local)", p);
                    muted(ui, &format!("Diretório: {}", self.lab_cwd.display()), p);
                    ui.add_space(6.0);
                    ScrollArea::vertical().max_height(180.0).id_salt("lab_out").stick_to_bottom(true).show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(&self.lab_output).font(FontId::monospace(12.0)).color(p.text)).selectable(true));
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("$").font(FontId::monospace(13.0)).color(p.green));
                        let resp = ui.add(egui::TextEdit::singleline(&mut self.lab_input).font(egui::TextStyle::Monospace).desired_width(ui.available_width()-90.0).hint_text("git status"));
                        let run = ui.button("Executar").clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                        if run { self.run_lab_command(); }
                    });
                    ui.horizontal(|ui| {
                        if ui.small_button("Resetar sandbox").clicked() {
                            let _ = std::fs::remove_dir_all(&self.lab_cwd);
                            let _ = std::fs::create_dir_all(&self.lab_cwd);
                            self.lab_output = "Sandbox recriado.\n".into();
                        }
                        if ui.small_button("git status").clicked() { self.lab_input = "git status".into(); self.run_lab_command(); }
                    });
                });
            });
        });
    }

    fn run_lab_command(&mut self) {
        let cmd = self.lab_input.trim().to_string();
        if cmd.is_empty() { return; }
        self.lab_output.push_str(&format!("\n$ {}\n", cmd));
        // allow only safe git/basic commands in sandbox
        let allowed_prefixes = ["git ", "ls", "pwd", "cat ", "echo ", "mkdir ", "touch ", "rm ", "mv ", "cp "];
        let is_allowed = allowed_prefixes.iter().any(|p| cmd.starts_with(p)) || cmd == "ls" || cmd == "pwd";
        if !is_allowed {
            self.lab_output.push_str("Comando bloqueado no laboratório. Use comandos git/ls/cat/echo/mkdir/touch.\n");
            self.lab_input.clear();
            return;
        }
        // execute via sh -c in sandbox
        let output = std::process::Command::new("bash")
            .arg("-lc")
            .arg(&cmd)
            .current_dir(&self.lab_cwd)
            .env("GIT_TERMINAL_PROMPT", "0")
            .output();
        match output {
            Ok(o) => {
                let stdout = String::from_utf8_lossy(&o.stdout);
                let stderr = String::from_utf8_lossy(&o.stderr);
                if !stdout.is_empty() { self.lab_output.push_str(&stdout); }
                if !stderr.is_empty() { self.lab_output.push_str(&stderr); }
                if o.status.success() { self.lab_output.push_str(&format!("[ok] exit {}\n", o.status.code().unwrap_or(0))); }
                else { self.lab_output.push_str(&format!("[erro] exit {}\n", o.status.code().unwrap_or(1))); }
            }
            Err(e) => { self.lab_output.push_str(&format!("Erro ao executar: {}\n", e)); }
        }
        self.lab_input.clear();
        // keep output bounded
        if self.lab_output.len() > 12000 {
            let keep = self.lab_output.split_off(self.lab_output.len()-10000);
            self.lab_output = keep;
        }
    }
}

struct CourseModule { title: &'static str, description: &'static str, lessons: Vec<CourseLesson> }
struct CourseLesson { title: &'static str, content: &'static str, commands: &'static [&'static str] }

fn git_course_modules() -> Vec<CourseModule> {
    vec![
        CourseModule { title: "Fundamentos", description: "Entenda o que é Git, repositório, working tree e staging area.", lessons: vec![
            CourseLesson { title: "O que é Git", content: "Git é um sistema de controle de versão distribuído. Ele registra snapshots do seu projeto, permite voltar no tempo e colaborar com segurança.", commands: &["git --version", "git help"] },
            CourseLesson { title: "Criar repositório", content: "Um repositório Git começa com git init. O diretório .git guarda todo o histórico.", commands: &["mkdir meu-projeto", "cd meu-projeto", "git init", "git status"] },
            CourseLesson { title: "Configuração inicial", content: "Configure seu nome e email para que os commits tenham autoria correta.", commands: &["git config --global user.name \"Seu Nome\"", "git config --global user.email \"voce@exemplo.com\"", "git config --list"] },
        ]},
        CourseModule { title: "Commits e Desfazer Erros", description: "Aprenda o ciclo add/commit e como desfazer com segurança.", lessons: vec![
            CourseLesson { title: "Staging e commit", content: "git add coloca mudanças na staging area; git commit grava um snapshot no histórico.", commands: &["echo \"ola\" > README.md", "git add README.md", "git commit -m \"primeiro commit\"", "git log --oneline"] },
            CourseLesson { title: "Ver diferenças", content: "Use git diff para ver o que mudou antes de commitar.", commands: &["echo \"linha 2\" >> README.md", "git diff", "git add README.md", "git diff --staged"] },
            CourseLesson { title: "Desfazer com segurança", content: "git restore desfaz mudanças locais; git reset move a staging; git revert cria um commit que desfaz outro.", commands: &["git restore --staged README.md", "git restore README.md", "git revert HEAD"] },
        ]},
        CourseModule { title: "Branches e Merge", description: "Trabalhe em linhas paralelas sem quebrar a principal.", lessons: vec![
            CourseLesson { title: "Criar e trocar branch", content: "Branches isolam trabalho. Crie uma branch para cada feature/correção.", commands: &["git branch", "git switch -c feature-login", "git switch main"] },
            CourseLesson { title: "Merge", content: "Merge combina histórico de branches. Resolva conflitos quando o mesmo trecho foi alterado.", commands: &["git merge feature-login", "git log --oneline --graph --all"] },
            CourseLesson { title: "Conflitos", content: "Conflitos acontecem quando Git não consegue decidir automaticamente. Edite os marcadores, adicione e commite.", commands: &["git status", "git add arquivo.txt", "git commit"] },
        ]},
        CourseModule { title: "Remotos, SSH, Gitea e GitHub", description: "Conecte seu repo local a um remoto (Gitea/GitHub) com segurança.", lessons: vec![
            CourseLesson { title: "Remotos", content: "Um remoto é uma cópia do repositório em outro lugar. origin é o nome padrão.", commands: &["git remote -v", "git remote add origin http://127.0.0.1:3000/usuario/repo.git", "git push -u origin main"] },
            CourseLesson { title: "SSH", content: "SSH evita digitar senha e é mais seguro. Gere uma chave e cadastre no Gitea/GitHub.", commands: &["ssh-keygen -t ed25519 -C \"voce@exemplo.com\"", "cat ~/.ssh/id_ed25519.pub"] },
            CourseLesson { title: "Clone e pull", content: "Clone baixa um repo existente. Pull traz mudanças do remoto.", commands: &["git clone http://127.0.0.1:3000/usuario/repo.git", "git pull --rebase"] },
        ]},
        CourseModule { title: "Pull Requests e Releases", description: "Colabore com revisão e publique versões.", lessons: vec![
            CourseLesson { title: "Pull Request", content: "PR é um pedido para mesclar sua branch. No Gitea/GitHub você abre um PR, revisa e faz merge.", commands: &["git push -u origin feature-login"] },
            CourseLesson { title: "Tags e releases", content: "Tags marcam versões. Releases empacotam binários e notas.", commands: &["git tag -a v0.1.0 -m \"primeira versão\"", "git push origin v0.1.0"] },
            CourseLesson { title: "Boas práticas", content: "Commits pequenos, mensagens claras, branch por feature, README e .gitignore.", commands: &["echo target/ > .gitignore", "git add .gitignore", "git commit -m \"add gitignore\""] },
        ]},
    ]
}
