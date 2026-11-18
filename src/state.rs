use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Learning domain. Everything user-facing (prompts, curriculum, lesson
/// library) is scoped to one domain; the user picks one at first launch
/// and can switch from the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Domain {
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

impl Default for Domain {
    fn default() -> Self {
        Domain::Embedded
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
    // ESL_DATA_DIR wins everywhere (useful for tests and portable setups).
    if let Ok(dir) = std::env::var("ESL_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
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
    let base = dirs::data_local_dir().or_else(|| std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(".local/share")));
    match base {
        Some(b) => b.join("com.simson.embedded-learner"),
        None => PathBuf::from("data"),
    }
}

pub fn state_file_path() -> PathBuf {
    app_data_dir().join("state.json")
}
#[allow(dead_code)]
pub fn load_state() -> StoredState {
    let path = state_file_path();
    if path.exists() {
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(mut stored) = serde_json::from_slice::<StoredState>(&bytes) {
                if stored.lessons.is_empty() {
                    let seed_json = include_str!("../assets/lessons.json");
                    stored.lessons = serde_json::from_str(seed_json).unwrap_or_default();
                }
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
#[allow(dead_code)]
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
                other if (other as u32) < 0x20 => {
                    out.push_str(&format!("\\u{:04x}", other as u32));
                }
                other => out.push(other),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

/// Public alias used by `prompts::parse_suggestions`.
pub fn clean_trailing_commas_pub(s: &str) -> String {
    clean_trailing_commas(s)
}

fn clean_trailing_commas(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    let mut escape = false;
    let mut i = 0;
    while i < len {
        let c = chars[i];
        if in_str {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_str = false;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == ',' {
            let mut j = i + 1;
            while j < len && chars[j].is_whitespace() {
                j += 1;
            }
            if j < len && (chars[j] == '}' || chars[j] == ']') {
                i += 1;
                continue;
            }
        }
        if c == '"' {
            in_str = true;
        }
        out.push(c);
        i += 1;
    }
    out
}

pub fn parse_lesson_response(raw: &str, fallback_topic: &str) -> Result<Lesson, String> {
    // Tier 1 & 2: Strict & Sanitized JSON Parsing
    if let Ok(sanitized) = extract_and_sanitize_json(raw) {
        let parsed_val = serde_json::from_str::<serde_json::Value>(&sanitized)
            .or_else(|_| {
                let trailing_fixed = clean_trailing_commas(&sanitized);
                serde_json::from_str::<serde_json::Value>(&trailing_fixed)
            });
        if let Ok(val) = parsed_val {
            if let Ok(lesson) = build_lesson_from_value(&val, fallback_topic) {
                return Ok(lesson);
            }
        }
    }

    // Tier 3: Deterministic Content-Aware Field Extractor (Rescues unescaped quotes & syntax errors)
    if let Some(lesson) = extract_lesson_fallback(raw, fallback_topic) {
        return Ok(lesson);
    }

    // Tier 4: Direct Raw Markdown Fallback
    if let Some(lesson) = extract_raw_markdown_fallback(raw, fallback_topic) {
        return Ok(lesson);
    }

    let snippet: String = raw.chars().take(200).collect();
    Err(format!("Could not extract lesson content from AI response. Snippet: \"{snippet}\""))
}

fn build_lesson_from_value(val: &serde_json::Value, fallback_topic: &str) -> Result<Lesson, String> {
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
        return Err("empty body".to_string());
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

    Ok(Lesson {
        id: format!("gen_{timestamp}"),
        title,
        summary,
        body,
        from_topic: Some(fallback_topic.to_string()),
        quiz: quiz_vec,
        related: val["related"].as_array().cloned(),
        created_at: Some(timestamp),
        domain: Domain::default(),
    })
}

fn unescape_json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn extract_quoted_key(s: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{key}\"");
    let key_pos = s.find(&pattern)?;
    let after_key = &s[key_pos + pattern.len()..];
    let colon_pos = after_key.find(':')?;
    let after_colon = after_key[colon_pos + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let content = &after_colon[1..];
    let mut end_pos = 0;
    let mut escape = false;
    let chars: Vec<char> = content.chars().collect();
    while end_pos < chars.len() {
        if escape {
            escape = false;
        } else if chars[end_pos] == '\\' {
            escape = true;
        } else if chars[end_pos] == '"' {
            break;
        }
        end_pos += 1;
    }
    let raw_val: String = chars[..end_pos].iter().collect();
    Some(unescape_json_string(&raw_val))
}

fn extract_body_fallback(s: &str) -> Option<String> {
    for key in &["\"body\"", "\"content\"", "\"markdown\""] {
        if let Some(pos) = s.find(key) {
            let after_key = &s[pos + key.len()..];
            if let Some(colon_pos) = after_key.find(':') {
                let after_colon = after_key[colon_pos + 1..].trim_start();
                if let Some(start_quote) = after_colon.strip_prefix('"') {
                    let end_markers = [
                        "\",\n  \"quiz\"",
                        "\",\r\n  \"quiz\"",
                        "\", \"quiz\"",
                        "\",\"quiz\"",
                        "\",\n  \"related\"",
                        "\",\r\n  \"related\"",
                        "\", \"related\"",
                        "\",\"related\"",
                        "\",\n  \"title\"",
                        "\", \"title\"",
                    ];
                    let mut best_end = None;
                    for marker in &end_markers {
                        if let Some(m_pos) = start_quote.find(marker) {
                            if best_end.is_none() || m_pos < best_end.unwrap() {
                                best_end = Some(m_pos);
                            }
                        }
                    }
                    if let Some(end_idx) = best_end {
                        let raw_body = &start_quote[..end_idx];
                        return Some(unescape_json_string(raw_body));
                    } else if let Some(quiz_pos) = start_quote.find("\"quiz\"") {
                        let before_quiz = &start_quote[..quiz_pos];
                        if let Some(last_q) = before_quiz.rfind('"') {
                            return Some(unescape_json_string(&before_quiz[..last_q]));
                        }
                    } else if let Some(rel_pos) = start_quote.find("\"related\"") {
                        let before_rel = &start_quote[..rel_pos];
                        if let Some(last_q) = before_rel.rfind('"') {
                            return Some(unescape_json_string(&before_rel[..last_q]));
                        }
                    }
                    if let Some(last_quote) = start_quote.rfind('"') {
                        let tail = start_quote[last_quote + 1..].trim();
                        if tail == "}" || tail.is_empty() {
                            return Some(unescape_json_string(&start_quote[..last_quote]));
                        }
                    }
                    return Some(unescape_json_string(start_quote));
                }
            }
        }
    }
    None
}

fn split_json_array_items(s: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut escape = false;
    for c in s.chars() {
        if escape {
            cur.push(c);
            escape = false;
        } else if c == '\\' && in_str {
            cur.push(c);
            escape = true;
        } else if c == '"' {
            in_str = !in_str;
            cur.push(c);
        } else if c == ',' && !in_str {
            items.push(cur.trim().to_string());
            cur = String::new();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        items.push(cur.trim().to_string());
    }
    items
}

fn extract_quiz_fallback(s: &str) -> Vec<Question> {
    let mut questions = Vec::new();
    let mut search_from = 0;
    while let Some(q_pos) = s[search_from..].find("\"q\"") {
        let actual_pos = search_from + q_pos;
        let snippet = &s[actual_pos..];

        let q_text = extract_quoted_key(snippet, "q").unwrap_or_default();
        if q_text.is_empty() {
            search_from = actual_pos + 3;
            continue;
        }

        let mut opts = Vec::new();
        if let Some(opt_start) = snippet.find("\"options\"") {
            let after_opt = &snippet[opt_start + 9..];
            if let Some(bracket_start) = after_opt.find('[') {
                if let Some(bracket_end) = after_opt.find(']') {
                    let opt_slice = &after_opt[bracket_start + 1..bracket_end];
                    for part in split_json_array_items(opt_slice) {
                        let clean = part.trim().trim_matches('"').trim();
                        if !clean.is_empty() {
                            opts.push(unescape_json_string(clean));
                        }
                    }
                }
            }
        }

        let mut ans = 0;
        if let Some(ans_pos) = snippet.find("\"answer\"") {
            let after_ans = &snippet[ans_pos + 8..];
            if let Some(colon) = after_ans.find(':') {
                let num_str = after_ans[colon + 1..].trim_start();
                if let Some(first_digit) = num_str.chars().next().and_then(|c| c.to_digit(10)) {
                    ans = first_digit as usize;
                }
            }
        }

        let explain = extract_quoted_key(snippet, "explain").unwrap_or_default();

        if !q_text.is_empty() && !opts.is_empty() {
            questions.push(Question {
                q: q_text,
                options: opts,
                answer: ans.min(3),
                explain,
            });
        }
        search_from = actual_pos + 10;
        if questions.len() >= 4 {
            break;
        }
    }
    questions
}

fn extract_related_fallback(s: &str) -> Option<Vec<serde_json::Value>> {
    let rel_pos = s.find("\"related\"")?;
    let after_rel = &s[rel_pos + 9..];
    let b_start = after_rel.find('[')?;
    let b_end = after_rel.find(']')?;
    let slice = &after_rel[b_start + 1..b_end];
    let mut list = Vec::new();
    for chunk in slice.split('}') {
        if let Some(topic) = extract_quoted_key(chunk, "topic") {
            let pct = if let Some(pct_pos) = chunk.find("\"pct\"") {
                let after_pct = &chunk[pct_pos + 5..];
                if let Some(c_pos) = after_pct.find(':') {
                    after_pct[c_pos + 1..]
                        .chars()
                        .take_while(|c| c.is_ascii_digit())
                        .collect::<String>()
                        .parse::<i64>()
                        .unwrap_or(80)
                } else {
                    80
                }
            } else {
                80
            };
            list.push(serde_json::json!({
                "topic": topic,
                "pct": pct
            }));
        }
    }
    if list.is_empty() { None } else { Some(list) }
}

pub fn extract_lesson_fallback(raw: &str, fallback_topic: &str) -> Option<Lesson> {
    let title = extract_quoted_key(raw, "title")
        .or_else(|| extract_quoted_key(raw, "name"))
        .unwrap_or_else(|| fallback_topic.to_string());

    let summary = extract_quoted_key(raw, "summary")
        .or_else(|| extract_quoted_key(raw, "desc"))
        .unwrap_or_default();

    let body = extract_body_fallback(raw)?;
    if body.trim().len() < 20 {
        return None;
    }

    let quiz = extract_quiz_fallback(raw);
    let related = extract_related_fallback(raw);

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    Some(Lesson {
        id: format!("gen_{timestamp}"),
        title,
        summary,
        body,
        from_topic: Some(fallback_topic.to_string()),
        quiz,
        related,
        created_at: Some(timestamp),
        domain: Domain::default(),
    })
}

fn extract_raw_markdown_fallback(raw: &str, fallback_topic: &str) -> Option<Lesson> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('#') && !trimmed.contains("\n# ") {
        return None;
    }
    let body = trimmed.to_string();
    if body.len() < 80 {
        return None;
    }

    let mut title = fallback_topic.to_string();
    for line in body.lines() {
        if line.starts_with("# ") {
            title = line.trim_start_matches("# ").trim().to_string();
            break;
        }
    }

    let mut summary = String::new();
    for line in body.lines() {
        let l = line.trim();
        if !l.is_empty() && !l.starts_with('#') {
            summary = l.chars().take(120).collect();
            break;
        }
    }

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    Some(Lesson {
        id: format!("gen_{timestamp}"),
        title,
        summary,
        body,
        from_topic: Some(fallback_topic.to_string()),
        quiz: Vec::new(),
        related: None,
        created_at: Some(timestamp),
        domain: Domain::default(),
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
        assert!(err.contains("Could not extract lesson content"));
    }

    #[test]
    fn test_parse_lesson_with_broken_line_19_syntax_error() {
        let raw = r##"{
  "related": [
    { "topic": "Memory Protection Unit (MPU) Configuration for Cache Control", "pct": 85 },
    { "topic": "Interrupt Latency", "pct": 75 }
  ],
  "title": "Memory Protection Unit (MPU) Setup",
  "summary": "Hardware MPU regions and cache attributes",
  "body": "# MPU Setup\n\n```c\nMPU->RBAR = 0x20000000 | "broken unescaped quote on line 19";\n```\n\nGotchas:\nAlignment.",
  "quiz": [
    {
      "q": "What is MPU minimum alignment?",
      "options": ["Region size", "32 bytes", "4 KB", "1 MB"],
      "answer": 0,
      "explain": "Base must align with size."
    }
  ]
}"##;
        let l = parse_lesson_response(raw, "MPU").expect("fallback should deterministically rescue broken line 19");
        assert_eq!(l.title, "Memory Protection Unit (MPU) Setup");
        assert!(l.body.contains("MPU Setup"));
        assert_eq!(l.quiz.len(), 1);
        assert_eq!(l.quiz[0].answer, 0);
    }

    #[test]
    fn test_parse_lesson_raw_markdown_fallback() {
        let raw = "# Interrupt Controller Architecture\n\nThe NVIC handles exception stacking.\n\n```c\nNVIC_EnableIRQ(USART1_IRQn);\n```";
        let l = parse_lesson_response(raw, "NVIC").expect("should extract raw markdown lesson");
        assert_eq!(l.title, "Interrupt Controller Architecture");
        assert!(l.body.contains("NVIC_EnableIRQ"));
    }

    #[test]
    fn test_quiz_options_with_commas_not_split() {
        let raw = r#"{
  "title": "Protocols",
  "summary": "Bus summary",
  "body": "Short but sufficient body.",
  "quiz": [
    { "q": "Which buses?", "options": ["SPI, I2C, and UART", "CAN, LIN", "Only USB", "None"], "answer": 0, "explain": "First." }
  ]
}"#;
        let l = parse_lesson_response(raw, "Protocols").expect("should parse");
        assert_eq!(l.quiz[0].options[0], "SPI, I2C, and UART");
        assert_eq!(l.quiz[0].options[1], "CAN, LIN");
    }

    #[test]
    fn test_clean_trailing_commas_preserves_string_literals() {
        let s = r#"{"code": "foo(1, 2, );", "a": 1,}"#;
        let out = clean_trailing_commas(s);
        assert!(out.contains("foo(1, 2, );"));
        let v: serde_json::Value = serde_json::from_str(&out).expect("literal commas kept, trailing comma removed");
        assert_eq!(v["a"], 1);
    }

    #[test]
    fn test_control_characters_escaped_in_json_strings() {
        let raw = "{\n  \"title\": \"Bell\",\n  \"summary\": \"T\",\n  \"body\": \"line\u{7}bell\u{c}ff\",\n  \"quiz\": []\n}";
        let sanitized = extract_and_sanitize_json(raw).unwrap();
        let v: serde_json::Value = serde_json::from_str(&sanitized).expect("control chars escaped");
        assert_eq!(v["body"], "line\u{7}bell\u{c}ff");
    }

    #[test]
    fn test_concise_lesson_body_survives_fallback() {
        let raw = r##"{"title": "Tiny", "summary": "s", "body": "# T\nA concise lesson body.", "quiz": []}"##;
        let l = extract_lesson_fallback(raw, "Tiny").expect("body under 50 chars but >= 20 should survive");
        assert_eq!(l.title, "Tiny");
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
