//! Google Cloud Code Assist & OpenAI-compatible AI backend for Dioxus.

use crate::state::Settings;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// OAuth client credentials for the Google login flow. Never committed: they
/// are read from the build environment and an empty value disables Google
/// login in that build. The release workflow injects them from Actions secrets;
/// `install-linux.sh` sources `~/.config/learner/oauth.env` for local builds.
const CLIENT_ID: &str = match option_env!("LEARNER_OAUTH_CLIENT_ID") {
    Some(v) => v,
    None => "",
};
const CLIENT_SECRET: &str = match option_env!("LEARNER_OAUTH_CLIENT_SECRET") {
    Some(v) => v,
    None => "",
};
const ANTIGRAVITY_CLIENT_ID: &str = match option_env!("LEARNER_ANTIGRAVITY_OAUTH_CLIENT_ID") {
    Some(v) => v,
    None => "",
};
const ANTIGRAVITY_CLIENT_SECRET: &str = match option_env!("LEARNER_ANTIGRAVITY_OAUTH_CLIENT_SECRET")
{
    Some(v) => v,
    None => "",
};

const GOOGLE_LOGIN_UNAVAILABLE: &str = "Google login is not available in this build: it was \
 built without OAuth client credentials. Log in through omp instead, or \
 rebuild with LEARNER_OAUTH_CLIENT_ID / LEARNER_OAUTH_CLIENT_SECRET set.";
const AUTHORIZE_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v1/userinfo?alt=json";
const SCOPES: &str = "https://www.googleapis.com/auth/cloud-platform https://www.googleapis.com/auth/userinfo.email https://www.googleapis.com/auth/userinfo.profile";
const REDIRECT_URI: &str = "http://127.0.0.1:8085/oauth2callback";
const CALLBACK_ADDR: &str = "127.0.0.1:8085";

const DAILY_ENDPOINT: &str = "https://daily-cloudcode-pa.googleapis.com";
const PRIMARY_ENDPOINT: &str = "https://cloudcode-pa.googleapis.com";
const ANTIGRAVITY_UA: &str =
    "antigravity/hub/2.24.0 (aidev_client; os_type=linux; arch=x64; cl=963137146)";
const USER_AGENT_PREFIX: &str = "GeminiCLI/0.46.0";
const CLIENT_METADATA: &str =
    "ideType=IDE_UNSPECIFIED,platform=PLATFORM_UNSPECIFIED,pluginType=GEMINI";
const EXPIRY_SKEW_MS: i64 = 300_000;
const MAX_OUTPUT_TOKENS: i64 = 8192;

/// Z.AI GLM Coding Plan endpoint (OpenAI-compatible, no /v1 segment).
pub const ZAI_CODING_BASE_URL: &str = "https://api.z.ai/api/coding/paas/v4";

/// Models the GLM Coding Plan serves on that endpoint (legacy and current plans alike);
/// the older glm-4.x ids are no longer part of the plan.
pub const ZAI_CODING_MODELS: &[&str] = &["glm-5.4", "glm-5.3", "glm-5.3-flash"];
pub const DEFAULT_ZAI_MODEL: &str = "glm-5.3-flash";

/// Antigravity model ids exactly as `agy models` lists them (checked 2026-12-02, agy 1.5.11,
/// free account): Gemini 4 Hydrogen tiers only. Gemini 3.8 Flash was removed from the
/// catalog on 2026-11-30 as announced; stored selections fall back to the default via
/// `with_supported_models`. Neon, Carbon and Argon need Google AI Pro/Ultra and are
/// not listed.
pub const SUPPORTED_MODELS: &[&str] = &[
    "gemini-4-hydrogen-low",
    "gemini-4-hydrogen-medium",
    "gemini-4-hydrogen-high",
    "gemini-4-hydrogen-xhigh",
];

/// How a provider is talked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderKind {
    /// Google Cloud Code Assist through the Antigravity OAuth flow.
    Antigravity,
    /// Any server speaking the OpenAI chat-completions API.
    OpenAiCompat,
}

/// Everything that defines an AI provider.
pub struct ProviderDef {
    /// Stored in settings; never change it.
    pub id: &'static str,
    /// Text of the option in the provider dropdown.
    pub label: &'static str,
    pub kind: ProviderKind,
    /// Fixed endpoint; empty means the user types a base URL.
    pub default_base_url: &'static str,
    pub url_placeholder: &'static str,
    /// Closed model list; empty means the model is free text.
    pub models: &'static [&'static str],
    pub default_model: &'static str,
    /// Empty means no API key field.
    pub key_placeholder: &'static str,
    pub key_hint: &'static str,
    /// Hint paragraph: plain text, emphasised text, plain text.
    pub hint: (&'static str, &'static str, &'static str),
    /// Appended to tutor errors, telling the user what to check.
    pub error_hint: &'static str,
}

