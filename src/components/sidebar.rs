use crate::state::{Domain, LessonMeta};
use dioxus::prelude::*;

#[component]
pub fn Sidebar(
    lessons: Signal<Vec<LessonMeta>>,
    current_id: Signal<Option<String>>,
    completed: Signal<Vec<String>>,
    /// Topics still being generated; shown as placeholder rows under the lesson list.
    pending_lessons: Signal<Vec<String>>,
    search_query: Signal<String>,
    home_open: Signal<bool>,
    /// Active learning domain — controls the switcher highlight.
    domain: Domain,
    on_switch_domain: EventHandler<Domain>,
    on_delete: EventHandler<String>,
    /// Fired whenever the user navigates somewhere from the sidebar
    /// (lesson selected) so the mobile drawer can close itself.
    #[props(default)]
    on_navigated: Option<EventHandler<()>>,
    on_new_topic: EventHandler<()>,
    on_home: EventHandler<()>,
    on_graph: EventHandler<()>,
    on_playground: EventHandler<()>,
    on_settings: EventHandler<()>,
    #[props(default)] on_review_due: Option<EventHandler<()>>,
    #[props(default)] due_count: Option<Signal<usize>>,
    #[props(default)] on_delete_all: Option<EventHandler<()>>,
    /// Desktop chat-panel toggle (mobile uses the floating FABs).
    #[props(default)]
    on_toggle_chat: Option<EventHandler<()>>,
    #[props(default)] chat_open: bool,
) -> Element {
    let mut delete_arm_id = use_signal(|| None::<String>);
    let mut delete_all_armed = use_signal(|| false);
    let mut domain_menu_open = use_signal(|| false);
    // Debounce buffer for search; search_query only updates after 150ms of typing idle
    let mut pending_query = use_signal(|| search_query.read().clone());
    let all_lessons = lessons.read();
    let query = search_query.read().trim().to_lowercase();
    let completed_ids = completed.read();
    let pending = pending_lessons.read().clone();
    let curr_id = current_id.read();

    let filtered_lessons = filter_lessons(&all_lessons, &query);
    let (done_count, total_count, pct) = calculate_completion_stats(&all_lessons, &completed_ids);

    rsx! {
        div {
            id: "sidebar",
            div {
                class: "sidebar-brand",
                style: "display: flex; align-items: center; justify-content: space-between; padding: 12px 14px 10px; border-bottom: 1px solid var(--border);",
                div {
                    style: "display: flex; align-items: center; gap: 8px; cursor: pointer;",
                    title: "Click to go Home",
                    onclick: move |_| on_home.call(()),
                    span { class: "chip-logo", "⌁" }
                }
                div {
                    style: "display: flex; align-items: center; gap: 4px;",
                    if let Some(h) = on_toggle_chat {
                        button {
                            id: "btn-chat-toggle",
                            class: "ghost",
                            style: if chat_open {
                                "padding: 4px 6px; font-size: 12px; color: var(--accent); border-color: var(--accent); background: rgba(79,163,255,0.12);"
                            } else {
                                "padding: 4px 6px; font-size: 12px;"
                            },
                            title: "AI Tutor (Ctrl+E)",
                            aria_label: "Toggle AI tutor panel",
                            onclick: move |_| h.call(()),
                            "💬"
                        }
                    }
                    button {
                        id: "btn-home-icon",
                        class: "ghost",
                        style: "padding: 4px 6px; font-size: 13px;",
                        title: "Home / Explore Topics",
                        onclick: move |_| on_home.call(()),
                        "⌂"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 4px 6px; font-size: 12px;",
                        title: "Topic Relationship Graph",
                        onclick: move |_| on_graph.call(()),
                        "⛶"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 4px 6px; font-size: 12px;",
                        title: "32-bit Register Simulator",
                        onclick: move |_| on_playground.call(()),
                        "01"
                    }
                    button {
                        class: "ghost",
                        style: "padding: 4px 6px; font-size: 12px;",
                        title: "Settings",
                        onclick: move |_| on_settings.call(()),
                        "⚙"
                    }
                }
            }

            // Domain switcher: picks which curriculum/library is shown.
            // Custom menu instead of <select>: the native popup ignores the app theme.
            div {
                class: "domain-select-wrap",
                button {
                    id: "btn-domain-select",
                    class: "domain-select",
                    title: "Switch learning domain",
                    aria_label: "Switch learning domain",
                    aria_expanded: "{*domain_menu_open.read()}",
                    onclick: move |_| domain_menu_open.toggle(),
                    span { class: "domain-select-label", "{domain.label()}" }
                    span { class: "domain-select-caret", "▾" }
                }
                if *domain_menu_open.read() {
                    div {
                        class: "domain-select-backdrop",
                        onclick: move |_| domain_menu_open.set(false),
                    }
                    div {
                        class: "domain-select-menu",
                        role: "listbox",
                        for d in Domain::ALL {
                            button {
                                key: "{d.as_str()}",
                                class: if d == domain { "domain-option active" } else { "domain-option" },
                                role: "option",
                                aria_selected: "{d == domain}",
                                onclick: move |_| {
                                    domain_menu_open.set(false);
                                    on_switch_domain.call(d);
                                },
                                "{d.label()}"
                            }
                        }
                    }
                }
            }

            div {
                style: "display: flex; gap: 6px; padding: 10px 10px 6px;",
                button {
                    id: "btn-sidebar-home",
                    class: "ghost",
                    style: "flex: 1; margin: 0; padding: 8px 10px; font-size: 12.5px;",
                    title: "Home / Explore Topics",
                    onclick: move |_| on_home.call(()),
                    "⌂ Home"
                }
                button {
                    id: "btn-new-topic",
                    style: "flex: 1; margin: 0; padding: 8px 10px; font-size: 12.5px;",
                    onclick: move |_| on_new_topic.call(()),
                    "+ New topic"
                }
            }
            if let (Some(h), Some(dc)) = (on_review_due, due_count) {
                if *dc.read() > 0 {
                    button {
                        id: "btn-review-due",
                        class: "ghost",
                        style: "margin: 0 10px 4px; padding: 8px 10px; font-size: 12.5px; width: calc(100% - 20px); border-color: var(--accent); color: var(--accent); justify-content: center; display: flex;",
                        title: "Mixed review across all lessons (interleaving)",
                        onclick: move |_| h.call(()),
                        "🔁 Review {dc.read()} due"
                    }
                }
            }
            div {
                class: "sidebar-search-wrap",
                input {
                    id: "sidebar-search",
                    r#type: "search",
                    placeholder: "🔍 Search library...",
                    autocomplete: "off",
                    value: "{pending_query}",
                    oninput: move |evt| {
                        let v = evt.value();
                        pending_query.set(v.clone());
                        spawn(async move {
                            tokio::time::sleep(std::time::Duration::from_millis(150)).await;
                            if pending_query.read().as_str() == v.as_str() {
                                search_query.set(v);
                            }
                        });
                    },
                }
            }
            div {
                class: "progress-wrap",
                style: "padding: 0 10px 8px 10px; margin-left: 0;",
                title: "Lessons completed",
                div {
                    class: "progress-bar",
                    style: "flex: 1;",
                    div {
                        id: "progress-fill",
                        style: "width: {pct}%;",
                    }
                }
                span {
                    id: "progress-label",
                    class: "progress-label",
                    "{done_count}/{total_count}"
                }
            }
            nav {
                id: "lesson-list",
                aria_label: "Lessons",
                for topic in pending.iter() {
                    div {
                        key: "{topic}",
                        class: "lesson-item pending",
                        title: "This lesson is still being generated",
                        span { class: "tick" }
                        span { class: "li-text", "Generating: {topic}" }
                    }
                }
                if !query.is_empty() && filtered_lessons.is_empty() {
                    div {
                        class: "sidebar-search-empty",
                        "No matching lessons"
                    }
                } else {
                    for (orig_idx, lesson) in filtered_lessons {
                        {
                            let lid = lesson.id.clone();
                            let lid_click = lesson.id.clone();
                            let lid_del = lesson.id.clone();
                            let is_active = curr_id.as_deref() == Some(&lid);
                            let is_completed = completed_ids.contains(&lid);
                            let is_armed = delete_arm_id.read().as_deref() == Some(&lid);

                            rsx! {
                                button {
                                    key: "{lid}",
                                    class: if is_active { "lesson-item active" } else { "lesson-item" },
                                    onclick: move |_| {
                                        current_id.set(Some(lid_click.clone()));
                                        home_open.set(false);
                                        if let Some(h) = &on_navigated {
                                            h(());
                                        }
                                    },
                                    span {
                                        class: "tick",
                                        if is_completed {
                                            "✓"
                                        } else {
                                            "{orig_idx + 1}"
                                        }
                                    }
                                    span {
                                        class: "li-text",
                                        "{lesson.title}"
                                    }
                                    span {
                                        class: if is_armed { "li-del confirming" } else { "li-del" },
                                        title: "Delete lesson",
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            if delete_arm_id.read().as_deref() == Some(&lid_del) {
                                                delete_arm_id.set(None);
                                                on_delete.call(lid_del.clone());
                                            } else {
                                                delete_arm_id.set(Some(lid_del.clone()));
                                            }
                                        },
                                        if is_armed { "Sure?" } else { "×" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(handler) = on_delete_all {
                if !all_lessons.is_empty() {
                    div {
                        class: "sidebar-footer",
                        style: "padding: 8px 10px; border-top: 1px solid var(--border); display: flex; justify-content: flex-end; margin-top: auto;",
                        button {
                            r#type: "button",
                            id: "btn-delete-all-lessons",
                            class: "ghost danger",
                            style: "font-size: 11px; padding: 4px 8px; border-radius: 4px;",
                            onclick: move |_| {
                                if *delete_all_armed.read() {
                                    delete_all_armed.set(false);
                                    handler.call(());
                                } else {
                                    delete_all_armed.set(true);
                                }
                            },
                            if *delete_all_armed.read() {
                                "Sure? Delete all {total_count} lessons"
                            } else {
                                "🗑 Delete all lessons"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Filter lessons matching query in title or summary (case-insensitive, whitespace-trimmed)
pub fn filter_lessons<'a>(
    all_lessons: &'a [LessonMeta],
    query: &str,
) -> Vec<(usize, &'a LessonMeta)> {
    let q = query.trim().to_lowercase();
    all_lessons
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            if q.is_empty() {
                true
            } else {
                l.title.to_lowercase().contains(&q) || l.summary.to_lowercase().contains(&q)
            }
        })
        .collect()
}

/// Calculates completion progress stats, ignoring deleted/stale IDs
pub fn calculate_completion_stats(
    all_lessons: &[LessonMeta],
    completed_ids: &[String],
) -> (usize, usize, f64) {
    let total_count = all_lessons.len();
    let done_count = completed_ids
        .iter()
        .filter(|id| all_lessons.iter().any(|l| &l.id == *id))
        .count();
    let pct = if total_count > 0 {
        (done_count as f64 / total_count as f64) * 100.0
    } else {
        0.0
    };
    (done_count, total_count, pct)
}

/// Computes navigation bounds for previous and next buttons
#[cfg(test)]
pub fn compute_nav_bounds(
    lessons: &[LessonMeta],
    current_id: Option<&str>,
) -> (Option<usize>, bool, bool) {
    let active_index = current_id.and_then(|id| lessons.iter().position(|l| l.id == id));
    let has_prev = active_index.map(|idx| idx > 0).unwrap_or(false);
    let has_next = active_index
        .map(|idx| idx + 1 < lessons.len())
        .unwrap_or(false);
    (active_index, has_prev, has_next)
}

/// Returns the ID of the previous lesson if within bounds
#[cfg(test)]
pub fn get_prev_id(lessons: &[LessonMeta], current_id: Option<&str>) -> Option<String> {
    let id = current_id?;
    let idx = lessons.iter().position(|l| l.id == id)?;
    if idx > 0 {
        Some(lessons[idx - 1].id.clone())
    } else {
        None
    }
}

/// Returns the ID of the next lesson if within bounds
#[cfg(test)]
pub fn get_next_id(lessons: &[LessonMeta], current_id: Option<&str>) -> Option<String> {
    let id = current_id?;
    let idx = lessons.iter().position(|l| l.id == id)?;
    if idx + 1 < lessons.len() {
        Some(lessons[idx + 1].id.clone())
    } else {
        None
    }
}

/// Determines whether the view should show Explore vs LessonView
#[cfg(test)]
pub fn should_render_explore(home_open: bool, has_active_lesson: bool) -> bool {
    home_open || !has_active_lesson
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_lessons() -> Vec<LessonMeta> {
        vec![
            LessonMeta {
                id: "lesson-1".to_string(),
                title: "Memory-Mapped I/O".to_string(),
                summary: "Volatile pointers and peripheral register structs".to_string(),
                from_topic: None,
                created_at: None,
                domain: crate::state::Domain::Embedded,
            },
            LessonMeta {
                id: "lesson-2".to_string(),
                title: "Interrupt Architecture & NVIC".to_string(),
                summary: "Vector tables, priority levels, and tail-chaining".to_string(),
                from_topic: None,
                created_at: None,
                domain: crate::state::Domain::Embedded,
            },
            LessonMeta {
                id: "lesson-3".to_string(),
                title: "Direct Memory Access (DMA)".to_string(),
                summary: "Peripheral-to-memory streams and circular buffers".to_string(),
                from_topic: None,
                created_at: None,
                domain: crate::state::Domain::Embedded,
            },
            LessonMeta {
                id: "lesson-4".to_string(),
                title: "UART Protocol & Baud Rate Generation".to_string(),
                summary: "Asynchronous serial framing and oversampling".to_string(),
                from_topic: None,
                created_at: None,
                domain: crate::state::Domain::Embedded,
            },
        ]
    }

    #[test]
    fn test_filter_empty_and_whitespace_query() {
        let lessons = sample_lessons();
        let res_empty = filter_lessons(&lessons, "");
        assert_eq!(res_empty.len(), 4, "Empty query should return all lessons");
        assert_eq!(res_empty[0].0, 0);
        assert_eq!(res_empty[3].0, 3);

        let res_ws = filter_lessons(&lessons, "   \t\n  ");
        assert_eq!(
            res_ws.len(),
            4,
            "Whitespace query should return all lessons"
        );
    }

    #[test]
    fn test_filter_non_matching_query() {
        let lessons = sample_lessons();
        let res = filter_lessons(&lessons, "QuantumComputing");
        assert!(
            res.is_empty(),
            "Non-matching query should return empty list"
        );
    }

    #[test]
    fn test_filter_case_insensitivity() {
        let lessons = sample_lessons();

        // Lowercase query matches uppercase title
        let res_lower = filter_lessons(&lessons, "dma");
        assert_eq!(res_lower.len(), 1);
        assert_eq!(res_lower[0].1.title, "Direct Memory Access (DMA)");

        // Uppercase query matches title
        let res_upper = filter_lessons(&lessons, "NVIC");
        assert_eq!(res_upper.len(), 1);
        assert_eq!(res_upper[0].1.title, "Interrupt Architecture & NVIC");

        // Mixed case matches title
        let res_mixed = filter_lessons(&lessons, "uArT");
        assert_eq!(res_mixed.len(), 1);
        assert_eq!(res_mixed[0].1.title, "UART Protocol & Baud Rate Generation");
    }

    #[test]
    fn test_filter_matches_summary() {
        let lessons = sample_lessons();

        // "volatile" appears only in summary of lesson 1
        let res = filter_lessons(&lessons, "volatile");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].1.id, "lesson-1");

        // "circular" appears only in summary of lesson 3
        let res2 = filter_lessons(&lessons, "circular");
        assert_eq!(res2.len(), 1);
        assert_eq!(res2[0].1.id, "lesson-3");
    }

    #[test]
    fn test_filter_preserves_original_indices() {
        let lessons = sample_lessons();
        let res = filter_lessons(&lessons, "DMA");
        assert_eq!(res.len(), 1);
        // Lesson 3 was at index 2 in original list
        assert_eq!(
            res[0].0, 2,
            "Filtered result must preserve curriculum index (2)"
        );
    }

    #[test]
    fn test_filter_lessons_speed_benchmark() {
        // Create 200 mock lessons
        let mut many_lessons = Vec::with_capacity(200);
        for i in 0..200 {
            many_lessons.push(LessonMeta {
                id: format!("id-{}", i),
                title: format!("Microcontroller Topic #{}: Interrupts and Timers", i),
                summary: format!(
                    "Comprehensive analysis of peripheral block {} and volatile registers",
                    i
                ),
                from_topic: None,
                created_at: None,
                domain: crate::state::Domain::Embedded,
            });
        }

        let start = std::time::Instant::now();
        let iterations = 1000;
        for _ in 0..iterations {
            let _ = filter_lessons(&many_lessons, "interrupts");
            let _ = filter_lessons(&many_lessons, "block 42");
            let _ = filter_lessons(&many_lessons, "nonexistent");
        }
        let elapsed = start.elapsed();
        // 3000 filters over 200 lessons should complete in well under 1000ms even under CPU load
        assert!(
            elapsed.as_millis() < 1000,
            "Filtering 3,000 times took too long: {:?}",
            elapsed
        );
    }

    #[test]
    fn test_completion_stats() {
        let lessons = sample_lessons();
        let completed = vec![
            "lesson-1".to_string(),
            "lesson-3".to_string(),
            "stale-id".to_string(),
        ];

        let (done, total, pct) = calculate_completion_stats(&lessons, &completed);
        assert_eq!(done, 2, "Stale ID should be excluded from done count");
        assert_eq!(total, 4);
        assert!(
            (pct - 50.0).abs() < f64::EPSILON,
            "Percentage should be 50.0%"
        );

        let (done0, total0, pct0) = calculate_completion_stats(&[], &completed);
        assert_eq!(done0, 0);
        assert_eq!(total0, 0);
        assert_eq!(pct0, 0.0);
    }

    #[test]
    fn test_nav_bounds_empty_and_single() {
        let (idx, prev, next) = compute_nav_bounds(&[], None);
        assert_eq!(idx, None);
        assert!(!prev);
        assert!(!next);

        let one_lesson = vec![LessonMeta {
            id: "lone".to_string(),
            title: "Solo".to_string(),
            summary: "Only one".to_string(),
            from_topic: None,
            created_at: None,
            domain: crate::state::Domain::Embedded,
        }];
        let (idx1, prev1, next1) = compute_nav_bounds(&one_lesson, Some("lone"));
        assert_eq!(idx1, Some(0));
        assert!(!prev1, "Single lesson must disable Prev");
        assert!(!next1, "Single lesson must disable Next");
        assert_eq!(get_prev_id(&one_lesson, Some("lone")), None);
        assert_eq!(get_next_id(&one_lesson, Some("lone")), None);
    }

    #[test]
    fn test_nav_bounds_multi_lesson() {
        let lessons = sample_lessons(); // 4 lessons

        // 1. First lesson: index 0
        let (idx0, prev0, next0) = compute_nav_bounds(&lessons, Some("lesson-1"));
        assert_eq!(idx0, Some(0));
        assert!(!prev0, "First lesson must disable Prev");
        assert!(next0, "First lesson must enable Next");
        assert_eq!(get_prev_id(&lessons, Some("lesson-1")), None);
        assert_eq!(
            get_next_id(&lessons, Some("lesson-1")),
            Some("lesson-2".to_string())
        );

        // 2. Middle lesson: index 1
        let (idx1, prev1, next1) = compute_nav_bounds(&lessons, Some("lesson-2"));
        assert_eq!(idx1, Some(1));
        assert!(prev1, "Middle lesson must enable Prev");
        assert!(next1, "Middle lesson must enable Next");
        assert_eq!(
            get_prev_id(&lessons, Some("lesson-2")),
            Some("lesson-1".to_string())
        );
        assert_eq!(
            get_next_id(&lessons, Some("lesson-2")),
            Some("lesson-3".to_string())
        );

        // 3. Last lesson: index 3
        let (idx3, prev3, next3) = compute_nav_bounds(&lessons, Some("lesson-4"));
        assert_eq!(idx3, Some(3));
        assert!(prev3, "Last lesson must enable Prev");
        assert!(!next3, "Last lesson must disable Next");
        assert_eq!(
            get_prev_id(&lessons, Some("lesson-4")),
            Some("lesson-3".to_string())
        );
        assert_eq!(get_next_id(&lessons, Some("lesson-4")), None);

        // 4. Invalid ID
        let (id_inv, prev_inv, next_inv) = compute_nav_bounds(&lessons, Some("nonexistent"));
        assert_eq!(id_inv, None);
        assert!(!prev_inv);
        assert!(!next_inv);
    }

    #[test]
    fn test_view_transition_state_machine() {
        // 1. Initial empty state: no active lesson -> shows Explore
        assert!(should_render_explore(false, false));
        assert!(should_render_explore(true, false));

        // 2. Active lesson loaded, home closed -> shows LessonView
        assert!(!should_render_explore(false, true));

        // 3. From active lesson, user clicks "Home" -> home_open = true -> shows Explore
        assert!(should_render_explore(true, true));

        // 4. User selects lesson from sidebar or dynamic card -> home_open = false -> shows LessonView
        assert!(!should_render_explore(false, true));
    }
}
