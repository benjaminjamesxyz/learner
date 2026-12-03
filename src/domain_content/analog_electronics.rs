//! Analog Electronics: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/analog-electronics/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/analog-electronics/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/analog-electronics/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Passive RC & the Time Constant",
        desc: "Charging curves, filters & scope-measured values",
        prompt: "Passive RC circuits: the time constant with a scope-measured charging curve (1kΩ × 100nF = 100µs), high-pass vs low-pass behavior, and -3dB points you can verify on a bench.",
        keywords: &["rc", "time constant", "low-pass", "high-pass", "passive"],
    },
    TopicCard {
        title: "Diodes & Power Supplies",
        desc: "Rectifiers, dropout, zener refs & real regulators",
        prompt: "Diode circuits for power: rectifier topologies with 1N4007/1N4148, forward-drop numbers, zener references, linear regulator dropout (AMS1117 vs LM317), and rectified ripple math.",
        keywords: &["diode", "rectifier", "zener", "regulator", "power supply"],
    },
    TopicCard {
        title: "Transistor Switches & Amplifiers",
        desc: "2N7000/BC547, saturation vs active & gain math",
        prompt: "Using transistors for real: 2N7000 and BC547 as switches (saturation numbers, gate/base resistors), common-emitter gain math, and why an Arduino pin drives (or fails to drive) a load.",
        keywords: &["transistor", "mosfet", "bjt", "2n7000", "bc547", "switch"],
    },
    TopicCard {
        title: "Op-Amp Golden Rules & Real Limits",
        desc: "LM358 vs TL072: offset, GBW, slew & rail-to-rail myths",
        prompt: "Op-amps in practice: the golden rules and exactly when they break, LM358 vs TL072 datasheet limits (offset mV, GBW, slew rate), input common-mode range, and rail-to-rail output myths.",
        keywords: &["op-amp", "lm358", "tl072", "gbw", "slew rate", "offset"],
    },
    TopicCard {
        title: "Active Filters",
        desc: "Sallen-Key, biquad & cutoffs from E12 values",
        prompt: "Active filter design: Sallen-Key second-order topologies, cutoff and Q math with real E12 capacitor/resistor values, multiple-feedback alternatives, and component tolerance effects.",
        keywords: &["sallen-key", "active filter", "biquad", "cutoff", "mfb"],
    },
    TopicCard {
        title: "Noise, Grounding & Decoupling",
        desc: "100nF+10µF practice, ground loops & noise floors",
        prompt: "Analog noise hygiene: why the 100nF+10µF decoupling pair, ground loops and star grounds, op-amp voltage noise (nV/√Hz) into real bandwidth, and layout mistakes that show on the scope.",
        keywords: &["noise", "decoupling", "ground loop", "grounding", "layout"],
    },
    TopicCard {
        title: "ADC Front-Ends",
        desc: "Driving SAR inputs, references & dividers",
        prompt: "Analog front-ends for ADCs: source impedance vs sample-cap settling on MCP3201/ADS1115 SAR inputs, voltage dividers and buffering, reference stability, and anti-alias placement.",
        keywords: &["adc", "front-end", "sar", "mcp3201", "ads1115", "divider"],
    },
    TopicCard {
        title: "Power Integrity",
        desc: "LDO vs buck, ripple mV & regulator selection math",
        prompt: "Powering an analog board: LDO vs buck tradeoffs with real parts (AMS1117 vs TPS62xx), ripple and PSRR numbers, thermal math for a linear regulator, and sequencing multiple rails.",
        keywords: &["ldo", "buck", "ripple", "psrr", "thermal", "power"],
    },
];
