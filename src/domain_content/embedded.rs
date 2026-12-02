//! Embedded Systems: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/embedded/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/embedded/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/embedded/tutor.md");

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
