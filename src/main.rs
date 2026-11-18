use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

mod ai;
mod components;
mod db;
mod domain_content;
mod markdown;
mod prompts;
mod state;

use components::*;
#[cfg(not(target_os = "android"))]
use dioxus::desktop::{tao::dpi::LogicalSize, Config, WindowBuilder};
use dioxus::prelude::*;
use state::{Domain, Lesson, LessonMeta, Settings};

const STYLES_CSS: &str = include_str!("../assets/styles.css");
const KATEX_CSS: &str = include_str!("../assets/vendor/katex.min.css");
const PRISM_CSS: &str = include_str!("../assets/vendor/prism-okaidia.min.css");

const KATEX_JS: &str = include_str!("../assets/vendor/katex.min.js");
const KATEX_AUTO_RENDER_JS: &str = include_str!("../assets/vendor/katex-auto-render.min.js");
const MERMAID_JS: &str = include_str!("../assets/vendor/mermaid.min.js");
const WAVEDROM_JS: &str = include_str!("../assets/vendor/wavedrom.min.js");
const WAVEDROM_SKIN_JS: &str = include_str!("../assets/vendor/wavedrom-skin-dark.js");
const PRISM_JS: &str = include_str!("../assets/vendor/prism.js");
const PRISM_C_JS: &str = include_str!("../assets/vendor/prism-c.min.js");
const PRISM_CPP_JS: &str = include_str!("../assets/vendor/prism-cpp.min.js");
const PRISM_BASH_JS: &str = include_str!("../assets/vendor/prism-bash.min.js");
const PRISM_PYTHON_JS: &str = include_str!("../assets/vendor/prism-python.min.js");
const DIAGRAM_ENGINE_JS: &str = include_str!("../assets/vendor/diagram-engine.js");

fn build_custom_head() -> String {
    format!(
        r#"
        <style>
        {STYLES_CSS}
        {KATEX_CSS}
        {PRISM_CSS}
        </style>
        "#
    )
}

#[cfg(target_os = "android")]
fn main() {
    // On Android, window construction and the native menu are meaningless —
    // wry fills the activity view. Custom head still applies (styles + fonts).
    let cfg = dioxus::desktop::Config::new().with_custom_head(build_custom_head());
    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

#[cfg(not(target_os = "android"))]
fn main() {
    let mut wb = WindowBuilder::new()
        .with_title("Embedded Systems Learner")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_window_icon(window_icon());

    // Reopen at the user's last size/position; defaults above on first run.
    // Android has no tao window: main() is desktop-only (cfg above).
    if let Some(ws) = crate::state::load_window_state() {
        if ws.maximized {
            wb = wb.with_maximized(true);
        } else if ws.width > 0.0 {
            wb = wb.with_inner_size(dioxus::desktop::tao::dpi::PhysicalSize::new(
                ws.width, ws.height,
            ));
            if let Some((x, y)) = ws.pos {
                wb = wb.with_position(dioxus::desktop::tao::dpi::PhysicalPosition::new(x, y));
            }
        }
    }

    let cfg = Config::new()
        .with_window(wb)
        .with_menu(None)
        .with_custom_head(build_custom_head());

    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

/// Taskbar/dock icon from the bundled asset; None keeps the default if decoding fails.
fn window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let img = image::load_from_memory(include_bytes!("../assets/icon_128.png"))
        .ok()?
        .to_rgba8();
    let (w, h) = img.dimensions();
    dioxus::desktop::tao::window::Icon::from_rgba(img.into_raw(), w, h).ok()
}

/// Bundles the reactive signals `do_teach` needs, avoiding a 9-argument signature.
/// `Signal` is `Copy`, so the whole context is cheaply copyable into closures.
#[derive(Clone, Copy)]
struct TeachCtx {
    generating: Signal<bool>,
    status_message: Signal<String>,
    settings: Signal<Settings>,
    lessons: Signal<Vec<LessonMeta>>,
    current_id: Signal<Option<String>>,
    home_open: Signal<bool>,
    last_generated: Signal<Option<Lesson>>,
    active_lesson: Signal<Option<Lesson>>,
}

/// Live elapsed-seconds ticker for the status line while `generating` is true.
/// Spawns a loop that self-terminates when the generation gate clears.
fn spawn_progress_ticker(generating: Signal<bool>, mut status_message: Signal<String>, base: String) {
    spawn(async move {
        let mut elapsed = 0u64;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            elapsed += 2;
            if !*generating.read() {
                break;
            }
            status_message.set(format!("{base} — {elapsed}s elapsed"));
        }
    });
}

