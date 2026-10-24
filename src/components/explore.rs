use crate::state::Lesson;
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct TopicCard {
    pub title: &'static str,
    pub desc: &'static str,
    pub prompt: &'static str,
    pub keywords: &'static [&'static str],
}

pub const TOPIC_SUGGESTIONS: &[TopicCard] = &[
    TopicCard {
        title: "Memory-Mapped I/O",
        desc: "Volatile pointers, peripheral registers, bit-banding & atomic access",
        prompt: "Deep dive into memory-mapped I/O, volatile keyword in C, pointer casting to peripheral register structs, and bus fault hazards.",
        keywords: &["memory-mapped", "mmio", "memory mapped"],
    },
    TopicCard {
        title: "Interrupt Architecture & NVIC",
        desc: "Prioritization, hardware register stacking, tail-chaining & latency",
        prompt: "ARM Cortex-M interrupt latency: NVIC prioritization, vector table, hardware stack pushing, tail-chaining, late arrival, and ISR best practices.",
        keywords: &["interrupt", "nvic", "latency", "tail-chaining"],
    },
    TopicCard {
        title: "Direct Memory Access (DMA)",
        desc: "Peripheral-to-memory streams, circular mode & cache coherency",
        prompt: "How DMA controllers work: channels vs streams, memory-to-peripheral vs peripheral-to-memory, circular ring buffers, and cache coherency hazards.",
        keywords: &["dma", "direct memory access"],
    },
    TopicCard {
        title: "RTOS Mutex & Priority Inversion",
        desc: "Priority inheritance protocols, binary semaphores & deadlocks",
        prompt: "Real-time operating system priority inversion: Mars Pathfinder incident, priority inheritance mechanism, mutex vs semaphore rules.",
        keywords: &["priority inversion", "mutex", "freertos", "rtos"],
    },
    TopicCard {
        title: "UART vs I2C vs SPI Protocols",
        desc: "Bus topologies, clocking, open-drain vs push-pull & throughput tradeoffs",
        prompt: "Compare UART, I2C, and SPI serial protocols: clocking, push-pull vs open-drain, start/stop conditions, addressing, and practical hardware debugging.",
        keywords: &["uart", "i2c", "spi"],
    },
    TopicCard {
        title: "Hardware Timers & PWM Generation",
        desc: "Prescalers, auto-reload counters, duty cycle & dead-time insertion",
        prompt: "How hardware timers generate PWM: prescaler calculation, auto-reload registers (ARR), capture/compare channels (CCR), and motor dead-time insertion.",
        keywords: &["pwm", "timer", "timers"],
    },
    TopicCard {
        title: "ADC Sampling & Analog Inputs",
        desc: "Successive approximation, sampling time, Nyquist & DMA acquisition",
        prompt: "Reading analog signals with an ADC: SAR architecture, sample-and-hold capacitor timing, voltage references, Nyquist filtering, and continuous DMA conversion.",
        keywords: &["adc", "analog"],
    },
    TopicCard {
        title: "HardFault Debugging & Stack Unwinding",
        desc: "HFSR/CFSR registers, extracting PC/LR from exception frame",
        prompt: "Debugging Cortex-M HardFaults: examining HFSR, CFSR, MMAR, BFAR registers, extracting stacking frame from MSP/PSP, and root-causing null pointers/bus faults.",
        keywords: &["hardfault", "fault", "stack unwinding"],
    },
];

pub fn find_existing_lesson<'a>(card: &TopicCard, lessons: &'a [Lesson]) -> Option<&'a Lesson> {
    let title_lower = card.title.to_lowercase();
    let prompt_lower = card.prompt.to_lowercase();
    lessons.iter().find(|l| {
        let l_title = l.title.to_lowercase();
        let l_from = l.from_topic.as_deref().unwrap_or("").to_lowercase();

        if l_title.contains(&title_lower) || l_from == prompt_lower {
            return true;
        }

        card.keywords.iter().any(|k| {
            l_title.contains(k) || l_from.contains(k)
        })
    })
}

