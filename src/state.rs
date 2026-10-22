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
    #[serde(default)]
    pub current_id: Option<String>,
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
        current_id: None,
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

pub fn extract_and_sanitize_json(raw: &str) -> Result<String, String> {
    let start = raw.find('{').ok_or_else(|| {
        let snippet: String = raw.chars().take(120).collect();
        format!("no JSON object '{{' found in AI response: \"{snippet}...\"")
    })?;
    let end = raw.rfind('}').ok_or_else(|| {
        "no closing '}' found in AI response".to_string()
    })?;
    if end <= start {
        return Err("malformed JSON bounds in AI response".to_string());
    }
    let slice = &raw[start..=end];

    // Sanitize unescaped control characters inside string literals (e.g. raw newlines in markdown)
    let mut out = String::with_capacity(slice.len() + 64);
    let mut in_str = false;
    let mut escape = false;
    for c in slice.chars() {
        if escape {
            out.push(c);
            escape = false;
        } else if c == '\\' {
            out.push(c);
            escape = true;
        } else if c == '"' {
            in_str = !in_str;
            out.push(c);
        } else if in_str {
            match c {
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                other => out.push(other),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn clean_trailing_commas(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    let mut i = 0;
    while i < len {
        if chars[i] == ',' {
            let mut j = i + 1;
            while j < len && chars[j].is_whitespace() {
                j += 1;
            }
            if j < len && (chars[j] == '}' || chars[j] == ']') {
                i += 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn parse_lesson_response(raw: &str, fallback_topic: &str) -> Result<Lesson, String> {
    let sanitized = extract_and_sanitize_json(raw)?;

    let val: serde_json::Value = serde_json::from_str(&sanitized)
        .or_else(|orig_err| {
            let trailing_fixed = clean_trailing_commas(&sanitized);
            serde_json::from_str(&trailing_fixed).map_err(|_| {
                let snippet: String = raw.chars().take(160).collect();
                format!("JSON syntax error ({orig_err}). Response snippet: \"{snippet}\"")
            })
        })?;

    let title = val["title"]
        .as_str()
        .or_else(|| val["name"].as_str())
        .or_else(|| val["lessonTitle"].as_str())
        .unwrap_or(fallback_topic)
        .trim()
        .to_string();

    let summary = val["summary"]
        .as_str()
        .or_else(|| val["desc"].as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let body = val["body"]
        .as_str()
        .or_else(|| val["content"].as_str())
        .or_else(|| val["markdown"].as_str())
        .or_else(|| val["lesson"].as_str())
        .unwrap_or("")
        .to_string();

    if body.trim().is_empty() {
        return Err("AI returned a lesson with empty body/content".to_string());
    }

    let mut quiz_vec = Vec::new();
    if let Some(q_arr) = val["quiz"].as_array() {
        for q_val in q_arr {
            let q_text = q_val["q"].as_str().unwrap_or("").trim().to_string();
            let mut opts = Vec::new();
            if let Some(o_arr) = q_val["options"].as_array() {
                for o in o_arr {
                    if let Some(s) = o.as_str() {
                        opts.push(s.trim().to_string());
                    }
                }
            }
            let ans = q_val["answer"].as_u64().unwrap_or(0) as usize;
            let exp = q_val["explain"].as_str().unwrap_or("").trim().to_string();
            if !q_text.is_empty() && !opts.is_empty() {
                quiz_vec.push(Question {
                    q: q_text,
                    options: opts,
                    answer: ans.min(3),
                    explain: exp,
                });
            }
        }
    }

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let new_id = format!("gen_{timestamp}");

    Ok(Lesson {
        id: new_id,
        title,
        summary,
        body,
        from_topic: Some(fallback_topic.to_string()),
        quiz: quiz_vec,
        related: val["related"].as_array().cloned(),
        created_at: Some(timestamp),
    })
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

    #[test]
    fn test_parse_lesson_response_with_preamble_and_fences() {
        let raw = r##"Here is the lesson on SPI:
```json
{
  "title": "SPI Bus Protocol",
  "summary": "Serial Peripheral Interface deep dive",
  "body": "# SPI Bus\n\nFull duplex synchronous bus.",
  "quiz": [
    { "q": "What does MOSI stand for?", "options": ["Master Out Slave In", "Memory On State In", "Main Output Single In", "Master Only Serial In"], "answer": 0, "explain": "Master Out Slave In is the transmit line." }
  ]
}
```
Hope this was helpful!"##;
        let l = parse_lesson_response(raw, "SPI").expect("should parse successfully");
        assert_eq!(l.title, "SPI Bus Protocol");
        assert_eq!(l.quiz.len(), 1);
        assert_eq!(l.quiz[0].answer, 0);
    }

    #[test]
    fn test_parse_lesson_response_with_raw_unescaped_newlines() {
        let raw = "{\n  \"title\": \"GPIO Blinky\",\n  \"summary\": \"Test\",\n  \"body\": \"# Heading\nLine 1\nLine 2\",\n  \"quiz\": []\n}";
        let l = parse_lesson_response(raw, "GPIO").expect("should parse unescaped newlines");
        assert_eq!(l.title, "GPIO Blinky");
        assert!(l.body.contains("Line 1\nLine 2"));
    }

    #[test]
    fn test_parse_lesson_response_with_trailing_commas() {
        let raw = r##"{
  "title": "UART Protocol",
  "summary": "Serial comms",
  "body": "# UART\nUniversal Async Receiver Transmitter",
  "quiz": [
    { "q": "Is UART synchronous?", "options": ["No", "Yes", "Maybe", "Always"], "answer": 0, "explain": "It is asynchronous.", },
  ],
}"##;
        let l = parse_lesson_response(raw, "UART").expect("should parse trailing commas");
        assert_eq!(l.title, "UART Protocol");
        assert_eq!(l.quiz.len(), 1);
    }

    #[test]
    fn test_parse_lesson_missing_json_reports_error() {
        let raw = "I am sorry, but I cannot fulfill this request.";
        let err = parse_lesson_response(raw, "UART").unwrap_err();
        assert!(err.contains("no JSON object '{' found"));
    }
}