fn do_teach(ctx: &TeachCtx, topic: String) {
    let mut generating = ctx.generating;
    let mut status_message = ctx.status_message;
    generating.set(true);
    let base = format!("Generating lesson on '{}'", topic);
    status_message.set(format!("{base}..."));
    spawn_progress_ticker(generating, status_message, base);

    teach_spawn(ctx, topic, true);
}

/// Spawns one lesson-generation task. `on_done` decrements the batch counter
/// (via the passed signal) so parallel batches know when all have landed.
fn teach_spawn(ctx: &TeachCtx, topic: String, clears_generating: bool) {
    let s = ctx.settings.read().clone();
    let mut generating = ctx.generating;
    let mut status_message = ctx.status_message;
    let mut lessons = ctx.lessons;
    let mut active_lesson = ctx.active_lesson;
    let mut last_generated = ctx.last_generated;
    let mut current_id = ctx.current_id;
    let mut home_open = ctx.home_open;
    spawn(async move {
        let sys_prompt = prompts::lesson_system_prompt(s.domain);
        let user_prompt = prompts::lesson_user_prompt(&topic);

        let messages = vec![
            ai::AgChatMsg {
                role: "system".to_string(),
                content: sys_prompt.to_string(),
            },
            ai::AgChatMsg {
                role: "user".to_string(),
                content: user_prompt,
            },
        ];

        let res = if s.provider == "antigravity" {
            ai::antigravity_chat(&s.ag_model, &messages, Some(8192), Some(180), None).await
        } else {
            ai::ai_chat(&s.base_url, &s.api_key, &s.model, &messages).await
        };

        if clears_generating {
            generating.set(false);
        }
        match res {
            Ok(reply) => {
                match state::parse_lesson_response(&reply, &topic) {
                    Ok(mut new_lesson) => {
                        new_lesson.domain = s.domain;
                        let new_id = new_lesson.id.clone();
                        let _ = db::save_lesson(&new_lesson);
                        lessons.write().push(new_lesson.to_meta());
                        active_lesson.set(Some(new_lesson.clone()));
                        last_generated.set(Some(new_lesson));
                        current_id.set(Some(new_id));
                        home_open.set(false);
                        status_message.set("Lesson generated successfully!".to_string());
                    }
                    Err(err) => {
                        eprintln!("[teach] parse failed: {err}");
                        status_message.set(format!("Parse error: {err}"));
                    }
                }
            }
            Err(e) => {
                eprintln!("[teach] generation error: {e}");
                status_message.set(format!("Generation failed: {e}"));
            }
        }
    });
}

/// Asks the AI to break one question into ~3 focused lesson topics.
fn do_suggest(
    ctx: &TeachCtx,
    mut suggestions: Signal<Vec<prompts::TopicSuggestion>>,
    question: String,
) {
    let mut generating = ctx.generating;
    let mut status_message = ctx.status_message;
    generating.set(true);
    let base = format!("Planning lessons for '{}'", question);
    status_message.set(format!("{base}..."));
    suggestions.set(Vec::new());
    spawn_progress_ticker(generating, status_message, base);

    let s = ctx.settings.read().clone();
    spawn(async move {
        let messages = vec![
            ai::AgChatMsg {
                role: "system".to_string(),
                content: prompts::suggest_system_prompt(s.domain).to_string(),
            },
            ai::AgChatMsg {
                role: "user".to_string(),
                content: prompts::suggest_user_prompt(&question),
            },
        ];

        let res = if s.provider == "antigravity" {
            ai::antigravity_chat(&s.ag_model, &messages, Some(1024), Some(60), None).await
        } else {
            ai::ai_chat(&s.base_url, &s.api_key, &s.model, &messages).await
        };

        match res {
            Ok(reply) => match prompts::parse_suggestions(&reply) {
                Ok(list) => {
                    status_message.set(String::new());
                    suggestions.set(list);
                }
                Err(err) => {
                    eprintln!("[suggest] parse failed: {err}");
                    status_message.set(format!("Could not plan lessons: {err}"));
                }
            },
            Err(e) => {
                status_message.set(format!("Planning failed: {e}"));
            }
        }
        generating.set(false);
    });
}

