use crate::db::srs;
use crate::state::Question;
use dioxus::prelude::*;

/// One reviewable card (from a single lesson or a mixed due-deck).
#[derive(Clone, Debug, PartialEq)]
pub struct FlashCard {
    pub card_id: String,
    pub lesson_id: String,
    pub lesson_title: String,
    pub question: Question,
}

/// Full-screen flashcard viewer with persistent SM-2-lite spaced repetition.
/// Keyboard: Space/Enter flip · 1-4 rate · ←/→ navigate · Esc exit
#[component]
pub fn FlashcardView(
    deck: Vec<FlashCard>,
    on_close: EventHandler<()>,
    #[props(default)] on_session_end: Option<EventHandler<()>>,
) -> Element {
    let mut index = use_signal(|| 0usize);
    let mut flipped = use_signal(|| false);
    // Quality buckets: 0 = Again, 1 = Hard, 2 = Good, 3 = Easy
    let rated = use_signal(|| vec![false; deck.len()]);

    let deck_len = deck.len();
    let deck = std::rc::Rc::new(deck);

    // Global keybindings while the viewer is open.
    // Trailing `await new Promise(()=>{})` keeps the eval channel alive (see main.rs note).
    let deck_for_effect = std::rc::Rc::clone(&deck);
    use_effect(move || {
        let script = r#"
            (async function() {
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
        let deck = std::rc::Rc::clone(&deck_for_effect);
        spawn(async move {
            let mut eval = document::eval(script);
            while let Ok(cmd) = eval.recv::<String>().await {
                match cmd.as_str() {
                    "flip" => {
                        let cur = *flipped.read();
                        flipped.set(!cur);
                    }
                    "rate0" => do_rate(&deck, rated, index, 0),
                    "rate1" => do_rate(&deck, rated, index, 1),
                    "rate2" => do_rate(&deck, rated, index, 2),
                    "rate3" => do_rate(&deck, rated, index, 3),
                    "prev" => {
                        let i = *index.read();
                        if i > 0 {
                            index.set(i - 1);
                            flipped.set(false);
                        }
                    }
                    "next" => {
                        let i = *index.read();
                        if i + 1 < deck_len {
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

    if deck.is_empty() {
        return rsx! {
            section {
                id: "flashcard-view",
                div {
                    class: "fc-empty",
                    p { class: "hint", "No cards to review right now — generate a lesson with a quiz first." }
                    button {
                        class: "btn-primary",
                        onclick: move |_| on_close.call(()),
                        "← Back"
                    }
                }
            }
        };
    }

    let total = deck.len();
    let idx = *index.read();
    let is_flipped = *flipped.read();
    let rated_val = rated.read().clone();
    let rated_count = rated_val.iter().filter(|r| **r).count();
    let card = &deck[idx];
    let q = &card.question;
    let is_last = idx + 1 >= total;

    let deck_r0 = std::rc::Rc::clone(&deck);
    let deck_r1 = std::rc::Rc::clone(&deck);
    let deck_r2 = std::rc::Rc::clone(&deck);
    let deck_r3 = std::rc::Rc::clone(&deck);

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
                        "{card.lesson_title}"
                    }
                }
                div {
                    style: "display: flex; align-items: center; gap: 10px;",
                    span {
                        style: "font-size: 12px; color: var(--muted);",
                        "{rated_count}/{total} reviewed"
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
                style: "display: flex; gap: 5px; justify-content: center; margin: 18px 0 10px; flex-wrap: wrap;",
                for (i, done) in rated_val.iter().enumerate() {
                    span {
                        key: "{i}",
                        title: "Card {i + 1}",
                        style: "width: 9px; height: 9px; border-radius: 50%; background: var(--border);",
                        class: if i == idx {
                            "fc-dot current"
                        } else if *done {
                            "fc-dot good"
                        } else {
                            "fc-dot"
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
                        title: "Rate: Again (1) — back in 10 minutes",
                        onclick: move |_| {
                            do_rate(&deck_r0, rated, index, 0);
                            if !is_last { index.set(idx + 1); }
                            flipped.set(false);
                        },
                        "Again · 1"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 8px 18px; font-size: 12.5px;",
                        title: "Rate: Hard (2)",
                        onclick: move |_| {
                            do_rate(&deck_r1, rated, index, 1);
                            if !is_last { index.set(idx + 1); }
                            flipped.set(false);
                        },
                        "Hard · 2"
                    }
                    button {
                        class: "btn-primary",
                        style: "padding: 8px 18px; font-size: 12.5px;",
                        title: "Rate: Good (3)",
                        onclick: move |_| {
                            do_rate(&deck_r2, rated, index, 2);
                            if !is_last { index.set(idx + 1); }
                            flipped.set(false);
                        },
                        "Good · 3"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 8px 18px; font-size: 12.5px; border-color: var(--success); color: var(--success);",
                        title: "Rate: Easy (4)",
                        onclick: move |_| {
                            do_rate(&deck_r3, rated, index, 3);
                            if !is_last { index.set(idx + 1); }
                            flipped.set(false);
                        },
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

            if rated_count == total {
                div {
                    style: "margin-top: 16px; text-align: center; font-size: 13.5px; color: var(--success);",
                    "✓ Session complete — {rated_count}/{total} cards scheduled for review."
                }
                if let Some(h) = on_session_end {
                    button {
                        class: "btn-primary",
                        style: "display: block; margin: 12px auto 0; padding: 7px 18px; font-size: 12.5px;",
                        onclick: move |_| h.call(()),
                        "Done — back to lesson"
                    }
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

fn do_rate(
    deck: &std::rc::Rc<Vec<FlashCard>>,
    mut rated: Signal<Vec<bool>>,
    index: Signal<usize>,
    quality: u8,
) {
    let idx = *index.read();
    let card = match deck.get(idx) {
        Some(c) => c,
        None => return,
    };
    if let Err(e) = srs::rate_card(&card.card_id, &card.lesson_id, quality) {
        eprintln!("[srs] rating not saved for '{}': {e}", card.question.q);
    }
    let mut r = rated.write();
    if let Some(slot) = r.get_mut(idx) {
        *slot = true;
    }
}
