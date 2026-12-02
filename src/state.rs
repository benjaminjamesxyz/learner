use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Learning domain. Everything user-facing (prompts, curriculum, lesson
/// library) is scoped to one domain; the user picks one at first launch
/// and can switch from the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Domain {
    #[default]
    Embedded,
    SystemsDesign,
    ComputerArchitecture,
    Networking,
    DatabaseInternals,
    SecurityCryptography,
    OsInternals,
    MlSystems,
}

impl Domain {
    pub const ALL: [Domain; 8] = [
        Domain::Embedded,
        Domain::SystemsDesign,
        Domain::ComputerArchitecture,
        Domain::Networking,
        Domain::DatabaseInternals,
        Domain::SecurityCryptography,
        Domain::OsInternals,
        Domain::MlSystems,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Domain::Embedded => "embedded",
            Domain::SystemsDesign => "systems-design",
            Domain::ComputerArchitecture => "computer-architecture",
            Domain::Networking => "networking",
            Domain::DatabaseInternals => "database-internals",
            Domain::SecurityCryptography => "security-cryptography",
            Domain::OsInternals => "os-internals",
            Domain::MlSystems => "ml-systems",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Domain::Embedded => "Embedded Systems",
            Domain::SystemsDesign => "Systems Design & Architecture",
            Domain::ComputerArchitecture => "Computer Architecture",
            Domain::Networking => "Networking & Protocols",
            Domain::DatabaseInternals => "Database Internals",
            Domain::SecurityCryptography => "Security & Cryptography",
            Domain::OsInternals => "OS Internals",
            Domain::MlSystems => "ML & AI Systems",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Domain> {
        match s {
            "embedded" => Some(Domain::Embedded),
            "systems-design" => Some(Domain::SystemsDesign),
            "computer-architecture" => Some(Domain::ComputerArchitecture),
            "networking" => Some(Domain::Networking),
            "database-internals" => Some(Domain::DatabaseInternals),
            "security-cryptography" => Some(Domain::SecurityCryptography),
            "os-internals" => Some(Domain::OsInternals),
            "ml-systems" => Some(Domain::MlSystems),
            _ => None,
        }
    }
}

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
    #[serde(default)]
    pub domain: Domain,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonMeta {
    pub id: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub from_topic: Option<String>,
    #[serde(default)]
    pub created_at: Option<i64>,
    #[serde(default)]
    pub domain: Domain,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LessonSuggestion {
    pub topic: String,
    pub pct: u32,
}

impl Lesson {
    pub fn suggestions(&self) -> Vec<LessonSuggestion> {
        let mut out = Vec::new();
        if let Some(arr) = &self.related {
            for v in arr {
                let topic = v["topic"]
                    .as_str()
                    .or_else(|| v["title"].as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let pct = v["pct"].as_u64().unwrap_or(80) as u32;
                if !topic.is_empty() {
                    out.push(LessonSuggestion { topic, pct });
                }
            }
        }
        if out.is_empty() {
            out.push(LessonSuggestion {
                topic: format!("Hardware Register Integration for {}", self.title),
                pct: 85,
            });
            out.push(LessonSuggestion {
                topic: format!("Interrupt and Concurrency Hazards in {}", self.title),
                pct: 75,
            });
            out.push(LessonSuggestion {
                topic: format!("Debugging and Hardware Gotchas in {}", self.title),
                pct: 65,
            });
        }
        out
    }
    pub fn to_meta(&self) -> LessonMeta {
        LessonMeta {
            id: self.id.clone(),
            title: self.title.clone(),
            summary: self.summary.clone(),
            from_topic: self.from_topic.clone(),
            created_at: self.created_at,
            domain: self.domain,
        }
    }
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
    /// Active learning domain (which library/curriculum is shown).
    #[serde(default)]
    pub domain: Domain,
    /// False until the user completes the first-launch domain picker.
    #[serde(default)]
    pub domain_chosen: bool,
}

/// Antigravity default: Gemini 4 Hydrogen at Low effort is served on every Google AI plan
/// (fastest tier, same profile as the retired Gemini 3.8 Flash Low it replaces).
pub const DEFAULT_ANTIGRAVITY_MODEL: &str = "gemini-4-hydrogen-low";

fn default_provider() -> String {
    "antigravity".to_string()
}
fn default_base_url() -> String {
    "http://127.0.0.1:8317".to_string()
}
fn default_model() -> String {
    "gemini-4-hydrogen".to_string()
}
fn default_ag_model() -> String {
    DEFAULT_ANTIGRAVITY_MODEL.to_string()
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
            domain: Domain::default(),
            domain_chosen: false,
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
    #[serde(default)]
    pub current_id: Option<String>,
}

pub fn app_data_dir() -> PathBuf {
    // LEARNER_DATA_DIR wins everywhere (useful for tests and portable setups);
    // ESL_DATA_DIR kept as a deprecated alias.
    for var in ["LEARNER_DATA_DIR", "ESL_DATA_DIR"] {
        if let Ok(dir) = std::env::var(var) {
            if !dir.trim().is_empty() {
                return PathBuf::from(dir);
            }
        }
    }
    // Android: the process cwd is "/" (read-only) — resolve the app's internal
    // files directory through the Activity (getFilesDir) via JNI. wry
    // initializes ndk-context before main, so the JVM handle is valid here.
    #[cfg(target_os = "android")]
    {
        if let Some(dir) = android_files_dir() {
            return dir;
        }
    }
    let base = dirs::data_local_dir().or_else(|| {
        std::env::var("HOME")
            .ok()
            .map(|h| PathBuf::from(h).join(".local/share"))
    });
    match base {
        Some(b) => {
            let dir = b.join("com.simson.learner");
            let old = b.join("com.simson.embedded-learner");
            // One-time rename: carry pre-rename data (lessons, progress) over.
            if !dir.exists() && old.exists() {
                return if fs::rename(&old, &dir).is_ok() { dir } else { old };
            }
            dir
        }
        None => PathBuf::from("data"),
    }
}

pub fn state_file_path() -> PathBuf {
    app_data_dir().join("state.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_seed_lessons_parse() {
        let lessons: Vec<Lesson> =
            serde_json::from_str(include_str!("../assets/lessons.json")).unwrap();
        assert!(!lessons.is_empty(), "seed lessons should not be empty");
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

#[cfg(target_os = "android")]
fn android_files_dir() -> Option<PathBuf> {
    use jni::objects::JObject;
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
    let files = env
        .call_method(&activity, "getFilesDir", "()Ljava/io/File;", &[])
        .ok()?
        .l()
        .ok()?;
    let path = env
        .call_method(&files, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .ok()?
        .l()
        .ok()?;
    let jstr: String = env.get_string((&path).into()).ok()?.into();
    if jstr.is_empty() {
        None
    } else {
        Some(PathBuf::from(jstr))
    }
}

/// Persisted window geometry so the desktop app reopens where the user left it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    pub width: f64,
    pub height: f64,
    /// Wayland often denies inner_position; None means restore at WM default.
    pub pos: Option<(f64, f64)>,
    pub maximized: bool,
}

fn window_state_file_path() -> PathBuf {
    app_data_dir().join("window_state.json")
}

pub fn load_window_state() -> Option<WindowState> {
    let bytes = fs::read(window_state_file_path()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save_window_state(ws: &WindowState) {
    if let Ok(json) = serde_json::to_string(ws) {
        let _ = fs::write(window_state_file_path(), json);
    }
}