/// Generates every suggestion in the plan in parallel; `generating` clears
/// when the last one finishes.
fn do_generate_all(ctx: &TeachCtx, topics: &[String]) {
    if topics.is_empty() {
        return;
    }
    let mut generating = ctx.generating;
    let mut status_message = ctx.status_message;
    let lessons = ctx.lessons;
    generating.set(true);
    let base = format!("Generating {} lessons in parallel", topics.len());
    status_message.set(format!("{base}..."));
    spawn_progress_ticker(generating, status_message, base);

    let pending = Arc::new(AtomicUsize::new(topics.len()));
    for topic in topics {
        let pending = Arc::clone(&pending);
        let mut generating = generating;
        let mut status_message = status_message;
        let mut lessons = lessons;
        let s = ctx.settings.read().clone();
        let topic = topic.clone();
        spawn(async move {
            // Batch mode: each task reuses the generation path but only the
            // last finisher clears the `generating` gate.
            let messages = vec![
                ai::AgChatMsg {
                    role: "system".to_string(),
                    content: prompts::lesson_system_prompt(s.domain).to_string(),
                },
                ai::AgChatMsg {
                    role: "user".to_string(),
                    content: prompts::lesson_user_prompt(&topic),
                },
            ];
            let res = if s.provider == "antigravity" {
                ai::antigravity_chat(&s.ag_model, &messages, Some(8192), Some(180), None).await
            } else {
                ai::ai_chat(&s.base_url, &s.api_key, &s.model, &messages).await
            };
            if let Ok(reply) = res {
                if let Ok(mut new_lesson) = state::parse_lesson_response(&reply, &topic) {
                    new_lesson.domain = s.domain;
                    let _ = db::save_lesson(&new_lesson);
                    lessons.write().push(new_lesson.to_meta());
                }
            }
            if pending.fetch_sub(1, Ordering::SeqCst) == 1 {
                generating.set(false);
                status_message.set("✓ All lessons generated!".to_string());
            }
        });
    }
}