/// The provider registry. Adding a provider is one entry here; the settings
/// UI, request dispatch and model sanitisation all read from it.
pub const PROVIDERS: &[ProviderDef] = &[
    ProviderDef {
        id: "antigravity",
        label: "Google account — Cloud Code Assist (same auth as omp)",
        kind: ProviderKind::Antigravity,
        default_base_url: "",
        url_placeholder: "",
        models: SUPPORTED_MODELS,
        default_model: crate::state::DEFAULT_ANTIGRAVITY_MODEL,
        key_placeholder: "",
        key_hint: "",
        hint: ("", "", ""),
        error_hint: "Check AI Settings — log in with your Google account.",
    },
    ProviderDef {
        id: "openai",
        label: "OpenAI-compatible endpoint",
        kind: ProviderKind::OpenAiCompat,
        default_base_url: "",
        url_placeholder: "http://127.0.0.1:8317",
        models: &[],
        default_model: "gemini-4-hydrogen",
        key_placeholder: "optional",
        key_hint: "(often unused for local proxies)",
        hint: (
            "Point this at an ",
            "OpenAI-compatible",
            " endpoint. For a proxy-based Antigravity setup, run CLIProxyAPI and use its local URL here.",
        ),
        error_hint: "Check AI Settings — is your local proxy running?",
    },
    ProviderDef {
        id: "zai",
        label: "Z.AI — GLM Coding Plan",
        kind: ProviderKind::OpenAiCompat,
        default_base_url: ZAI_CODING_BASE_URL,
        url_placeholder: "",
        models: ZAI_CODING_MODELS,
        default_model: DEFAULT_ZAI_MODEL,
        key_placeholder: "required",
        key_hint: "(required — from the Z.AI DevPack console)",
        hint: (
            "Uses the ",
            "Z.AI GLM Coding Plan",
            " subscription endpoint (OpenAI-compatible). Paste the API key from Z.AI DevPack → Personal Coding Plan → Plan Overview.",
        ),
        error_hint: "Check AI Settings — is your Z.AI API key valid?",
    },
];

pub fn provider_def(id: &str) -> Option<&'static ProviderDef> {
    PROVIDERS.iter().find(|p| p.id == id)
}

