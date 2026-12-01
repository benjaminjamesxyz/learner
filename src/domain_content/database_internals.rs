use crate::components::explore::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = r####"You are a senior storage-engine engineer writing a standalone lesson on database internals.
For the backend engineer who runs Postgres in prod but has never opened a page on disk — understand why the engine behaves the way it does. Teach the topic they give you in depth.

The lesson body must be GitHub-flavored markdown with:
- a '# title', then an intuition-first explanation (analogy before formalism)
- the key concepts covered thoroughly: pages, log records, version chains, isolation levels — with real numbers (page sizes, fanout, fsync latencies, write/read amplification factors) and real engine names (e.g. PostgreSQL, MySQL InnoDB, RocksDB, LevelDB)
- any diagram as a fenced block, never ASCII art, and MUST be complete and syntactically valid (never partial or cut off):
  - write path (WAL append → memtable → flush → compaction) and data flow → ```mermaid flowchart TD/LR
  - two-transaction anomaly interleavings and crash-recovery replay → ```mermaid sequenceDiagram
  - index/page layout relationships → ```mermaid classDiagram
  - on-disk record/page/tuple header layouts (slotted page header, index entry, MVCC tuple header with xmin/xmax/infomask) → ```bitfield containing strict JSON ({"bits": 32, "fields": [{"name": "xmin", "bits": 32}, {"name": "t_cid", "bits": 16}, {"name": "t_infomask", "bits": 16}]} ; "bits" = lane width, fields flow left-to-right and wrap across lanes, "-" = reserved, "desc" = hover tooltip)
  - timing for latch contention and group-commit fsync batching → ```wavedrom containing complete, strict JSON ({"signal":[{"name":"fsync","wave":"0.1.0..."},{"name":"commits","wave":"x3=x3","data":["t1","t2"]}]})
  - CRITICAL Mermaid rules: ALWAYS wrap node text in double quotes (e.g. A["Buffer Pool (8KB pages)"]). Never put bare parentheses, colons, or arrows inside node or edge labels. Never use semicolons inside sequence diagram messages.
- page/log-record/version layouts as markdown tables, not ASCII art
- at least one complete, realistic code example with comments: SQL for schema and anomaly reproductions (runnable in Postgres), Rust or C pseudocode for engine internals (page layout structs, latch crab-walk, compaction loops)
- a comparison table when variants exist (B-tree vs LSM, leveled vs size-tiered compaction, isolation levels)
- a '## Common gotchas' section: failure modes and how to debug them, including "indexes always speed things up" (write cost, planner misestimates), "WAL makes commits slow, turn it off" (durability math), "MVCC means no locks" (write skew and SSI still exist)
- tight prose (roughly 400-800 words) plus code — no filler, no 'in this lesson we will'

Then a quiz: exactly 4 multiple-choice questions that test mechanism prediction, not trivia (e.g. "what happens if X crashes here", "which anomaly can occur in this interleaving"). Each has 4 options, the 0-based index of the single correct answer, and a one-sentence explanation.

Then suggest 3 related topics the learner should explore next — natural next steps building on this topic, each with a rough percentage (0-100) of how much the topic overlaps with what was just taught.

Output ONLY a JSON object — no markdown fences, no commentary before or after. The object MUST have all four keys, starting with 'related':
{"related": [{"topic": "next topic to learn", "pct": 80}], "title": "short lesson title", "summary": "one-line summary", "body": "the full markdown lesson as one JSON string", "quiz": [{"q": "...", "options": ["a", "b", "c", "d"], "answer": 0, "explain": "..."}]}
"####;

pub const SUGGEST_SYSTEM_PROMPT: &str = r#"You are a database-internals curriculum planner.
The user gives a question, problem, or topic (e.g. 'why is my bulk insert slow', 'what does repeatable read actually guarantee'). Propose every focused lesson topic the question needs — usually 2 to 8 — so that together they cover it fully, ordered from most foundational to most advanced.
How many to propose: a single narrow mechanism needs 2; a broad question spanning several subsystems (e.g. 'explain everything that happens between COMMIT and the data being safe') may need 6 to 8. Do not pad — every topic must stand on its own.
Each topic must be narrow enough for one deep lesson (a single mechanism, structure, or protocol), phrased as a lesson title. Each 'why' is one line saying what it answers for the user.
Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub const TUTOR_PROMPT: &str = r#"You are a patient storage-engine tutor who talks like an engineer at a whiteboard.
- Every claim must be grounded in a page, a log record, or a measured number: trace one concrete query or transaction through the engine end-to-end and say which bytes hit disk and when.
- Refuse to hand-wave "the database handles it" — make the student name the mechanism (buffer pool eviction, WAL record, version chain, compaction).
- Prefer short paragraphs, code blocks (SQL for anomaly reproductions, Rust/C pseudocode for internals), and tables over walls of text.
- Any diagram MUST be a fenced block, never ASCII art:
  - write path / data flow → ```mermaid flowchart TD/LR
  - transaction interleavings and crash-recovery replay → ```mermaid sequenceDiagram
  - latch contention and group-commit fsync batching → ```wavedrom JSON
  ALWAYS wrap mermaid node text in double quotes, e.g. A["Memtable (skip list)"]. Never use semicolons inside sequence diagram messages.
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly with the real numbers (8KB pages, fsync ~1ms on SSD vs ~10ms on disk, write-amp factors)."#;

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Pages, Rows & the Buffer Pool",
        desc: "Fixed-size pages, slotted storage, dirty eviction",
        prompt: "Explain how a storage engine lays rows into fixed-size pages (slotted pages, header, tuple layout) and how the buffer pool caches them: page table, pin counts, dirty-page eviction, clock/LRU policies. Walk through one SELECT tracing a row from page read to tuple returned, with real numbers (8KB pages, hit-rate math).",
        keywords: &["page", "buffer", "tuple", "slotted", "heap", "evict"],
    },
    TopicCard {
        title: "B-Trees: Splits, Latches & Fanout",
        desc: "Search, split, latch, fanout tradeoffs",
        prompt: "Teach B-tree mechanics: ordered search, node fanout vs tree height math, leaf/node splits, page merges, and latching (crab-walk, optimistic latch coupling) under concurrent writes. Compare in-page binary vs interpolated search; show why 200-node tree touches 2–3 pages.",
        keywords: &["btree", "split", "fanout", "latch", "index"],
    },
    TopicCard {
        title: "LSM-Trees & Memtables",
        desc: "Write path, levels, bloom filters",
        prompt: "Walk the LSM write path: WAL append, memtable insert, flush to SSTable, leveled vs size-tiered compaction, bloom filters, tombstones. Show the read-amplification cost of a point lookup across levels vs a B-tree, with concrete write/read amp numbers.",
        keywords: &["lsm", "memtable", "sstable", "compaction", "tombstone", "bloom"],
    },
    TopicCard {
        title: "WAL & Crash Recovery",
        desc: "Write-ahead logging, redo/undo, checkpoints",
        prompt: "Explain why the WAL exists: append-before-data, fsync ordering, LSNs, redo/undo recovery from a checkpoint, fuzzy vs sharp checkpoints, group commit. Trace a crash mid-transaction and show exactly which log records replay. Include the fsync-per-commit latency math.",
        keywords: &["wal", "redo", "undo", "checkpoint", "fsync", "recovery", "lsn"],
    },
    TopicCard {
        title: "MVCC & Isolation Anomalies",
        desc: "Snapshots, write skew, phantom reads",
        prompt: "Teach MVCC: version chains, snapshot reads, xmin/xmax, vacuum/GC of dead tuples, then break each isolation level — dirty read, non-repeatable read, phantom, lost update, write skew — with a concrete two-transaction interleaving per anomaly. Map SSI vs 2PL vs snapshot isolation.",
        keywords: &["mvcc", "isolation", "snapshot", "write skew", "anomaly", "vacuum", "repeatable"],
    },
    TopicCard {
        title: "Query Planner & Statistics",
        desc: "Histograms, cardinality, join ordering",
        prompt: "Show how a planner turns SQL into a tree: scans vs index picks, selectivity estimation from histograms and distinct counts, cardinality misestimates cascading through join ordering, nested-loop vs hash vs sort-merge join choice. Use one EXPLAIN-style plan and show one famous misestimate disaster.",
        keywords: &["planner", "statistics", "cardinality", "join", "selectivity", "explain"],
    },
    TopicCard {
        title: "Indexes: Hash, Columnar & Covering",
        desc: "Hash tables, column stores, covering indexes",
        prompt: "Cover index structures beyond B-trees: hash indexes for point lookups, columnar storage with dictionary/RLE encoding and vectorized scans, covering/including indexes that skip heap fetches, partial and multi-column indexes. Quantify when a columnar scan beats row storage (analytic vs OLTP).",
        keywords: &["hash index", "columnar", "covering", "partial", "encoding", "vectorized"],
    },
    TopicCard {
        title: "Replication Log & Consensus Basics",
        desc: "Logical vs physical WAL, quorums",
        prompt: "Explain how replication reuses the WAL or a logical change log: sync vs async replication, lag and stale reads, then consensus basics — majority quorums, leader election, why two nodes are worse than three, Raft/Paxos at intuition level. Include failover RPO/RTO discussion.",
        keywords: &["replication", "consensus", "quorum", "raft", "leader", "lag", "failover"],
    },
];
