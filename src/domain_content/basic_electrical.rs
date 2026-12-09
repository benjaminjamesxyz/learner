//! Basic Electrical: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/basic-electrical/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/basic-electrical/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/basic-electrical/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Ohm's Law, Power & Real Components",
        desc: "V=IR, power ratings, color codes & E12 values",
        prompt: "Ohm's law and power with real parts: V=IR and P=VI worked on actual resistor values, color codes, E12/E24 series, power ratings and derating, and what a multimeter actually measures.",
        keywords: &["ohm", "voltage", "current", "resistor", "power"],
    },
    TopicCard {
        title: "Kirchhoff's Laws & Network Analysis",
        desc: "KVL, KCL, series/parallel & divider math",
        prompt: "Analyzing networks: Kirchhoff's voltage and current laws on real circuits, series and parallel reduction, voltage and current dividers with worked numbers, and loading effects.",
        keywords: &["kirchhoff", "kvl", "kcl", "series", "parallel", "divider"],
    },
    TopicCard {
        title: "Thévenin & Norton Equivalents",
        desc: "Equivalent sources & maximum power transfer",
        prompt: "Circuit theorems you will actually use: finding Thévenin and Norton equivalents step by step, why a source with output resistance sags under load, and the maximum power transfer theorem.",
        keywords: &["thevenin", "norton", "equivalent", "max power transfer"],
    },
    TopicCard {
        title: "Capacitors & Inductors in DC",
        desc: "Charging curves, time constants & real caps",
        prompt: "Capacitors and inductors with DC: charging and discharging curves, time constants (RC and L/R) with worked examples, energy storage, why electrolytic and ceramic caps differ in practice.",
        keywords: &["capacitor", "inductor", "time constant", "charging", "energy"],
    },
    TopicCard {
        title: "RLC Series Circuits & Resonance",
        desc: "Impedance, X_L/X_C, resonant frequency & Q",
        prompt: "Series RLC circuits: reactance of L and C vs frequency, impedance phasors, the resonant frequency formula, Q and bandwidth with a real radio-tuning example, and what the scope shows at resonance.",
        keywords: &["rlc", "resonance", "impedance", "q factor", "reactance"],
    },
    TopicCard {
        title: "RLC Combinations: Transients & Filters",
        desc: "Over/critical/underdamped steps, RC/RL filters",
        prompt: "RLC combinations in practice: step response of RLC (overdamped, critically damped, underdamped ringing with worked numbers), RC and RL as low-pass/high-pass filters, and parallel RLC behavior.",
        keywords: &["transient", "ringing", "damping", "rlc filter", "low-pass"],
    },
    TopicCard {
        title: "Diodes: Behavior & Basic Circuits",
        desc: "Forward drop, rectifiers, clamps & LED resistors",
        prompt: "Diode fundamentals with real parts: the forward-drop curve (1N4148, 1N4007), half- and full-wave rectification, clamping and protection roles, and sizing an LED series resistor with worked math.",
        keywords: &["diode", "forward drop", "rectifier", "led", "clamp"],
    },
    TopicCard {
        title: "Transistors: Switches & Amplifiers",
        desc: "BJT/MOSFET regions, gain & driving real loads",
        prompt: "Transistor fundamentals: cutoff, saturation and active regions on a BC547 and a 2N7000, base/gate resistor sizing for a real load, common-emitter gain math, and MOSFET vs BJT for switching.",
        keywords: &["transistor", "bjt", "mosfet", "saturation", "gain", "switch"],
    },
];
