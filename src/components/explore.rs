use dioxus::prelude::*;

pub const SUGGESTION_CHIPS: &[&str] = &[
    "How do interrupts work on ARM Cortex-M?",
    "Memory-mapped GPIO registers and blinky on STM32",
    "UART vs I2C vs SPI — when to use which",
    "What is PWM and how do timers generate it?",
    "FreeRTOS tasks, mutexes and priority inversion",
    "Reading analog signals with an ADC",
    "DMA Controller architecture and circular buffers",
    "HardFault handler debugging and stack unwinding",
];

pub struct QuickStarter {
    pub title: &'static str,
    pub desc: &'static str,
    pub prompt: &'static str,
}

pub const QUICK_STARTERS: &[QuickStarter] = &[
    QuickStarter {
        title: "Memory-Mapped I/O",
        desc: "Volatile pointers, peripheral registers, bit-banding & atomic access",
        prompt: "Deep dive into memory-mapped I/O, volatile keyword in C, pointer casting to peripheral register structs, and bus fault hazards.",
    },
    QuickStarter {
        title: "Interrupt Latency & Tail-Chaining",
        desc: "NVIC priorities, subpriorities, exception stacking, and latency optimizations",
        prompt: "ARM Cortex-M interrupt latency: NVIC prioritization, vector table, hardware stack pushing, tail-chaining, late arrival, and ISR best practices.",
    },
    QuickStarter {
        title: "Direct Memory Access (DMA)",
        desc: "Peripheral-to-memory streams, circular mode, cache coherency & D-Cache clean/invalidate",
        prompt: "How DMA controllers work: channels vs streams, memory-to-peripheral vs peripheral-to-memory, circular ring buffers, and cache coherency hazards.",
    },
    QuickStarter {
        title: "RTOS Mutex & Priority Inversion",
        desc: "Priority inheritance protocols, binary semaphores vs mutexes, and deadlocks",
        prompt: "Real-time operating system priority inversion: Mars Pathfinder incident, priority inheritance mechanism, mutex vs semaphore rules.",
    },
];

#[component]
pub fn Explore(
    on_teach: EventHandler<String>,
    generating: Signal<bool>,
    status_message: Signal<String>,
) -> Element {
    let mut input_text = use_signal(String::new);

    let is_busy = *generating.read();
    let status = status_message.read().clone();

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

            // Topic suggestion chips
            div {
                class: "examples",
                for topic in SUGGESTION_CHIPS.iter() {
                    {
                        let t = topic.to_string();
                        rsx! {
                            button {
                                key: "{topic}",
                                class: "example",
                                disabled: is_busy,
                                onclick: move |_| {
                                    if !*generating.read() {
                                        input_text.set(t.clone());
                                        on_teach.call(t.clone());
                                    }
                                },
                                "{topic}"
                            }
                        }
                    }
                }
            }

            // Quick starter topic cards
            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 12px; margin-top: 24px; text-align: left;",
                for card in QUICK_STARTERS.iter() {
                    {
                        let card_prompt = card.prompt.to_string();
                        rsx! {
                            div {
                                key: "{card.title}",
                                class: "related-item",
                                style: "display: flex; flex-direction: column; gap: 4px; padding: 12px 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 8px; cursor: pointer; transition: border-color 0.15s;",
                                onclick: move |_| {
                                    if !*generating.read() {
                                        input_text.set(card_prompt.clone());
                                        on_teach.call(card_prompt.clone());
                                    }
                                },
                                div {
                                    style: "font-weight: 600; font-size: 14px; color: var(--accent);",
                                    "{card.title}"
                                }
                                div {
                                    style: "font-size: 12px; color: var(--muted); line-height: 1.4;",
                                    "{card.desc}"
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
