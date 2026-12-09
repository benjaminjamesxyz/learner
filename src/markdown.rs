use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};

/// Parses markdown into HTML with pulldown-cmark.
/// GitHub-flavored markdown is supported (tables, footnotes, strikethrough, tasklists).
/// Code blocks with language "wavedrom" or "mermaid" are converted into
/// <div class="language-wavedrom">...</div> and <div class="language-mermaid">...</div> wrappers.
/// Inline $...$ and block $$...$$ KaTeX formulas are preserved intact for client-side auto-render.
/// Lesson bodies open with an H1 repeating the title the header already shows.
pub fn strip_leading_h1(md: &str) -> &str {
    let trimmed = md.trim_start();
    if let Some(rest) = trimmed.strip_prefix("# ") {
        match rest.find('\n') {
            Some(i) => rest[i + 1..].trim_start_matches('\n'),
            None => "",
        }
    } else {
        md
    }
}

pub fn render_markdown(md: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(md, options);

    let mut custom_events = Vec::new();
    let mut in_custom_block: Option<String> = None;
    let mut custom_block_text = String::new();

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                let l = lang.trim().to_lowercase();
                if l == "wavedrom" || l == "waveform" || l == "wave" || l == "timing" {
                    in_custom_block = Some("wavedrom".to_string());
                    custom_block_text.clear();
                } else if matches!(
                    l.as_str(),
                    "bitfield" | "bit-field" | "register" | "reg" | "packet" | "header" | "layout"
                ) {
                    in_custom_block = Some("bitfield".to_string());
                    custom_block_text.clear();
                } else if l == "mermaid" {
                    in_custom_block = Some("mermaid".to_string());
                    custom_block_text.clear();
                } else if matches!(l.as_str(), "circuit" | "schematic" | "circ") {
                    in_custom_block = Some("circuit".to_string());
                    custom_block_text.clear();
                } else {
                    custom_events.push(Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))));
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(lang) = in_custom_block.take() {
                    let escaped_text = html_escape(&custom_block_text);
                    let html_chunk = format!(
                        r#"<div class="language-{}"><pre><code class="language-{}">{}</code></pre></div>"#,
                        lang, lang, escaped_text
                    );
                    custom_events.push(Event::Html(CowStr::Boxed(html_chunk.into_boxed_str())));
                    custom_block_text.clear();
                } else {
                    custom_events.push(event);
                }
            }
            Event::Text(text) => {
                if in_custom_block.is_some() {
                    custom_block_text.push_str(&text);
                } else {
                    custom_events.push(Event::Text(text));
                }
            }
            other => {
                custom_events.push(other);
            }
        }
    }

    let mut html_output = String::new();
    html::push_html(&mut html_output, custom_events.into_iter());
    html_output
}

fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_markdown_basic() {
        let md = "# Title\n\nHello **world**!";
        let html = render_markdown(md);
        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<strong>world</strong>"));
    }

    #[test]
    fn test_render_bitfield_aliases() {
        let md = "```packet\n{reg: [{bits: 4, name: 'ver'}]}\n```";
        let html = render_markdown(md);
        assert!(html
            .contains(r#"<div class="language-bitfield"><pre><code class="language-bitfield">"#));
        // wavedrom timing aliases must NOT be captured by the bitfield route
        let md2 = "```timing\n{signal: []}\n```";
        let html2 = render_markdown(md2);
        assert!(html2.contains("language-wavedrom"));
        assert!(!html2.contains("language-bitfield"));
    }

    #[test]
    fn test_render_mermaid_and_wavedrom() {
        let md = "```mermaid\ngraph TD;\nA-->B;\n```\n\n```wavedrom\n{signal: []}\n```";
        let html = render_markdown(md);
        assert!(html.contains(
            r#"<div class="language-mermaid"><pre><code class="language-mermaid">graph TD;"#
        ));
        assert!(html.contains(
            r#"<div class="language-wavedrom"><pre><code class="language-wavedrom">{signal: []}"#
        ));
    }

    #[test]
    fn test_render_circuit_routing() {
        let md = "```circuit\n{\"parts\":[{\"t\":\"battery\",\"dir\":\"down\"}]}\n```";
        let html = render_markdown(md);
        assert!(
            html.contains(r#"<div class="language-circuit"><pre><code class="language-circuit">"#)
        );
        let md2 = "```schematic\n{\"parts\":[]}\n```";
        let html2 = render_markdown(md2);
        assert!(html2.contains("language-circuit"));
        assert!(!html2.contains("language-schematic"));
    }

    #[test]
    fn test_katex_delimiters_intact() {
        let md = "Formula: $E = mc^2$ and block:\n\n$$V = IR$$";
        let html = render_markdown(md);
        assert!(html.contains("$E = mc^2$"));
        assert!(html.contains("$$V = IR$$"));
    }

    #[test]
    fn test_all_diagram_block_kinds() {
        let md = "```timing\n{\"signal\": []}\n```\n\n```wave\n{\"signal\": []}\n```\n\n```waveform\n{\"signal\": []}\n```";
        let html = render_markdown(md);
        assert!(html.contains(r#"<div class="language-wavedrom"><pre><code class="language-wavedrom">{&quot;signal&quot;: []}"#));
    }
}