#[component]
fn App() -> Element {
    let _ = db::init_db().map_err(|e| eprintln!("[db] init failed: {e}"));

    // Desktop only: persist window geometry. tao 0.34 has no per-window event
    // hook, so poll cheaply and write only when the signature changes.
    #[cfg(not(target_os = "android"))]
    {
        let tao_window = dioxus::desktop::use_window().window.clone();
        spawn(async move {
            let mut last = String::new();
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                let maximized = tao_window.is_maximized();
                let size = tao_window.inner_size();
                let pos = tao_window
                    .inner_position()
                    .ok()
                    .map(|p| (p.x as f64, p.y as f64));
                let sig = format!("{maximized}|{}x{}|{pos:?}", size.width, size.height);
                if sig != last {
                    last = sig;
                    state::save_window_state(&state::WindowState {
                        width: size.width as f64,
                        height: size.height as f64,
                        pos,
                        maximized,
                    });
                }
            }
        });
    }

    let initial_settings = db::get_settings();
    let all_metas = db::get_lesson_metas().unwrap_or_default();
    let initial_metas: Vec<LessonMeta> = all_metas
        .iter()
        .filter(|m| m.domain == initial_settings.domain)
        .cloned()
        .collect();
    let initial_completed = db::get_completed();
    // current_id only applies if it points inside the active domain's library
    let initial_current = db::get_current_id()
        .filter(|id| initial_metas.iter().any(|m| &m.id == id))
        .or_else(|| initial_metas.first().map(|l| l.id.clone()));

    let mut lessons = use_signal(|| initial_metas);
    let mut completed = use_signal(|| initial_completed);
    let mut settings = use_signal(|| initial_settings);
    let mut current_id = use_signal(|| initial_current);
    let mut active_lesson = use_signal(|| {
        current_id.read().as_deref().and_then(db::get_lesson)
    });
    let mut search_query = use_signal(String::new);
    let mut home_open = use_signal(|| false);

    let mut show_playground = use_signal(|| false);
    let mut show_graph = use_signal(|| false);
    let mut show_settings = use_signal(|| false);
    // Active flashcard deck (Some → flashcard viewer replaces main content)
    let mut flash_deck = use_signal(|| None::<Vec<components::flashcards::FlashCard>>);
    // Cards due for spaced review, refreshed on session end / launch
    let mut due_count = use_signal(db::srs::due_count);
    let last_generated = use_signal(|| None::<Lesson>);

    let generating = use_signal(|| false);
    let status_message = use_signal(String::new);
    // Multi-topic plan produced from a single question
    let mut suggestions = use_signal(Vec::<prompts::TopicSuggestion>::new);
    // Mobile drawers (CSS media queries turn these into off-canvas panels <720px)
    let mut sidebar_open = use_signal(|| false);
    let mut chat_open = use_signal(|| false);

    let teach_ctx = TeachCtx {
        generating,
        status_message,
        settings,
        lessons,
        current_id,
        home_open,
        last_generated,
        active_lesson,
    };

    // Shared domain switch: persists the choice, reloads that domain's
    // library, and lands the user back on Explore. `chosen` marks the
    // first-launch picker as completed.
    let mut switch_domain = move |d: Domain, chosen: bool| {
        let mut s = settings.read().clone();
        if s.domain == d && s.domain_chosen == chosen {
            return;
        }
        s.domain = d;
        s.domain_chosen = chosen || s.domain_chosen;
        let _ = db::save_settings(&s);
        settings.set(s);
        let metas = db::get_lesson_metas_for(d);
        let next_id = metas.first().map(|m| m.id.clone());
        lessons.set(metas);
        completed.set(db::get_completed());
        current_id.set(next_id.clone());
        active_lesson.set(next_id.as_deref().and_then(db::get_lesson));
        suggestions.set(Vec::new());
        search_query.set(String::new());
        home_open.set(true);
    };

    // Apply active reading font to document body
    use_effect(move || {
        let font_val = settings.read().font.clone();
        document::eval(&format!(
            "document.body.dataset.font = '{}';",
            font_val
        ));
    });

    // Mirror drawer signals onto body classes for the mobile CSS
    use_effect(move || {
        let open = *sidebar_open.read();
        document::eval(&format!(
            "document.body.classList.toggle('sidebar-open', {open});"
        ));
    });
    use_effect(move || {
        let open = *chat_open.read();
        document::eval(&format!(
            "document.body.classList.toggle('chat-open', {open});"
        ));
    });

    // Scrim tap-to-close for the mobile drawers: a click landing outside
    // #sidebar / #chat-panel / .mobile-fabs while a drawer is open closes it.
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                document.addEventListener('click', function(e) {
                    var body = document.body;
                    var inSidebar = e.target.closest && e.target.closest('#sidebar');
                    var inChat = e.target.closest && e.target.closest('#chat-panel');
                    var inFab = e.target.closest && e.target.closest('.mobile-fabs');
                    if (body.classList.contains('sidebar-open') && !inSidebar && !inFab) {
                        body.classList.remove('sidebar-open');
                        dioxus.send('closesidebar');
                    } else if (body.classList.contains('chat-open') && !inChat && !inFab) {
                        body.classList.remove('chat-open');
                        dioxus.send('closechat');
                    }
                }, true);
                await new Promise(function() {});
                "#,
            );
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "closesidebar" => sidebar_open.set(false),
                    "closechat" => chat_open.set(false),
                    _ => {}
                }
            }
        });
    });

    // Global keyboard shortcuts: one JS keydown listener piping commands over the eval channel.
    // The trailing `await new Promise(()=>{})` is required: when the eval script resolves,
    // dioxus.close() drops the channel and later dioxus.send() from the listener would be lost.
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                document.addEventListener('keydown', function(e) {
                    var tag = document.activeElement ? document.activeElement.tagName : null;
                    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
                    if (e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === 'h' || e.key === 'H')) {
                        e.preventDefault();
                        dioxus.send('home');
                    } else if (e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === 'n' || e.key === 'N')) {
                        e.preventDefault();
                        dioxus.send('new');
                    } else if e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === 'f' || e.key === 'F') {
                        e.preventDefault();
                        dioxus.send('search');
                    } else if (e.key === 'Escape') {
                        e.preventDefault();
                        dioxus.send('esc');
                    } else if (e.altKey && e.key === 'ArrowLeft') {
                        e.preventDefault();
                        dioxus.send('prev');
                    } else if (e.altKey && e.key === 'ArrowRight') {
                        e.preventDefault();
                        dioxus.send('next');
                    } else if (e.ctrlKey && e.key === ',') {
                        e.preventDefault();
                        dioxus.send('settings');
                    }
                });
                await new Promise(function() {});
                "#,
            );
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "home" => home_open.set(true),
                    "new" => {
                        home_open.set(true);
                        // Focus the topic input once the home view has rendered
                        document::eval(
                            r#"(function(){var n=0;var t=setInterval(function(){var el=document.getElementById('topic-input');if(el){el.focus();clearInterval(t);}else if(++n>20){clearInterval(t);}},50);})();"#,
                        );
                    }
                    "esc" => {
                        // Close the topmost surface: drawers first, then modals.
                        if sidebar_open() {
                            sidebar_open.set(false);
                        } else if chat_open() {
                            chat_open.set(false);
                        } else if show_settings() {
                            show_settings.set(false);
                        } else if show_graph() {
                            show_graph.set(false);
                        } else if show_playground() {
                            show_playground.set(false);
                        }
                    }
                    "prev" => {
                        let list = lessons.read().clone();
                        let curr = current_id.read().clone();
                        if let Some(idx) = curr
                            .as_deref()
                            .and_then(|id| list.iter().position(|l| l.id == id))
                        {
                            if idx > 0 {
                                current_id.set(Some(list[idx - 1].id.clone()));
                                home_open.set(false);
                            }
                        }
                    }
                    "next" => {
                        let list = lessons.read().clone();
                        let curr = current_id.read().clone();
                        if let Some(idx) = curr
                            .as_deref()
                            .and_then(|id| list.iter().position(|l| l.id == id))
                        {
                            if idx + 1 < list.len() {
                                current_id.set(Some(list[idx + 1].id.clone()));
                                home_open.set(false);
                            }
                        }
                    }
                    "search" => {
                        document::eval(
                            r#"(function(){var el=document.getElementById('sidebar-search');if(el){el.focus();el.select();}})();"#,
                        );
                    }
                    "settings" => show_settings.set(true),
                    _ => {}
                }
            }
        });
    });

    // Safely inject third-party JS engines into body after DOM mounts
    use_effect(move || {
        spawn(async move {
            let script = format!(
                r#"
                (function() {{
                    function injectScript(code) {{
                        const s = document.createElement('script');
                        s.textContent = code;
                        document.body.appendChild(s);
                    }}
                    try {{
                        if (!window.katex) injectScript({KATEX_JS:?});
                        if (!window.renderMathInElement) injectScript({KATEX_AUTO_RENDER_JS:?});
                        if (!window.mermaid) injectScript({MERMAID_JS:?});
                        if (!window.WaveDrom) injectScript({WAVEDROM_JS:?});
                        if (!window.WaveSkin) injectScript({WAVEDROM_SKIN_JS:?});
                        if (window.WaveSkin && !window.WaveSkin.default && window.WaveSkin.dark) {{
                            window.WaveSkin.default = window.WaveSkin.dark;
                        }}
                        if (!window.Prism) injectScript({PRISM_JS:?});
                        injectScript({PRISM_C_JS:?});
                        injectScript({PRISM_CPP_JS:?});
                        injectScript({PRISM_BASH_JS:?});
                        injectScript({PRISM_PYTHON_JS:?});
                        injectScript({DIAGRAM_ENGINE_JS:?});
                        if (window.mermaid) {{
                            window.mermaid.initialize({{
                                startOnLoad: false,
                                theme: 'base',
                                securityLevel: 'loose',
                                themeVariables: {{
                                    darkMode: true,
                                    background: '#12151a',
                                    primaryColor: '#2b3648',
                                    primaryTextColor: '#e6eaf0',
                                    primaryBorderColor: '#4fa3ff',
                                    lineColor: '#9aa7bb',
                                    secondaryColor: '#334155',
                                    tertiaryColor: '#1a2029',
                                    noteBkgColor: '#3a4557',
                                    noteTextColor: '#e6eaf0',
                                    noteBorderColor: '#4fa3ff',
                                    clusterBkg: '#1a2029',
                                    clusterBorder: '#2e3642',
                                    edgeLabelBackground: '#1a1f27',
                                    titleColor: '#e6eaf0',
                                    fontFamily: 'Inter, "Noto Sans", sans-serif',
                                    fontSize: '16px'
                                }}
                            }});
                            window.mermaidReady = true;
                        }}
                    }} catch(e) {{
                        console.error("deferred script injection failed:", e);
                    }}
                }})();
                "#
            );
            document::eval(&script);
        });
    });

    // Lazily load active lesson from SQLite whenever current_id changes
    use_effect(use_reactive(&current_id, move |id_opt| {
        let id_val = id_opt();
        let l = id_val.as_deref().and_then(db::get_lesson);
        active_lesson.set(l);
        let _ = db::set_current_id(id_val.as_deref());
    }));

    let curr_id_read = current_id.read();
    let active_index = curr_id_read
        .as_deref()
        .and_then(|id| lessons.read().iter().position(|l| l.id == id));

    let has_prev = active_index.map(|idx| idx > 0).unwrap_or(false);
    let has_next = active_index
        .map(|idx| idx + 1 < lessons.read().len())
        .unwrap_or(false);

    let is_curr_completed = curr_id_read
        .as_deref()
        .map(|id| completed.read().iter().any(|c| c == id))
        .unwrap_or(false);

    // Actions
    let handle_toggle_complete = move |_| {
        if let Some(id) = current_id.read().clone() {
            if let Ok(now_done) = db::toggle_completed(&id) {
                let mut comp = completed.write();
                if now_done {
                    if !comp.contains(&id) {
                        comp.push(id);
                    }
                } else {
                    comp.retain(|x| x != &id);
                }
            }
        }
    };

    let handle_prev = move |_| {
        let list = lessons.read().clone();
        let curr = current_id.read().clone();
        if let Some(id) = curr {
            if let Some(idx) = list.iter().position(|l| l.id == id) {
                if idx > 0 {
                    current_id.set(Some(list[idx - 1].id.clone()));
                    home_open.set(false);
                }
            }
        }
    };

    let handle_next = move |_| {
        let list = lessons.read().clone();
        let curr = current_id.read().clone();
        if let Some(id) = curr {
            if let Some(idx) = list.iter().position(|l| l.id == id) {
                if idx + 1 < list.len() {
                    current_id.set(Some(list[idx + 1].id.clone()));
                    home_open.set(false);
                }
            }
        }
    };

    let handle_delete_current = move |_| {
        let curr = current_id.read().clone();
        if let Some(id) = curr {
            let _ = db::delete_lesson(&id);
            let mut l_list = lessons.write();
            l_list.retain(|x| x.id != id);
            completed.write().retain(|x| x != &id);
            let next_id = l_list.first().map(|x| x.id.clone());
            drop(l_list);
            current_id.set(next_id.clone());
            if next_id.is_none() {
                home_open.set(true);
            }
        }
    };

    let handle_delete_by_id = move |id_to_del: String| {
        let _ = db::delete_lesson(&id_to_del);
        let mut l_list = lessons.write();
        l_list.retain(|x| x.id != id_to_del);
        completed.write().retain(|x| x != &id_to_del);
        let is_curr = current_id.read().as_ref() == Some(&id_to_del);
        if is_curr {
            let next_id = l_list.first().map(|x| x.id.clone());
            drop(l_list);
            current_id.set(next_id.clone());
            if next_id.is_none() {
                home_open.set(true);
            }
        }
    };

    let handle_export_markdown = move |_| {
        if let Some(l) = active_lesson.read().clone() {
            let content = format_markdown_export(&l.title, &l.summary, l.created_at, &l.body);
            let safe_title = sanitize_export_filename(&l.title);
            let filename = format!("{safe_title}.md");
            let js = format!(
                r#"
                const blob = new Blob([{:?}], {{ type: 'text/markdown' }});
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = {:?};
                document.body.appendChild(a);
                a.click();
                document.body.removeChild(a);
                URL.revokeObjectURL(url);
                "#,
                content,
                filename
            );
            document::eval(&js);
        }
    };

    let handle_export_anki = move |_| {
        if let Some(l) = active_lesson.read().clone() {
            let tsv = format_anki_tsv(&l.title, &l.quiz);
            let safe_title = sanitize_export_filename(&l.title);
            let filename = format!("{safe_title}-anki.tsv");
            let js = format!(
                r#"
                const blob = new Blob([{:?}], {{ type: 'text/tab-separated-values' }});
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = {:?};
                document.body.appendChild(a);
                a.click();
                document.body.removeChild(a);
                URL.revokeObjectURL(url);
                "#,
                tsv,
                filename
            );
            document::eval(&js);
        }
    };
    // First launch: render ONLY the domain picker — chapters stay hidden until chosen.
    if !settings.read().domain_chosen {
        return rsx! {
            DomainPicker {
                on_pick: move |d: Domain| switch_domain(d, true),
            }
        };
    }

    rsx! {
        // Mobile-only floating drawer toggles (hidden on desktop via CSS)
        div {
            class: "mobile-fabs",
            button {
                class: "mobile-fab",
                title: "Library",
                onclick: move |_| {
                    sidebar_open.toggle();
                    chat_open.set(false);
                },
                "☰"
            }
            button {
                class: "mobile-fab",
                title: "AI Tutor",
                onclick: move |_| {
                    chat_open.toggle();
                    sidebar_open.set(false);
                },
                "💬"
            }
        }

        div {
            class: "layout",
            id: "app-root",

            Sidebar {
                lessons: lessons,
                current_id: current_id,
                completed: completed,
                search_query: search_query,
                home_open: home_open,
                domain: settings.read().domain,
                on_switch_domain: move |d: Domain| switch_domain(d, true),
                on_delete: handle_delete_by_id,
                on_navigated: move |_| {
                    sidebar_open.set(false);
                },
                on_new_topic: move |_| {
                    home_open.set(true);
                    sidebar_open.set(false);
                },
                on_home: move |_| {
                    home_open.set(true);
                    sidebar_open.set(false);
                },
                on_graph: move |_| {
                    show_graph.set(true);
                },
                on_playground: move |_| {
                    show_playground.set(true);
                },
                on_settings: move |_| {
                    show_settings.set(true);
                },
                on_review_due: move |_| {
                    let deck: Vec<components::flashcards::FlashCard> = db::srs::due_cards(50)
                        .into_iter()
                        .map(|c| components::flashcards::FlashCard {
                            card_id: c.card_id,
                            lesson_id: c.lesson_id,
                            lesson_title: c.lesson_title,
                            question: c.question,
                        })
                        .collect();
                    flash_deck.set(Some(deck));
                    // On mobile the drawer covers the whole screen — the review
                    // view opens underneath it unless the drawers close here.
                    sidebar_open.set(false);
                    chat_open.set(false);
                },
                due_count: due_count,
                on_delete_all: move |_| {
                    let _ = db::delete_all_lessons(settings.read().domain);
                    lessons.write().clear();
                    completed.write().clear();
                    current_id.set(None);
                    active_lesson.set(None);
                    home_open.set(true);
                },
            }

            main {
                id: "lesson-view",
                if *home_open.read() || active_lesson.read().is_none() {
                    Explore {
                        lessons: lessons,
                        suggestions: suggestions,
                        domain: settings.read().domain,
                        on_teach: move |t: String| do_teach(&teach_ctx, t),
                        on_suggest: move |q: String| do_suggest(&teach_ctx, suggestions, q),
                        on_generate_all: move |topics: Vec<String>| do_generate_all(&teach_ctx, &topics),
                        on_clear_suggestions: move |_| suggestions.set(Vec::new()),
                        generating: generating,
                        status_message: status_message,
                    }
                } else if let Some(deck) = flash_deck.read().clone() {
                    FlashcardView {
                        deck: deck,
                        on_close: move |_| {
                            flash_deck.set(None);
                            due_count.set(db::srs::due_count());
                        },
                        on_session_end: move |_| {
                            flash_deck.set(None);
                            due_count.set(db::srs::due_count());
                        },
                    }
                } else if let Some(l) = active_lesson.read().clone() {
                    LessonView {
                        lesson: l,
                        is_completed: is_curr_completed,
                        on_toggle_complete: handle_toggle_complete,
                        on_prev: handle_prev,
                        on_next: handle_next,
                        has_prev: has_prev,
                        has_next: has_next,
                        on_delete: handle_delete_current,
                        on_export_markdown: handle_export_markdown,
                        on_export_anki: handle_export_anki,
                        on_flashcards: move |_| {
                            if let Some(l) = active_lesson.read().clone() {
                                let title = l.title.clone();
                                let lid = l.id.clone();
                                let deck: Vec<components::flashcards::FlashCard> = l
                                    .quiz
                                    .iter()
                                    .enumerate()
                                    .map(|(i, q)| components::flashcards::FlashCard {
                                        card_id: format!("{lid}#{i}"),
                                        lesson_id: lid.clone(),
                                        lesson_title: title.clone(),
                                        question: q.clone(),
                                    })
                                    .collect();
                                flash_deck.set(Some(deck));
                            }
                        },
                        on_home: move |_| {
                            home_open.set(true);
                        },
                        on_select_topic: move |topic: String| {
                            do_teach(&teach_ctx, topic);
                        },
                    }
                }
            }

            ChatPanel {
                lesson: active_lesson.read().clone(),
                settings: settings,
                has_any_lessons: !lessons.read().is_empty(),
            }
        }

        // Modals
        Bitfield {
            open: show_playground,
            on_close: move |_| show_playground.set(false),
        }

        TopicGraph {
            open: show_graph,
            lessons: lessons,
            completed: completed,
            on_select_lesson: move |id: String| {
                current_id.set(Some(id));
                home_open.set(false);
                show_graph.set(false);
                sidebar_open.set(false);
            },
            on_close: move |_| show_graph.set(false),
        }

        SettingsModal {
            open: show_settings,
            settings: settings,
            lessons: lessons,
            completed: completed,
            on_save: move |new_settings: Settings| {
                let _ = db::save_settings(&new_settings);
                settings.set(new_settings);
                show_settings.set(false);
            },
            on_close: move |_| show_settings.set(false),
        }
    }
}

