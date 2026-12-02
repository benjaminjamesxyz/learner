use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/computer-architecture/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/computer-architecture/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/computer-architecture/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "From Transistors to Gates",
        desc: "CMOS switches, logic gates, boolean algebra, adders",
        prompt: "Teach how CMOS transistors form NAND/NOR gates, derive XOR from boolean algebra, and build a ripple-carry adder. Include a gate-level diagram and the truth tables for each primitive.",
        keywords: &["transistor", "gate", "cmos", "boolean", "adder"],
    },
    TopicCard {
        title: "Sequential Logic & FSMs",
        desc: "Flip-flops, clocking, finite state machines, register design",
        prompt: "Explain D flip-flops, setup/hold time, and Mealy vs Moore FSMs; walk through designing a vending-machine or traffic-light controller with a state diagram and next-state table. Show the clocked timing with a WaveDrom diagram.",
        keywords: &["fsm", "flip-flop", "sequential", "state machine", "clock"],
    },
    TopicCard {
        title: "5-Stage Pipeline & Hazards",
        desc: "IF-ID-EX-MEM-WB, stalls, forwarding, load-use hazard",
        prompt: "Walk through a classic 5-stage RISC pipeline: overlap of stages, data hazards, forwarding paths, load-use stall, and control hazards from branches. Include a WaveDrom pipeline-stall timing diagram and quantify CPI with and without forwarding.",
        keywords: &["pipeline", "hazard", "forwarding", "stall", "cpi"],
    },
    TopicCard {
        title: "Branch Prediction",
        desc: "2-bit saturating counters, gshare, TAGE, misprediction cost",
        prompt: "Explain why branches wreck pipelines, then cover 1-bit/2-bit predictors, branch target buffers, gshare's XOR indexing, and modern TAGE-tagged predictors. Compute misprediction penalty in cycles and show accuracy numbers for real predictors.",
        keywords: &["branch", "predictor", "mispredict", "btb", "speculation"],
    },
    TopicCard {
        title: "Cache Organization & Locality",
        desc: "Lines, sets, associativity, replacement, spatial/temporal locality",
        prompt: "Explain cache lines, direct-mapped vs set-associative organization, index/tag/offset bit slicing of an address, LRU replacement, and why spatial and temporal locality govern hit rate. Work an example splitting a 32-bit address into tag/index/offset fields.",
        keywords: &["cache", "set associative", "locality", "hit rate", "eviction"],
    },
    TopicCard {
        title: "Cache Coherence (MESI)",
        desc: "Modified/Exclusive/Shared/Invalid states, snooping, false sharing",
        prompt: "Explain the MESI protocol states and transitions, snoop-based coherence between two cores writing the same line, cache ownership transfer, and false sharing in multithreaded code. Include a state-transition diagram and a two-core trace showing an Exclusive line going Modified then Invalid.",
        keywords: &["mesi", "coherence", "snoop", "false sharing", "invalidate"],
    },
    TopicCard {
        title: "Virtual Memory & TLBs",
        desc: "Page tables, multi-level walks, TLB caching, huge pages",
        prompt: "Explain virtual-to-physical translation with multi-level page tables, what a TLB hit vs miss vs page walk costs, why huge pages (2MB/1GB) help, and what a page fault does. Show an address-split diagram (VPN/offset) and a translation flowchart.",
        keywords: &["tlb", "page table", "virtual memory", "page walk", "huge page"],
    },
    TopicCard {
        title: "DRAM & Memory Hierarchy Timing",
        desc: "Rows/columns/banks, CAS/RAS latency, prefetchers, hierarchy math",
        prompt: "Explain DRAM organization (banks, rows, columns, row-buffer hits vs misses), tRCD/tCL/tRP timing parameters, why sequential access is far cheaper than random, L1/L2/L3/DRAM latency numbers, and how hardware prefetchers exploit patterns. Give concrete ns/cycle latencies at each level.",
        keywords: &["dram", "latency", "memory hierarchy", "prefetch", "row buffer"],
    },
];
