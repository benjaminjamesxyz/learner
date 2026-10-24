use dioxus::prelude::*;

#[allow(dead_code)]
pub struct Preset {
    pub name: &'static str,
    pub desc: &'static str,
    pub value: u32,
    pub snippet: &'static str,
}

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "Custom / Manual",
        desc: "Interactive custom register state",
        value: 0x00000000,
        snippet: "// Click any bit, type hex, or run operations below",
    },
    Preset {
        name: "STM32 GPIOx_CRL (Reset 0x44444444)",
        desc: "Port config low: Floating inputs on pins 0-7 (MODE=00, CNF=01)",
        value: 0x44444444,
        snippet: "GPIOA->CRL = 0x44444444u;  // Reset default: Floating inputs",
    },
    Preset {
        name: "STM32 GPIOx_ODR (Blinky Pin 5)",
        desc: "Pin 5 set HIGH (Standard PA5 user LED on Nucleo)",
        value: 0x00000020,
        snippet: "GPIOA->ODR |= (1u << 5);  // Turn ON user LED (PA5)",
    },
    Preset {
        name: "STM32 TIMx_CR1 (Counter Enable)",
        desc: "CEN=1: Timer counter enabled, upcounting mode",
        value: 0x00000001,
        snippet: "TIM2->CR1 |= TIM_CR1_CEN;  // Enable Timer 2 counter",
    },
    Preset {
        name: "ARM NVIC_ISER0 (Enable IRQ 6)",
        desc: "Interrupt Set-Enable: enables EXTI0 interrupt channel",
        value: 0x00000040,
        snippet: "NVIC->ISER[0] = (1u << 6);  // Enable IRQ 6 (EXTI0)",
    },
    Preset {
        name: "STM32 USART_CR1 (TX, RX, Enable)",
        desc: "UE=1 (bit 13), TE=1 (bit 3), RE=1 (bit 2): 8N1 active",
        value: 0x0000200C,
        snippet: "USART1->CR1 = (1u << 13) | (1u << 3) | (1u << 2);  // UE | TE | RE",
    },
    Preset {
        name: "STM32 SPI_CR1 (Master Mode, fPCLK/16)",
        desc: "SPE=1, MSTR=1, BR=010, SSM=1, SSI=1",
        value: 0x00000354,
        snippet: "SPI1->CR1 = (1u << 6) | (1u << 2) | (2u << 3) | (1u << 9) | (1u << 8);",
    },
    Preset {
        name: "STM32 I2C_CR1 (Peripheral Enable)",
        desc: "PE=1: I2C peripheral enabled",
        value: 0x00000001,
        snippet: "I2C1->CR1 |= I2C_CR1_PE;  // Enable I2C peripheral",
    },
];
pub fn format_hex(val: u32) -> String {
    format!("0x{:08X}", val)
}

pub fn format_dec(val: u32) -> String {
    format!("{}", val)
}

pub fn format_bin(val: u32) -> String {
    format!(
        "0b{:08b}_{:08b}_{:08b}_{:08b}",
        (val >> 24) & 0xFF,
        (val >> 16) & 0xFF,
        (val >> 8) & 0xFF,
        val & 0xFF
    )
}

pub fn parse_hex_input(raw: &str) -> Option<u32> {
    let clean = raw.trim().trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(clean, 16).ok()
}

pub fn apply_bit_op(mut current: u32, op: &str, bit: usize) -> (u32, String) {
    let bit = bit.min(31);
    match op {
        "set" => {
            current |= 1u32 << bit;
            let snippet = format!("REG |= (1u << {});  // Set bit {} HIGH", bit, bit);
            (current, snippet)
        }
        "clear" => {
            current &= !(1u32 << bit);
            let snippet = format!("REG &= ~(1u << {});  // Clear bit {} LOW", bit, bit);
            (current, snippet)
        }
        "toggle" => {
            current ^= 1u32 << bit;
            let snippet = format!("REG ^= (1u << {});  // Invert bit {}", bit, bit);
            (current, snippet)
        }
        "test" => {
            let is_set = (current & (1u32 << bit)) != 0;
            let state_str = if is_set { "1 (HIGH)" } else { "0 (LOW)" };
            let snippet = format!(
                "if (REG & (1u << {})) {{\n    /* Bit {} is currently {} */\n}}",
                bit, bit, state_str
            );
            (current, snippet)
        }
        _ => (current, String::new()),
    }
}

