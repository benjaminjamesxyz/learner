use crate::components::quiz::QuizComponent;
use crate::markdown::{render_markdown, strip_leading_h1};
use crate::state::Lesson;
use dioxus::prelude::*;

#[component]
pub fn LessonView(
    lesson: Lesson,
    is_completed: bool,
    on_toggle_complete: EventHandler<()>,
    on_prev: EventHandler<()>,
    on_next: EventHandler<()>,
    has_prev: bool,
    has_next: bool,
    on_delete: EventHandler<()>,
    on_export_markdown: EventHandler<()>,
    on_export_anki: EventHandler<()>,
    #[props(default)] on_flashcards: Option<EventHandler<()>>,
    #[props(default)] on_select_topic: Option<EventHandler<String>>,
    #[props(default)] on_home: Option<EventHandler<()>>,
) -> Element {
    // The wrapper starts out hidden (`enhancing`, see styles.css) so the raw markdown never
    // paints; the effect below removes the class once diagrams and highlighting are done.
    let rendered_html = format!(
        "<div class=\"md-body enhancing\">{}</div>",
        render_markdown(strip_leading_h1(&lesson.body))
    );

    // Post-mount evaluation for KaTeX, Mermaid, and WaveDrom. Runs once per lesson; the
    // wrapper's `enhancing` class doubles as the in-flight marker, so a late eval of a previous
    // lesson either takes over the current body or stays out of the way.
    use_effect(use_reactive(&lesson.id, move |_| {
        spawn(async move {
            let eval_script = r#"
                (function() {
                    let tries = 0;
                    function go() {
                        const body = document.getElementById('lesson-body');
                        const wrap = body && body.firstElementChild;
                        if (!wrap || !wrap.classList.contains('enhancing')) return;
                        if (!window.enhanceDiagrams) {
                            // Vendor scripts are injected by the shell right after mount.
                            if (++tries > 150) { wrap.classList.remove('enhancing'); return; }
                            setTimeout(go, 20);
                            return;
                        }
                        (async function() {
                            try {
                                if (window.renderMathInElement) {
                                    try {
                                        window.renderMathInElement(body, {
                                            delimiters: [
                                                { left: "$$", right: "$$", display: true },
                                                { left: "$", right: "$", display: false },
                                                { left: "\\(", right: "\\)", display: false },
                                                { left: "\\[", right: "\\]", display: true }
                                            ],
                                            throwOnError: false
                                        });
                                    } catch (e) {
                                        console.warn('KaTeX error:', e);
                                    }
                                }
                                try {
                                    await window.enhanceDiagrams(body);
                                } catch (e) {
                                    console.warn('enhanceDiagrams error:', e);
                                }
                                if (window.Prism && typeof window.Prism.highlightAllUnder === 'function') {
                                    try {
                                        window.Prism.highlightAllUnder(body);
                                    } catch (e) {}
                                }
                            } finally {
                                wrap.classList.remove('enhancing');
                            }
                        })();
                    }
                    go();
                })();
            "#;
            let _ = document::eval(eval_script);
        });
    }));

    let complete_btn_text = if is_completed {
        "✓ Completed"
    } else {
        "Mark complete"
    };
    let mut complete_btn_class = String::from("ghost");
    if is_completed {
        complete_btn_class.push_str(" done");
    }

    // Extract related topics if any
    let related_items = lesson.related.clone().unwrap_or_default();

    rsx! {
        div {
            id: "lesson-content",
            div {
                class: "lesson-head",
                h2 {
                    id: "lesson-title",
                    "{lesson.title}"
                }
                div {
                    class: "lesson-actions",
                    button {
                        id: "btn-flashcards",
                        class: "ghost",
                        title: "Review this lesson as flashcards",
                        onclick: move |_| {
                            if let Some(h) = &on_flashcards {
                                h(());
                            }
                        },
                        "⚡ Flashcards"
                    }
                    button {
                        id: "btn-export-md",
                        class: "ghost",
                        title: "Save lesson Markdown to Downloads",
                        onclick: move |_| on_export_markdown.call(()),
                        "📥 .md"
                    }
                    button {
                        id: "btn-export-anki",
                        class: "ghost",
                        title: "Export quiz cards for Anki",
                        onclick: move |_| on_export_anki.call(()),
                        "🗂 Anki"
                    }
                    button {
                        id: "btn-complete",
                        class: "{complete_btn_class}",
                        onclick: move |_| on_toggle_complete.call(()),
                        "{complete_btn_text}"
                    }
                    if let Some(h) = on_home {
                        button {
                            id: "btn-home",
                            class: "ghost",
                            title: "Return to Home / Explore",
                            onclick: move |_| h.call(()),
                            "⌂ Home"
                        }
                    }
                    button {
                        id: "btn-prev",
                        class: "ghost",
                        disabled: !has_prev,
                        onclick: move |_| on_prev.call(()),
                        "← Prev"
                    }
                    button {
                        id: "btn-next",
                        class: "ghost",
                        disabled: !has_next,
                        onclick: move |_| on_next.call(()),
                        "Next →"
                    }
                    span { class: "lesson-actions-spacer" }
                    button {
                        id: "btn-delete",
                        class: "ghost danger",
                        title: "Delete this lesson (asks to confirm)",
                        onclick: move |_| on_delete.call(()),
                        "Delete"
                    }
                }
            }

            // Lesson body article
            article {
                id: "lesson-body",
                class: "markdown",
                dangerous_inner_html: "{rendered_html}"
            }

            // Embedded Quiz component
            QuizComponent {
                lesson_id: lesson.id.clone(),
                quiz: lesson.quiz.clone(),
                on_complete: move |_| {
                    if !is_completed {
                        on_toggle_complete.call(());
                    }
                }
            }

            // Related topics section
            if !related_items.is_empty() {
                section {
                    id: "related-section",
                    h3 { "Explore related" }
                    div {
                        id: "related-list",
                        for (idx, item) in related_items.iter().enumerate() {
                            {
                                let topic = item.get("topic")
                                    .and_then(|t| t.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let pct = item.get("pct")
                                    .and_then(|p| p.as_i64())
                                    .unwrap_or(0);

                                if !topic.is_empty() {
                                    let topic_cloned = topic.clone();
                                    rsx! {
                                        button {
                                            key: "{idx}",
                                            class: "related-item suggest",
                                            onclick: move |_| {
                                                if let Some(ref cb) = on_select_topic {
                                                    cb.call(topic_cloned.clone());
                                                }
                                            },
                                            span { class: "r-pct", "{pct}%" }
                                            span { class: "r-text", "{topic}" }
                                            span { class: "r-hint", "generate →" }
                                        }
                                    }
                                } else {
                                    rsx! {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
