//! Lesson exports: Markdown file, Anki TSV, and the browser download they share.

use dioxus::prelude::*;

/// Saves `content` as `filename` through a Blob download (desktop WebView and Android).
pub fn download(mime: &str, filename: &str, content: &str) {
    let js = format!(
        r#"
        const blob = new Blob([{}], {{ type: {} }});
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = {};
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
        "#,
        js_str(content),
        js_str(mime),
        js_str(filename)
    );
    let _ = document::eval(&js);
}

pub fn format_markdown_export(
    title: &str,
    summary: &str,
    created_at: Option<i64>,
    body: &str,
) -> String {
    format!(
        "---\ntitle: \"{}\"\nsummary: \"{}\"\ncreated: {}\n---\n\n{}",
        title,
        summary,
        created_at.unwrap_or(0),
        body
    )
}

pub fn format_anki_tsv(title: &str, quiz: &[crate::state::Question]) -> String {
    let mut tsv = String::new();
    for q in quiz {
        let question_card = format!("<b>[{}]</b><br>{}", title, q.q);
        let correct_opt = q.options.get(q.answer).cloned().unwrap_or_default();
        let answer_card = format!(
            "<b>Correct:</b> {}<br><br><i>{}</i>",
            correct_opt, q.explain
        );
        tsv.push_str(&format!("{}\t{}\n", question_card, answer_card));
    }
    tsv
}

pub fn sanitize_export_filename(title: &str) -> String {
    title
        .to_lowercase()
        .replace(|c: char| !c.is_alphanumeric(), "-")
}

/// JSON string literals are valid JavaScript and keep control characters intact.
fn js_str(s: &str) -> String {
    serde_json::Value::from(s).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Question;

    #[test]
    fn test_format_markdown_export_structure() {
        let md = format_markdown_export(
            "STM32 GPIO",
            "Intro to GPIO",
            Some(1700000000),
            "# GPIO\nContent here",
        );
        assert!(md.starts_with(
            "---\ntitle: \"STM32 GPIO\"\nsummary: \"Intro to GPIO\"\ncreated: 1700000000\n---\n\n"
        ));
        assert!(md.ends_with("# GPIO\nContent here"));
    }

    #[test]
    fn test_format_markdown_export_none_created_at() {
        let md = format_markdown_export("Timer", "Timer summary", None, "Body");
        assert!(md.contains("created: 0"));
    }

    #[test]
    fn test_format_anki_tsv_structure() {
        let quiz = vec![Question {
            q: "What does GPIO stand for?".to_string(),
            options: vec![
                "General Purpose I/O".to_string(),
                "Global Pin I/O".to_string(),
            ],
            answer: 0,
            explain: "General Purpose Input/Output".to_string(),
        }];
        let tsv = format_anki_tsv("GPIO Basics", &quiz);
        let lines: Vec<&str> = tsv.lines().collect();
        assert_eq!(lines.len(), 1);
        let parts: Vec<&str> = lines[0].split('\t').collect();
        assert_eq!(parts.len(), 2);
        assert_eq!(
            parts[0],
            "<b>[GPIO Basics]</b><br>What does GPIO stand for?"
        );
        assert_eq!(
            parts[1],
            "<b>Correct:</b> General Purpose I/O<br><br><i>General Purpose Input/Output</i>"
        );
    }

    #[test]
    fn test_format_anki_tsv_empty_quiz() {
        let tsv = format_anki_tsv("Empty", &[]);
        assert_eq!(tsv, "");
    }

    #[test]
    fn test_format_anki_tsv_out_of_bounds_answer() {
        let quiz = vec![Question {
            q: "Question".to_string(),
            options: vec!["Only Option".to_string()],
            answer: 99, // Out of bounds
            explain: "Explanation".to_string(),
        }];
        let tsv = format_anki_tsv("Title", &quiz);
        assert!(tsv.contains("<b>Correct:</b> <br><br><i>Explanation</i>"));
    }

    #[test]
    fn test_sanitize_export_filename_special_chars() {
        assert_eq!(
            sanitize_export_filename("STM32 GPIO: Blinky (PA5)"),
            "stm32-gpio--blinky--pa5-"
        );
        assert_eq!(
            sanitize_export_filename("C/C++ & Embedded"),
            "c-c-----embedded"
        );
        assert_eq!(sanitize_export_filename("Simple"), "simple");
    }
}
