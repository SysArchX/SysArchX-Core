use anyhow::{Context, Result};
use chrono::{Duration, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use crate::models::*;
use crate::xp;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open_default() -> Result<Self> {
        let path = default_db_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        Self::open(path)
    }

    /// Abre o banco padrão; se não for possível (ex.: Android, onde o
    /// caminho de dados pode não ser válido), usa um banco em memória
    /// para não crashar na inicialização do app.
    pub fn open_default_or_memory() -> Self {
        match Self::open_default() {
            Ok(db) => db,
            Err(_) => Self::open(PathBuf::from(":memory:"))
                .expect("failed to open in-memory db"),
        }
    }

    pub fn open(path: PathBuf) -> Result<Self> {
        let conn = Connection::open(&path)
            .with_context(|| format!("failed to open db at {}", path.display()))?;
        conn.pragma_update(None, "journal_mode", "WAL").ok();
        conn.pragma_update(None, "synchronous", "NORMAL").ok();
        let db = Self { conn: Mutex::new(conn) };
        db.migrate()?;
        db.ensure_profile()?;
        Ok(db)
    }

    fn c(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().expect("db mutex poisoned")
    }

    fn migrate(&self) -> Result<()> {
        let c = self.c();
        c.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS profile (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                name TEXT NOT NULL DEFAULT 'Lazaro',
                xp INTEGER NOT NULL DEFAULT 0,
                level INTEGER NOT NULL DEFAULT 1,
                current_streak INTEGER NOT NULL DEFAULT 0,
                longest_streak INTEGER NOT NULL DEFAULT 0,
                last_active_date TEXT,
                selected_theme TEXT NOT NULL DEFAULT 'github_dark',
                openrouter_key TEXT NOT NULL DEFAULT '',
                openrouter_model TEXT NOT NULL DEFAULT '',
                gitea_url TEXT NOT NULL DEFAULT 'http://127.0.0.1:3000',
                gitea_token TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS activity_days (
                date TEXT PRIMARY KEY,
                count INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT '',
                folder TEXT NOT NULL DEFAULT '',
                tags TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                done INTEGER NOT NULL DEFAULT 0,
                project TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                completed_at TEXT,
                xp_reward INTEGER NOT NULL DEFAULT 15,
                source TEXT NOT NULL DEFAULT 'manual'
            );

            CREATE TABLE IF NOT EXISTS diary (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                rating INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL DEFAULT 'planejado',
                comment TEXT NOT NULL DEFAULT '',
                cover TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS memories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                fact TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS chat_messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS music_tracks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                video_id TEXT NOT NULL,
                title TEXT NOT NULL,
                artist TEXT NOT NULL,
                album TEXT NOT NULL DEFAULT '',
                cover_url TEXT NOT NULL DEFAULT '',
                played_at TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'ytmusic',
                synced INTEGER NOT NULL DEFAULT 1
            );
            CREATE INDEX IF NOT EXISTS idx_music_played_at ON music_tracks(played_at DESC);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_music_unique ON music_tracks(video_id, played_at);

            CREATE TABLE IF NOT EXISTS art_pieces (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                kind TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            "#,
        )?;
        Ok(())
    }

    fn ensure_profile(&self) -> Result<()> {
        let c = self.c();
        let exists: i64 = c.query_row("SELECT COUNT(*) FROM profile WHERE id=1", [], |r| r.get(0))?;
        if exists == 0 {
            c.execute(
                "INSERT INTO profile (id, name, selected_theme, gitea_url, gitea_token) VALUES (1, 'Lazaro', 'github_dark', 'http://127.0.0.1:3000', '')",
                [],
            )?;
        }
        Ok(())
    }

    // -------- Profile / streak / xp --------
    pub fn get_profile(&self) -> Result<Profile> {
        let c = self.c();
        let p = c.query_row(
            "SELECT id,name,xp,level,current_streak,longest_streak,last_active_date,selected_theme,openrouter_key,openrouter_model,gitea_url,gitea_token FROM profile WHERE id=1",
            [],
            |r| Ok(Profile {
                id: r.get(0)?,
                name: r.get(1)?,
                xp: r.get(2)?,
                level: r.get(3)?,
                current_streak: r.get(4)?,
                longest_streak: r.get(5)?,
                last_active_date: r.get(6)?,
                selected_theme: r.get(7)?,
                openrouter_key: r.get(8)?,
                openrouter_model: r.get(9)?,
                gitea_url: r.get(10)?,
                gitea_token: r.get(11)?,
            }),
        )?;
        Ok(p)
    }

    pub fn update_profile_name(&self, name: &str) -> Result<()> {
        self.c().execute("UPDATE profile SET name=?1 WHERE id=1", params![name])?;
        Ok(())
    }

    pub fn set_theme(&self, key: &str) -> Result<()> {
        self.c().execute("UPDATE profile SET selected_theme=?1 WHERE id=1", params![key])?;
        Ok(())
    }

    pub fn set_openrouter(&self, key: &str, model: &str) -> Result<()> {
        self.c().execute("UPDATE profile SET openrouter_key=?1, openrouter_model=?2 WHERE id=1", params![key, model])?;
        Ok(())
    }

    pub fn set_gitea(&self, url: &str, token: &str) -> Result<()> {
        self.c().execute("UPDATE profile SET gitea_url=?1, gitea_token=?2 WHERE id=1", params![url, token])?;
        Ok(())
    }

    pub fn add_xp(&self, amount: i64) -> Result<Profile> {
        let mut p = self.get_profile()?;
        p.xp += amount.max(0);
        p.level = xp::level_for_xp(p.xp);
        let c = self.c();
        c.execute("UPDATE profile SET xp=?1, level=?2 WHERE id=1", params![p.xp, p.level])?;
        drop(c);
        self.get_profile()
    }

    pub fn record_activity_today(&self) -> Result<Profile> {
        let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
        self.record_activity_on(&today)
    }

    pub fn record_activity_on(&self, date: &str) -> Result<Profile> {
        let mut p = self.get_profile()?;
        let today = NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap_or_else(|_| Utc::now().date_naive());
        let yesterday = (today - Duration::days(1)).format("%Y-%m-%d").to_string();
        let today_s = today.format("%Y-%m-%d").to_string();

        let last = p.last_active_date.clone();
        if last.as_deref() == Some(today_s.as_str()) {
            // already counted today; just bump counter
        } else if last.as_deref() == Some(yesterday.as_str()) {
            p.current_streak += 1;
        } else {
            p.current_streak = 1;
        }
        if p.current_streak > p.longest_streak {
            p.longest_streak = p.current_streak;
        }
        p.last_active_date = Some(today_s.clone());
        p.level = xp::level_for_xp(p.xp);

        let c = self.c();
        c.execute(
            "INSERT INTO activity_days(date, count) VALUES(?1, 1) ON CONFLICT(date) DO UPDATE SET count=count+1",
            params![today_s],
        )?;
        c.execute(
            "UPDATE profile SET current_streak=?1, longest_streak=?2, last_active_date=?3, level=?4 WHERE id=1",
            params![p.current_streak, p.longest_streak, p.last_active_date, p.level],
        )?;
        drop(c);
        self.get_profile()
    }

    pub fn activity_days(&self, limit: i64) -> Result<Vec<DayActivity>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT date, count FROM activity_days ORDER BY date DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| Ok(DayActivity { date: r.get(0)?, count: r.get(1)? }))?;
        let mut out = Vec::new();
        for row in rows { out.push(row?); }
        out.reverse();
        Ok(out)
    }

    pub fn activity_map_for_year(&self, year: i32) -> Result<std::collections::HashMap<String, i64>> {
        let start = format!("{:04}-01-01", year);
        let end = format!("{:04}-12-31", year);
        let c = self.c();
        let mut stmt = c.prepare("SELECT date, count FROM activity_days WHERE date >= ?1 AND date <= ?2")?;
        let rows = stmt.query_map(params![start, end], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        let mut map = std::collections::HashMap::new();
        for row in rows { let (d, n) = row?; map.insert(d, n); }
        Ok(map)
    }

    // -------- Notes --------
    pub fn list_notes(&self, query: &str) -> Result<Vec<Note>> {
        let c = self.c();
        let (sql, param): (String, String) = if query.trim().is_empty() {
            ("SELECT id,title,content,folder,tags,created_at,updated_at FROM notes ORDER BY updated_at DESC LIMIT 500".into(), String::new())
        } else {
            let like = format!("%{}%", query.trim().to_lowercase());
            ("SELECT id,title,content,folder,tags,created_at,updated_at FROM notes WHERE lower(title) LIKE ?1 OR lower(content) LIKE ?1 OR lower(tags) LIKE ?1 ORDER BY updated_at DESC LIMIT 500".into(), like)
        };
        let mut stmt = c.prepare(&sql)?;
        let map_row = |r: &rusqlite::Row| Ok(Note {
            id: r.get(0)?, title: r.get(1)?, content: r.get(2)?, folder: r.get(3)?, tags: r.get(4)?, created_at: r.get(5)?, updated_at: r.get(6)?,
        });
        let mut out = Vec::new();
        if param.is_empty() {
            for row in stmt.query_map([], map_row)? { out.push(row?); }
        } else {
            for row in stmt.query_map(params![param], map_row)? { out.push(row?); }
        }
        Ok(out)
    }

    pub fn get_note(&self, id: i64) -> Result<Option<Note>> {
        let c = self.c();
        let r = c.query_row("SELECT id,title,content,folder,tags,created_at,updated_at FROM notes WHERE id=?1", params![id], |r| Ok(Note {
            id: r.get(0)?, title: r.get(1)?, content: r.get(2)?, folder: r.get(3)?, tags: r.get(4)?, created_at: r.get(5)?, updated_at: r.get(6)?,
        })).optional()?;
        Ok(r)
    }

    pub fn upsert_note(&self, id: Option<i64>, title: &str, content: &str, folder: &str, tags: &str) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        let c = self.c();
        if let Some(id) = id {
            c.execute("UPDATE notes SET title=?1, content=?2, folder=?3, tags=?4, updated_at=?5 WHERE id=?6",
                params![title, content, folder, tags, now, id])?;
            Ok(id)
        } else {
            c.execute("INSERT INTO notes(title,content,folder,tags,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6)",
                params![title, content, folder, tags, now, now])?;
            Ok(c.last_insert_rowid())
        }
    }

    pub fn delete_note(&self, id: i64) -> Result<()> {
        self.c().execute("DELETE FROM notes WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn note_count(&self) -> Result<i64> {
        Ok(self.c().query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0))?)
    }

    // -------- Tasks --------
    pub fn list_tasks(&self) -> Result<Vec<Task>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT id,title,done,project,created_at,completed_at,xp_reward,source FROM tasks ORDER BY done ASC, created_at DESC LIMIT 500")?;
        let rows = stmt.query_map([], |r| Ok(Task {
            id: r.get(0)?, title: r.get(1)?, done: r.get::<_, i64>(2)? != 0, project: r.get(3)?, created_at: r.get(4)?, completed_at: r.get(5)?, xp_reward: r.get(6)?, source: r.get(7)?,
        }))?;
        let mut out = Vec::new();
        for row in rows { out.push(row?); }
        Ok(out)
    }

    pub fn add_task(&self, title: &str, project: &str, source: &str, xp_reward: i64) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        let c = self.c();
        c.execute("INSERT INTO tasks(title,done,project,created_at,completed_at,xp_reward,source) VALUES(?1,0,?2,?3,NULL,?4,?5)",
            params![title, project, now, xp_reward, source])?;
        Ok(c.last_insert_rowid())
    }

    pub fn set_task_done(&self, id: i64, done: bool) -> Result<Option<i64>> {
        let now = Utc::now().to_rfc3339();
        let c = self.c();
        let prev: Option<(i64, i64)> = c.query_row("SELECT done, xp_reward FROM tasks WHERE id=?1", params![id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        if let Some((prev_done, reward)) = prev {
            let was_done = prev_done != 0;
            if done && !was_done {
                c.execute("UPDATE tasks SET done=1, completed_at=?1 WHERE id=?2", params![now, id])?;
                return Ok(Some(reward));
            } else if !done && was_done {
                c.execute("UPDATE tasks SET done=0, completed_at=NULL WHERE id=?1", params![id])?;
                return Ok(None);
            }
        }
        Ok(None)
    }

    pub fn delete_task(&self, id: i64) -> Result<()> {
        self.c().execute("DELETE FROM tasks WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn task_counts(&self) -> Result<(i64, i64)> {
        let c = self.c();
        let total: i64 = c.query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0))?;
        let done: i64 = c.query_row("SELECT COUNT(*) FROM tasks WHERE done=1", [], |r| r.get(0))?;
        Ok((done, total))
    }

    // -------- Diary --------
    pub fn list_diary(&self, kind_filter: Option<&str>) -> Result<Vec<DiaryEntry>> {
        let c = self.c();
        let base = "SELECT id,kind,title,rating,status,comment,cover,created_at,updated_at FROM diary";
        let (sql, param) = match kind_filter {
            Some(k) if !k.is_empty() && k != "todos" => (format!("{} WHERE kind=?1 ORDER BY updated_at DESC LIMIT 500", base), Some(k.to_string())),
            _ => (format!("{} ORDER BY updated_at DESC LIMIT 500", base), None),
        };
        let mut stmt = c.prepare(&sql)?;
        let map_row = |r: &rusqlite::Row| Ok(DiaryEntry {
            id: r.get(0)?, kind: r.get(1)?, title: r.get(2)?, rating: r.get(3)?, status: r.get(4)?, comment: r.get(5)?, cover: r.get(6)?, created_at: r.get(7)?, updated_at: r.get(8)?,
        });
        let mut out = Vec::new();
        if let Some(p) = param {
            for row in stmt.query_map(params![p], map_row)? { out.push(row?); }
        } else {
            for row in stmt.query_map([], map_row)? { out.push(row?); }
        }
        Ok(out)
    }

    pub fn upsert_diary(&self, id: Option<i64>, kind: &str, title: &str, rating: i64, status: &str, comment: &str, cover: &str) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        let c = self.c();
        if let Some(id) = id {
            c.execute("UPDATE diary SET kind=?1,title=?2,rating=?3,status=?4,comment=?5,cover=?6,updated_at=?7 WHERE id=?8",
                params![kind,title,rating,status,comment,cover,now,id])?;
            Ok(id)
        } else {
            c.execute("INSERT INTO diary(kind,title,rating,status,comment,cover,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
                params![kind,title,rating,status,comment,cover,now,now])?;
            Ok(c.last_insert_rowid())
        }
    }

    pub fn delete_diary(&self, id: i64) -> Result<()> { self.c().execute("DELETE FROM diary WHERE id=?1", params![id])?; Ok(()) }

    // -------- Memories --------
    pub fn list_memories(&self, limit: i64) -> Result<Vec<MemoryFact>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT id,fact,created_at FROM memories ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| Ok(MemoryFact { id: r.get(0)?, fact: r.get(1)?, created_at: r.get(2)? }))?;
        let mut out = Vec::new();
        for row in rows { out.push(row?); }
        Ok(out)
    }
    pub fn add_memory(&self, fact: &str) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        let c = self.c();
        // avoid exact duplicates
        let exists: i64 = c.query_row("SELECT COUNT(*) FROM memories WHERE fact=?1", params![fact], |r| r.get(0)).unwrap_or(0);
        if exists > 0 { return Ok(0); }
        c.execute("INSERT INTO memories(fact,created_at) VALUES(?1,?2)", params![fact, now])?;
        Ok(c.last_insert_rowid())
    }
    pub fn delete_memory(&self, id: i64) -> Result<()> { self.c().execute("DELETE FROM memories WHERE id=?1", params![id])?; Ok(()) }

    // -------- Chat --------
    pub fn list_chat(&self, limit: i64) -> Result<Vec<ChatMessage>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT id,role,content,created_at FROM chat_messages ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| Ok(ChatMessage { id: r.get(0)?, role: r.get(1)?, content: r.get(2)?, created_at: r.get(3)? }))?;
        let mut out = Vec::new();
        for row in rows { out.push(row?); }
        out.reverse();
        Ok(out)
    }
    pub fn add_chat(&self, role: &str, content: &str) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        let c = self.c();
        c.execute("INSERT INTO chat_messages(role,content,created_at) VALUES(?1,?2,?3)", params![role,content,now])?;
        Ok(c.last_insert_rowid())
    }
    pub fn clear_chat(&self) -> Result<()> { self.c().execute("DELETE FROM chat_messages", [])?; Ok(()) }

    // -------- Music --------
    pub fn upsert_music(&self, t: &MusicTrack) -> Result<()> {
        let c = self.c();
        c.execute(
            "INSERT OR IGNORE INTO music_tracks(video_id,title,artist,album,cover_url,played_at,source,synced) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![t.video_id, t.title, t.artist, t.album, t.cover_url, t.played_at, t.source, if t.synced {1} else {0}],
        )?;
        Ok(())
    }
    pub fn latest_music(&self) -> Result<Option<MusicTrack>> {
        let c = self.c();
        let r = c.query_row("SELECT id,video_id,title,artist,album,cover_url,played_at,source,synced FROM music_tracks ORDER BY played_at DESC, id DESC LIMIT 1", [], |r| Ok(MusicTrack {
            id: r.get(0)?, video_id: r.get(1)?, title: r.get(2)?, artist: r.get(3)?, album: r.get(4)?, cover_url: r.get(5)?, played_at: r.get(6)?, source: r.get(7)?, synced: r.get::<_,i64>(8)? != 0,
        })).optional()?;
        Ok(r)
    }
    pub fn recent_music(&self, limit: i64) -> Result<Vec<MusicTrack>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT id,video_id,title,artist,album,cover_url,played_at,source,synced FROM music_tracks ORDER BY played_at DESC, id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| Ok(MusicTrack {
            id: r.get(0)?, video_id: r.get(1)?, title: r.get(2)?, artist: r.get(3)?, album: r.get(4)?, cover_url: r.get(5)?, played_at: r.get(6)?, source: r.get(7)?, synced: r.get::<_,i64>(8)? != 0,
        }))?;
        let mut out = Vec::new(); for row in rows { out.push(row?); } Ok(out)
    }
    pub fn top_artists(&self, limit: i64) -> Result<Vec<(String, i64)>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT artist, COUNT(*) as c FROM music_tracks WHERE artist != '' GROUP BY artist ORDER BY c DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let mut out=Vec::new(); for row in rows { out.push(row?); } Ok(out)
    }
    pub fn top_tracks(&self, limit: i64) -> Result<Vec<(String, String, i64)>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT title, artist, COUNT(*) as c FROM music_tracks WHERE title != '' GROUP BY title, artist ORDER BY c DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let mut out=Vec::new(); for row in rows { out.push(row?); } Ok(out)
    }
    pub fn music_count(&self) -> Result<i64> {
        Ok(self.c().query_row("SELECT COUNT(*) FROM music_tracks", [], |r| r.get(0))?)
    }

    // -------- Art --------
    pub fn list_art(&self, limit: i64) -> Result<Vec<ArtPiece>> {
        let c = self.c();
        let mut stmt = c.prepare("SELECT id,title,kind,content,created_at FROM art_pieces ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| Ok(ArtPiece { id:r.get(0)?, title:r.get(1)?, kind:r.get(2)?, content:r.get(3)?, created_at:r.get(4)? }))?;
        let mut out=Vec::new(); for row in rows { out.push(row?); } Ok(out)
    }
    pub fn add_art(&self, title:&str, kind:&str, content:&str) -> Result<i64> {
        let now = Utc::now().to_rfc3339();
        let c = self.c();
        c.execute("INSERT INTO art_pieces(title,kind,content,created_at) VALUES(?1,?2,?3,?4)", params![title,kind,content,now])?;
        Ok(c.last_insert_rowid())
    }
    pub fn delete_art(&self, id:i64) -> Result<()> { self.c().execute("DELETE FROM art_pieces WHERE id=?1", params![id])?; Ok(()) }

    // -------- Stats / summary --------
    pub fn stats(&self) -> Result<Stats> {
        let p = self.get_profile()?;
        let c = self.c();
        let active_days: i64 = c.query_row("SELECT COUNT(*) FROM activity_days", [], |r| r.get(0)).unwrap_or(0);
        let total_notes: i64 = c.query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0)).unwrap_or(0);
        let total_tasks_done: i64 = c.query_row("SELECT COUNT(*) FROM tasks WHERE done=1", [], |r| r.get(0)).unwrap_or(0);
        let total_diary: i64 = c.query_row("SELECT COUNT(*) FROM diary", [], |r| r.get(0)).unwrap_or(0);
        let total_art: i64 = c.query_row("SELECT COUNT(*) FROM art_pieces", [], |r| r.get(0)).unwrap_or(0);
        let total_music: i64 = c.query_row("SELECT COUNT(*) FROM music_tracks", [], |r| r.get(0)).unwrap_or(0);
        Ok(Stats { active_days, current_streak: p.current_streak, longest_streak: p.longest_streak, total_notes, total_tasks_done, total_diary, total_art, total_music, xp: p.xp, level: p.level })
    }

    pub fn context_summary(&self) -> Result<String> {
        let p = self.get_profile()?;
        let stats = self.stats()?;
        let recent_notes: Vec<Note> = self.list_notes("")?.into_iter().take(5).collect();
        let recent_music = self.recent_music(5)?;
        let tasks = self.list_tasks()?;
        let open_tasks: Vec<&Task> = tasks.iter().filter(|t| !t.done).take(8).collect();
        let mems = self.list_memories(12)?;
        let mut s = String::new();
        s.push_str(&format!("Perfil: {} | Nivel: {} | XP: {} | Sequencia atual: {} dias | Maior sequencia: {} dias\n", p.name, p.level, p.xp, p.current_streak, p.longest_streak));
        s.push_str(&format!("Totais: notas={}, tarefas concluidas={}, diario={}, artes={}, musicas={}\n", stats.total_notes, stats.total_tasks_done, stats.total_diary, stats.total_art, stats.total_music));
        if !open_tasks.is_empty() {
            s.push_str("Tarefas abertas: ");
            let names: Vec<String> = open_tasks.iter().map(|t| t.title.clone()).collect();
            s.push_str(&names.join("; "));
            s.push('\n');
        }
        if !recent_notes.is_empty() {
            s.push_str("Notas recentes: ");
            let names: Vec<String> = recent_notes.iter().map(|n| n.title.clone()).collect();
            s.push_str(&names.join("; "));
            s.push('\n');
        }
        if !recent_music.is_empty() {
            s.push_str("Ultimas musicas (YouTube Music): ");
            let names: Vec<String> = recent_music.iter().map(|m| format!("{} - {}", m.title, m.artist)).collect();
            s.push_str(&names.join(" | "));
            s.push('\n');
        }
        if !mems.is_empty() {
            s.push_str("Fatos sobre o usuario (memoria):\n");
            for m in mems.iter().take(10) {
                s.push_str(&format!("- {}\n", m.fact));
            }
        }
        Ok(s)
    }

    // -------- Settings --------
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let c = self.c();
        let r = c.query_row("SELECT value FROM settings WHERE key=?1", params![key], |r| r.get(0)).optional()?;
        Ok(r)
    }
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        let c = self.c();
        c.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key,value])?;
        Ok(())
    }
}

pub fn default_db_path() -> PathBuf {
    if let Ok(p) = std::env::var("SYSARCHX_DB") {
        return PathBuf::from(p);
    }
    if let Some(dirs) = directories::ProjectDirs::from("com", "sysarchx", "SysArchX") {
        return dirs.data_dir().join("sysarchx.db");
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join("sysarchx.db")
}

pub fn today_str() -> String {
    Utc::now().date_naive().format("%Y-%m-%d").to_string()
}
