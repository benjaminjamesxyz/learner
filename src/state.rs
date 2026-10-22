use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub q: String,
    pub options: Vec<String>,
    pub answer: usize,
    pub explain: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub body: String,
    #[serde(default)]
    pub from_topic: Option<String>,
    #[serde(default)]
    pub quiz: Vec<Question>,
    #[serde(default)]
    pub related: Option<Vec<serde_json::Value>>,
    #[serde(default)]
    pub created_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_provider")]
    pub provider: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_ag_model")]
    pub ag_model: String,
    #[serde(default)]
    pub gcp_project: String,
    #[serde(default = "default_font")]
    pub font: String,
    #[serde(default)]
    pub speed_migrated: Option<bool>,
}

fn default_provider() -> String {
    "antigravity".to_string()
}
fn default_base_url() -> String {
    "http://127.0.0.1:8317".to_string()
}
fn default_model() -> String {
    "gemini-3-flash".to_string()
}
fn default_ag_model() -> String {
    "gemini-3.8-flash-low".to_string()
}
fn default_font() -> String {
    "inter".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            provider: default_provider(),
            base_url: default_base_url(),
            api_key: String::new(),
            model: default_model(),
            ag_model: default_ag_model(),
            gcp_project: String::new(),
            font: default_font(),
            speed_migrated: Some(true),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredState {
    pub lessons: Vec<Lesson>,
    #[serde(default)]
    pub completed: Vec<String>,
    #[serde(default)]
    pub settings: Settings,
}

pub fn app_data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("com.simson.embedded-learner")
}

pub fn state_file_path() -> PathBuf {
    app_data_dir().join("state.json")
}

pub fn load_state() -> StoredState {
    let path = state_file_path();
    if path.exists() {
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(stored) = serde_json::from_slice::<StoredState>(&bytes) {
                return stored;
            }
        }
    }

    // Fallback: embedded seed lessons
    let seed_json = include_str!("../assets/lessons.json");
    let lessons: Vec<Lesson> = serde_json::from_str(seed_json).unwrap_or_default();
    StoredState {
        lessons,
        completed: Vec::new(),
        settings: Settings::default(),
    }
}

pub fn save_state(state: &StoredState) -> Result<(), String> {
    let dir = app_data_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create data dir: {e}"))?;
    let path = state_file_path();
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| format!("failed to write state: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_seed_lessons_parse() {
        let state = load_state();
        assert!(!state.lessons.is_empty(), "seed lessons should not be empty");
        assert_eq!(state.settings.font, "inter");
    }

    #[test]
    fn test_settings_serialization_roundtrip() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        let deserialized: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.provider, "antigravity");
        assert_eq!(deserialized.font, "inter");
    }
}
