use crate::components::Dialog;
use crate::state::LessonMeta;
use dioxus::prelude::*;
use std::collections::{HashMap, HashSet};

fn word_vec(text: &str) -> HashMap<String, u32> {
    let stopwords: HashSet<&'static str> = [
        "the", "and", "for", "are", "but", "not", "you", "all", "can", "was", "one", "our", "out",
        "get", "has", "him", "his", "how", "its", "new", "now", "old", "see", "two", "way", "who",
        "did", "that", "this", "with", "from", "they", "have", "will", "your", "what", "when",
        "which", "their", "there", "these", "those", "about", "would", "been", "also", "into",
        "than", "them", "then", "like", "some", "more", "only", "over", "such", "most", "each",
        "very", "used", "using", "because", "while", "where", "after", "before", "between", "both",
        "should", "could", "does", "done", "make", "made", "just", "common", "often", "need",
        "needs",
    ]
    .iter()
    .copied()
    .collect();

    let mut map = HashMap::new();
    let lower = text.to_lowercase();
    for word in lower.split(|c: char| !c.is_alphanumeric() && c != '+' && c != '-') {
        if word.len() >= 3 && !stopwords.contains(word) {
            *map.entry(word.to_string()).or_insert(0) += 1;
        }
    }
    map
}

fn cosine_pct(a: &HashMap<String, u32>, b: &HashMap<String, u32>) -> u32 {
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;

    for (k, &va) in a {
        na += (va as f64) * (va as f64);
        if let Some(&vb) = b.get(k) {
            dot += (va as f64) * (vb as f64);
        }
    }
    for &vb in b.values() {
        nb += (vb as f64) * (vb as f64);
    }
    if na == 0.0 || nb == 0.0 {
        return 0;
    }
    ((dot / (na.sqrt() * nb.sqrt())) * 100.0).round() as u32
}

pub fn compute_radius(count: usize) -> f64 {
    (130.0 + (count as f64) * 16.0).min(280.0)
}

#[cfg(test)]
pub fn compute_node_coordinates(count: usize, cx: f64, cy: f64) -> Vec<(f64, f64)> {
    if count == 0 {
        return Vec::new();
    }
    let r = compute_radius(count);
    let mut coords = Vec::with_capacity(count);
    for i in 0..count {
        let a =
            -std::f64::consts::FRAC_PI_2 + (i as f64 * 2.0 * std::f64::consts::PI) / (count as f64);
        coords.push((cx + r * a.cos(), cy + r * a.sin()));
    }
    coords
}

struct NodePos {
    id: String,
    title: String,
    x: f64,
    y: f64,
    is_done: bool,
    below: bool,
}

struct EdgeInfo {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    mx: f64,
    my: f64,
    pct: u32,
    opacity: f64,
    stroke_width: f64,
}

fn close_dialog(mut open: Signal<bool>, on_close: Option<EventHandler<()>>) {
    open.set(false);
    if let Some(h) = &on_close {
        h.call(());
    }
}

