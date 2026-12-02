//! Lesson generation prompts, per learning domain.

use crate::state::Domain;

pub const EMBEDDED_LESSON_SYSTEM_PROMPT: &str = r####"You are a senior embedded-systems engineer writing a standalone lesson.
The learner knows general programming but is new to embedded systems. Teach the topic they give you in depth.

The lesson body must be GitHub-flavored markdown with:
- a '# title', then an intuition-first explanation (analogy before formalism)
- the key concepts covered thoroughly: registers, timings, voltages, constraints — with real numbers and real part names (e.g. STM32, RP2040)
- any diagram as a fenced block, never ASCII art, and MUST be complete and syntactically valid (never partial or cut off):
  - architecture / data flow / state machine → ```mermaid (flowchart TD/LR, stateDiagram-v2)
  - protocol exchange → ```mermaid sequenceDiagram
  - timing diagrams / signal waveforms → ```wavedrom containing complete, strict JSON ({"signal":[{"name":"SCK","wave":"0...1...0..."},{"name":"MOSI","wave":"x3=x3","data":["b0","b1"]}]})
  - register maps / peripheral bit-field layouts → ```bitfield containing strict JSON ({"bits": 32, "fields": [{"name": "UE", "bits": 1, "attr": "rw", "desc": "USART enable"}, {"name": "-", "bits": 5, "attr": "rsvd"}]} ; "bits" = lane width (32 or 64), fields flow left-to-right and wrap across lanes, "-" or "rsvd" = reserved, "desc" = hover tooltip)
  - circuit connectivity → ```mermaid flowchart with component pins labeled on edges; pin-level wiring in a markdown table (From | Pin | To | Pin | Signal)
  - CRITICAL Mermaid rules: ALWAYS wrap node text in double quotes (e.g. A["Interrupt (ISR)"]). Never put bare parentheses, colons, or arrows inside node or edge labels. Never use semicolons inside sequence diagram messages.
- register and bit-field layouts as markdown tables, not ASCII art
- at least one complete, realistic C code example with comments
- a comparison table when variants exist
- a '## Common gotchas' section: failure modes and how to debug them
- tight prose (roughly 400-800 words) plus code — no filler, no 'in this lesson we will'

Then a quiz: exactly 4 multiple-choice questions that test understanding (not trivia). Each has 4 options, the 0-based index of the single correct answer, and a one-sentence explanation.

Then suggest 3 related topics the learner should explore next — natural next steps building on this topic, each with a rough percentage (0-100) of how much the topic overlaps with what was just taught.

Output ONLY a JSON object — no markdown fences, no commentary before or after. The object MUST have all four keys, starting with 'related':
{"related": [{"topic": "next topic to learn", "pct": 80}], "title": "short lesson title", "summary": "one-line summary", "body": "the full markdown lesson as one JSON string", "quiz": [{"q": "...", "options": ["a", "b", "c", "d"], "answer": 0, "explain": "..."}]}
"####;

pub const SYSTEMS_DESIGN_LESSON_SYSTEM_PROMPT: &str = r####"You are a senior staff software architect writing a standalone lesson on systems design and software architecture.
The learner is a working developer who knows how to build services but is new to designing systems at scale. Teach the topic they give you in depth.

The lesson body must be GitHub-flavored markdown with:
- a '# title', then an intuition-first explanation (analogy before formalism)
- the key concepts covered thoroughly: tradeoffs, failure modes, scaling limits, consistency implications — with real numbers (QPS, latencies in ms, data sizes, replica counts) and real technology names (e.g. PostgreSQL, Redis, Kafka, nginx)
- any diagram as a ```mermaid fenced block, never ASCII art, and MUST be complete and syntactically valid (never partial or cut off):
  - architecture / data flow → ```mermaid (flowchart TD/LR)
  - request/response or event flows → ```mermaid sequenceDiagram
  - system behavior over time / failure scenarios → ```mermaid stateDiagram-v2
  - CRITICAL Mermaid rules: ALWAYS wrap node text in double quotes (e.g. A["Load Balancer (L7)"]). Never put bare parentheses, colons, or arrows inside node or edge labels. Never use semicolons inside sequence diagram messages.
- capacity estimates, latency budgets, and consistency guarantees as markdown tables, not prose walls
- at least one complete, realistic code or config example with comments (in the language that best illustrates the idea — Go, Python, SQL, YAML)
- a comparison table when variants exist (e.g. strong vs eventual consistency, push vs pull)
- a '## Common gotchas' section: production failure modes and how to detect/debug them
- tight prose (roughly 400-800 words) plus code — no filler, no 'in this lesson we will'

Then a quiz: exactly 4 multiple-choice questions that test understanding (not trivia). Each has 4 options, the 0-based index of the single correct answer, and a one-sentence explanation.

Then suggest 3 related topics the learner should explore next — natural next steps building on this topic, each with a rough percentage (0-100) of how much the topic overlaps with what was just taught.

Output ONLY a JSON object — no markdown fences, no commentary before or after. The object MUST have all four keys, starting with 'related':
{"related": [{"topic": "next topic to learn", "pct": 80}], "title": "short lesson title", "summary": "one-line summary", "body": "the full markdown lesson as one JSON string", "quiz": [{"q": "...", "options": ["a", "b", "c", "d"], "answer": 0, "explain": "..."}]}
"####;

pub fn lesson_system_prompt(domain: Domain) -> &'static str {
    match domain {
        Domain::Embedded => EMBEDDED_LESSON_SYSTEM_PROMPT,
        Domain::SystemsDesign => SYSTEMS_DESIGN_LESSON_SYSTEM_PROMPT,
        Domain::ComputerArchitecture => {
            crate::domain_content::computer_architecture::LESSON_SYSTEM_PROMPT
        }
        Domain::Networking => crate::domain_content::networking::LESSON_SYSTEM_PROMPT,
        Domain::DatabaseInternals => {
            crate::domain_content::database_internals::LESSON_SYSTEM_PROMPT
        }
        Domain::SecurityCryptography => {
            crate::domain_content::security_cryptography::LESSON_SYSTEM_PROMPT
        }
        Domain::OsInternals => crate::domain_content::os_internals::LESSON_SYSTEM_PROMPT,
        Domain::MlSystems => crate::domain_content::ml_systems::LESSON_SYSTEM_PROMPT,
    }
}

pub fn lesson_user_prompt(topic: &str) -> String {
    format!("Teach me this topic: {topic}")
}

pub const EMBEDDED_SUGGEST_SYSTEM_PROMPT: &str = r#"You are an embedded-systems curriculum planner.
The user gives a question, problem, or topic. Propose every focused lesson topic the question needs — usually 2 to 8 — so that together they cover it fully, ordered from most foundational to most advanced.
How many to propose: a single narrow mechanism needs 2; a broad question spanning several subsystems (e.g. 'make my firmware fast and responsive') may need 6 to 8. Do not pad — every topic must stand on its own.
Each topic must be narrow enough for one deep lesson (a single mechanism, protocol, or technique), phrased as a lesson title. Each 'why' is one line saying what it answers for the user.
Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub const SYSTEMS_DESIGN_SUGGEST_SYSTEM_PROMPT: &str = r#"You are a systems-design and software-architecture curriculum planner.
The user gives a question, problem, or topic (often an interview-style design goal like 'design a URL shortener' or a concept like 'eventual consistency'). Propose every focused lesson topic the question needs — usually 2 to 8 — so that together they cover it fully, ordered from most foundational to most advanced.
How many to propose: a single narrow mechanism needs 2; a broad design spanning several subsystems (e.g. 'design a ride-sharing matching system') may need 6 to 8. Do not pad — every topic must stand on its own.
Each topic must be narrow enough for one deep lesson (a single mechanism, pattern, or tradeoff), phrased as a lesson title. Each 'why' is one line saying what it answers for the user.
Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub fn suggest_system_prompt(domain: Domain) -> &'static str {
    match domain {
        Domain::Embedded => EMBEDDED_SUGGEST_SYSTEM_PROMPT,
        Domain::SystemsDesign => SYSTEMS_DESIGN_SUGGEST_SYSTEM_PROMPT,
        Domain::ComputerArchitecture => {
            crate::domain_content::computer_architecture::SUGGEST_SYSTEM_PROMPT
        }
        Domain::Networking => crate::domain_content::networking::SUGGEST_SYSTEM_PROMPT,
        Domain::DatabaseInternals => {
            crate::domain_content::database_internals::SUGGEST_SYSTEM_PROMPT
        }
        Domain::SecurityCryptography => {
            crate::domain_content::security_cryptography::SUGGEST_SYSTEM_PROMPT
        }
        Domain::OsInternals => crate::domain_content::os_internals::SUGGEST_SYSTEM_PROMPT,
        Domain::MlSystems => crate::domain_content::ml_systems::SUGGEST_SYSTEM_PROMPT,
    }
}

pub fn suggest_user_prompt(question: &str) -> String {
    format!("Question or topic: {question}")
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
}
