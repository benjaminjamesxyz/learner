use crate::db;
use crate::prompts;
use crate::state::{Domain, Lesson, LessonMeta};
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct TopicCard {
    pub title: &'static str,
    pub desc: &'static str,
    pub prompt: &'static str,
    pub keywords: &'static [&'static str],
}

pub const EMBEDDED_TOPICS: &[TopicCard] = &[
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

pub const SYSTEMS_DESIGN_TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Load Balancers & Consistent Hashing",
        desc: "L4 vs L7, round-robin vs least-connections, hash rings & hot keys",
        prompt: "Load balancing strategies: L4 vs L7 proxies, round-robin vs least-connections vs consistent hashing, health checks, session affinity, and hot-key mitigation.",
        keywords: &["load balanc", "consistent hashing"],
    },
    TopicCard {
        title: "Caching Strategies & Invalidation",
        desc: "Read-through vs write-behind, TTLs, stampedes & eviction policies",
        prompt: "Caching in distributed systems: cache-aside vs read-through vs write-through vs write-behind, TTL choice, thundering-herd prevention, LRU/LFU eviction, and cache invalidation pitfalls.",
        keywords: &["caching", "cache"],
    },
    TopicCard {
        title: "CAP Theorem & Consistency Models",
        desc: "Strong vs eventual consistency, quorums & partition behavior",
        prompt: "CAP and PACELC in practice: strong vs eventual consistency, quorum reads/writes, read-repair, hinted handoff, and what actually happens during a network partition.",
        keywords: &["cap theorem", "consistency", "quorum"],
    },
    TopicCard {
        title: "Message Queues & Event-Driven Architecture",
        desc: "Kafka/partitioning, at-least-once delivery & idempotent consumers",
        prompt: "Event-driven systems: message queues vs event streams (Kafka), partitioning and consumer groups, delivery guarantees (at-most/at-least/exactly-once), and idempotent consumer design.",
        keywords: &["message queue", "kafka", "event-driven", "event driven"],
    },
    TopicCard {
        title: "SQL vs NoSQL: Data Modeling Tradeoffs",
        desc: "Relational vs document vs wide-column, denormalization & access patterns",
        prompt: "Choosing a database: relational vs document vs wide-column vs key-value, modeling for access patterns, denormalization costs, transactions across shards, and when NoSQL actually wins.",
        keywords: &["sql", "nosql", "database"],
    },
    TopicCard {
        title: "Sharding & Data Partitioning",
        desc: "Range vs hash partitioning, resharding, scatter-gather & skew",
        prompt: "Sharding strategies: range vs hash vs directory partitioning, resharding and consistent hashing, hot partitions and data skew, scatter-gather queries, and cross-shard transactions.",
        keywords: &["shard", "partition"],
    },
    TopicCard {
        title: "Rate Limiting & Backpressure",
        desc: "Token buckets, sliding windows, load shedding & graceful degradation",
        prompt: "Rate limiting and backpressure: token bucket vs sliding window algorithms, distributed rate limiting with Redis, load shedding, circuit breakers, and graceful degradation under overload.",
        keywords: &["rate limit", "backpressure", "circuit breaker"],
    },
    TopicCard {
        title: "Idempotency & Exactly-Once Delivery",
        desc: "Idempotency keys, dedup windows & outbox pattern",
        prompt: "Idempotency in distributed systems: idempotency keys, exactly-once delivery myths, deduplication windows, transactional outbox pattern, and safe retries for payments and writes.",
        keywords: &["idempoten", "exactly-once", "outbox"],
    },
];

/// Core starter curriculum for one domain.
pub fn core_topics(domain: Domain) -> &'static [TopicCard] {
    match domain {
        Domain::Embedded => EMBEDDED_TOPICS,
        Domain::SystemsDesign => SYSTEMS_DESIGN_TOPICS,
        Domain::ComputerArchitecture => crate::domain_content::computer_architecture::TOPICS,
        Domain::Networking => crate::domain_content::networking::TOPICS,
        Domain::DatabaseInternals => crate::domain_content::database_internals::TOPICS,
        Domain::SecurityCryptography => crate::domain_content::security_cryptography::TOPICS,
        Domain::OsInternals => crate::domain_content::os_internals::TOPICS,
        Domain::MlSystems => crate::domain_content::ml_systems::TOPICS,
    }
}

