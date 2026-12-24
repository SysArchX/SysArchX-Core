use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Profile {
    pub id: i64,
    pub name: String,
    pub xp: i64,
    pub level: i64,
    pub current_streak: i64,
    pub longest_streak: i64,
    pub last_active_date: Option<String>, // YYYY-MM-DD
    pub selected_theme: String,
    pub openrouter_key: String,
    pub openrouter_model: String,
    pub gitea_url: String,
    pub gitea_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub folder: String,
    pub tags: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
    pub project: String,
    pub created_at: String,
    pub completed_at: Option<String>,
    pub xp_reward: i64,
    pub source: String, // manual, challenge, project
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiaryEntry {
    pub id: i64,
    pub kind: String, // jogo, serie, anime, musica, sistema
    pub title: String,
    pub rating: i64, // 1-10
    pub status: String, // concluido, em_andamento, abandonado, planejado
    pub comment: String,
    pub cover: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryFact {
    pub id: i64,
    pub fact: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: i64,
    pub role: String, // user, assistant, system
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicTrack {
    pub id: i64,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover_url: String,
    pub played_at: String, // ISO
    pub source: String,    // ytmusic
    pub synced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover_url: String,
    pub video_id: String,
    pub played_at: String,
    pub synced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Stats {
    pub active_days: i64,
    pub current_streak: i64,
    pub longest_streak: i64,
    pub total_notes: i64,
    pub total_tasks_done: i64,
    pub total_diary: i64,
    pub total_art: i64,
    pub total_music: i64,
    pub xp: i64,
    pub level: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayActivity {
    pub date: String, // YYYY-MM-DD
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtPiece {
    pub id: i64,
    pub title: String,
    pub kind: String, // ascii, pixel
    pub content: String, // ascii text or json pixels
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GiteaRepo {
    pub name: String,
    pub full_name: String,
    pub description: String,
    pub html_url: String,
    pub clone_url: String,
    pub stars: i64,
    pub open_issues: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GiteaCommit {
    pub sha: String,
    pub message: String,
    pub author: String,
    pub date: String,
    pub repo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GiteaIssue {
    pub number: i64,
    pub title: String,
    pub state: String,
    pub body: String,
    pub repo: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OpenRouterModel {
    pub id: String,
    pub name: String,
    pub context_length: Option<i64>,
    pub is_free: bool,
    pub prompt_price: String,
    pub completion_price: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Challenge {
    pub id: String,
    pub category: String, // distros, terminal, apps, ascii
    pub title: String,
    pub description: String,
    pub difficulty: String, // facil, medio, dificil
    pub xp: i64,
}
