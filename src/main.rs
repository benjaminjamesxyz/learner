mod ai;
mod components;
mod markdown;
mod prompts;
mod state;

use components::*;
use dioxus::desktop::{tao::dpi::LogicalSize, Config, WindowBuilder};
use dioxus::prelude::*;
use state::{Lesson, Question, Settings, StoredState};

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
fn main() {
    let cfg = Config::new()
        .with_window(
            WindowBuilder::new()
                .with_title("Embedded Systems Learner")
                .with_inner_size(LogicalSize::new(1280.0, 800.0)),
        )
        .with_custom_head(build_custom_head());

    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

fn do_teach(
    topic: String,
    mut generating: Signal<bool>,
    mut status_message: Signal<String>,
    settings: Signal<Settings>,
    mut lessons: Signal<Vec<Lesson>>,
    mut current_id: Signal<Option<String>>,
    mut home_open: Signal<bool>,
) {
    if *generating.read() {
        return;
    }
    generating.set(true);
    status_message.set(format!("Generating lesson on '{}'...", topic));

    let s = settings.read().clone();
    spawn(async move {
        let sys_prompt = prompts::LESSON_SYSTEM_PROMPT;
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

        generating.set(false);
        match res {
            Ok(reply) => {
                let clean = reply
                    .trim()
                    .trim_start_matches("```json")
                    .trim_start_matches("```")
                    .trim_end_matches("```")
                    .trim();

                if let Ok(val) = serde_json::from_str::<serde_json::Value>(clean) {
                    let new_id = format!("gen_{}", chrono_now());
                    let title = val["title"].as_str().unwrap_or(&topic).to_string();
                    let summary = val["summary"].as_str().unwrap_or("").to_string();
                    let body = val["body"].as_str().unwrap_or("").to_string();

                    let mut quiz_vec = Vec::new();
                    if let Some(q_arr) = val["quiz"].as_array() {
                        for q_val in q_arr {
                            let q_text = q_val["q"].as_str().unwrap_or("").to_string();
                            let mut opts = Vec::new();
                            if let Some(o_arr) = q_val["options"].as_array() {
                                for o in o_arr {
                                    if let Some(s) = o.as_str() {
                                        opts.push(s.to_string());
                                    }
                                }
                            }
                            let ans = q_val["answer"].as_u64().unwrap_or(0) as usize;
                            let exp = q_val["explain"].as_str().unwrap_or("").to_string();
                            quiz_vec.push(Question {
                                q: q_text,
                                options: opts,
                                answer: ans,
                                explain: exp,
                            });
                        }
                    }

                    let new_lesson = Lesson {
                        id: new_id.clone(),
                        title,
                        summary,
                        body,
                        from_topic: Some(topic),
                        quiz: quiz_vec,
                        related: val["related"].as_array().cloned(),
                        created_at: Some(chrono_now()),
                    };

                    lessons.write().push(new_lesson);
                    current_id.set(Some(new_id));
                    home_open.set(false);
                    status_message.set("Lesson generated successfully!".to_string());
                } else {
                    status_message.set("Failed to parse AI response JSON.".to_string());
                }
            }
            Err(e) => {
                status_message.set(format!("Generation failed: {e}"));
            }
        }
    });
}

#[component]
fn App() -> Element {
    let stored = state::load_state();
    let initial_current = stored.lessons.first().map(|l| l.id.clone());

    let mut lessons = use_signal(|| stored.lessons);
    let mut completed = use_signal(|| stored.completed);
    let mut settings = use_signal(|| stored.settings);
    let mut current_id = use_signal(|| initial_current);
    let search_query = use_signal(String::new);
    let mut home_open = use_signal(|| false);

    let mut show_playground = use_signal(|| false);
    let mut show_graph = use_signal(|| false);
    let mut show_settings = use_signal(|| false);

    let generating = use_signal(|| false);
    let status_message = use_signal(String::new);

    // Apply active reading font to document body
    use_effect(move || {
        let font_val = settings.read().font.clone();
        document::eval(&format!(
            "document.body.dataset.font = '{}';",
            font_val
        ));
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
                        if (!window.WaveDrom?.ProcessAll) injectScript({WAVEDROM_SKIN_JS:?});
                        if (!window.Prism) injectScript({PRISM_JS:?});
                        injectScript({PRISM_C_JS:?});
                        injectScript({PRISM_CPP_JS:?});
                        injectScript({PRISM_BASH_JS:?});
                        injectScript({PRISM_PYTHON_JS:?});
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

    // Auto-save state whenever lessons, completed, or settings change
    use_effect(move || {
        let s = StoredState {
            lessons: lessons.read().clone(),
            completed: completed.read().clone(),
            settings: settings.read().clone(),
        };
        let _ = state::save_state(&s);
    });

    let total_lessons_count = lessons.read().len();
    let completed_count = completed.read().len();
    let curr_id_opt = current_id.read().clone();

    // Determine active lesson
    let active_index = curr_id_opt
        .as_ref()
        .and_then(|id| lessons.read().iter().position(|l| &l.id == id));
    let active_lesson = active_index.and_then(|idx| lessons.read().get(idx).cloned());

    let has_prev = active_index.map(|idx| idx > 0).unwrap_or(false);
    let has_next = active_index
        .map(|idx| idx + 1 < lessons.read().len())
        .unwrap_or(false);

    let is_curr_completed = curr_id_opt
        .as_ref()
        .map(|id| completed.read().contains(id))
        .unwrap_or(false);

    // Actions
    let handle_toggle_complete = move |_| {
        if let Some(id) = current_id.read().clone() {
            let mut comp = completed.write();
            if let Some(pos) = comp.iter().position(|x| x == &id) {
                comp.remove(pos);
            } else {
                comp.push(id);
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
        let curr = current_id.read().clone();
        let l_opt = curr.and_then(|id| lessons.read().iter().find(|x| x.id == id).cloned());
        if let Some(l) = l_opt {
            let content = format!(
                "---\ntitle: \"{}\"\nsummary: \"{}\"\ncreated: {}\n---\n\n{}",
                l.title,
                l.summary,
                l.created_at.unwrap_or(0),
                l.body
            );
            let safe_title = l
                .title
                .to_lowercase()
                .replace(|c: char| !c.is_alphanumeric(), "-");
            let filename = format!("{safe_title}.md");
            let js = format!(
                r#"
                const blob = new Blob([{content:?}[0]], {{ type: 'text/markdown' }});
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = {filename:?};
                a.click();
                URL.revokeObjectURL(url);
                "#
            );
            document::eval(&js);
        }
    };

    let handle_export_anki = move |_| {
        let curr = current_id.read().clone();
        let l_opt = curr.and_then(|id| lessons.read().iter().find(|x| x.id == id).cloned());
        if let Some(l) = l_opt {
            let mut tsv = String::new();
            for q in &l.quiz {
                let question_card = format!("<b>[{}]</b><br>{}", l.title, q.q);
                let correct_opt = q.options.get(q.answer).cloned().unwrap_or_default();
                let answer_card = format!("<b>Correct:</b> {}<br><br><i>{}</i>", correct_opt, q.explain);
                tsv.push_str(&format!("{}\t{}\n", question_card, answer_card));
            }
            let safe_title = l
                .title
                .to_lowercase()
                .replace(|c: char| !c.is_alphanumeric(), "-");
            let filename = format!("{safe_title}-anki.tsv");
            let js = format!(
                r#"
                const blob = new Blob([{tsv:?}[0]], {{ type: 'text/tab-separated-values' }});
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = {filename:?};
                a.click();
                URL.revokeObjectURL(url);
                "#
            );
            document::eval(&js);
        }
    };

    rsx! {
        Header {
            completed_count: completed_count,
            total_count: total_lessons_count,
            on_home: move |_| {
                home_open.set(true);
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
            on_new_topic: move |_| {
                home_open.set(true);
            },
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
                on_delete: handle_delete_by_id,
                on_new_topic: move |_| {
                    home_open.set(true);
                },
            }

            main {
                id: "lesson-view",
                if *home_open.read() || active_lesson.is_none() {
                    Explore {
                        on_teach: move |t: String| do_teach(t, generating, status_message, settings, lessons, current_id, home_open),
                        generating: generating,
                        status_message: status_message,
                    }
                } else if let Some(l) = active_lesson.clone() {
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
                        on_select_topic: move |topic: String| {
                            do_teach(topic, generating, status_message, settings, lessons, current_id, home_open);
                        },
                    }
                }
            }

            ChatPanel {
                lesson: active_lesson,
                settings: settings,
                has_any_lessons: total_lessons_count > 0,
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
            },
            on_close: move |_| show_graph.set(false),
        }

        SettingsModal {
            open: show_settings,
            settings: settings,
            lessons: lessons,
            completed: completed,
            on_save: move |new_settings: Settings| {
                settings.set(new_settings);
                show_settings.set(false);
            },
            on_close: move |_| show_settings.set(false),
        }
    }
}

fn chrono_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
