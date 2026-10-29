use crate::state::Domain;
use dioxus::prelude::*;

/// First-launch, blocking domain selection. Shown until the user picks a
/// learning domain; the choice persists in settings (`domain_chosen`).
#[component]
pub fn DomainPicker(on_pick: EventHandler<Domain>) -> Element {
    rsx! {
        div {
            class: "domain-picker-backdrop",
            div {
                class: "domain-picker",
                h1 { "What do you want to learn?" }
                p { class: "domain-picker-sub", "Pick a domain — you can switch anytime from the sidebar. Each domain keeps its own lessons, curriculum, and AI tutor." }
                div {
                    class: "domain-picker-grid",
                    for d in Domain::ALL {
                        button {
                            key: "{d.as_str()}",
                            class: "domain-card",
                            onclick: move |_| on_pick.call(d),
                            div {
                                style: "font-size: 34px; line-height: 1;",
                                match d {
                                    Domain::Embedded => "⚡",
                                    Domain::SystemsDesign => "🏗",
                                    Domain::ComputerArchitecture => "🔬",
                                    Domain::Networking => "🌐",
                                    Domain::DatabaseInternals => "🗄",
                                    Domain::SecurityCryptography => "🔐",
                                    Domain::OsInternals => "🐧",
                                    Domain::MlSystems => "🤖",
                                }
                            }
                            div {
                                style: "font-weight: 650; font-size: 17px; color: var(--fg);",
                                "{d.label()}"
                            }
                            div {
                                style: "font-size: 13px; color: var(--muted); line-height: 1.5;",
                                match d {
                                    Domain::Embedded => "Registers, interrupts, DMA, buses, RTOS, HardFaults — program real hardware like STM32 & RP2040.",
                                    Domain::SystemsDesign => "Scalability, caching, queues, consistency, sharding — design systems like a staff engineer.",
                                    Domain::ComputerArchitecture => "Gates, pipelines, caches, TLBs, DRAM timing — see inside the CPU like a microarchitect.",
                                    Domain::Networking => "Ethernet frames, TCP handshakes, BBR, DNS, TLS 1.3, QUIC, NAT traversal — know what every packet actually does.",
                                    Domain::DatabaseInternals => "Pages, B-trees, LSM compaction, WAL, MVCC, isolation anomalies — learn how storage engines actually work.",
                                    Domain::SecurityCryptography => "AEAD, key exchange, TLS, PKI, OAuth2, memory-safety exploits, threat models — break and defend like a security engineer.",
                                    Domain::OsInternals => "Syscalls, schedulers, page tables, page cache, journaling, namespaces, eBPF — learn how Linux actually works under your processes.",
                                    Domain::MlSystems => "Tensors, backprop, attention, quantization, RAG, drift — how ML systems actually run, end to end.",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