pub fn find_existing_lesson<'a>(
    card: &TopicCard,
    lessons: &'a [LessonMeta],
) -> Option<&'a LessonMeta> {
    let title_lower = card.title.to_lowercase();
    let prompt_lower = card.prompt.to_lowercase();
    lessons.iter().find(|l| {
        let l_title = l.title.to_lowercase();
        let l_from = l.from_topic.as_deref().unwrap_or("").to_lowercase();

        if l_title.contains(&title_lower) || l_from == prompt_lower {
            return true;
        }

        card.keywords
            .iter()
            .any(|k| l_title.contains(k) || l_from.contains(k))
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

pub fn compute_dynamic_explore_cards(lessons: &[LessonMeta], domain: Domain) -> Vec<DynamicCard> {
    compute_dynamic_explore_cards_with(lessons, domain, db::get_lesson)
}

/// `load` fetches a lesson by id; the library list only carries metadata.
fn compute_dynamic_explore_cards_with(
    lessons: &[LessonMeta],
    domain: Domain,
    load: impl Fn(&str) -> Option<Lesson>,
) -> Vec<DynamicCard> {
    let mut cards = Vec::new();
    let mut seen = std::collections::HashSet::new();

    // 1. Collect next lesson suggestions from the 3 most recently added lessons in library
    for meta in lessons.iter().rev().take(3) {
        if let Some(l) = load(&meta.id) {
            for s in l.suggestions() {
                let norm = s.topic.trim().to_lowercase();
                if seen.contains(&norm) {
                    continue;
                }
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
                    desc: format!("Next suggested lesson based on \"{}\"", meta.title),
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
    }
    // 2. Add ungenerated core foundational topics
    for core in core_topics(domain) {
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
    lessons: Signal<Vec<LessonMeta>>,
    mut suggestions: Signal<Vec<prompts::TopicSuggestion>>,
    domain: Domain,
    on_teach: EventHandler<String>,
    on_suggest: EventHandler<String>,
    on_generate_all: EventHandler<Vec<String>>,
    mut on_clear_suggestions: EventHandler<()>,
    generating: Signal<bool>,
    status_message: Signal<String>,
) -> Element {
    let mut input_text = use_signal(String::new);

    let is_busy = *generating.read();
    let status = status_message.read().clone();
    let current_lessons = lessons.read().clone();
    let plan = suggestions.read().clone();

    let dynamic_cards = if plan.is_empty() {
        compute_dynamic_explore_cards(&current_lessons, domain)
    } else {
        Vec::new()
    };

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
                        on_suggest.call(topic);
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
                    if is_busy { "Working…" } else { "Teach me" }
                }
            }

            // Multi-lesson plan: one question broken into focused lessons
            if !plan.is_empty() {
                div {
                    class: "gen-completed-card",
                    style: "margin-top: 24px; padding: 18px 20px; background: var(--surface); border: 1px solid var(--accent); border-radius: 10px; text-align: left;",

                    div {
                        style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 4px;",
                        span {
                            style: "font-size: 11px; font-weight: 600; color: var(--accent); background: rgba(79,163,255,0.15); border: 1px solid var(--accent); border-radius: 4px; padding: 3px 8px;",
                            "📘 {plan.len()}-Lesson Plan"
                        }
                        button {
                            r#type: "button",
                            class: "ghost",
                            style: "font-size: 11px; padding: 2px 8px; color: var(--muted);",
                            onclick: move |_| on_clear_suggestions.call(()),
                            "✕"
                        }
                    }
                    p {
                        class: "hint",
                        style: "margin: 6px 0 14px 0; font-size: 12.5px;",
                        "Ordered from most foundational to most advanced — generate all, or pick individual lessons."
                    }

                    for (i, s) in plan.iter().enumerate() {
                        {
                            let topic = s.topic.clone();
                            rsx! {
                                div {
                                    key: "{topic}",
                                    style: "display: flex; align-items: center; gap: 10px; padding: 10px 12px; margin-bottom: 8px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px;",
                                    span {
                                        style: "width: 22px; height: 22px; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center; border-radius: 50%; background: var(--accent); color: #fff; font-size: 11px; font-weight: 700;",
                                        "{i + 1}"
                                    }
                                    div {
                                        style: "flex: 1; min-width: 0;",
                                        div {
                                            style: "font-weight: 600; font-size: 13.5px; color: var(--fg);",
                                            "{topic}"
                                        }
                                        if !s.why.is_empty() {
                                            div {
                                                style: "font-size: 12px; color: var(--muted); margin-top: 2px;",
                                                "{s.why}"
                                            }
                                        }
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn-primary",
                                        style: "padding: 5px 12px; font-size: 12px; flex-shrink: 0;",
                                        disabled: is_busy,
                                        onclick: move |_| {
                                            if !*generating.read() {
                                                on_teach.call(topic.clone());
                                            }
                                        },
                                        "Generate"
                                    }
                                }
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "btn-primary",
                        style: "width: 100%; margin-top: 6px; padding: 9px 16px; font-size: 13px;",
                        disabled: is_busy,
                        onclick: move |_| {
                            if !*generating.read() {
                                let topics: Vec<String> = plan.iter().map(|s| s.topic.clone()).collect();
                                on_generate_all.call(topics);
                            }
                        },
                        if is_busy { "Generating…" } else { "⚡ Generate all {plan.len()} in parallel" }
                    }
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
        let meta = LessonMeta {
            id: "test1".to_string(),
            title: "Deep Dive: Memory-Mapped I/O, Volatile Pointers, and Bus Fault Hazards"
                .to_string(),
            summary: "Volatile pointers".to_string(),
            from_topic: Some("Deep dive into memory-mapped I/O".to_string()),
            created_at: None,
            domain: Domain::Embedded,
        };
        let lessons = vec![meta];

        let mmio_card = &EMBEDDED_TOPICS[0];
        assert!(find_existing_lesson(mmio_card, &lessons).is_some());

        let dma_card = &EMBEDDED_TOPICS[2];
        assert!(find_existing_lesson(dma_card, &lessons).is_none());
    }

    #[test]
    fn test_find_existing_lesson_variations() {
        // Match by keyword
        let nvic_meta = LessonMeta {
            id: "nvic-1".to_string(),
            title: "Cortex-M Exception Handler".to_string(),
            summary: "Handling interrupts".to_string(),
            from_topic: Some("nvic prioritization and tail-chaining".to_string()),
            created_at: None,
            domain: Domain::Embedded,
        };
        let nvic_card = &EMBEDDED_TOPICS[1]; // Interrupt Architecture & NVIC
        assert!(find_existing_lesson(nvic_card, &[nvic_meta]).is_some());

        // Case-insensitive matching
        let timer_meta = LessonMeta {
            id: "tim-1".to_string(),
            title: "HARDWARE TIMERS & PWM GENERATION".to_string(),
            summary: "PWM signals".to_string(),
            from_topic: None,
            created_at: None,
            domain: Domain::Embedded,
        };
        let timer_card = &EMBEDDED_TOPICS[5]; // Hardware Timers & PWM Generation
        assert!(find_existing_lesson(timer_card, &[timer_meta]).is_some());
    }

    #[test]
    fn test_compute_dynamic_explore_cards_empty_library() {
        let cards = compute_dynamic_explore_cards(&[], Domain::Embedded);
        assert_eq!(cards.len(), EMBEDDED_TOPICS.len());
        for card in &cards {
            assert!(!card.is_new_recommendation);
            assert_eq!(card.badge, "Core topic");
        }
    }

    #[test]
    fn test_compute_dynamic_explore_cards_all_core_in_library() {
        // Populate all 8 core topics as existing lessons
        let all_core: Vec<LessonMeta> = EMBEDDED_TOPICS
            .iter()
            .enumerate()
            .map(|(i, t)| LessonMeta {
                id: format!("core-{}", i),
                title: t.title.to_string(),
                summary: t.desc.to_string(),
                from_topic: Some(t.prompt.to_string()),
                created_at: None,
                domain: Domain::Embedded,
            })
            .collect();

        let cards = compute_dynamic_explore_cards(&all_core, Domain::Embedded);
        // Since no custom suggestions in DB and all core topics are generated, cards should be empty
        assert!(
            cards.is_empty(),
            "All generated topics should produce empty cards list to trigger completion banner"
        );
    }

    #[test]
    fn test_compute_dynamic_explore_cards_surfaces_next_suggestions_and_excludes_existing() {
        let parent_lesson = crate::state::Lesson {
            id: "parent-spi".to_string(),
            title: "SPI Bus Protocol".to_string(),
            summary: "Serial Peripheral Interface details".to_string(),
            body: "# SPI".to_string(),
            from_topic: Some("SPI".to_string()),
            quiz: Vec::new(),
            related: Some(vec![
                serde_json::json!({ "topic": "Quad-SPI and Octal-SPI Flash", "pct": 92 }),
                serde_json::json!({ "topic": "I2C Bus Protocol", "pct": 88 }),
            ]),
            created_at: Some(1700000000),
            domain: Domain::Embedded,
        };

        // Library has SPI and I2C already
        let lessons = vec![
            parent_lesson.to_meta(),
            LessonMeta {
                id: "existing-i2c".to_string(),
                title: "I2C Bus Protocol".to_string(),
                summary: "Inter-Integrated Circuit".to_string(),
                from_topic: Some("I2C Bus Protocol".to_string()),
                created_at: Some(1700000001),
                domain: Domain::Embedded,
            },
        ];

        // Only the parent lesson is in the "library"; the loader stands in for the db.
        let cards = compute_dynamic_explore_cards_with(&lessons, Domain::Embedded, |id| {
            (id == "parent-spi").then(|| parent_lesson.clone())
        });
        // "Quad-SPI and Octal-SPI Flash" should be surfaced as a new recommendation
        let qspi_card = cards
            .iter()
            .find(|c| c.title == "Quad-SPI and Octal-SPI Flash");
        assert!(
            qspi_card.is_some(),
            "Next suggestion Quad-SPI should be surfaced"
        );
        let qspi = qspi_card.unwrap();
        assert!(qspi.is_new_recommendation);
        assert_eq!(qspi.badge, "92% match");
        assert_eq!(
            qspi.prompt,
            "Teach me this topic in depth: Quad-SPI and Octal-SPI Flash"
        );

        // "I2C Bus Protocol" is ALREADY in the library, so it must NOT be surfaced as a new recommendation
        let i2c_card = cards
            .iter()
            .find(|c| c.title == "I2C Bus Protocol" && c.is_new_recommendation);
        assert!(
            i2c_card.is_none(),
            "Already-generated I2C must be excluded from suggestions"
        );
    }
}
