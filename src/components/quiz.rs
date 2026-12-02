use dioxus::prelude::*;
use crate::state::Question;

#[component]
pub fn QuizComponent(
    /// Resets all picked/checked state when the surrounding lesson changes —
    /// Dioxus reuses this component instance across lessons otherwise.
    lesson_id: String,
    quiz: Vec<Question>,
    #[props(default)]
    on_complete: Option<EventHandler<()>>,
) -> Element {
    // Stores picked option index for each question
    let mut picks = use_signal(|| vec![None::<usize>; quiz.len()]);
    // Keeps track of whether answers have been checked
    let mut checked = use_signal(|| false);

    // Reset state if the quiz changes (new lesson or different question count)
    let quiz_len = quiz.len();
    use_effect(use_reactive(&lesson_id, move |_| {
        picks.set(vec![None; quiz_len]);
        checked.set(false);
    }));

    if quiz.is_empty() {
        return rsx! {};
    }

    let is_checked = *checked.read();
    let picks_val = picks.read().clone();

    let mut correct_count = 0;
    for (qi, q) in quiz.iter().enumerate() {
        if let Some(picked) = picks_val.get(qi).copied().flatten() {
            if picked == q.answer {
                correct_count += 1;
            }
        }
    }
    let all_correct = correct_count == quiz.len() && !quiz.is_empty();

    let check_answers = move |_| {
        checked.set(true);
        if all_correct {
            if let Some(ref on_done) = on_complete {
                on_done.call(());
            }
        }
    };

    rsx! {
        section {
            id: "quiz-section",
            h3 { "Check yourself" }
            div {
                id: "quiz-questions",
                for (qi, q) in quiz.iter().enumerate() {
                    {
                        let picked_opt = picks_val.get(qi).copied().flatten();
                        let is_right = is_checked && picked_opt == Some(q.answer);
                        let is_wrong = is_checked && picked_opt.is_some() && picked_opt != Some(q.answer);
                        let card_class = if is_right {
                            "quiz-q right"
                        } else if is_wrong {
                            "quiz-q wrong"
                        } else {
                            "quiz-q"
                        };

                        rsx! {
                            div {
                                key: "{qi}",
                                class: "{card_class}",
                                p {
                                    class: "q-text",
                                    "{qi + 1}. {q.q}"
                                }
                                for (oi, opt) in q.options.iter().enumerate() {
                                    {
                                        let is_picked = picked_opt == Some(oi);
                                        let mut opt_class = String::from("quiz-opt");
                                        if is_picked {
                                            opt_class.push_str(" picked");
                                        }

                                        let inline_style = if is_checked {
                                            if oi == q.answer {
                                                "outline: 2px solid var(--success);"
                                            } else if is_picked {
                                                "outline: 2px solid var(--error);"
                                            } else {
                                                ""
                                            }
                                        } else {
                                            ""
                                        };

                                        rsx! {
                                            label {
                                                key: "{oi}",
                                                class: "{opt_class}",
                                                style: "{inline_style}",
                                                input {
                                                    r#type: "radio",
                                                    name: "q{qi}",
                                                    value: "{oi}",
                                                    checked: is_picked,
                                                    onchange: move |_| {
                                                        let mut p = picks.write();
                                                        if qi < p.len() {
                                                            p[qi] = Some(oi);
                                                        }
                                                    }
                                                }
                                                "{opt}"
                                            }
                                        }
                                    }
                                }
                                if is_checked {
                                    p {
                                        class: "explain",
                                        if is_right {
                                            "✓ "
                                        } else {
                                            "✗ "
                                        }
                                        "{q.explain}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div {
                class: "quiz-actions",
                button {
                    id: "btn-check",
                    onclick: check_answers,
                    "Check answers"
                }
                if is_checked {
                    span {
                        id: "quiz-result",
                        class: if all_correct { "pass" } else { "" },
                        "{correct_count}/{quiz.len()} correct"
                    }
                } else {
                    span {
                        id: "quiz-result",
                    }
                }
            }
        }
    }
}
