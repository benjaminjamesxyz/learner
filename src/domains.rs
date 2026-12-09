//! Single source of truth for learning domains.
//!
//! Adding a domain is two steps: put its prompts and core curriculum in a new
//! `domain_content/<name>.rs`, then add one enum variant and one entry in
//! [`Domain::def`]. Everything user-facing (picker, prompts, curriculum, tutor,
//! persistence key) reads from that entry — nothing else needs touching.

/// One card of a domain's core curriculum.
#[derive(Clone, Debug, PartialEq)]
pub struct TopicCard {
    pub title: &'static str,
    pub desc: &'static str,
    pub prompt: &'static str,
    pub keywords: &'static [&'static str],
}

/// Everything that defines a learning domain.
pub struct DomainDef {
    /// Stable persistence key (`kebab-case`; matches the serde name) — never change it.
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    /// One line shown under the label in the domain picker.
    pub blurb: &'static str,
    pub lesson_prompt: &'static str,
    pub suggest_prompt: &'static str,
    pub tutor_prompt: &'static str,
    pub topics: &'static [TopicCard],
}

use crate::state::Domain;

impl Domain {
    /// The one place each variant is mapped to its content.
    pub const fn def(self) -> &'static DomainDef {
        match self {
            Domain::Embedded => &DomainDef {
                id: "embedded",
                label: "Embedded Systems",
                icon: "⚡",
                blurb: "Registers, interrupts, DMA, buses, RTOS, HardFaults — program real hardware like STM32 & RP2040.",
                lesson_prompt: crate::domain_content::embedded::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::embedded::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::embedded::TUTOR_PROMPT,
                topics: crate::domain_content::embedded::TOPICS,
            },
            Domain::SystemsDesign => &DomainDef {
                id: "systems-design",
                label: "Systems Design & Architecture",
                icon: "🏗",
                blurb: "Scalability, caching, queues, consistency, sharding — design systems like a staff engineer.",
                lesson_prompt: crate::domain_content::systems_design::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::systems_design::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::systems_design::TUTOR_PROMPT,
                topics: crate::domain_content::systems_design::TOPICS,
            },
            Domain::ComputerArchitecture => &DomainDef {
                id: "computer-architecture",
                label: "Computer Architecture",
                icon: "🔬",
                blurb: "Gates, pipelines, caches, TLBs, DRAM timing — see inside the CPU like a microarchitect.",
                lesson_prompt: crate::domain_content::computer_architecture::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::computer_architecture::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::computer_architecture::TUTOR_PROMPT,
                topics: crate::domain_content::computer_architecture::TOPICS,
            },
            Domain::Networking => &DomainDef {
                id: "networking",
                label: "Networking & Protocols",
                icon: "🌐",
                blurb: "Ethernet frames, TCP handshakes, BBR, DNS, TLS 1.3, QUIC, NAT traversal — know what every packet actually does.",
                lesson_prompt: crate::domain_content::networking::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::networking::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::networking::TUTOR_PROMPT,
                topics: crate::domain_content::networking::TOPICS,
            },
            Domain::DatabaseInternals => &DomainDef {
                id: "database-internals",
                label: "Database Internals",
                icon: "🗄",
                blurb: "Pages, B-trees, LSM compaction, WAL, MVCC, isolation anomalies — learn how storage engines actually work.",
                lesson_prompt: crate::domain_content::database_internals::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::database_internals::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::database_internals::TUTOR_PROMPT,
                topics: crate::domain_content::database_internals::TOPICS,
            },
            Domain::SecurityCryptography => &DomainDef {
                id: "security-cryptography",
                label: "Security & Cryptography",
                icon: "🔐",
                blurb: "AEAD, key exchange, TLS, PKI, OAuth2, memory-safety exploits, threat models — break and defend like a security engineer.",
                lesson_prompt: crate::domain_content::security_cryptography::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::security_cryptography::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::security_cryptography::TUTOR_PROMPT,
                topics: crate::domain_content::security_cryptography::TOPICS,
            },
            Domain::OsInternals => &DomainDef {
                id: "os-internals",
                label: "OS Internals",
                icon: "🐧",
                blurb: "Syscalls, schedulers, page tables, page cache, journaling, namespaces, eBPF — learn how Linux actually works under your processes.",
                lesson_prompt: crate::domain_content::os_internals::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::os_internals::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::os_internals::TUTOR_PROMPT,
                topics: crate::domain_content::os_internals::TOPICS,
            },
            Domain::MlSystems => &DomainDef {
                id: "ml-systems",
                label: "ML & AI Systems",
                icon: "🤖",
                blurb: "Tensors, backprop, attention, quantization, RAG, drift — how ML systems actually run, end to end.",
                lesson_prompt: crate::domain_content::ml_systems::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::ml_systems::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::ml_systems::TUTOR_PROMPT,
                topics: crate::domain_content::ml_systems::TOPICS,
            },
            Domain::Compilers => &DomainDef {
                id: "compilers",
                label: "Compilers & Runtimes",
                icon: "🧩",
                blurb: "SSA, register allocation, JIT tiers, linking, GC — why your code compiles to the machine code it does.",
                lesson_prompt: crate::domain_content::compilers::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::compilers::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::compilers::TUTOR_PROMPT,
                topics: crate::domain_content::compilers::TOPICS,
            },
            Domain::DspAudio => &DomainDef {
                id: "dsp-audio",
                label: "DSP & Audio",
                icon: "🎛",
                blurb: "Sampling, filters, FFT, fixed-point, I2S codecs, effects — process real audio on real chips.",
                lesson_prompt: crate::domain_content::dsp_audio::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::dsp_audio::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::dsp_audio::TUTOR_PROMPT,
                topics: crate::domain_content::dsp_audio::TOPICS,
            },
            Domain::ControlSystems => &DomainDef {
                id: "control-systems",
                label: "Control Systems",
                icon: "🎯",
                blurb: "PID tuning, discrete loops, sensor fusion, motor control — hold a setpoint without oscillating.",
                lesson_prompt: crate::domain_content::control_systems::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::control_systems::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::control_systems::TUTOR_PROMPT,
                topics: crate::domain_content::control_systems::TOPICS,
            },
            Domain::DigitalElectronics => &DomainDef {
                id: "digital-electronics",
                label: "Digital Electronics",
                icon: "🔲",
                blurb: "Gates, flip-flops, FSMs, CDC, timing closure, FPGA flow — design logic that meets timing on real silicon.",
                lesson_prompt: crate::domain_content::digital_electronics::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::digital_electronics::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::digital_electronics::TUTOR_PROMPT,
                topics: crate::domain_content::digital_electronics::TOPICS,
            },
            Domain::AnalogElectronics => &DomainDef {
                id: "analog-electronics",
                label: "Analog Electronics",
                icon: "📈",
                blurb: "Op-amps, filters, noise, ADC front-ends, power rails — build signal chains with real parts and datasheet numbers.",
                lesson_prompt: crate::domain_content::analog_electronics::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::analog_electronics::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::analog_electronics::TUTOR_PROMPT,
                topics: crate::domain_content::analog_electronics::TOPICS,
            },
            Domain::BasicElectrical => &DomainDef {
                id: "basic-electrical",
                label: "Basic Electrical",
                icon: "🔋",
                blurb: "Ohm & Kirchhoff, RLC circuits and combinations, resonance, transients, diodes, transistors — read and analyze real circuits.",
                lesson_prompt: crate::domain_content::basic_electrical::LESSON_SYSTEM_PROMPT,
                suggest_prompt: crate::domain_content::basic_electrical::SUGGEST_SYSTEM_PROMPT,
                tutor_prompt: crate::domain_content::basic_electrical::TUTOR_PROMPT,
                topics: crate::domain_content::basic_electrical::TOPICS,
            },
        }
    }

    pub fn as_str(self) -> &'static str {
        self.def().id
    }

    pub fn label(self) -> &'static str {
        self.def().label
    }

    pub fn from_str_opt(s: &str) -> Option<Domain> {
        Domain::ALL.iter().copied().find(|d| d.def().id == s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every entry must be complete, and the persistence key must equal the
    /// serde name so DB rows and settings keep resolving.
    #[test]
    fn registry_entries_are_complete_and_keys_match_serde() {
        let mut ids = std::collections::HashSet::new();
        for d in Domain::ALL {
            let def = d.def();
            assert!(ids.insert(def.id), "duplicate domain id {}", def.id);
            assert_eq!(
                serde_json::to_string(&d).unwrap(),
                format!("\"{}\"", def.id),
                "id of {:?} must equal its serde name",
                d
            );
            for (what, value) in [
                ("label", def.label),
                ("icon", def.icon),
                ("blurb", def.blurb),
                ("lesson_prompt", def.lesson_prompt),
                ("suggest_prompt", def.suggest_prompt),
                ("tutor_prompt", def.tutor_prompt),
            ] {
                assert!(!value.trim().is_empty(), "{}: empty {what}", def.id);
            }
            assert!(!def.topics.is_empty(), "{}: no core topics", def.id);
            assert_eq!(Domain::from_str_opt(def.id), Some(d));
            assert_eq!(d.as_str(), def.id);
            assert_eq!(d.label(), def.label);
        }
    }
}