#[component]
pub fn Explore(
    lessons: Signal<Vec<Lesson>>,
    mut last_generated: Signal<Option<Lesson>>,
    on_teach: EventHandler<String>,
    on_select_lesson: EventHandler<String>,
    generating: Signal<bool>,
    status_message: Signal<String>,
) -> Element {
    let mut input_text = use_signal(String::new);

    let is_busy = *generating.read();
    let status = status_message.read().clone();
    let current_lessons = lessons.read().clone();

    rsx! {
        div {
            id: "empty-state",
            h2 { "What do you want to understand?" }
            p {
                class: "hint",
                "Ask a question or name a topic — the app suggests focused lessons and teaches each one in depth: explanations, diagrams, code, gotchas, and a quiz."
            }

            form {
                id: "topic-form",
                onsubmit: move |e| {
                    e.stop_propagation();
                    let topic = input_text.read().trim().to_string();
                    if !topic.is_empty() && !*generating.read() {
                        on_teach.call(topic);
                    }
                },
                input {
                    id: "topic-input",
                    r#type: "text",
                    placeholder: "e.g. How do interrupts work on Cortex-M?",
                    autocomplete: "off",
                    disabled: is_busy,
                    value: "{input_text}",
                    oninput: move |evt| input_text.set(evt.value()),
                }
                button {
                    id: "btn-teach",
                    r#type: "submit",
                    disabled: is_busy,
                    if is_busy { "Generating…" } else { "Teach me" }
                }
            }

            // If a lesson was just generated, show its next lesson suggestions card!
            if let Some(new_l) = last_generated.read().clone() {
                div {
                    class: "gen-completed-card",
                    style: "margin-top: 24px; padding: 18px 20px; background: var(--surface); border: 1px solid var(--accent); border-radius: 10px; text-align: left;",

                    div {
                        style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 10px;",
                        span {
                            style: "font-size: 11px; font-weight: 600; background: rgba(79, 163, 255, 0.15); color: var(--accent); border: 1px solid var(--accent); border-radius: 4px; padding: 3px 8px;",
                            "✓ New Lesson Ready"
                        }
                        button {
                            r#type: "button",
                            class: "ghost",
                            style: "font-size: 11px; padding: 2px 8px; color: var(--muted);",
                            onclick: move |_| last_generated.set(None),
                            "View all starter topics ✕"
                        }
                    }

                    h3 {
                        style: "margin: 0 0 6px 0; font-size: 17px; color: var(--fg);",
                        "{new_l.title}"
                    }
                    p {
                        class: "hint",
                        style: "margin: 0 0 14px 0; font-size: 13px;",
                        "{new_l.summary}"
                    }

                    button {
                        r#type: "button",
                        class: "btn-primary",
                        style: "margin-bottom: 18px; padding: 7px 16px; font-size: 13px;",
                        onclick: {
                            let lid = new_l.id.clone();
                            move |_| on_select_lesson.call(lid.clone())
                        },
                        "Read \"{new_l.title}\" →"
                    }

                    // Next Lesson Suggestions section
                    div {
                        style: "border-top: 1px solid var(--border); padding-top: 14px;",
                        div {
                            style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 10px;",
                            h4 {
                                style: "margin: 0; font-size: 13px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em;",
                                "Next Lessons to Explore on this Topic:"
                            }
                        }

                        div {
                            style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 10px;",
                            for sugg in new_l.suggestions() {
                                {
                                    let prompt_text = format!("Teach me this topic in depth: {}", sugg.topic);
                                    rsx! {
                                        div {
                                            key: "{sugg.topic}",
                                            class: "related-item",
                                            style: "display: flex; flex-direction: column; gap: 6px; padding: 12px 14px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px; cursor: pointer; transition: all 0.15s;",
                                            onclick: move |_| {
                                                if !*generating.read() {
                                                    on_teach.call(prompt_text.clone());
                                                }
                                            },
                                            div {
                                                style: "display: flex; align-items: center; justify-content: space-between; gap: 6px;",
                                                span {
                                                    style: "font-weight: 600; font-size: 13px; color: var(--accent); flex: 1;",
                                                    "{sugg.topic}"
                                                }
                                                span {
                                                    style: "font-size: 10px; font-weight: 600; color: var(--muted); background: var(--surface); border: 1px solid var(--border); border-radius: 4px; padding: 1px 5px; white-space: nowrap;",
                                                    "{sugg.pct}% match"
                                                }
                                            }
                                            div {
                                                style: "font-size: 11.5px; color: var(--muted); margin-top: auto; display: flex; align-items: center; gap: 4px;",
                                                "Generate this lesson →"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                div {
                    style: "display: grid; grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: 12px; margin-top: 24px; text-align: left;",
                    for card in TOPIC_SUGGESTIONS.iter() {
                        {
                            let matched_lesson = find_existing_lesson(card, &current_lessons);
                            let is_in_lib = matched_lesson.is_some();
                            let matched_id = matched_lesson.map(|l| l.id.clone());
                            let card_prompt = card.prompt.to_string();

                            rsx! {
                                div {
                                    key: "{card.title}",
                                    class: if is_in_lib { "related-item in-library" } else { "related-item" },
                                    style: if is_in_lib {
                                        "display: flex; flex-direction: column; gap: 6px; padding: 14px 16px; background: var(--surface); border: 1px solid var(--success); border-radius: 8px; cursor: pointer; transition: all 0.15s;"
                                    } else {
                                        "display: flex; flex-direction: column; gap: 6px; padding: 14px 16px; background: var(--surface); border: 1px solid var(--border); border-radius: 8px; cursor: pointer; transition: all 0.15s;"
                                    },
                                    onclick: move |_| {
                                        if !*generating.read() {
                                            if let Some(lid) = matched_id.clone() {
                                                on_select_lesson.call(lid);
                                            } else {
                                                input_text.set(card_prompt.clone());
                                                on_teach.call(card_prompt.clone());
                                            }
                                        }
                                    },
                                    div {
                                        style: "display: flex; align-items: center; justify-content: space-between; gap: 8px;",
                                        span {
                                            style: if is_in_lib {
                                                "font-weight: 600; font-size: 14px; color: var(--success);"
                                            } else {
                                                "font-weight: 600; font-size: 14px; color: var(--accent);"
                                            },
                                            "{card.title}"
                                        }
                                        if is_in_lib {
                                            span {
                                                style: "font-size: 10.5px; font-weight: 600; background: rgba(63, 206, 122, 0.12); color: var(--success); border: 1px solid var(--success); border-radius: 4px; padding: 2px 6px; white-space: nowrap;",
                                                "✓ In library"
                                            }
                                        }
                                    }
                                    div {
                                        style: "font-size: 12px; color: var(--muted); line-height: 1.45; flex: 1;",
                                        "{card.desc}"
                                    }
                                    div {
                                        style: if is_in_lib {
                                            "font-size: 12px; font-weight: 500; color: var(--success); margin-top: 4px; display: flex; align-items: center; gap: 4px;"
                                        } else {
                                            "font-size: 12px; font-weight: 500; color: var(--accent); margin-top: 4px; display: flex; align-items: center; gap: 4px;"
                                        },
                                        if is_in_lib {
                                            "Read lesson →"
                                        } else {
                                            "Teach me →"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Generation status feedback
            div {
                id: "gen-status",
                if !status.is_empty() {
                    "{status}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_existing_lesson_matches() {
        let lesson = Lesson {
            id: "test1".to_string(),
            title: "Deep Dive: Memory-Mapped I/O, Volatile Pointers, and Bus Fault Hazards".to_string(),
            summary: "Volatile pointers".to_string(),
            body: "# Memory-Mapped I/O".to_string(),
            from_topic: Some("Deep dive into memory-mapped I/O".to_string()),
            quiz: Vec::new(),
            related: None,
            created_at: None,
        };
        let lessons = vec![lesson];

        let mmio_card = &TOPIC_SUGGESTIONS[0];
        assert_eq!(mmio_card.title, "Memory-Mapped I/O");
        assert!(find_existing_lesson(mmio_card, &lessons).is_some());

        let dma_card = &TOPIC_SUGGESTIONS[2];
        assert_eq!(dma_card.title, "Direct Memory Access (DMA)");
        assert!(find_existing_lesson(dma_card, &lessons).is_none());
    }
}
