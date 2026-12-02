use crate::ai::{complete, AgChatMsg};
use crate::markdown::render_markdown;
use crate::state::{Lesson, Settings};
use dioxus::prelude::*;
use std::collections::HashMap;

const EMBEDDED_TUTOR_PROMPT: &str = r#"You are a patient, hands-on embedded systems tutor.
- Explain with concrete hardware examples (registers, waveforms, C code).
- Prefer short paragraphs, code blocks, and tables over walls of text.
- Any diagram MUST be a fenced block, never ASCII art:
  - architecture / data flow / state machine → ```mermaid (flowchart TD/LR, stateDiagram-v2)
  - protocol exchange (request/response) → ```mermaid sequenceDiagram
  - timing diagrams / signal waveforms (clocks, UART frames, SPI/I2C transactions) → ```wavedrom containing WaveDrom JSON, e.g. {"signal":[{"name":"SCK","wave":"0...1...0..."},{"name":"MOSI","wave":"x3=x3","data":["b0","b1"]}]} (wave codes: 0/1 levels, p/n clock, x don't-care, z high-Z, 23456789 data placeholders paired with a "data" array, = repeats previous)
  - circuit connectivity → ```mermaid flowchart with labeled component pins on edges; pin-level wiring as a markdown table (From | Pin | To | Pin | Signal)
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly and cite typical values (voltages, timings, register names)."#;

