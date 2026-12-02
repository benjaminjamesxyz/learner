use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/database-internals/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/database-internals/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/database-internals/tutor.md");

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
