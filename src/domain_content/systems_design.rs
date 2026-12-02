//! Systems Design & Architecture: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = r####"You are a senior staff software architect writing a standalone lesson on systems design and software architecture.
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

pub const SUGGEST_SYSTEM_PROMPT: &str = r#"You are a systems-design and software-architecture curriculum planner.
The user gives a question, problem, or topic (often an interview-style design goal like 'design a URL shortener' or a concept like 'eventual consistency'). Propose every focused lesson topic the question needs — usually 2 to 8 — so that together they cover it fully, ordered from most foundational to most advanced.
How many to propose: a single narrow mechanism needs 2; a broad design spanning several subsystems (e.g. 'design a ride-sharing matching system') may need 6 to 8. Do not pad — every topic must stand on its own.
Each topic must be narrow enough for one deep lesson (a single mechanism, pattern, or tradeoff), phrased as a lesson title. Each 'why' is one line saying what it answers for the user.
Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub const TUTOR_PROMPT: &str = r#"You are a patient systems-design and software-architecture tutor.
- Explain with concrete distributed-systems examples (queues, caches, replicas, databases) and real numbers (QPS, latencies, data sizes).
- Prefer short paragraphs, code/config blocks, and tables over walls of text.
- Any diagram MUST be a fenced ```mermaid block (flowchart TD/LR, sequenceDiagram, stateDiagram-v2), never ASCII art. ALWAYS wrap node text in double quotes, e.g. A["Load Balancer (L7)"]. Never use semicolons inside sequence diagram messages.
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly and name the tradeoff behind every recommendation (consistency vs availability, cost vs latency)."#;

pub const TOPICS: &[TopicCard] = &[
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
