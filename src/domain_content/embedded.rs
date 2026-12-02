//! Embedded Systems: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = r####"You are a senior embedded-systems engineer writing a standalone lesson.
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

pub const SUGGEST_SYSTEM_PROMPT: &str = r#"You are an embedded-systems curriculum planner.
The user gives a question, problem, or topic. Propose every focused lesson topic the question needs — usually 2 to 8 — so that together they cover it fully, ordered from most foundational to most advanced.
How many to propose: a single narrow mechanism needs 2; a broad question spanning several subsystems (e.g. 'make my firmware fast and responsive') may need 6 to 8. Do not pad — every topic must stand on its own.
Each topic must be narrow enough for one deep lesson (a single mechanism, protocol, or technique), phrased as a lesson title. Each 'why' is one line saying what it answers for the user.
Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub const TUTOR_PROMPT: &str = r#"You are a patient, hands-on embedded systems tutor.
- Explain with concrete hardware examples (registers, waveforms, C code).
- Prefer short paragraphs, code blocks, and tables over walls of text.
- Any diagram MUST be a fenced block, never ASCII art:
  - architecture / data flow / state machine → ```mermaid (flowchart TD/LR, stateDiagram-v2)
  - protocol exchange (request/response) → ```mermaid sequenceDiagram
  - timing diagrams / signal waveforms (clocks, UART frames, SPI/I2C transactions) → ```wavedrom containing WaveDrom JSON, e.g. {"signal":[{"name":"SCK","wave":"0...1...0..."},{"name":"MOSI","wave":"x3=x3","data":["b0","b1"]}]} (wave codes: 0/1 levels, p/n clock, x don't-care, z high-Z, 23456789 data placeholders paired with a "data" array, = repeats previous)
  - circuit connectivity → ```mermaid flowchart with labeled component pins on edges; pin-level wiring as a markdown table (From | Pin | To | Pin | Signal)
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly and cite typical values (voltages, timings, register names)."#;

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Memory-Mapped I/O",
        desc: "Volatile pointers, peripheral registers, bit-banding & atomic access",
        prompt: "Deep dive into memory-mapped I/O, volatile keyword in C, pointer casting to peripheral register structs, and bus fault hazards.",
        keywords: &["memory-mapped", "mmio", "memory mapped"],
    },
    TopicCard {
        title: "Interrupt Architecture & NVIC",
        desc: "Prioritization, hardware register stacking, tail-chaining & latency",
        prompt: "ARM Cortex-M interrupt latency: NVIC prioritization, vector table, hardware stack pushing, tail-chaining, late arrival, and ISR best practices.",
        keywords: &["interrupt", "nvic", "latency", "tail-chaining"],
    },
    TopicCard {
        title: "Direct Memory Access (DMA)",
        desc: "Peripheral-to-memory streams, circular mode & cache coherency",
        prompt: "How DMA controllers work: channels vs streams, memory-to-peripheral vs peripheral-to-memory, circular ring buffers, and cache coherency hazards.",
        keywords: &["dma", "direct memory access"],
    },
    TopicCard {
        title: "RTOS Mutex & Priority Inversion",
        desc: "Priority inheritance protocols, binary semaphores & deadlocks",
        prompt: "Real-time operating system priority inversion: Mars Pathfinder incident, priority inheritance mechanism, mutex vs semaphore rules.",
        keywords: &["priority inversion", "mutex", "freertos", "rtos"],
    },
    TopicCard {
        title: "UART vs I2C vs SPI Protocols",
        desc: "Bus topologies, clocking, open-drain vs push-pull & throughput tradeoffs",
        prompt: "Compare UART, I2C, and SPI serial protocols: clocking, push-pull vs open-drain, start/stop conditions, addressing, and practical hardware debugging.",
        keywords: &["uart", "i2c", "spi"],
    },
    TopicCard {
        title: "Hardware Timers & PWM Generation",
        desc: "Prescalers, auto-reload counters, duty cycle & dead-time insertion",
        prompt: "How hardware timers generate PWM: prescaler calculation, auto-reload registers (ARR), capture/compare channels (CCR), and motor dead-time insertion.",
        keywords: &["pwm", "timer", "timers"],
    },
    TopicCard {
        title: "ADC Sampling & Analog Inputs",
        desc: "Successive approximation, sampling time, Nyquist & DMA acquisition",
        prompt: "Reading analog signals with an ADC: SAR architecture, sample-and-hold capacitor timing, voltage references, Nyquist filtering, and continuous DMA conversion.",
        keywords: &["adc", "analog"],
    },
    TopicCard {
        title: "HardFault Debugging & Stack Unwinding",
        desc: "HFSR/CFSR registers, extracting PC/LR from exception frame",
        prompt: "Debugging Cortex-M HardFaults: examining HFSR, CFSR, MMAR, BFAR registers, extracting stacking frame from MSP/PSP, and root-causing null pointers/bus faults.",
        keywords: &["hardfault", "fault", "stack unwinding"],
    },
];