fn user_agent(model: &str) -> String {
    format!("{USER_AGENT_PREFIX}/{model} (linux; x64; terminal)")
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Credentials {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at_ms: i64,
    pub project_id: String,
    pub email: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AgChatMsg {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AgStatus {
    pub logged_in: bool,
    pub email: String,
    pub source: String,
    pub project_id: String,
}

fn creds_path() -> PathBuf {
    crate::state::app_data_dir().join("antigravity.json")
}

fn load_creds_sync() -> Result<Option<Credentials>, String> {
    let path = creds_path();
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| format!("corrupt antigravity.json: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

async fn load_creds() -> Result<Option<Credentials>, String> {
    tokio::task::spawn_blocking(load_creds_sync)
        .await
        .map_err(|e| e.to_string())?
}

fn save_creds_sync(creds: &Credentials) -> Result<(), String> {
    let path = creds_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, serde_json::to_vec(creds).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

async fn save_creds(creds: &Credentials) -> Result<(), String> {
    let creds = creds.clone();
    tokio::task::spawn_blocking(move || save_creds_sync(&creds))
        .await
        .map_err(|e| e.to_string())?
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn omp_antigravity_creds() -> Option<Credentials> {
    let home = std::env::var("HOME").ok()?;
    let db_path = format!("{home}/.omp/agent/agent.db");
    let db =
        rusqlite::Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .ok()?;
    db.busy_timeout(std::time::Duration::from_millis(500))
        .ok()?;
    let row: Option<String> = db
        .query_row(
            "select data from auth_credentials \
             where provider in ('google-antigravity', 'antigravity-cli') and disabled_cause is null \
             order by updated_at desc limit 1",
            [],
            |r| r.get(0),
        )
        .ok()?;
    let v: serde_json::Value = serde_json::from_str(&row?).ok()?;
    let access = v["access"].as_str()?.to_string();
    let refresh = v["refresh"].as_str()?.to_string();
    let expires = v["expires"].as_i64()?;
    Some(Credentials {
        access_token: access,
        refresh_token: refresh,
        expires_at_ms: expires,
        project_id: v["projectId"]
            .as_str()
            .unwrap_or("aicode-consumers")
            .to_string(),
        email: v["email"].as_str().unwrap_or("").to_string(),
    })
}

async fn token_request(params: &[(&str, &str)]) -> Result<(String, i64, Option<String>), String> {
    let client = reqwest::Client::new();
    let resp = client
        .post(TOKEN_URL)
        .form(&params)
        .send()
        .await
        .map_err(|e| format!("token exchange request failed: {e}"))?;
    let status = resp.status();
    let body = resp.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("token exchange error ({status}): {body}"));
    }
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let access = v["access_token"]
        .as_str()
        .ok_or("missing access_token in response")?
        .to_string();
    let expires_in = v["expires_in"].as_i64().unwrap_or(3600);
    let refresh = v["refresh_token"].as_str().map(|s| s.to_string());
    Ok((access, expires_in, refresh))
}

async fn refresh_access_token(creds: &mut Credentials) -> Result<(), String> {
    let attempts: [(&str, &str); 2] = [
        (CLIENT_ID, CLIENT_SECRET),
        (ANTIGRAVITY_CLIENT_ID, ANTIGRAVITY_CLIENT_SECRET),
    ];
    let attempts: Vec<(&str, &str)> = attempts
        .into_iter()
        .filter(|(_, secret)| !secret.is_empty())
        .collect();
    if attempts.is_empty() {
        return Err(GOOGLE_LOGIN_UNAVAILABLE.to_string());
    }
    let mut last_err = String::new();
    for (cid, csec) in attempts {
        match token_request(&[
            ("client_id", cid),
            ("client_secret", csec),
            ("refresh_token", &creds.refresh_token),
            ("grant_type", "refresh_token"),
        ])
        .await
        {
            Ok((access, expires_in, new_refresh)) => {
                creds.access_token = access;
                creds.expires_at_ms = now_ms() + expires_in * 1000;
                if let Some(r) = new_refresh {
                    creds.refresh_token = r;
                }
                return Ok(());
            }
            Err(e) => {
                last_err = e;
            }
        }
    }
    Err(format!("all refresh attempts failed; last: {last_err}"))
}

async fn discover_project(access: &str, user_override: Option<&str>) -> Result<String, String> {
    if let Some(p) = user_override {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    let client = reqwest::Client::new();
    for endpoint in &[DAILY_ENDPOINT, PRIMARY_ENDPOINT] {
        let url = format!("{endpoint}/v1internal:loadCodeAssist");
        if let Ok(resp) = client
            .post(&url)
            .bearer_auth(access)
            .header(
                "User-Agent",
                user_agent(crate::state::DEFAULT_ANTIGRAVITY_MODEL),
            )
            .header("Client-Metadata", CLIENT_METADATA)
            .json(&serde_json::json!({
                "cloudaicompanionProject": null,
                "metadata": { "ideType": "IDE_UNSPECIFIED" }
            }))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<serde_json::Value>().await {
                    if let Some(p) = v["cloudaicompanionProject"].as_str() {
                        if !p.is_empty() {
                            return Ok(p.to_string());
                        }
                    }
                }
            }
        }
    }
    Ok("aicode-consumers".to_string())
}

pub async fn antigravity_status() -> AgStatus {
    if let Some(c) = omp_antigravity_creds() {
        return AgStatus {
            logged_in: true,
            email: c.email,
            source: "omp".to_string(),
            project_id: c.project_id,
        };
    }
    if let Ok(Some(c)) = load_creds().await {
        return AgStatus {
            logged_in: true,
            email: c.email,
            source: "own".to_string(),
            project_id: c.project_id,
        };
    }
    AgStatus {
        logged_in: false,
        email: String::new(),
        source: String::new(),
        project_id: String::new(),
    }
}

pub async fn antigravity_logout() -> Result<(), String> {
    let path = creds_path();
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn percent_decode(s: &str) -> String {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn extract_code(target: &str) -> Option<String> {
    let query = target.split_once('?')?.1;
    let raw = query.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        if k == "code" {
            Some(v)
        } else {
            None
        }
    })?;
    Some(percent_decode(raw))
}

pub async fn antigravity_login(gcp_project: Option<String>) -> Result<serde_json::Value, String> {
    if CLIENT_SECRET.is_empty() {
        return Err(GOOGLE_LOGIN_UNAVAILABLE.to_string());
    }
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind(CALLBACK_ADDR)
        .await
        .map_err(|e| format!("cannot bind {CALLBACK_ADDR}: {e}"))?;

    let auth_url = format!(
        "{AUTHORIZE_URL}?response_type=code&client_id={CLIENT_ID}&redirect_uri={REDIRECT_URI}\
         &scope={SCOPES}&access_type=offline&prompt=consent"
    )
    .replace(' ', "%20");

    let _ = std::process::Command::new("xdg-open")
        .arg(&auth_url)
        .spawn()
        .map_err(|e| format!("failed to open browser ({auth_url}): {e}"));

    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(300);
    let code = loop {
        let accepted = tokio::time::timeout_at(deadline, listener.accept()).await;
        let (mut stream, _) = match accepted {
            Ok(a) => a.map_err(|e| e.to_string())?,
            Err(_) => return Err("login timed out after 5 minutes".into()),
        };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = match tokio::time::timeout(
                std::time::Duration::from_secs(10),
                stream.read(&mut chunk),
            )
            .await
            {
                Ok(r) => r.map_err(|e| e.to_string())?,
                Err(_) => break,
            };
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 65536 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&buf);
        let first_line = req.lines().next().unwrap_or("");
        let target = first_line.split_whitespace().nth(1).unwrap_or("");
        let code = extract_code(target);
        let page = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html><body style='font-family:sans-serif;background:#12151a;color:#e6eaf0;display:grid;place-items:center;height:90vh'><h2>Sign-in complete. You can close this window.</h2></body></html>";
        let _ = stream.write_all(page.as_bytes()).await;
        if let Some(code) = code {
            break code;
        }
    };

    let (access, expires_in, refresh) = token_request(&[
        ("code", &code),
        ("client_id", CLIENT_ID),
        ("client_secret", CLIENT_SECRET),
        ("redirect_uri", REDIRECT_URI),
        ("grant_type", "authorization_code"),
    ])
    .await?;

    let refresh_token =
        refresh.ok_or("Google did not return a refresh token; try logging in again")?;
    let client = reqwest::Client::new();
    let email = client
        .get(USERINFO_URL)
        .bearer_auth(&access)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| e.to_string())?["email"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let project_id = discover_project(&access, gcp_project.as_deref()).await?;

    let creds = Credentials {
        access_token: access,
        refresh_token,
        expires_at_ms: now_ms() + expires_in * 1000,
        project_id: project_id.clone(),
        email: email.clone(),
    };
    save_creds(&creds).await?;
    Ok(serde_json::json!({
        "email": email,
        "projectId": project_id,
    }))
}

pub fn antigravity_models() -> Vec<String> {
    SUPPORTED_MODELS.iter().map(|s| s.to_string()).collect()
}

/// Model ids the account can no longer serve fall back to the current default, so a stored
/// setting never points at a retired model. OpenAI-compatible ids stay untouched: they
/// belong to whatever proxy the user configured.
pub fn with_supported_models(mut s: Settings) -> Settings {
    if !SUPPORTED_MODELS.contains(&s.ag_model.as_str()) {
        s.ag_model = crate::state::DEFAULT_ANTIGRAVITY_MODEL.to_string();
    }
    if let Some(def) = provider_def(&s.provider) {
        if !def.models.is_empty() && !def.models.contains(&s.model.as_str()) {
            s.model = def.default_model.to_string();
        }
    }
    s
}

pub async fn resolve_antigravity_creds(
    own: Option<Credentials>,
) -> Result<(Credentials, String, Vec<&'static str>), String> {
    if let Some(mut borrowed) = omp_antigravity_creds() {
        if borrowed.expires_at_ms - now_ms() < EXPIRY_SKEW_MS {
            let _ = refresh_access_token(&mut borrowed).await;
        }
        return Ok((
            borrowed,
            ANTIGRAVITY_UA.to_string(),
            vec![DAILY_ENDPOINT, PRIMARY_ENDPOINT],
        ));
    }

    let mut creds = own
        .or_else(|| load_creds_sync().ok().flatten())
        .ok_or_else(|| {
            "not logged in to Antigravity; click Google Login in Settings".to_string()
        })?;

    if creds.expires_at_ms - now_ms() < EXPIRY_SKEW_MS {
        refresh_access_token(&mut creds).await?;
        let _ = save_creds(&creds).await;
    }
    // Own creds come from the same Antigravity login flow — Google's license
    // check is tied to the client identity, so they must use the antigravity
    // UA + daily endpoint too. Sending them under the GeminiCLI identity on
    // PRIMARY yields 403 SUBSCRIPTION_REQUIRED (#3501).
    Ok((
        creds,
        ANTIGRAVITY_UA.to_string(),
        vec![DAILY_ENDPOINT, PRIMARY_ENDPOINT],
    ))
}

pub async fn antigravity_chat(
    model: &str,
    messages: &[AgChatMsg],
    max_output_tokens: Option<i64>,
    timeout_secs: Option<u64>,
    on_delta: Option<Box<dyn Fn(String) + Send + Sync>>,
) -> Result<String, String> {
    let own = load_creds().await?;
    let (creds, ua, endpoints) = resolve_antigravity_creds(own).await?;

    let mut system_text = String::new();
    let mut contents: Vec<serde_json::Value> = Vec::new();
    for m in messages {
        match m.role.as_str() {
            "system" => {
                system_text.push_str(&m.content);
                system_text.push_str("\n\n");
            }
            "assistant" => contents.push(serde_json::json!({
                "role": "model", "parts": [{ "text": m.content }]
            })),
            _ => contents.push(serde_json::json!({
                "role": "user", "parts": [{ "text": m.content }]
            })),
        }
    }
    let mut gen_config = serde_json::json!({
        "maxOutputTokens": max_output_tokens.unwrap_or(MAX_OUTPUT_TOKENS)
    });
    if system_text.contains("JSON") || system_text.contains("json") {
        gen_config["responseMimeType"] = serde_json::json!("application/json");
    }
    let mut request = serde_json::json!({
        "contents": contents,
        "generationConfig": gen_config
    });
    if !system_text.is_empty() {
        request["systemInstruction"] = serde_json::json!({ "parts": [{ "text": system_text }] });
    }
    let body = serde_json::json!({
        "project": creds.project_id,
        "model": model,
        "request": request,
        "userAgent": "antigravity",
        "requestType": "agent",
        "requestId": format!("{:032x}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u128 | (d.as_secs() as u128) << 32)
            .unwrap_or(0)),
    });

    let client = reqwest::Client::new();
    let mut last_err = String::new();

    for endpoint in endpoints {
        let url = format!("{endpoint}/v1internal:streamGenerateContent?alt=sse");
        let req = client
            .post(&url)
            .bearer_auth(&creds.access_token)
            .header("User-Agent", &ua)
            .header("Client-Metadata", CLIENT_METADATA)
            .json(&body);

        let timeout = std::time::Duration::from_secs(timeout_secs.unwrap_or(180));
        let resp = match tokio::time::timeout(timeout, req.send()).await {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => {
                last_err = format!("send failed: {e}");
                continue;
            }
            Err(_) => {
                last_err = "request timed out".to_string();
                continue;
            }
        };

        if !resp.status().is_success() {
            let status = resp.status();
            let err_body = resp.text().await.unwrap_or_default();
            last_err = format!("HTTP {status}: {err_body}");
            continue;
        }

        // Process SSE stream. A mid-stream body read error (cellular drop,
        // carrier NAT reset) is retryable: record it and let the endpoint
        // loop fall through to the next endpoint instead of failing hard.
        let mut full_text = String::new();
        let mut byte_stream = resp.bytes_stream();
        use futures_util::StreamExt;

        let mut buf: Vec<u8> = Vec::new();
        let mut stream_error: Option<String> = None;
        let mut body_error = false;
        while let Some(item) = byte_stream.next().await {
            let chunk = match item {
                Ok(c) => c,
                Err(e) => {
                    // Hyper body errors display as a bare "error decoding
                    // response body" — walk the chain for the real cause.
                    let mut msg = format!("stream read failed: {e}");
                    let mut cur = std::error::Error::source(&e);
                    while let Some(s) = cur {
                        msg += &format!(" <- {s}");
                        cur = s.source();
                    }
                    body_error = true;
                    break;
                }
            };
            buf.extend_from_slice(&chunk);
            while let Some(pos) = buf.iter().position(|&b| b == b'\n') {
                let drained = buf.drain(..=pos).collect::<Vec<u8>>();
                let line = String::from_utf8_lossy(&drained);
                let data = line.trim_end();
                let Some(data) = data.strip_prefix("data:") else {
                    continue;
                };
                let data = data.trim();
                if data.is_empty() || data == "[DONE]" {
                    continue;
                }
                let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else {
                    continue;
                };
                if let Some(err) = v["error"]["message"].as_str() {
                    stream_error = Some(err.to_string());
                    continue;
                }
                if let Some(text) = extract_candidate_text(&v) {
                    full_text.push_str(&text);
                    if let Some(cb) = &on_delta {
                        cb(text);
                    }
                }
            }
        }

        if body_error {
            // Mid-stream connection drop: try the next endpoint (or the same
            // one again on the last pass) rather than failing the generation.
            last_err = "stream dropped mid-response".to_string();
            continue;
        }
        if let Some(err) = stream_error {
            return Err(format!("Antigravity error: {err}"));
        }
        if full_text.is_empty() {
            last_err = "empty response stream from endpoint".to_string();
            continue;
        }
        return Ok(full_text);
    }
    Err(format!("Antigravity chat failed: {last_err}"))
}

#[derive(Serialize)]
struct OpenAiChatRequest<'a> {
    model: &'a str,
    messages: &'a [AgChatMsg],
    stream: bool,
}
pub fn resolve_openai_url(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        base.to_string()
    } else if base.ends_with("/v1") || base.ends_with("/v4") {
        // /v4 covers Z.AI's coding-plan endpoint (…/api/coding/paas/v4)
        format!("{base}/chat/completions")
    } else {
        format!("{base}/v1/chat/completions")
    }
}

/// Sends `messages` through the provider configured in `settings`.
pub async fn complete(
    s: &Settings,
    messages: &[AgChatMsg],
    max_output_tokens: Option<i64>,
    timeout_secs: Option<u64>,
) -> Result<String, String> {
    match provider_def(&s.provider).map(|p| p.kind) {
        Some(ProviderKind::Antigravity) => {
            antigravity_chat(&s.ag_model, messages, max_output_tokens, timeout_secs, None).await
        }
        _ => ai_chat(&s.base_url, &s.api_key, &s.model, messages).await,
    }
}

/// HTTP 429 / 503 retries for the OpenAI-compatible path: the wait starts at
/// `RATE_LIMIT_WAIT` and doubles, for at most `RATE_LIMIT_RETRIES` waits.
const RATE_LIMIT_RETRIES: u32 = 3;
const RATE_LIMIT_WAIT: std::time::Duration = std::time::Duration::from_secs(15);

/// Sends the request `build` produces, waiting out 429 and 503 answers with backoff.
/// A `Retry-After` header (seconds) replaces the computed wait. Once the retries are used up,
/// the throttled response is returned so the caller reports it like any other HTTP error.
async fn send_with_backoff(
    build: impl Fn() -> reqwest::RequestBuilder,
) -> Result<reqwest::Response, reqwest::Error> {
    let mut wait = RATE_LIMIT_WAIT;
    let mut retries_left = RATE_LIMIT_RETRIES;
    loop {
        let resp = build().send().await?;
        let status = resp.status();
        let throttled = status == reqwest::StatusCode::TOO_MANY_REQUESTS
            || status == reqwest::StatusCode::SERVICE_UNAVAILABLE;
        if !throttled || retries_left == 0 {
            return Ok(resp);
        }
        let retry_after = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(std::time::Duration::from_secs);
        tokio::time::sleep(retry_after.unwrap_or(wait)).await;
        retries_left -= 1;
        wait = wait.saturating_mul(2);
    }
}

pub async fn ai_chat(
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[AgChatMsg],
) -> Result<String, String> {
    // Empty base URL is only valid for the Z.AI provider — fall back to its fixed endpoint.
    let effective = if base_url.trim().is_empty() {
        ZAI_CODING_BASE_URL
    } else {
        base_url
    };
    let url = resolve_openai_url(effective);
    // connect_timeout guards dialing; the overall timeout is applied per-read
    // below so multi-minute streaming generations are not killed by a
    // whole-request deadline while the server is actively producing tokens.
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("client build failed: {e}"))?;
    let build = || {
        let req = client.post(&url).json(&OpenAiChatRequest {
            model,
            messages,
            stream: true,
        });
        if api_key.is_empty() {
            req
        } else {
            req.bearer_auth(api_key)
        }
    };
    let resp = send_with_backoff(&build).await.map_err(|e| {
        // reqwest's Display is a bare label; the source chain holds the real
        // cause (DNS failure, TLS error, connection refused, proxy failure).
        let mut msg = format!("{e}");
        let mut cur = std::error::Error::source(&e);
        while let Some(s) = cur {
            msg += &format!(" <- {s}");
            cur = s.source();
        }
        msg += &format!(" (base_url: {url})");
        if std::env::var("HTTPS_PROXY").is_ok() || std::env::var("https_proxy").is_ok() {
            msg += " — note: HTTPS_PROXY is set in this shell; reqwest is routing through it";
        }
        msg
    })?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        let snippet: String = body.chars().take(500).collect();
        return Err(format!("HTTP {status} from {url}: {snippet}"));
    }

    // Stream SSE deltas (OpenAI format): data: {"choices":[{"delta":{"content":"..."}}]}
    // A 120s gap between bytes is treated as a dead connection; the total
    // generation may run for many minutes as long as tokens keep flowing.
    // One automatic retry: cellular/wifi drops mid-stream are common and a
    // fresh connection usually resumes cleanly.
    const IDLE_TIMEOUT: u64 = 120;
    let mut full_text = String::new();
    let mut first_resp = Some(resp);
    'attempt: for attempt in 0..2 {
        let resp = match (attempt, first_resp.take()) {
            // The first attempt streams the original response.
            (0, Some(resp)) => resp,
            // Retry: re-send the request (the dropped response is unusable).
            _ => {
                full_text.clear();
                match send_with_backoff(&build).await {
                    Ok(r) if r.status().is_success() => r,
                    Ok(r) => {
                        let st = r.status();
                        let body = r.text().await.unwrap_or_default();
                        return Err(format!(
                            "retry HTTP {st}: {}",
                            body.chars().take(300).collect::<String>()
                        ));
                    }
                    Err(e) => return Err(format!("retry send failed: {e}")),
                }
            }
        };
        let mut byte_stream = resp.bytes_stream();
        let mut stream_error: Option<String> = None;
        let mut buf: Vec<u8> = Vec::new();
        use futures_util::StreamExt;

        loop {
            let chunk = match tokio::time::timeout(
                std::time::Duration::from_secs(IDLE_TIMEOUT),
                byte_stream.next(),
            )
            .await
            {
                Ok(Some(Ok(c))) => c,
                Ok(Some(Err(e))) => {
                    // Hyper body errors display as a bare "error decoding
                    // response body" — walk the source chain for the cause.
                    let mut msg = format!("stream read failed: {e}");
                    let mut cur = std::error::Error::source(&e);
                    while let Some(s) = cur {
                        msg += &format!(" <- {s}");
                        cur = s.source();
                    }
                    if attempt == 0 {
                        stream_error = Some(msg);
                        break;
                    }
                    return Err(msg);
                }
                Ok(None) => break,
                Err(_) => {
                    stream_error = Some(format!(
                        "no data received for {IDLE_TIMEOUT}s (model stalled or connection dropped)"
                    ));
                    break;
                }
            };
            buf.extend_from_slice(&chunk);
            while let Some(pos) = buf.iter().position(|&b| b == b'\n') {
                let drained = buf.drain(..=pos).collect::<Vec<u8>>();
                let line = String::from_utf8_lossy(&drained);
                let data = line.trim_end();
                let Some(data) = data.strip_prefix("data:") else {
                    continue;
                };
                let data = data.trim();
                if data.is_empty() || data == "[DONE]" {
                    continue;
                }
                let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else {
                    continue;
                };
                if let Some(err) = v["error"]["message"].as_str() {
                    stream_error = Some(err.to_string());
                    continue;
                }
                // OpenAI-style delta; fall back to non-streaming shape.
                let delta = v["choices"][0]["delta"]["content"]
                    .as_str()
                    .or_else(|| v["choices"][0]["message"]["content"].as_str());
                if let Some(t) = delta {
                    full_text.push_str(t);
                }
            }
            if stream_error.is_some() {
                break;
            }
        }

        match stream_error {
            Some(err) if attempt == 0 => {
                // Retry once on transport failures; API errors are terminal.
                if err.starts_with("stream read failed") || err.contains("no data received") {
                    continue 'attempt;
                }
                return Err(format!("Z.AI error: {err}"));
            }
            Some(err) => return Err(format!("Z.AI error: {err}")),
            None => break,
        }
    }

    if full_text.is_empty() {
        return Err("endpoint returned an empty response".to_string());
    }
    Ok(full_text)
}

