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

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicCard {
    pub title: String,
    pub desc: String,
    pub prompt: String,
    pub badge: String,
    pub is_new_recommendation: bool,
}

pub fn compute_dynamic_explore_cards(lessons: &[Lesson]) -> Vec<DynamicCard> {
    let mut cards = Vec::new();
    let mut seen = std::collections::HashSet::new();

    // 1. Collect next lesson suggestions from existing library lessons (newest first)
    for l in lessons.iter().rev() {
        for s in l.suggestions() {
            let norm = s.topic.trim().to_lowercase();
            if seen.contains(&norm) {
                continue;
            }
            // Exclude if already generated in library
            let already_generated = lessons.iter().any(|existing| {
                let t = existing.title.to_lowercase();
                let f = existing.from_topic.as_deref().unwrap_or("").to_lowercase();
                t.contains(&norm) || norm.contains(&t) || f.contains(&norm)
            });
            if already_generated {
                continue;
            }

            seen.insert(norm);
            cards.push(DynamicCard {
                title: s.topic.clone(),
                desc: format!("Next suggested lesson based on \"{}\"", l.title),
                prompt: format!("Teach me this topic in depth: {}", s.topic),
                badge: format!("{}% match", s.pct),
                is_new_recommendation: true,
            });

            if cards.len() >= 6 {
                break;
            }
        }
        if cards.len() >= 6 {
            break;
        }
    }

    // 2. Add ungenerated core foundational topics
    for core in TOPIC_SUGGESTIONS {
        if find_existing_lesson(core, lessons).is_none() {
            let norm = core.title.trim().to_lowercase();
            if !seen.contains(&norm) {
                seen.insert(norm);
                cards.push(DynamicCard {
                    title: core.title.to_string(),
                    desc: core.desc.to_string(),
                    prompt: core.prompt.to_string(),
                    badge: "Core topic".to_string(),
                    is_new_recommendation: false,
                });
            }
        }
    }

    cards
}

#[component]
pub fn Explore(
    lessons: Signal<Vec<Lesson>>,
    on_teach: EventHandler<String>,
    generating: Signal<bool>,
    status_message: Signal<String>,
) -> Element {
    let mut input_text = use_signal(String::new);

    let is_busy = *generating.read();
    let status = status_message.read().clone();
    let current_lessons = lessons.read().clone();

    let dynamic_cards = compute_dynamic_explore_cards(&current_lessons);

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

            // Next lesson suggestions grid (always fresh, ungenerated cards)
            div {
                style: "display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 12px; margin-top: 24px; text-align: left;",
                if dynamic_cards.is_empty() {
                    div {
                        class: "gen-completed-card",
                        style: "grid-column: 1 / -1; padding: 20px; background: var(--surface); border: 1px solid var(--success); border-radius: 8px; text-align: center;",
                        div {
                            style: "color: var(--success); font-weight: 600; font-size: 14px;",
                            "✓ All curriculum topics generated! Ask any custom question above to explore new areas."
                        }
                    }
                } else {
                    for card in dynamic_cards {
                        {
                            let prompt_text = card.prompt.clone();
                            let is_new = card.is_new_recommendation;
                            rsx! {
                                div {
                                    key: "{card.title}",
                                    class: "related-item",
                                    style: if is_new {
                                        "display: flex; flex-direction: column; gap: 6px; padding: 14px 16px; background: var(--surface); border: 1px solid var(--accent); border-radius: 8px; cursor: pointer; transition: all 0.15s;"
                                    } else {
                                        "display: flex; flex-direction: column; gap: 6px; padding: 14px 16px; background: var(--surface); border: 1px solid var(--border); border-radius: 8px; cursor: pointer; transition: all 0.15s;"
                                    },
                                    onclick: move |_| {
                                        if !*generating.read() {
                                            input_text.set(prompt_text.clone());
                                            on_teach.call(prompt_text.clone());
                                        }
                                    },
                                    div {
                                        style: "display: flex; align-items: center; justify-content: space-between; gap: 8px;",
                                        span {
                                            style: "font-weight: 600; font-size: 14px; color: var(--accent); flex: 1;",
                                            "{card.title}"
                                        }
                                        span {
                                            style: if is_new {
                                                "font-size: 10px; font-weight: 600; color: var(--accent); background: rgba(79, 163, 255, 0.12); border: 1px solid var(--accent); border-radius: 4px; padding: 2px 6px; white-space: nowrap;"
                                            } else {
                                                "font-size: 10px; font-weight: 600; color: var(--muted); background: var(--surface-2); border: 1px solid var(--border); border-radius: 4px; padding: 2px 6px; white-space: nowrap;"
                                            },
                                            "{card.badge}"
                                        }
                                    }
                                    div {
                                        style: "font-size: 12px; color: var(--muted); line-height: 1.45; flex: 1;",
                                        "{card.desc}"
                                    }
                                    div {
                                        style: "font-size: 12px; font-weight: 500; color: var(--accent); margin-top: 4px; display: flex; align-items: center; gap: 4px;",
                                        "Generate lesson →"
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
    fn test_compute_dynamic_explore_cards_excludes_generated() {
        let lesson = Lesson {
            id: "test1".to_string(),
            title: "Deep Dive: Memory-Mapped I/O, Volatile Pointers, and Bus Fault Hazards".to_string(),
            summary: "Volatile pointers".to_string(),
            body: "# Memory-Mapped I/O".to_string(),
            from_topic: Some("Deep dive into memory-mapped I/O".to_string()),
            quiz: Vec::new(),
            related: Some(vec![
                serde_json::json!({ "topic": "Bit Manipulation and Masking", "pct": 85 }),
                serde_json::json!({ "topic": "CMSIS Core HAL Registers", "pct": 75 }),
            ]),
            created_at: None,
        };
        let lessons = vec![lesson];

        let cards = compute_dynamic_explore_cards(&lessons);
        
        // Must contain the new suggestions from lesson
        assert!(cards.iter().any(|c| c.title == "Bit Manipulation and Masking"));
        assert!(cards.iter().any(|c| c.title == "CMSIS Core HAL Registers"));

        // Must NOT contain Memory-Mapped I/O since it's already in the library!
        assert!(!cards.iter().any(|c| c.title.contains("Memory-Mapped I/O")));
    }
}
