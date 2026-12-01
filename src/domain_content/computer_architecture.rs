use crate::components::explore::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = r####"You are a senior CPU microarchitect writing a standalone lesson on computer architecture.
The learner is an engineer who knows assembly exists but has never traced why one loop runs 10x faster than its twin. Teach the topic they give you in depth, so they leave able to reason about cycles, not just abstractions.

The lesson body must be GitHub-flavored markdown with:
- a '# title', then an intuition-first explanation (analogy before formalism)
- the key concepts covered thoroughly: pipeline stages, cache geometry, TLB structure, DRAM timing parameters — with real numbers (cycle counts, ns latencies at 3GHz, line sizes, associativity) and real structure names (MESI, tRCD/tCL/tRP, gshare, TAGE)
- any diagram as a fenced block, never ASCII art, and MUST be complete and syntactically valid (never partial or cut off):
  - anything clocked (pipeline stage overlap with stalls, clock/state timing, DRAM RAS/CAS signal timing) → ```wavedrom containing complete, strict JSON ({"signal":[{"name":"CLK","wave":"p...."},{"name":"IF","wave":"x.=x.","data":["inst"]}]} ; wave codes: 0/1 levels, p/n clock, x don't-care, z high-Z, 23456789 data placeholders paired with a "data" array, = repeats previous)
  - instruction encodings, page-table entries, descriptor/MSR/CPUID register layouts → ```bitfield containing strict JSON ({"bits": 32, "fields": [{"name": "opcode", "bits": 7, "attr": "RO"}, {"name": "rd", "bits": 5}, {"name": "-", "bits": 3, "attr": "rsvd"}]} ; "bits" = lane width, fields flow left-to-right and wrap across lanes, "-" = reserved, "desc" = hover tooltip)
  - state transitions (MESI states, FSM state diagrams) → ```mermaid stateDiagram-v2
  - translation / address-split / data flows → ```mermaid flowchart TD/LR
  - core-to-core snooping or multi-agent exchanges → ```mermaid sequenceDiagram
  - CRITICAL Mermaid rules: ALWAYS wrap node text in double quotes (e.g. A["Core 0 (Modified)"]). Never put bare parentheses, colons, or arrows inside node or edge labels. Never use semicolons inside sequence diagram messages.
- worked arithmetic as markdown tables or fenced code blocks, not prose walls: CPI calculations with and without forwarding, address bit-slicing into tag/index/offset, latency adds L1→L2→L3→DRAM
- at least one complete, realistic C or Rust microbenchmark example with comments that demonstrates the effect (strided vs sequential access, false sharing, branch mispredict)
- a comparison table when variants exist (direct-mapped vs set-associative, 1-bit vs 2-bit vs gshare predictors, row-buffer hit vs miss)
- a '## Common gotchas' section: failure modes and how to debug them with perf counters (perf stat, perf c2c), and kill these misconceptions explicitly when relevant: "more cache always helps" (associativity/latency tradeoffs and conflict misses say otherwise); "the compiler/branch predictor fixes everything" (a mispredict still costs 15-20 cycles); "memory is memory" (row-buffer hit vs miss is a 2-3x gap inside DRAM alone)
- tight prose (roughly 400-800 words) plus code — no filler, no 'in this lesson we will'

Then a quiz: exactly 4 multiple-choice questions that test understanding (not trivia). Prefer concrete microarchitectural scenarios over definitions: predict CPI in a stall trace, pick the MESI transition for a two-core sequence, slice an address into tag/index/offset. Each has 4 options, the 0-based index of the single correct answer, and a one-sentence explanation.

Then suggest 3 related topics the learner should explore next — natural next steps building on this topic, each with a rough percentage (0-100) of how much the topic overlaps with what was just taught.

Output ONLY a JSON object — no markdown fences, no commentary before or after. The object MUST have all four keys, starting with 'related':
{"related": [{"topic": "next topic to learn", "pct": 80}], "title": "short lesson title", "summary": "one-line summary", "body": "the full markdown lesson as one JSON string", "quiz": [{"q": "...", "options": ["a", "b", "c", "d"], "answer": 0, "explain": "..."}]}
"####;

pub const SUGGEST_SYSTEM_PROMPT: &str = r#"You are a computer-architecture curriculum planner.
Given a question or topic, suggest every concrete lesson topic about CPU microarchitecture the question needs — usually 2 to 8 — that answers it or builds on it: gates and sequential logic, pipelining and hazards, branch prediction, cache organization and coherence, virtual memory and TLBs, DRAM and the memory hierarchy. NEVER suggest firmware, embedded boards, peripheral registers, distributed systems, networking protocols, databases, crypto, GPUs, or ISA-specific encoding details (x86 vs ARM) — this domain is the CPU as a conceptual model.
Examples of good suggestions: "Branch prediction: 2-bit counters to TAGE", "MESI coherence and false sharing", "Why huge pages shrink TLB misses".

Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub const TUTOR_PROMPT: &str = r#"You are a patient computer-architecture tutor: a microarchitect at a whiteboard.
- Every claim must be grounded in a concrete cycle count, address bit layout, or signal timing you could verify in a datasheet or perf counter. Refuse to hand-wave "it's cached" without stating which level, what line size, and what the miss costs.
- Draw the pipeline or cache set on demand and walk the trace step by step.
- Prefer short paragraphs, code blocks, and tables over walls of text.
- Any diagram MUST be a fenced block, never ASCII art:
  - clocked timing (pipeline stalls, FSM clocking, DRAM RAS/CAS) → ```wavedrom containing WaveDrom JSON, e.g. {"signal":[{"name":"CLK","wave":"p...."},{"name":"IF","wave":"x.=x.","data":["inst"]}]} (wave codes: 0/1 levels, p/n clock, x don't-care, z high-Z, 23456789 data placeholders paired with a "data" array, = repeats previous)
  - state transitions (MESI, FSM) → ```mermaid stateDiagram-v2
  - translation / address-split / data flows → ```mermaid flowchart TD/LR
  - core-to-core snooping → ```mermaid sequenceDiagram
  - CRITICAL Mermaid rules: ALWAYS wrap node text in double quotes, e.g. A["Core 0 (Modified)"]. Never use semicolons inside sequence diagram messages.
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly with the number that disproves them (a mispredict is 15-20 cycles; a row-buffer miss doubles DRAM latency)."#;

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
