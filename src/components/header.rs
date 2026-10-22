use dioxus::prelude::*;

#[component]
pub fn Header(
    completed_count: usize,
    total_count: usize,
    on_home: EventHandler<()>,
    on_graph: EventHandler<()>,
    on_playground: EventHandler<()>,
    on_settings: EventHandler<()>,
    #[props(default)]
    on_new_topic: Option<EventHandler<()>>,
) -> Element {
    let pct = if total_count > 0 {
        (completed_count as f64 / total_count as f64) * 100.0
    } else {
        0.0
    };

    rsx! {
        header {
            div {
                class: "brand",
                span { class: "chip-logo", "⌁" }
                h1 { "Embedded Systems Learner" }
                span {
                    style: "font-size: 11px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 4px; padding: 2px 6px; color: var(--accent); margin-left: 4px;",
                    "Tauri → Dioxus"
                }
            }

            div {
                class: "progress-wrap",
                title: "Lessons completed",
                div {
                    class: "progress-bar",
                    div {
                        id: "progress-fill",
                        style: "width: {pct}%;",
                    }
                }
                span {
                    id: "progress-label",
                    class: "progress-label",
                    "{completed_count}/{total_count}"
                }
            }

            button {
                id: "btn-home",
                class: "ghost",
                title: "Back to explore",
                aria_label: "Navigate to home explore screen",
                onclick: move |_| on_home.call(()),
                "⌂ Home"
            }
            button {
                id: "btn-graph",
                class: "ghost",
                title: "Show topic graph",
                aria_label: "Toggle topic relationship graph",
                onclick: move |_| on_graph.call(()),
                "Graph"
            }
            button {
                id: "btn-playground",
                class: "ghost",
                title: "Interactive 32-bit Register & Bitfield Playground",
                aria_label: "Open bitfield playground",
                onclick: move |_| on_playground.call(()),
                "🔢 Bitfield"
            }
            button {
                id: "btn-settings",
                class: "ghost",
                title: "AI settings",
                aria_label: "Open AI settings",
                onclick: move |_| on_settings.call(()),
                "⚙ Settings"
            }
            if let Some(handler) = on_new_topic {
                button {
                    id: "btn-header-new-topic",
                    class: "ghost",
                    title: "New topic",
                    onclick: move |_| handler.call(()),
                    "+ New"
                }
            }
        }
    }
}
