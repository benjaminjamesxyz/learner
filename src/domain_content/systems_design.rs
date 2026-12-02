//! Systems Design & Architecture: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/systems-design/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/systems-design/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/systems-design/tutor.md");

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
