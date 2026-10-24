use crate::state::{Lesson, Question};
use dioxus::prelude::*;

/// In-app flashcard review: front = question, back = answer + explanation.
#[component]
pub fn FlashcardView(
    lesson: Lesson,
    #[props(default)]
    on_close: Option<EventHandler<()>>,
) -> Element {
    let quiz: Vec<Question> = lesson.quiz.clone();
    let mut index = use_signal(|| 0usize);
    let mut flipped = use_signal(|| false);
    // Spaced-repetition style buckets: 0 = "Again", 1 = "Hard", 2 = "Good", 3 = "Easy"
    let mut known = use_signal(|| vec![None::<u8>; quiz.len()]);

    let quiz_len = quiz.len();
    // Reset when lesson changes
    use_effect(use_reactive(&lesson.id, move |_| {
        index.set(0);
        flipped.set(false);
        known.set(vec![None; quiz_len]);
    }));

    if quiz.is_empty() {
        return rsx! {
            dialog {
                id: "flashcard-dialog",
                open: true,
                div {
                    class: "fc-wrap",
                    p { class: "hint", "This lesson has no quiz questions to turn into flashcards." }
                    button {
                        class: "ghost",
                        onclick: move |_| {
                            if let Some(h) = &on_close {
                                h(());
                            }
                        },
                        "Close"
                    }
                }
            }
        };
    }

    let total = quiz.len();
    let idx = *index.read();
    let is_flipped = *flipped.read();
    let known_val = known.read().clone();
    let known_count = known_val.iter().filter(|k| k.map_or(false, |v| v >= 2)).count();
    let q = &quiz[idx];

    let mut advance = move |quality: Option<u8>| {
        if let Some(k) = quality {
            let mut kv = known.write();
            if let Some(slot) = kv.get_mut(idx) {
                *slot = Some(k);
            }
        }
        if idx + 1 < total {
            index.set(idx + 1);
        }
        flipped.set(false);
    };

    rsx! {
        dialog {
            id: "flashcard-dialog",
            class: "fc-dialog",
            div {
                class: "fc-wrap",

                div {
                    class: "fc-head",
                    span {
                        style: "font-size: 11px; font-weight: 600; color: var(--accent); background: rgba(79,163,255,0.15); border: 1px solid var(--accent); border-radius: 4px; padding: 2px 8px;",
                        "⚡ Flashcards"
                    }
                    span {
                        class: "hint",
                        style: "font-size: 12px;",
                        "{known_count}/{total} known · {idx + 1} of {total}"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 2px 8px; font-size: 12px;",
                        onclick: move |_| {
                            if let Some(h) = &on_close {
                                h(());
                            }
                        },
                        "✕"
                    }
                }

                h3 {
                    style: "margin: 0 0 12px 0; font-size: 14px; color: var(--muted);",
                    "{lesson.title}"
                }

                // Card
                div {
                    class: if is_flipped { "fc-card flipped" } else { "fc-card" },
                    style: "min-height: 160px; display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center; padding: 24px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 10px; cursor: pointer; user-select: none;",
                    onclick: move |_| flipped.set(!is_flipped),

                    if !is_flipped {
                        div {
                            style: "font-size: 10px; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); margin-bottom: 10px;",
                            "Question — click to flip"
                        }
                        div {
                            style: "font-size: 16px; font-weight: 500; line-height: 1.5; color: var(--fg);",
                            "{q.q}"
                        }
                    } else {
                        div {
                            style: "font-size: 10px; letter-spacing: 0.08em; text-transform: uppercase; color: var(--success); margin-bottom: 10px;",
                            "Answer"
                        }
                        div {
                            style: "font-size: 15px; font-weight: 600; color: var(--fg); margin-bottom: 8px;",
                            "{q.options.get(q.answer).cloned().unwrap_or_default()}"
                        }
                        if !q.explain.is_empty() {
                            div {
                                style: "font-size: 12.5px; color: var(--muted); line-height: 1.55;",
                                "{q.explain}"
                            }
                        }
                    }
                }

                // Progress dots
                div {
                    style: "display: flex; gap: 4px; justify-content: center; margin-top: 14px;",
                    for (i, k) in known_val.iter().enumerate() {
                        span {
                            key: "{i}",
                            style: "width: 8px; height: 8px; border-radius: 50%; background: var(--border);",
                            class: if i == idx { "fc-dot current" } else { "fc-dot" },
                        }
                    }
                }

                // Controls
                div {
                    style: "display: flex; gap: 8px; justify-content: center; margin-top: 14px;",
                    if is_flipped {
                        button {
                            class: "ghost danger",
                            style: "padding: 6px 14px; font-size: 12.5px;",
                            onclick: move |_| advance(Some(0)),
                            "Again"
                        }
                        button {
                            class: "ghost",
                            style: "padding: 6px 14px; font-size: 12.5px;",
                            onclick: move |_| advance(Some(1)),
                            "Hard"
                        }
                        button {
                            class: "btn-primary",
                            style: "padding: 6px 14px; font-size: 12.5px;",
                            onclick: move |_| advance(Some(2)),
                            "Good"
                        }
                        button {
                            class: "ghost",
                            style: "padding: 6px 14px; font-size: 12.5px; border-color: var(--success); color: var(--success);",
                            onclick: move |_| advance(Some(3)),
                            "Easy"
                        }
                    } else {
                        button {
                            class: "btn-primary",
                            style: "padding: 6px 20px; font-size: 12.5px;",
                            onclick: move |_| flipped.set(true),
                            "Flip card"
                        }
                    }
                }

                if idx + 1 >= total {
                    div {
                        style: "margin-top: 12px; text-align: center; font-size: 13px; color: var(--success);",
                        "✓ Deck complete — {known_count}/{total} marked known. Restart to review again."
                    }
                }
            }
        }
    }
}
