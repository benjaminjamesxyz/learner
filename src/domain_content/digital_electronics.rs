//! Digital Electronics: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/digital-electronics/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/digital-electronics/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/digital-electronics/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "From Boolean Algebra to Gates",
        desc: "K-maps, 74HC series, real propagation delays",
        prompt: "Combinational logic design: K-maps, sum-of-products to real 74HC gates, propagation delay budgets (74HC00 vs 74LVC), and fanout limits with datasheet numbers.",
        keywords: &["k-map", "boolean", "combinational", "74hc", "gates"],
    },
    TopicCard {
        title: "Flip-Flops & Timing Budgets",
        desc: "Setup/hold windows, metastability & MTBF math",
        prompt: "Sequential logic timing: setup and hold windows on a 74HC74, what metastability actually does, MTBF math for an unsynchronized crossing, and why faster logic dies younger.",
        keywords: &["flip-flop", "setup", "hold", "metastability", "mtbf"],
    },
    TopicCard {
        title: "FSM Design & Encoding",
        desc: "State tables, one-hot vs binary, synthesis results",
        prompt: "Designing finite state machines: state tables, next-state logic, one-hot vs binary encoding tradeoffs, and how synthesis reports (LUT/FF counts) differ on an iCE40 or Artix-7.",
        keywords: &["fsm", "state machine", "one-hot", "encoding", "synthesis"],
    },
    TopicCard {
        title: "Clock Domain Crossing",
        desc: "2-FF synchronizers, async FIFOs & CDC bugs",
        prompt: "Crossing clock domains safely: 2-flip-flop synchronizers and their MTBF, handshake and async FIFO patterns, gray-code counters, and real CDC bugs that passed simulation.",
        keywords: &["cdc", "clock domain", "synchronizer", "async fifo", "gray code"],
    },
    TopicCard {
        title: "Hazards, Glitches & Debounce",
        desc: "Combinational hazards, switch bounce & filtering",
        prompt: "Glitches in real circuits: combinational hazards and when they matter, switch bounce numbers (1-10 ms), debounce circuits (RC + Schmitt 74HC14, counter-based), and scope-visible examples.",
        keywords: &["hazard", "glitch", "debounce", "bounce", "schmitt"],
    },
    TopicCard {
        title: "Timing Closure & STA",
        desc: "Slack reports, constraints & fixing violations",
        prompt: "Static timing analysis: setup/hold slack from a real timing report, clock constraints in XDC/SDC, why hold violations can't be fixed by slowing the clock, and pipelining to close timing.",
        keywords: &["sta", "timing closure", "slack", "constraints", "fmax"],
    },
    TopicCard {
        title: "The FPGA Flow: Sim to Silicon",
        desc: "iverilog, yosys, nextpnr — open toolchain on real boards",
        prompt: "The open FPGA toolchain end to end: simulating with iverilog and viewing waves in GTKWave, synthesis with yosys, place-and-route with nextpnr, and loading an iCE40 or ECP5 board.",
        keywords: &["fpga", "verilog", "yosys", "nextpnr", "iverilog", "ice40"],
    },
    TopicCard {
        title: "Memory Arrays",
        desc: "6T SRAM cells, DRAM refresh & real timing specs",
        prompt: "How memory arrays work: the 6T SRAM cell, DRAM's leaky capacitor and refresh intervals, address setup timing on a real 62256-style SRAM, and why LUTRAM vs BRAM differ on FPGAs.",
        keywords: &["sram", "dram", "refresh", "6t", "bram", "lutram"],
    },
];