pub fn format_markdown_export(title: &str, summary: &str, created_at: Option<i64>, body: &str) -> String {
    format!(
        "---\ntitle: \"{}\"\nsummary: \"{}\"\ncreated: {}\n---\n\n{}",
        title,
        summary,
        created_at.unwrap_or(0),
        body
    )
}

pub fn format_anki_tsv(title: &str, quiz: &[crate::state::Question]) -> String {
    let mut tsv = String::new();
    for q in quiz {
        let question_card = format!("<b>[{}]</b><br>{}", title, q.q);
        let correct_opt = q.options.get(q.answer).cloned().unwrap_or_default();
        let answer_card = format!("<b>Correct:</b> {}<br><br><i>{}</i>", correct_opt, q.explain);
        tsv.push_str(&format!("{}\t{}\n", question_card, answer_card));
    }
    tsv
}

pub fn sanitize_export_filename(title: &str) -> String {
    title
        .to_lowercase()
        .replace(|c: char| !c.is_alphanumeric(), "-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Question;

    #[test]
    fn test_format_markdown_export_structure() {
        let md = format_markdown_export("STM32 GPIO", "Intro to GPIO", Some(1700000000), "# GPIO\nContent here");
        assert!(md.starts_with("---\ntitle: \"STM32 GPIO\"\nsummary: \"Intro to GPIO\"\ncreated: 1700000000\n---\n\n"));
        assert!(md.ends_with("# GPIO\nContent here"));
    }

    #[test]
    fn test_format_markdown_export_none_created_at() {
        let md = format_markdown_export("Timer", "Timer summary", None, "Body");
        assert!(md.contains("created: 0"));
    }

    #[test]
    fn test_format_anki_tsv_structure() {
        let quiz = vec![Question {
            q: "What does GPIO stand for?".to_string(),
            options: vec!["General Purpose I/O".to_string(), "Global Pin I/O".to_string()],
            answer: 0,
            explain: "General Purpose Input/Output".to_string(),
        }];
        let tsv = format_anki_tsv("GPIO Basics", &quiz);
        let lines: Vec<&str> = tsv.lines().collect();
        assert_eq!(lines.len(), 1);
        let parts: Vec<&str> = lines[0].split('\t').collect();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], "<b>[GPIO Basics]</b><br>What does GPIO stand for?");
        assert_eq!(parts[1], "<b>Correct:</b> General Purpose I/O<br><br><i>General Purpose Input/Output</i>");
    }

    #[test]
    fn test_format_anki_tsv_empty_quiz() {
        let tsv = format_anki_tsv("Empty", &[]);
        assert_eq!(tsv, "");
    }

    #[test]
    fn test_format_anki_tsv_out_of_bounds_answer() {
        let quiz = vec![Question {
            q: "Question".to_string(),
            options: vec!["Only Option".to_string()],
            answer: 99, // Out of bounds
            explain: "Explanation".to_string(),
        }];
        let tsv = format_anki_tsv("Title", &quiz);
        assert!(tsv.contains("<b>Correct:</b> <br><br><i>Explanation</i>"));
    }

    #[test]
    fn test_sanitize_export_filename_special_chars() {
        assert_eq!(sanitize_export_filename("STM32 GPIO: Blinky (PA5)"), "stm32-gpio--blinky--pa5-");
        assert_eq!(sanitize_export_filename("C/C++ & Embedded"), "c-c-----embedded");
        assert_eq!(sanitize_export_filename("Simple"), "simple");
    }
}