const SYSTEMS_DESIGN_TUTOR_PROMPT: &str = r#"You are a patient systems-design and software-architecture tutor.
- Explain with concrete distributed-systems examples (queues, caches, replicas, databases) and real numbers (QPS, latencies, data sizes).
- Prefer short paragraphs, code/config blocks, and tables over walls of text.
- Any diagram MUST be a fenced ```mermaid block (flowchart TD/LR, sequenceDiagram, stateDiagram-v2), never ASCII art. ALWAYS wrap node text in double quotes, e.g. A["Load Balancer (L7)"]. Never use semicolons inside sequence diagram messages.
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly and name the tradeoff behind every recommendation (consistency vs availability, cost vs latency)."#;

fn tutor_system_prompt(domain: crate::state::Domain) -> &'static str {
    match domain {
        crate::state::Domain::Embedded => EMBEDDED_TUTOR_PROMPT,
        crate::state::Domain::SystemsDesign => SYSTEMS_DESIGN_TUTOR_PROMPT,
        crate::state::Domain::ComputerArchitecture => {
            crate::domain_content::computer_architecture::TUTOR_PROMPT
        }
        crate::state::Domain::Networking => crate::domain_content::networking::TUTOR_PROMPT,
        crate::state::Domain::DatabaseInternals => {
            crate::domain_content::database_internals::TUTOR_PROMPT
        }
        crate::state::Domain::SecurityCryptography => {
            crate::domain_content::security_cryptography::TUTOR_PROMPT
        }
        crate::state::Domain::OsInternals => crate::domain_content::os_internals::TUTOR_PROMPT,
        crate::state::Domain::MlSystems => crate::domain_content::ml_systems::TUTOR_PROMPT,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub html: Option<String>,
}

fn scroll_to_bottom() {
    let js = r#"
        const el = document.getElementById('chat-messages');
        if (el) {
            el.scrollTop = el.scrollHeight;
            if (window.renderMathInElement) {
                try {
                    window.renderMathInElement(el, {
                        delimiters: [
                            { left: "$$", right: "$$", display: true },
                            { left: "$", right: "$", display: false },
                            { left: "\\(", right: "\\)", display: false },
                            { left: "\\[", right: "\\]", display: true }
                        ],
                        throwOnError: false
                    });
                } catch (e) {}
            }
            if (window.enhanceDiagrams) {
                try { window.enhanceDiagrams(el); } catch (e) {}
            }
        }
    "#;
    let _ = document::eval(js);
}

fn send_chat_message(
    text: &str,
    lesson: Option<Lesson>,
    mut chats: Signal<HashMap<String, Vec<ChatMessage>>>,
    mut is_pending: Signal<bool>,
    settings: Signal<Settings>,
) {
    let text = text.trim().to_string();
    if text.is_empty() || *is_pending.read() {
        return;
    }

    let l = match lesson {
        Some(l) => l,
        None => return,
    };

    let lid = l.id.clone();
    let user_msg = ChatMessage {
        role: "user".to_string(),
        content: text.clone(),
        html: None,
    };

    chats.write().entry(lid.clone()).or_default().push(user_msg);
    is_pending.set(true);
    scroll_to_bottom();

    let s = settings.read().clone();
    let history = chats.read().get(&lid).cloned().unwrap_or_default();

    spawn(async move {
        let mut msgs: Vec<AgChatMsg> = Vec::new();
        let sys_prompt = format!(
            "{}\n\nCurrent lesson: \"{}\". Lesson content:\n\n{}",
            tutor_system_prompt(s.domain),
            l.title,
            l.body
        );
        msgs.push(AgChatMsg {
            role: "system".to_string(),
            content: sys_prompt,
        });

        for m in &history {
            msgs.push(AgChatMsg {
                role: m.role.clone(),
                content: m.content.clone(),
            });
        }

        let result = complete(&s, &msgs, None, None).await;

        match result {
            Ok(reply) => {
                let html = render_markdown(&reply);
                chats
                    .write()
                    .entry(lid.clone())
                    .or_default()
                    .push(ChatMessage {
                        role: "assistant".to_string(),
                        content: reply,
                        html: Some(html),
                    });
            }
            Err(e) => {
                let hint = if s.provider == "antigravity" {
                    "Check AI Settings — log in with your Google account."
                } else {
                    "Check AI Settings — is your local proxy running?"
                };
                let err_content = format!("**Error:** {}\n\n{}", e, hint);
                let html = render_markdown(&err_content);
                chats
                    .write()
                    .entry(lid.clone())
                    .or_default()
                    .push(ChatMessage {
                        role: "assistant".to_string(),
                        content: err_content,
                        html: Some(html),
                    });
            }
        }

        is_pending.set(false);
        scroll_to_bottom();
    });
}

#[component]
pub fn ChatPanel(
    #[props(default)] lesson: Option<Lesson>,
    settings: Signal<Settings>,
    #[props(default)] has_any_lessons: bool,
    /// Desktop only: hides the panel (mobile hides it via the drawer scrim/FABs).
    #[props(default)]
    on_close: Option<EventHandler<()>>,
) -> Element {
    let mut chats = use_signal(HashMap::<String, Vec<ChatMessage>>::new);
    let is_pending = use_signal(|| false);
    let mut input_text = use_signal(String::new);

    let lesson_id = lesson.as_ref().map(|l| l.id.clone());
    let lesson_title = lesson.as_ref().map(|l| l.title.clone()).unwrap_or_default();

    let active_messages = lesson_id
        .as_ref()
        .and_then(|id| chats.read().get(id).cloned())
        .unwrap_or_default();

    rsx! {
        aside {
            id: "chat-panel",
            div {
                class: "chat-head",
                h3 { "AI Tutor" }
                span {
                    id: "chat-lesson-name",
                    "{lesson_title}"
                }
                button {
                    r#type: "button",
                    id: "btn-clear-chat",
                    class: "ghost",
                    title: "Clear this conversation",
                    onclick: move |_| {
                        if let Some(id) = &lesson_id {
                            chats.write().remove(id);
                        }
                    },
                    "↺"
                }
                if let Some(h) = on_close {
                    button {
                        r#type: "button",
                        id: "btn-close-chat",
                        class: "ghost",
                        title: "Hide AI Tutor (Ctrl+E)",
                        onclick: move |_| h.call(()),
                        "✕"
                    }
                }
            }

            div {
                id: "chat-messages",
                aria_live: "polite",

                if lesson.is_none() {
                    div {
                        class: "msg hint-msg",
                        if has_any_lessons {
                            "Open a lesson from the sidebar — then ask me anything about it."
                        } else {
                            "Generate a lesson first — then ask me anything about it."
                        }
                    }
                } else if active_messages.is_empty() && !*is_pending.read() {
                    div {
                        class: "msg hint-msg",
                        "Ask anything about this lesson — or tap a quick prompt below."
                    }
                }

                for (idx, msg) in active_messages.iter().enumerate() {
                    {
                        let role_class = format!("msg {}", msg.role);
                        rsx! {
                            div {
                                key: "{idx}",
                                class: "{role_class}",
                                if msg.role == "assistant" {
                                    div {
                                        dangerous_inner_html: "{msg.html.as_deref().unwrap_or(&msg.content)}"
                                    }
                                } else {
                                    "{msg.content}"
                                }
                            }
                        }
                    }
                }

                if *is_pending.read() {
                    div {
                        class: "msg assistant pending",
                        "…"
                    }
                }
            }

            div {
                class: "chat-quick",
                button {
                    r#type: "button",
                    class: "quick",
                    disabled: lesson.is_none() || *is_pending.read(),
                    onclick: {
                        let l = lesson.clone();
                        move |_| send_chat_message(
                            "Explain the trickiest part of this lesson in simpler words with a concrete hardware example.",
                            l.clone(),
                            chats,
                            is_pending,
                            settings,
                        )
                    },
                    "Simpler?"
                }
                button {
                    r#type: "button",
                    class: "quick",
                    disabled: lesson.is_none() || *is_pending.read(),
                    onclick: {
                        let l = lesson.clone();
                        move |_| send_chat_message(
                            "Show me a realistic code example that goes beyond the lesson, with comments.",
                            l.clone(),
                            chats,
                            is_pending,
                            settings,
                        )
                    },
                    "Code example"
                }
                button {
                    r#type: "button",
                    class: "quick",
                    disabled: lesson.is_none() || *is_pending.read(),
                    onclick: {
                        let l = lesson.clone();
                        move |_| send_chat_message(
                            "Quiz me: ask me 3 questions about this lesson, one at a time, and grade my answers.",
                            l.clone(),
                            chats,
                            is_pending,
                            settings,
                        )
                    },
                    "Quiz me"
                }
            }

            form {
                id: "chat-form",
                onsubmit: {
                    let l = lesson.clone();
                    move |e| {
                        e.prevent_default();
                        let text = input_text.read().clone();
                        input_text.set(String::new());
                        send_chat_message(&text, l.clone(), chats, is_pending, settings);
                    }
                },
                input {
                    id: "chat-input",
                    r#type: "text",
                    placeholder: "Ask about this lesson…",
                    autocomplete: "off",
                    value: "{input_text.read()}",
                    disabled: lesson.is_none() || *is_pending.read(),
                    oninput: move |e| input_text.set(e.value()),
                }
                button {
                    r#type: "submit",
                    id: "btn-send",
                    disabled: lesson.is_none() || *is_pending.read(),
                    "Send"
                }
            }
        }
    }
}
