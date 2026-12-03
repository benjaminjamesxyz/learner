//! Compilers & Language Internals: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/compilers/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/compilers/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/compilers/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "The Compiler Pipeline",
        desc: "Lexing, parsing, AST lowering, IR passes, codegen — end to end",
        prompt: "How a compiler turns source into assembly: lexing, parsing, AST lowering to IR, optimization passes, and code generation, with a real example traced through every stage.",
        keywords: &["compiler", "pipeline", "ir", "frontend", "backend"],
    },
    TopicCard {
        title: "SSA Form & Dominance",
        desc: "Phi nodes, dominance trees & why SSA unlocks optimizations",
        prompt: "Static single assignment form: phi nodes, dominance frontiers, construction and destruction of SSA, and why optimizations like constant propagation become trivial on SSA.",
        keywords: &["ssa", "dominance", "phi", "static single assignment"],
    },
    TopicCard {
        title: "Register Allocation",
        desc: "Live ranges, linear scan vs graph coloring & spill costs",
        prompt: "Register allocation: live range analysis, interference graphs, graph coloring vs linear scan, spill decisions and their cost, and why debug builds are slow.",
        keywords: &["register allocation", "spill", "graph coloring", "linear scan"],
    },
    TopicCard {
        title: "Inlining & Escape Analysis",
        desc: "Cost models, stack allocation & devirtualization",
        prompt: "How inlining decisions are made: cost models, inline storms, escape analysis turning heap allocations into stack slots, and devirtualization of indirect calls.",
        keywords: &["inlining", "escape analysis", "devirtualization", "optimizer"],
    },
    TopicCard {
        title: "JIT Tiers & Deoptimization",
        desc: "Baseline, optimizing tiers, guards & bailout paths",
        prompt: "How JITs work: interpreter to baseline to optimizing tier transitions, inline caches, speculative guards, and deoptimization when assumptions break, with V8 or JVM examples.",
        keywords: &["jit", "deoptimization", "tiered", "inline cache", "v8", "jvm"],
    },
    TopicCard {
        title: "Bytecode & Instruction Encodings",
        desc: "WebAssembly, JVM bytecode, x86 prefixes — reading wire formats",
        prompt: "Reading binary program representations: WebAssembly module encoding, JVM class file and bytecode layout, and x86 instruction prefixes — decode real bytes by hand.",
        keywords: &["bytecode", "wasm", "webassembly", "encoding", "class file"],
    },
    TopicCard {
        title: "Linking, Symbols & Relocation",
        desc: "Object files, GOT/PLT, static vs dynamic linking costs",
        prompt: "How linking works: object file symbols and sections, relocation entries, GOT and PLT for dynamic linking, static vs dynamic tradeoffs, and why undefined symbol errors happen.",
        keywords: &["linker", "elf", "got", "plt", "relocation", "symbol"],
    },
    TopicCard {
        title: "Garbage Collector Designs",
        desc: "Mark-sweep, compaction, generational hypotheses & barriers",
        prompt: "Garbage collector designs: mark-sweep, mark-compact, copying collectors, generational hypothesis, write barriers, pause times, and when tracing GC beats reference counting.",
        keywords: &["garbage collection", "gc", "mark sweep", "generational", "write barrier"],
    },
];
