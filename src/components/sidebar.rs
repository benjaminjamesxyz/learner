use crate::state::LessonMeta;
use dioxus::prelude::*;

#[component]
pub fn Sidebar(
    lessons: Signal<Vec<LessonMeta>>,
    current_id: Signal<Option<String>>,
    completed: Signal<Vec<String>>,
    search_query: Signal<String>,
    home_open: Signal<bool>,
    on_delete: EventHandler<String>,
    on_new_topic: EventHandler<()>,
    on_home: EventHandler<()>,
    on_graph: EventHandler<()>,
    on_playground: EventHandler<()>,
    on_settings: EventHandler<()>,
    #[props(default)]
    on_delete_all: Option<EventHandler<()>>,
) -> Element {
    let mut delete_arm_id = use_signal(|| None::<String>);
    let mut delete_all_armed = use_signal(|| false);
    let all_lessons = lessons.read();
    let query = search_query.read().trim().to_lowercase();
    let completed_ids = completed.read();
    let curr_id = current_id.read();

    // Filter lessons matching query in title, summary, or body
    let filtered_lessons: Vec<(usize, &LessonMeta)> = all_lessons
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            if query.is_empty() {
                true
            } else {
                l.title.to_lowercase().contains(&query)
                    || l.summary.to_lowercase().contains(&query)
            }
        })
        .collect();

    // Completed count of existing lessons
    let done_count = completed_ids
        .iter()
        .filter(|id| all_lessons.iter().any(|l| &l.id == *id))
        .count();
    let total_count = all_lessons.len();
    let pct = if total_count > 0 {
        (done_count as f64 / total_count as f64) * 100.0
    } else {
        0.0
    };

    let is_home = *home_open.read();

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
                    span { style: "font-weight: 600; font-size: 13.5px; color: var(--fg);", "Embedded Systems" }
                }
                div {
                    style: "display: flex; align-items: center; gap: 4px;",
                    button {
                        id: "btn-home-icon",
                        class: if is_home { "ghost active" } else { "ghost" },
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

            div {
                style: "display: flex; gap: 6px; padding: 10px 10px 6px;",
                button {
                    id: "btn-home",
                    class: if is_home { "btn-home active" } else { "btn-home ghost" },
                    style: if is_home {
                        "flex: 1; padding: 8px 10px; font-size: 12.5px; font-weight: 600; background: var(--surface-2); border: 1px solid var(--accent); color: var(--accent); border-radius: 6px; cursor: pointer;"
                    } else {
                        "flex: 1; padding: 8px 10px; font-size: 12.5px; font-weight: 500; background: var(--surface); border: 1px solid var(--border); color: var(--fg); border-radius: 6px; cursor: pointer;"
                    },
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
            div {
                class: "sidebar-search-wrap",
                input {
                    id: "sidebar-search",
                    r#type: "search",
                    placeholder: "🔍 Search library...",
                    autocomplete: "off",
                    value: "{search_query}",
                    oninput: move |evt| search_query.set(evt.value()),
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
