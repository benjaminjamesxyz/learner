//! Control Systems: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/control-systems/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/control-systems/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/control-systems/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Open vs Closed Loop",
        desc: "Error signal, plant model & why feedback beats calibration",
        prompt: "Feedback control fundamentals: open-loop calibration vs closed-loop error correction, the plant and its disturbance response, and why a thermostat beats a timetable.",
        keywords: &["open loop", "closed loop", "feedback", "error signal", "plant"],
    },
    TopicCard {
        title: "PID Controllers & Tuning",
        desc: "P, I, D terms, Ziegler–Nichols, anti-windup",
        prompt: "PID control: what each term does with worked numbers, Ziegler–Nichols tuning, integral windup and anti-windup clamping, derivative filtering, and symptoms of bad gains.",
        keywords: &["pid", "tuning", "ziegler nichols", "anti-windup", "gains"],
    },
    TopicCard {
        title: "Discrete-Time Control",
        desc: "Loop rates, Tustin discretization & sample-rate choice",
        prompt: "Implementing controllers in software: choosing the loop rate, discretizing continuous PID (Tustin/backward Euler), quantization and timing jitter effects, and float vs fixed implementations.",
        keywords: &["discrete", "loop rate", "tustin", "sample time", "discretization"],
    },
    TopicCard {
        title: "State Machines for Sequencing",
        desc: "Modes, transitions, hysteresis & fault states",
        prompt: "State machines in control firmware: mode management, transition guards, hysteresis to stop chattering, fault and recovery states, with mermaid state diagrams.",
        keywords: &["state machine", "fsm", "hysteresis", "mode", "sequencing"],
    },
    TopicCard {
        title: "Sensor Fusion: Encoders + IMU",
        desc: "Complementary filters, drift & fusion rates",
        prompt: "Combining sensors: complementary filter math, gyro drift and accelerometer noise, encoder vs IMU tradeoffs, and fusion loop rates on a small MCU.",
        keywords: &["sensor fusion", "complementary filter", "imu", "encoder", "drift"],
    },
    TopicCard {
        title: "Motors: PWM, H-Bridges & Dead-Time",
        desc: "Direction, braking modes & current sensing",
        prompt: "Driving DC motors: PWM frequency choice, H-bridge modes (coast vs brake), dead-time insertion, current sensing for torque control, and back-EMF as a speed sensor.",
        keywords: &["motor", "pwm", "h-bridge", "dead-time", "back-emf", "brushed"],
    },
    TopicCard {
        title: "Stability & Oscillation",
        desc: "Why loops oscillate, phase-margin intuition & diagnosis",
        prompt: "Diagnosing unstable loops: delay as the hidden phase-lag, oscillation frequency telling you which gain is wrong, phase-margin intuition without full control theory, and scope-based debugging.",
        keywords: &["stability", "oscillation", "phase margin", "instability", "debugging"],
    },
    TopicCard {
        title: "Cascaded Loops",
        desc: "Position/velocity/current stacks & bandwidth separation",
        prompt: "Cascaded control: current-inner/velocity-middle/position-outer loop stacks, why each inner loop must be 5-10x faster, tuning order, and anti-cascade simplifications.",
        keywords: &["cascade", "nested loop", "bandwidth", "position control", "velocity loop"],
    },
];