fn close_dialog(mut open: Signal<bool>, on_close: Option<EventHandler<()>>) {
    open.set(false);
    if let Some(h) = &on_close {
        h.call(());
    }
}

#[component]
pub fn Bitfield(
    open: Signal<bool>,
    #[props(default)]
    on_close: Option<EventHandler<()>>,
) -> Element {
    let mut reg_value = use_signal(|| 0x00000000u32);
    let mut hex_input = use_signal(|| "0x00000000".to_string());
    let mut c_snippet = use_signal(|| "// Click any bit, edit Hex, or test bitwise operations below:".to_string());
    let mut op_type = use_signal(|| "set".to_string());
    let mut op_bit = use_signal(|| 0usize);
    let mut selected_preset = use_signal(|| 0usize);
    let mut copied_toast = use_signal(|| false);

    if !*open.read() {
        return rsx! {};
    }

    let val = *reg_value.read();
    let hex_display = format_hex(val);
    let dec_display = format_dec(val);
    let bin_display = format_bin(val);


    let copy_snippet = move |_| {
        let snippet = c_snippet.read().clone();
        let js = format!("navigator.clipboard.writeText({:?});", snippet);
        let _ = document::eval(&js);
        copied_toast.set(true);
        spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            copied_toast.set(false);
        });
    };

    rsx! {
        // Overlay backdrop
        div {
            class: "dialog-backdrop",
            style: "position: fixed; inset: 0; background: rgba(0, 0, 0, 0.65); z-index: 999; backdrop-filter: blur(2px);",
            onclick: move |_| close_dialog(open, on_close),
        }

        dialog {
            id: "playground-dialog",
            open: true,
            style: "position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); z-index: 1000; margin: 0; box-shadow: 0 16px 48px rgba(0, 0, 0, 0.7);",
            div {
                class: "pg-wrap",
                div {
                    class: "pg-head",
                    div {
                        class: "brand",
                        span { class: "chip-logo", "🔢" }
                        h3 { "32-bit Register & Bitfield Playground" }
                    }
                    button {
                        type: "button",
                        id: "btn-close-pg",
                        class: "ghost",
                        aria_label: "Close playground",
                        onclick: move |_| close_dialog(open, on_close),
                        "✕"
                    }
                }

                // Preset selector bar
                div {
                    style: "display: flex; align-items: center; gap: 10px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px; padding: 8px 12px;",
                    label {
                        style: "font-size: 12px; font-weight: 600; color: var(--muted); white-space: nowrap;",
                        "Register Preset:"
                    }
                    select {
                        style: "flex: 1; font: inherit; background: var(--surface); color: var(--fg); border: 1px solid var(--border); border-radius: 6px; padding: 5px 8px; font-size: 13px;",
                        value: "{*selected_preset.read()}",
                        onchange: move |e| {
                            if let Ok(idx) = e.value().parse::<usize>() {
                                if let Some(p) = PRESETS.get(idx) {
                                    selected_preset.set(idx);
                                    reg_value.set(p.value);
                                    hex_input.set(format!("0x{:08X}", p.value));
                                    c_snippet.set(p.snippet.to_string());
                                }
                            }
                        },
                        for (i, p) in PRESETS.iter().enumerate() {
                            option {
                                value: "{i}",
                                "{p.name}"
                            }
                        }
                    }
                }

                // Real-time Readouts
                div {
                    class: "pg-readouts",
                    div {
                        class: "pg-box",
                        label { "HEX" }
                        span { id: "pg-hex", "{hex_display}" }
                    }
                    div {
                        class: "pg-box",
                        label { "U32 DEC" }
                        span { id: "pg-dec", "{dec_display}" }
                    }
                    div {
                        class: "pg-box",
                        label { "HEX INPUT" }
                        input {
                            id: "pg-hex-input",
                            r#type: "text",
                            value: "{hex_input.read()}",
                            maxlength: "10",
                            spellcheck: "false",
                            oninput: move |e| {
                                let raw = e.value();
                                hex_input.set(raw.clone());
                                if let Some(parsed) = parse_hex_input(&raw) {
                                    reg_value.set(parsed);
                                    c_snippet.set(format!("REG = 0x{:08X}u;  // Direct hex assignment", parsed));
                                }
                            }
                        }
                    }
                }

                // Binary Readout Bar
                div {
                    style: "background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px; padding: 6px 12px; display: flex; align-items: center; justify-content: space-between;",
                    span { style: "font-size: 11px; font-weight: 600; color: var(--muted);", "BINARY (B3_B2_B1_B0)" }
                    span { style: "font-family: 'JetBrains Mono', ui-monospace, monospace; font-size: 13px; color: var(--accent); font-weight: 600;", "{bin_display}" }
                }

                // 32-bit Interactive Grid: Bytes 3 down to 0
                div {
                    id: "pg-grid",
                    class: "pg-grid",
                    for b in (0..=3).rev() {
                        div {
                            key: "{b}",
                            class: "pg-byte",
                            div {
                                class: "pg-byte-title",
                                "Byte {b} [{b * 8 + 7}:{b * 8}]"
                            }
                            div {
                                class: "pg-bits-row",
                                for bit in (b * 8..=b * 8 + 7).rev() {
                                    {
                                        let is_set = (val & (1u32 << bit)) != 0;
                                        let bit_char = if is_set { "1" } else { "0" };
                                        rsx! {
                                            div {
                                                key: "{bit}",
                                                class: "pg-bit-cell",
                                                span { class: "pg-bit-idx", "{bit}" }
                                                button {
                                                    r#type: "button",
                                                    class: if is_set { "pg-bit-btn active" } else { "pg-bit-btn" },
                                                    onclick: move |_| {
                                                        let new_val = val ^ (1u32 << bit);
                                                        reg_value.set(new_val);
                                                        hex_input.set(format!("0x{:08X}", new_val));
                                                        c_snippet.set(format!("REG ^= (1u << {});  // Toggle bit {}", bit, bit));
                                                    },
                                                    "{bit_char}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Bitwise Operations and Quick Actions
                div {
                    class: "pg-controls",
                    div {
                        class: "pg-op-bar",
                        label { "Bitwise Operation:" }
                        select {
                            id: "pg-op-type",
                            value: "{op_type.read()}",
                            onchange: move |e| op_type.set(e.value()),
                            option { value: "set", "Set Bit: REG |= (1u << n)" }
                            option { value: "clear", "Clear Bit: REG &= ~(1u << n)" }
                            option { value: "toggle", "Toggle Bit: REG ^= (1u << n)" }
                            option { value: "test", "Test Bit: (REG & (1u << n)) != 0" }
                        }
                        input {
                            id: "pg-op-bit",
                            r#type: "number",
                            min: "0",
                            max: "31",
                            value: "{*op_bit.read()}",
                            oninput: move |e| {
                                if let Ok(n) = e.value().parse::<usize>() {
                                    op_bit.set(n.min(31));
                                }
                            }
                        }
                        button {
                            id: "btn-pg-exec",
                            r#type: "button",
                            onclick: move |_| {
                                let bit = *op_bit.read();
                                let op = op_type.read().clone();
                                let current = *reg_value.read();
                                let (new_val, snippet) = apply_bit_op(current, &op, bit);
                                if op != "test" {
                                    reg_value.set(new_val);
                                    hex_input.set(format_hex(new_val));
                                }
                                c_snippet.set(snippet);
                            },
                            "Execute"
                        }
                    }

                    div {
                        class: "pg-quick-bar",
                        button {
                            r#type: "button",
                            class: "ghost",
                            onclick: move |_| {
                                reg_value.set(0);
                                hex_input.set("0x00000000".to_string());
                                c_snippet.set("REG = 0u;  // Clear all 32 bits".to_string());
                            },
                            "Clear All (0x0)"
                        }
                        button {
                            r#type: "button",
                            class: "ghost",
                            onclick: move |_| {
                                reg_value.set(0xFFFFFFFFu32);
                                hex_input.set("0xFFFFFFFF".to_string());
                                c_snippet.set("REG = 0xFFFFFFFFu;  // Set all 32 bits".to_string());
                            },
                            "Set All (0xFFFFFFFF)"
                        }
                        button {
                            r#type: "button",
                            class: "ghost",
                            onclick: move |_| {
                                let inv = !*reg_value.read();
                                reg_value.set(inv);
                                hex_input.set(format_hex(inv));
                                c_snippet.set("REG = ~REG;  // Bitwise NOT all 32 bits".to_string());
                            },
                            "Invert (~REG)"
                        }
                    }
                }

                // Dynamic C Code Snippet Generator
                div {
                    class: "pg-code-wrap",
                    div {
                        class: "pg-code-head",
                        label { "C Firmware Syntax:" }
                        button {
                            r#type: "button",
                            id: "btn-pg-copy",
                            class: "ghost",
                            style: "padding: 2px 8px; font-size: 12px;",
                            onclick: copy_snippet,
                            if *copied_toast.read() {
                                "✓ Copied!"
                            } else {
                                "Copy C"
                            }
                        }
                    }
                    pre {
                        code {
                            id: "pg-c-code",
                            class: "language-c",
                            "{c_snippet.read()}"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_presets_exist() {
        assert!(PRESETS.len() >= 6);
        let odr = PRESETS.iter().find(|p| p.name.contains("ODR")).unwrap();
        assert_eq!(odr.value, 0x00000020);
    }

    #[test]
    fn test_readout_formatting_zero() {
        assert_eq!(format_hex(0), "0x00000000");
        assert_eq!(format_dec(0), "0");
        assert_eq!(format_bin(0), "0b00000000_00000000_00000000_00000000");
    }

    #[test]
    fn test_readout_formatting_max() {
        assert_eq!(format_hex(0xFFFFFFFF), "0xFFFFFFFF");
        assert_eq!(format_dec(0xFFFFFFFF), "4294967295");
        assert_eq!(format_bin(0xFFFFFFFF), "0b11111111_11111111_11111111_11111111");
    }

    #[test]
    fn test_readout_formatting_msb_bit31() {
        let msb = 1u32 << 31;
        assert_eq!(msb, 0x80000000);
        assert_eq!(format_hex(msb), "0x80000000");
        assert_eq!(format_dec(msb), "2147483648"); // Unsigned, positive
        assert_eq!(format_bin(msb), "0b10000000_00000000_00000000_00000000");
    }

    #[test]
    fn test_toggle_each_bit_0_to_31() {
        for bit in 0..=31 {
            let initial = 0u32;
            let toggled = initial ^ (1u32 << bit);
            assert_eq!(toggled, 1u32 << bit, "Bit {} failed to set upon toggle", bit);
            assert_eq!((toggled >> bit) & 1, 1, "Bit {} should be 1", bit);
            // Toggling again returns to zero
            let back = toggled ^ (1u32 << bit);
            assert_eq!(back, 0, "Bit {} failed to clear upon second toggle", bit);
        }
    }

    #[test]
    fn test_toggle_all_32_bits_accumulation() {
        let mut reg = 0u32;
        for bit in 0..=31 {
            reg ^= 1u32 << bit;
        }
        assert_eq!(reg, 0xFFFFFFFF, "All 32 bits set should equal 0xFFFFFFFF");
        assert_eq!(format_hex(reg), "0xFFFFFFFF");
        assert_eq!(format_bin(reg), "0b11111111_11111111_11111111_11111111");

        for bit in (0..=31).rev() {
            reg ^= 1u32 << bit;
        }
        assert_eq!(reg, 0, "Clearing all 32 bits should equal 0");
    }

    #[test]
    fn test_bitwise_operations_accuracy() {
        // Set bit 5
        let (val, snippet) = apply_bit_op(0, "set", 5);
        assert_eq!(val, 32);
        assert_eq!(snippet, "REG |= (1u << 5);  // Set bit 5 HIGH");

        // Set bit 31 (MSB)
        let (val31, snippet31) = apply_bit_op(0, "set", 31);
        assert_eq!(val31, 0x80000000);
        assert_eq!(snippet31, "REG |= (1u << 31);  // Set bit 31 HIGH");

        // Clear bit 5
        let (val_clear, snippet_clear) = apply_bit_op(0xFFFFFFFF, "clear", 5);
        assert_eq!(val_clear, 0xFFFFFFFF ^ (1 << 5));
        assert_eq!(snippet_clear, "REG &= ~(1u << 5);  // Clear bit 5 LOW");

        // Clear bit 31
        let (val_clear31, snippet_clear31) = apply_bit_op(0xFFFFFFFF, "clear", 31);
        assert_eq!(val_clear31, 0x7FFFFFFF);
        assert_eq!(snippet_clear31, "REG &= ~(1u << 31);  // Clear bit 31 LOW");

        // Toggle bit 12
        let (val_tog, snippet_tog) = apply_bit_op(0, "toggle", 12);
        assert_eq!(val_tog, 1 << 12);
        assert_eq!(snippet_tog, "REG ^= (1u << 12);  // Invert bit 12");

        // Test bit 31 when set
        let (val_test, snippet_test) = apply_bit_op(0x80000000, "test", 31);
        assert_eq!(val_test, 0x80000000);
        assert!(snippet_test.contains("/* Bit 31 is currently 1 (HIGH) */"));

        // Test bit 31 when clear
        let (_, snippet_test_low) = apply_bit_op(0, "test", 31);
        assert!(snippet_test_low.contains("/* Bit 31 is currently 0 (LOW) */"));
    }

    #[test]
    fn test_hex_input_parsing_edge_cases() {
        assert_eq!(parse_hex_input("0x0"), Some(0));
        assert_eq!(parse_hex_input("0x1234"), Some(0x1234));
        assert_eq!(parse_hex_input("0XABCD"), Some(0xABCD));
        assert_eq!(parse_hex_input("0xDEADBEEF"), Some(0xDEADBEEF));
        assert_eq!(parse_hex_input("0xFFFFFFFF"), Some(0xFFFFFFFF));
        assert_eq!(parse_hex_input("  0x44444444  "), Some(0x44444444));
        assert_eq!(parse_hex_input("1A2B"), Some(0x1A2B));

        // Invalid hex
        assert_eq!(parse_hex_input(""), None);
        assert_eq!(parse_hex_input("0x"), None);
        assert_eq!(parse_hex_input("0xG123"), None);
        assert_eq!(parse_hex_input("0x100000000"), None); // Overflow 32 bits
    }

    #[test]
    fn test_presets_validity_and_hardware_accuracy() {
        assert_eq!(PRESETS.len(), 8);
        for p in PRESETS {
            assert!(!p.name.is_empty());
            assert!(!p.desc.is_empty());
            assert!(!p.snippet.is_empty());
        }
        // STM32 GPIOx_CRL Reset Value is 0x44444444
        assert_eq!(PRESETS[1].value, 0x44444444);
        // Blinky LED is Pin 5
        assert_eq!(PRESETS[2].value, 0x00000020);
        // SPI1 CR1
        assert_eq!(PRESETS[6].value, 0x00000354);
    }
}