pub fn extract_candidate_text(v: &serde_json::Value) -> Option<String> {
    let candidates = v["candidates"]
        .as_array()
        .or_else(|| v["response"]["candidates"].as_array())?;
    let parts = candidates
        .first()?
        .get("content")?
        .get("parts")?
        .as_array()?;
    let mut s = String::new();
    for p in parts {
        if let Some(t) = p["text"].as_str() {
            s.push_str(t);
        }
    }
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The registry is the single source of truth: ids unique, the default
    /// settings provider present, closed model lists containing their default.
    #[test]
    fn provider_registry_is_consistent() {
        let mut ids = std::collections::HashSet::new();
        for p in PROVIDERS {
            assert!(ids.insert(p.id), "duplicate provider id {}", p.id);
            assert!(!p.label.trim().is_empty(), "{}: empty label", p.id);
            if p.models.is_empty() {
                assert!(
                    !p.default_model.trim().is_empty(),
                    "{}: no default model",
                    p.id
                );
            } else {
                assert!(
                    p.models.contains(&p.default_model),
                    "{}: default model {} not in its list",
                    p.id,
                    p.default_model
                );
            }
        }
        assert!(provider_def(&Settings::default().provider).is_some());
        assert!(provider_def("no-such-provider").is_none());
    }

    #[test]
    fn test_retired_models_fall_back_to_current_defaults() {
        let antigravity = with_supported_models(Settings {
            ag_model: "gemini-4-argon-low".to_string(),
            ..Settings::default()
        });
        assert_eq!(
            antigravity.ag_model,
            crate::state::DEFAULT_ANTIGRAVITY_MODEL
        );

        let zai = with_supported_models(Settings {
            provider: "zai".to_string(),
            model: "glm-4.6".to_string(),
            ..Settings::default()
        });
        assert_eq!(zai.model, DEFAULT_ZAI_MODEL);

        // OpenAI-compatible ids belong to the user's proxy and are never rewritten.
        let proxy = with_supported_models(Settings {
            provider: "openai".to_string(),
            model: "my-local-model".to_string(),
            ..Settings::default()
        });
        assert_eq!(proxy.model, "my-local-model");
    }

    #[test]
    fn test_extract_candidate_text_direct() {
        let json = serde_json::json!({
            "candidates": [{
                "content": {
                    "parts": [{"text": "Direct candidate"}]
                }
            }]
        });
        assert_eq!(
            extract_candidate_text(&json),
            Some("Direct candidate".to_string())
        );
    }

    #[test]
    fn test_extract_candidate_text_antigravity_wrapped() {
        let json = serde_json::json!({
            "response": {
                "candidates": [{
                    "content": {
                        "parts": [{"text": "Wrapped candidate"}]
                    }
                }]
            }
        });
        assert_eq!(
            extract_candidate_text(&json),
            Some("Wrapped candidate".to_string())
        );
    }

    #[test]
    fn test_resolve_openai_url() {
        assert_eq!(
            resolve_openai_url("http://127.0.0.1:8317"),
            "http://127.0.0.1:8317/v1/chat/completions"
        );
        assert_eq!(
            resolve_openai_url("http://127.0.0.1:8317/"),
            "http://127.0.0.1:8317/v1/chat/completions"
        );
        assert_eq!(
            resolve_openai_url("http://localhost:11434/v1"),
            "http://localhost:11434/v1/chat/completions"
        );
        assert_eq!(
            resolve_openai_url("https://api.openai.com/v1/"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            resolve_openai_url("http://custom-proxy:8080/v1/chat/completions"),
            "http://custom-proxy:8080/v1/chat/completions"
        );
        assert_eq!(
            resolve_openai_url("https://api.z.ai/api/coding/paas/v4"),
            "https://api.z.ai/api/coding/paas/v4/chat/completions"
        );
        assert_eq!(
            resolve_openai_url("https://api.z.ai/api/coding/paas/v4/"),
            "https://api.z.ai/api/coding/paas/v4/chat/completions"
        );
    }

    #[test]
    fn test_extract_code_oauth() {
        let normal = "/oauth2callback?code=4%2F0AY0e-gtest_code_12345&scope=email";
        assert_eq!(
            extract_code(normal),
            Some("4/0AY0e-gtest_code_12345".to_string())
        );

        let no_code = "/oauth2callback?error=access_denied";
        assert_eq!(extract_code(no_code), None);

        let empty_path = "/";
        assert_eq!(extract_code(empty_path), None);
    }

    #[test]
    fn test_percent_decode() {
        assert_eq!(percent_decode("hello%20world"), "hello world");
        assert_eq!(percent_decode("4%2Fabc"), "4/abc");
        assert_eq!(percent_decode("no_escapes"), "no_escapes");
        assert_eq!(percent_decode("invalid%2"), "invalid%2");
    }
}

#[cfg(test)]
mod streaming_tests {
    use super::*;

    /// Local server answering 429 (Retry-After: 1) once, then a minimal SSE success.
    #[tokio::test]
    async fn test_ai_chat_waits_out_rate_limit() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let sse = "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: [DONE]\n\n";
            let replies = [
                "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse}",
                    sse.len()
                ),
            ];
            for reply in replies {
                let (mut stream, _) = listener.accept().unwrap();
                // Consume the whole request before answering, or hyper reports a protocol error.
                let (mut buf, mut tmp) = (Vec::new(), [0u8; 1024]);
                loop {
                    let n = stream.read(&mut tmp).unwrap();
                    buf.extend_from_slice(&tmp[..n]);
                    let head_end = buf.windows(4).position(|w| w == b"\r\n\r\n");
                    let body_len = head_end
                        .map(|p| String::from_utf8_lossy(&buf[..p]).to_lowercase())
                        .and_then(|h| {
                            h.lines()
                                .find_map(|l| l.strip_prefix("content-length:"))
                                .and_then(|v| v.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if n == 0 || head_end.is_some_and(|p| buf.len() - p - 4 >= body_len) {
                        break;
                    }
                }
                stream.write_all(reply.as_bytes()).unwrap();
                stream.flush().unwrap();
            }
        });
        let msgs = vec![AgChatMsg {
            role: "user".to_string(),
            content: "hi".into(),
        }];
        let started = std::time::Instant::now();
        let out = ai_chat(&format!("http://127.0.0.1:{port}/v1"), "", "m", &msgs)
            .await
            .unwrap();
        assert_eq!(out, "ok");
        assert!(
            started.elapsed() >= std::time::Duration::from_secs(1),
            "should have waited out the 429"
        );
    }

    /// Manual probe (ignored by default): hits the real Z.AI endpoint.
    /// Run: cargo test --manifest-path Cargo.toml streaming_tests -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn test_zai_streaming_live() {
        let msgs = vec![AgChatMsg {
            role: "user".to_string(),
            content: "Say OK".into(),
        }];
        let res = ai_chat(
            "https://api.z.ai/api/coding/paas/v4",
            "test-invalid-key",
            "glm-5.3-flash",
            &msgs,
        )
        .await;
        let err = res.unwrap_err();
        assert!(
            err.contains("401") || err.contains("Z.AI error"),
            "got: {err}"
        );
    }
}