#[component]
pub fn TopicGraph(
    open: Signal<bool>,
    lessons: Signal<Vec<LessonMeta>>,
    completed: Signal<Vec<String>>,
    on_select_lesson: EventHandler<String>,
    #[props(default)] on_close: Option<EventHandler<()>>,
) -> Element {
    if !*open.read() {
        return rsx! {};
    }

    let all_lessons = lessons.read().clone();
    let completed_ids = completed.read().clone();

    let w = 1000.0f64;
    let h = 700.0f64;
    let cx = w / 2.0;
    let cy = h / 2.0;
    let count = all_lessons.len();

    let (nodes, edges) = if count > 0 {
        let r = compute_radius(count);
        let vecs: Vec<HashMap<String, u32>> = all_lessons
            .iter()
            .map(|l| word_vec(&format!("{} {}", l.title, l.summary)))
            .collect();

        let mut computed_nodes = Vec::new();
        for (i, l) in all_lessons.iter().enumerate() {
            let a = -std::f64::consts::FRAC_PI_2
                + (i as f64 * 2.0 * std::f64::consts::PI) / (count as f64);
            let x = cx + r * a.cos();
            let y = cy + r * a.sin();
            let is_done = completed_ids.contains(&l.id);
            let title = if l.title.chars().count() > 30 {
                format!("{}…", l.title.chars().take(29).collect::<String>())
            } else {
                l.title.clone()
            };
            computed_nodes.push(NodePos {
                id: l.id.clone(),
                title,
                x,
                y,
                is_done,
                below: y > cy,
            });
        }

        let mut computed_edges = Vec::new();
        for i in 0..count {
            for j in (i + 1)..count {
                let pct = cosine_pct(&vecs[i], &vecs[j]);
                if pct >= 10 {
                    let a = &computed_nodes[i];
                    let b = &computed_nodes[j];
                    let opacity = (0.12 + (pct as f64) / 180.0).min(0.9);
                    let stroke_width = (1.0 + (pct as f64) / 22.0).min(5.0);
                    computed_edges.push(EdgeInfo {
                        x1: a.x,
                        y1: a.y,
                        x2: b.x,
                        y2: b.y,
                        mx: (a.x + b.x) / 2.0,
                        my: (a.y + b.y) / 2.0 - 3.0,
                        pct,
                        opacity,
                        stroke_width,
                    });
                }
            }
        }

        (computed_nodes, computed_edges)
    } else {
        (Vec::new(), Vec::new())
    };

    rsx! {
        Dialog {
            id: "graph-dialog",
            style: "width: 1060px; max-width: 95vw; height: 780px; max-height: 92vh; display: flex; flex-direction: column; padding: 20px 24px;",
            on_close: move |_| close_dialog(open, on_close),
            div {
                style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--border); padding-bottom: 12px; margin-bottom: 8px;",
                div {
                    class: "brand",
                    span { class: "chip-logo", "🕸" }
                    h3 { style: "margin: 0; font-size: 16px;", "Topic Knowledge Graph" }
                    span { style: "font-size: 12px; color: var(--muted); margin-left: 8px;", "({all_lessons.len()} lessons)" }
                }
                button {
                    r#type: "button",
                    id: "btn-close-graph",
                    class: "ghost",
                    aria_label: "Close graph",
                    onclick: move |_| close_dialog(open, on_close),
                    "✕"
                }
            }

            if count == 0 {
                p {
                    class: "hint",
                    style: "text-align: center; margin-top: 64px;",
                    "Generate lessons first — the graph maps how they relate."
                }
            } else {
                div {
                    id: "graph-view",
                    style: "flex: 1; width: 100%; height: 100%; overflow: hidden; display: flex; align-items: center; justify-content: center;",
                    svg {
                        view_box: "0 0 1000 700",
                        style: "width: 100%; height: 100%; user-select: none;",

                        // Edges (similarity lines)
                        for edge in edges.iter() {
                            line {
                                x1: "{edge.x1}",
                                y1: "{edge.y1}",
                                x2: "{edge.x2}",
                                y2: "{edge.y2}",
                                stroke: "var(--accent)",
                                stroke_opacity: "{edge.opacity}",
                                stroke_width: "{edge.stroke_width}",
                            }
                            text {
                                x: "{edge.mx}",
                                y: "{edge.my}",
                                fill: "var(--muted)",
                                font_size: "11",
                                text_anchor: "middle",
                                "{edge.pct}%"
                            }
                        }

                        // Nodes (lesson circles and titles)
                        for node in nodes.iter() {
                            {
                                let node_id = node.id.clone();
                                let stroke_color = if node.is_done { "var(--success)" } else { "var(--accent)" };
                                let text_y = if node.below { node.y + 32.0 } else { node.y - 20.0 };
                                rsx! {
                                    g {
                                        key: "{node.id}",
                                        class: "graph-node",
                                        style: "cursor: pointer;",
                                        onclick: move |_| {
                                            let id = node_id.clone();
                                            close_dialog(open, on_close);
                                            on_select_lesson.call(id);
                                        },
                                        circle {
                                            cx: "{node.x}",
                                            cy: "{node.y}",
                                            r: "13",
                                            fill: "var(--surface-2)",
                                            stroke: "{stroke_color}",
                                            stroke_width: "2",
                                        }
                                        text {
                                            x: "{node.x}",
                                            y: "{text_y}",
                                            fill: "var(--fg)",
                                            font_size: "13",
                                            text_anchor: "middle",
                                            "{node.title}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_similarity_identical() {
        let a = word_vec("stm32 gpio timer interrupts uart");
        let b = word_vec("stm32 gpio timer interrupts uart");
        let pct = cosine_pct(&a, &b);
        assert_eq!(pct, 100);
    }

    #[test]
    fn test_similarity_disjoint() {
        let a = word_vec("dma memory stream buffer");
        let b = word_vec("bluetooth zigbee wireless rf");
        let pct = cosine_pct(&a, &b);
        assert_eq!(pct, 0);
    }

    #[test]
    fn test_similarity_bounds_exhaustive() {
        let test_cases = [
            ("stm32 gpio uart timer spi dma", "stm32 gpio uart i2c can"),
            (
                "c++ embedded firmware register volatile",
                "c++ template metaprogramming inline",
            ),
            (
                "arm cortex-m4 nvic systick rtos",
                "rtos task queue semaphore mutex",
            ),
            (
                "flash eeprom memory-mapped io bus",
                "bus fault hardfault usagefault memmanage",
            ),
            (
                "adc dac dma sampling buffer",
                "sampling timer pwm capture compare",
            ),
        ];

        for (text_a, text_b) in test_cases {
            let a = word_vec(text_a);
            let b = word_vec(text_b);
            let pct = cosine_pct(&a, &b);
            assert!(
                pct <= 100,
                "Cosine percentage {} exceeded 100 for texts: '{}' vs '{}'",
                pct,
                text_a,
                text_b
            );
            assert!(
                pct > 0,
                "Expected non-zero similarity for overlapping texts"
            );
        }
    }

    #[test]
    fn test_similarity_empty_and_stopwords() {
        let empty = word_vec("");
        let stopwords = word_vec("the and for with from that this");
        assert!(empty.is_empty());
        assert!(
            stopwords.is_empty(),
            "Stopwords should be filtered out entirely"
        );

        let a = word_vec("stm32");
        assert_eq!(cosine_pct(&empty, &a), 0);
        assert_eq!(cosine_pct(&stopwords, &a), 0);
    }

    #[test]
    fn test_tokenization_special_cases() {
        let map = word_vec("C++ programming with I2C and SPI-bus on Cortex-M4");
        assert!(
            map.contains_key("c++"),
            "c++ should be preserved as 3-char token"
        );
        assert!(map.contains_key("i2c"), "i2c should be preserved");
        assert!(
            map.contains_key("spi-bus"),
            "hyphenated token spi-bus should be preserved"
        );
        assert!(
            map.contains_key("cortex-m4"),
            "cortex-m4 should be preserved"
        );
        assert!(!map.contains_key("and"), "Stopword 'and' should be removed");
        assert!(
            !map.contains_key("on"),
            "Short token 'on' (<3 chars) should be removed"
        );
    }

    #[test]
    fn test_circular_layout_radius() {
        assert_eq!(compute_radius(0), 130.0);
        assert_eq!(compute_radius(1), 146.0);
        assert_eq!(compute_radius(5), 210.0);
        assert_eq!(compute_radius(9), 274.0);
        assert_eq!(compute_radius(10), 280.0); // Clamped to 280.0
        assert_eq!(compute_radius(50), 280.0); // Clamped to 280.0
    }

    #[test]
    fn test_circular_layout_bounds_and_spacing() {
        let cx = 500.0;
        let cy = 350.0;

        for count in 1..=30 {
            let coords = compute_node_coordinates(count, cx, cy);
            assert_eq!(coords.len(), count);

            // Every node must be strictly inside the 1000x700 canvas with padding
            for (x, y) in &coords {
                assert!(
                    *x >= 200.0 && *x <= 800.0,
                    "x coordinate {} out of bounds for count {}",
                    x,
                    count
                );
                assert!(
                    *y >= 60.0 && *y <= 640.0,
                    "y coordinate {} out of bounds for count {}",
                    y,
                    count
                );
            }

            // Node spacing check: for count >= 2, adjacent nodes must maintain separation
            if count >= 2 {
                for i in 0..count {
                    let next = (i + 1) % count;
                    let dx = coords[next].0 - coords[i].0;
                    let dy = coords[next].1 - coords[i].1;
                    let dist = (dx * dx + dy * dy).sqrt();
                    assert!(
                        dist > 30.0 || count > 25,
                        "Node spacing {} too close for count {}",
                        dist,
                        count
                    );
                }
            }
        }
    }

    #[test]
    fn test_single_node_layout() {
        let coords = compute_node_coordinates(1, 500.0, 350.0);
        assert_eq!(coords.len(), 1);
        // At -pi/2, cos is ~0, sin is -1 -> top center
        assert!((coords[0].0 - 500.0).abs() < 1e-6);
        assert!((coords[0].1 - (350.0 - 146.0)).abs() < 1e-6);
    }
}
