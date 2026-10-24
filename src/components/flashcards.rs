use crate::state::{Lesson, Question};
use dioxus::prelude::*;

/// Full-screen flashcard viewer: front = question, back = answer + explanation.
/// Keyboard: Space/Enter flip · 1-4 rate (Again/Hard/Good/Easy) · ←/→ navigate · Esc exit
#[component]
pub fn FlashcardView(
    lesson: Lesson,
    on_close: EventHandler<()>,
) -> Element {
    let quiz: Vec<Question> = lesson.quiz.clone();
    let mut index = use_signal(|| 0usize);
    let mut flipped = use_signal(|| false);
    // Quality buckets: 0 = Again, 1 = Hard, 2 = Good, 3 = Easy
    let mut known = use_signal(|| vec![None::<u8>; quiz.len()]);

    let quiz_len = quiz.len();

    // Reset when lesson changes
    use_effect(use_reactive(&lesson.id, move |_| {
        index.set(0);
        flipped.set(false);
        known.set(vec![None; quiz_len]);
    }));

    // Global keybindings while the viewer is open.
    // Trailing `await new Promise(()=>{})` keeps the eval channel alive (see main.rs note).
    use_effect(move || {
        let script = r#"
            (function() {
                const handler = function(e) {
                    const tag = document.activeElement && document.activeElement.tagName;
                    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
                    let cmd = null;
                    if (e.key === ' ' || e.key === 'Enter') { cmd = 'flip'; }
                    else if (e.key === '1') { cmd = 'rate0'; }
                    else if (e.key === '2') { cmd = 'rate1'; }
                    else if (e.key === '3') { cmd = 'rate2'; }
                    else if (e.key === '4') { cmd = 'rate3'; }
                    else if (e.key === 'ArrowLeft') { cmd = 'prev'; }
                    else if (e.key === 'ArrowRight') { cmd = 'next'; }
                    else if (e.key === 'Escape') { cmd = 'exit'; }
                    if (cmd) { e.preventDefault(); dioxus.send(cmd); }
                };
                window.addEventListener('keydown', handler);
                dioxus.recv(function(cmd) {
                    if (cmd === '__close') {
                        window.removeEventListener('keydown', handler);
                        dioxus.close();
                    }
                });
                await new Promise(function(){});
            })();
        "#;
        spawn(async move {
            let mut do_rate = |quality: u8, idx: usize| {
                let mut kv = known.write();
                if let Some(slot) = kv.get_mut(idx) {
                    *slot = Some(quality);
                }
            };
            let mut eval = document::eval(script);
            while let Ok(cmd) = eval.recv::<String>().await {
                match cmd.as_str() {
                    "flip" => {
                        let cur = *flipped.read();
                        flipped.set(!cur);
                    }
                    "rate0" => do_rate(0, *index.read()),
                    "rate1" => do_rate(1, *index.read()),
                    "rate2" => do_rate(2, *index.read()),
                    "rate3" => do_rate(3, *index.read()),
                    "prev" => {
                        let i = *index.read();
                        if i > 0 {
                            index.set(i - 1);
                            flipped.set(false);
                        }
                    }
                    "next" => {
                        let i = *index.read();
                        if i + 1 < quiz_len {
                            index.set(i + 1);
                            flipped.set(false);
                        }
                    }
                    "exit" => {
                        let _ = eval.send("__close");
                        on_close.call(());
                        break;
                    }
                    _ => {}
                }
            }
        });
    });

    if quiz.is_empty() {
        return rsx! {
            section {
                id: "flashcard-view",
                div {
                    class: "fc-empty",
                    p { class: "hint", "This lesson has no quiz questions to review as flashcards." }
                    button {
                        class: "btn-primary",
                        onclick: move |_| on_close.call(()),
                        "← Back to lesson"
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
    let is_last = idx + 1 >= total;

    let mut advance_rated = move |quality: u8| {
        {
            let mut kv = known.write();
            if let Some(slot) = kv.get_mut(idx) {
                *slot = Some(quality);
            }
        }
        if !is_last {
            index.set(idx + 1);
        }
        flipped.set(false);
    };

    rsx! {
        section {
            id: "flashcard-view",

            div {
                class: "fc-head",
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    span {
                        style: "font-size: 11px; font-weight: 600; color: var(--accent); background: rgba(79,163,255,0.15); border: 1px solid var(--accent); border-radius: 4px; padding: 2px 8px;",
                        "⚡ Flashcards"
                    }
                    span {
                        class: "hint",
                        style: "font-size: 12.5px; color: var(--muted);",
                        "{lesson.title}"
                    }
                }
                div {
                    style: "display: flex; align-items: center; gap: 10px;",
                    span {
                        style: "font-size: 12px; color: var(--muted);",
                        "{known_count}/{total} known"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 3px 10px; font-size: 12px;",
                        title: "Exit flashcards (Esc)",
                        onclick: move |_| on_close.call(()),
                        "✕ Exit"
                    }
                }
            }

            // Progress dots
            div {
                style: "display: flex; gap: 5px; justify-content: center; margin: 18px 0 10px;",
                for (i, k) in known_val.iter().enumerate() {
                    span {
                        key: "{i}",
                        title: "Card {i + 1}",
                        style: "width: 9px; height: 9px; border-radius: 50%; border: 1px solid var(--border); background: var(--border);",
                        class: if i == idx {
                            "fc-dot current"
                        } else {
                            match k {
                                Some(v) if *v >= 2 => "fc-dot good",
                                Some(_) => "fc-dot again",
                                _ => "fc-dot",
                            }
                        },
                    }
                }
            }

            // Card
            div {
                class: "fc-card",
                style: "min-height: 220px; display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center; padding: 32px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 12px; cursor: pointer; user-select: none; max-width: 680px; margin: 0 auto;",
                onclick: move |_| flipped.set(!is_flipped),

                if !is_flipped {
                    div {
                        style: "font-size: 10px; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); margin-bottom: 14px;",
                        "Question — Space to flip"
                    }
                    div {
                        style: "font-size: 17px; font-weight: 500; line-height: 1.55; color: var(--fg);",
                        "{q.q}"
                    }
                } else {
                    div {
                        style: "font-size: 10px; letter-spacing: 0.1em; text-transform: uppercase; color: var(--success); margin-bottom: 14px;",
                        "Answer"
                    }
                    div {
                        style: "font-size: 16px; font-weight: 600; color: var(--success); margin-bottom: 10px;",
                        "{q.options.get(q.answer).cloned().unwrap_or_default()}"
                    }
                    if !q.explain.is_empty() {
                        div {
                            style: "font-size: 13px; color: var(--muted); line-height: 1.6; max-width: 560px;",
                            "{q.explain}"
                        }
                    }
                }
            }

            // Rating controls
            div {
                style: "display: flex; gap: 10px; justify-content: center; margin-top: 20px;",
                if is_flipped {
                    button {
                        class: "ghost danger",
                        style: "padding: 8px 18px; font-size: 12.5px;",
                        title: "Rate: Again (1)",
                        onclick: move |_| advance_rated(0),
                        "Again · 1"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 8px 18px; font-size: 12.5px;",
                        title: "Rate: Hard (2)",
                        onclick: move |_| advance_rated(1),
                        "Hard · 2"
                    }
                    button {
                        class: "btn-primary",
                        style: "padding: 8px 18px; font-size: 12.5px;",
                        title: "Rate: Good (3)",
                        onclick: move |_| advance_rated(2),
                        "Good · 3"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 8px 18px; font-size: 12.5px; border-color: var(--success); color: var(--success);",
                        title: "Rate: Easy (4)",
                        onclick: move |_| advance_rated(3),
                        "Easy · 4"
                    }
                } else {
                    button {
                        class: "btn-primary",
                        style: "padding: 8px 26px; font-size: 13px;",
                        title: "Flip card (Space)",
                        onclick: move |_| flipped.set(true),
                        "Flip card · Space"
                    }
                }
            }

            // Prev / next row
            div {
                style: "display: flex; gap: 8px; justify-content: center; margin-top: 14px;",
                button {
                    class: "ghost",
                    style: "padding: 4px 12px; font-size: 12px;",
                    disabled: idx == 0,
                    onclick: move |_| {
                        if idx > 0 {
                            index.set(idx - 1);
                            flipped.set(false);
                        }
                    },
                    "← Prev"
                }
                span {
                    style: "font-size: 12px; color: var(--muted); padding: 4px 8px;",
                    "{idx + 1} / {total}"
                }
                button {
                    class: "ghost",
                    style: "padding: 4px 12px; font-size: 12px;",
                    disabled: is_last,
                    onclick: move |_| {
                        if !is_last {
                            index.set(idx + 1);
                            flipped.set(false);
                        }
                    },
                    "Next →"
                }
            }

            if is_last {
                div {
                    style: "margin-top: 16px; text-align: center; font-size: 13.5px; color: var(--success);",
                    "✓ Deck complete — {known_count}/{total} marked Good or Easy."
                }
            }

            div {
                class: "hint",
                style: "text-align: center; margin-top: 14px; font-size: 11.5px;",
                "Space flip · 1-4 rate · ← → navigate · Esc exit"
            }
        }
    }
}
