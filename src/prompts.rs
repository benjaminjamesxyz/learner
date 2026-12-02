//! Lesson generation prompts, per learning domain.

use crate::state::Domain;

pub fn lesson_system_prompt(domain: Domain) -> &'static str {
    domain.def().lesson_prompt
}

/// Every prompt lives as a text file under `prompts/` and is embedded at compile time.
pub fn lesson_user_prompt(topic: &str) -> String {
    include_str!("../prompts/lesson_user.md")
        .trim_end()
        .replace("{topic}", topic)
}

pub fn suggest_system_prompt(domain: Domain) -> &'static str {
    domain.def().suggest_prompt
}

pub fn suggest_user_prompt(question: &str) -> String {
    include_str!("../prompts/suggest_user.md")
        .trim_end()
        .replace("{question}", question)
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicSuggestion {
    pub topic: String,
    #[serde(default)]
    pub why: String,
}

/// Robustly extracts the suggestions array from an AI response.
/// Reuses the same sanitization tier as lesson parsing.
pub fn parse_suggestions(raw: &str) -> Result<Vec<TopicSuggestion>, String> {
    let sanitized = crate::lesson_parse::extract_and_sanitize_json(raw)?;

    let parse = |s: &str| -> Option<serde_json::Value> {
        serde_json::from_str::<serde_json::Value>(s)
            .ok()
            .or_else(|| {
                let fixed = crate::lesson_parse::clean_trailing_commas_pub(s);
                serde_json::from_str(&fixed).ok()
            })
    };

    let val = parse(&sanitized)
        .ok_or_else(|| "no JSON object found in suggestions response".to_string())?;

    let arr = val["suggestions"]
        .as_array()
        .ok_or_else(|| "missing 'suggestions' array".to_string())?;

    let mut out = Vec::new();
    for s in arr {
        let topic = s["topic"].as_str().unwrap_or("").trim().to_string();
        let why = s["why"].as_str().unwrap_or("").trim().to_string();
        if !topic.is_empty() {
            out.push(TopicSuggestion { topic, why });
        }
    }
    if out.is_empty() {
        return Err("suggestions array was empty".to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_suggestions_valid() {
        let raw = r#"{"suggestions":[{"topic":"GPIO Basics","why":"Start here"},{"topic":"NVIC Priorities","why":"Preemption"}]}"#;
        let out = parse_suggestions(raw).unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].topic, "GPIO Basics");
        assert_eq!(out[1].why, "Preemption");
    }

    #[test]
    fn test_parse_suggestions_with_preamble_and_fences() {
        let raw = "Here are 3 lessons:\n```json\n{\"suggestions\":[{\"topic\":\"SPI\",\"why\":\"serial bus\"}]}\n```\nEnjoy!";
        let out = parse_suggestions(raw).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].topic, "SPI");
    }

    #[test]
    fn test_parse_suggestions_skips_empty_topics() {
        let raw = r#"{"suggestions":[{"topic":"","why":"x"},{"topic":"Real","why":"y"}]}"#;
        let out = parse_suggestions(raw).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].topic, "Real");
    }

    #[test]
    fn test_parse_suggestions_rejects_missing_array() {
        assert!(parse_suggestions("no json here at all").is_err());
        assert!(parse_suggestions(r#"{"wrong": []}"#).is_err());
    }

    #[test]
    fn user_prompt_templates_render_as_before() {
        assert_eq!(lesson_user_prompt("SPI"), "Teach me this topic: SPI");
        assert_eq!(
            suggest_user_prompt("Why DMA?"),
            "Question or topic: Why DMA?"
        );
    }
}
