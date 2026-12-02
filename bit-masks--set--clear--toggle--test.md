---
title: "Bit Masks: Set, Clear, Toggle, Test"
summary: "How to safely manipulate individual register bits on real MCUs using masks, read-modify-write, and atomic set/reset registers."
created: 1796141868
---

# Setting, Clearing, Toggling, and Testing Bits with Masks

## The breaker-panel analogy

Picture a hotel breaker panel with 32 switches, one per light. To turn on switch 5 you don't flip the whole panel to a new pattern — you reach in and touch exactly one switch. A **mask** is your fingertip: a binary pattern with a 1 under every bit you intend to touch and a 0 under every bit you promise to leave alone.

Every peripheral on a microcontroller is a bank of such panels: **memory-mapped registers** at ordinary bus addresses. On an STM32F401, GPIOA starts at `0x40020000`, so a plain C store reaches its output register. Bits map to physical voltages: a 1 in an output register drives the pin to VDD (3.3 V on typical boards); an input bit reads 1 only when the pin exceeds VIH ≈ 0.65 × VDD ≈ 2.15 V, and 0 below VIL ≈ 0.35 × VDD ≈ 1.16 V. Between those thresholds the input Schmitt trigger is in no-man's land — a hardware fact no mask trick can fix.

## The four operations

| Operation | Operator | Idiom | Target bit | Other bits |
|---|---|---|---|---|
| Set to 1 | OR \| | `reg \|= (1UL << n)` | becomes 1 | unchanged |
| Clear to 0 | AND + NOT | `reg &= ~(1UL << n)` | becomes 0 | unchanged |
| Toggle | XOR ^ | `reg ^= (1UL << n)` | flips | unchanged |
| Test | AND & | `if (reg & (1UL << n))` | read only | none |

Why they work: `x | 1 = 1` and `x | 0 = x`, so OR forces ones; `x & 1 = x` and `x & 0 = 0`, so an inverted mask forces zeros; `x ^ 1` flips. Writing `reg = mask` instead **replaces all 32 bits** — the classic beginner bug.

`|=`, `&=`, `^=` are **read-modify-write (RMW)**: the CPU reads the register, applies the mask in an ALU register, then writes it back. Each AHB bus access on an STM32F401 at 84 MHz takes ~12 ns, so an interrupt can fire between the read and the write:

```mermaid
flowchart LR
    A["Register in peripheral"] --> B["CPU reads value"]
    B --> C["CPU applies mask with OR AND or XOR"]
    C --> D["CPU writes value back"]
    D --> E{"Did an interrupt change<br/>the register in between?"}
    E -->|"Yes"| F["Stale write clobbers the ISR update"]
    E -->|"No"| G["Bits correct"]
```

## Atomic escape hatches

Vendors add registers built for masks, needing a single store — no read, no race window:

| MCU | Register(s) | Action | Atomic? |
|---|---|---|---|
| STM32 (F1/F4/G0/H7) | BSRR | write 1 in bits 15:0 sets the pin, 1 in bits 31:16 clears it | yes — one store |
| RP2040 | GPIO_OUT_SET / _CLR / _XOR at 0xD0000024/28/2C | write 1 to set / clear / **toggle** | yes |
| Legacy MCUs | ODR / PORTx | full-width write, RMW to change one bit | no |

STM32 **BSRR** layout (write-only; reads return 0; BR wins if both halves set):

| Bits | Field | Access | Function |
|---|---|---|---|
| 31:16 | BR15..BR0 | write | 1 clears the matching pin |
| 15:0 | BS15..BS0 | write | 1 sets the matching pin |

```bitfield
{"bits": 32, "fields": [{"name": "BRy", "bits": 16, "attr": "w", "desc": "write 1 to clear pin y"}, {"name": "BSy", "bits": 16, "attr": "w", "desc": "write 1 to set pin y"}]}
```

The race, and why BSRR closes it:

```wavedrom
{"signal":[{"name":"HCLK","wave":"p........."},{"name":"RMW on ODR","wave":"0.2..3.0..","data":["RD ODR","WR ODR"]},{"name":"EXTI ISR","wave":"0...1.0..."},{"name":"BSRR store","wave":"0.....3...","data":["WR BSRR"]}]}
```

Also note **write-1-to-clear (W1C)** registers such as STM32 `EXTI->PR`: you write 1 to clear a pending flag; writing 0 does nothing — the mask polarity is inverted on purpose.

**Testing:** `(reg & mask)` is nonzero if *any* masked bit is set; use `(reg & mask) == mask` to require *all*. And remember `IDR` reflects pin voltage: an active-low button pressed to GND reads as 0.

## Complete example — STM32F401, bare registers

```c
#include <stdint.h>

/* STM32F401 register addresses (RM0368) */
#define GPIOA_BASE   0x40020000UL
#define GPIOA_MODER  (*(volatile uint32_t *)(GPIOA_BASE + 0x00UL))
#define GPIOA_IDR    (*(volatile uint32_t *)(GPIOA_BASE + 0x10UL))
#define GPIOA_ODR    (*(volatile uint32_t *)(GPIOA_BASE + 0x14UL))
#define GPIOA_BSRR   (*(volatile uint32_t *)(GPIOA_BASE + 0x18UL))
#define RCC_AHB1ENR  (*(volatile uint32_t *)(0x40023800UL + 0x30UL))

#define LED_MASK (1UL << 5)   /* PA5, bit 5  -> 0x00000020 */
#define BTN_MASK (1UL << 6)   /* PA6, input  */

void led_init(void)
{
    RCC_AHB1ENR |= (1UL << 0);              /* set bit 0: GPIOA clock on */

    /* MODER uses TWO bits per pin: 01 = output, 10 = alternate,
       11 = analog. Set bit 5 alone would give 10 (alternate!), so
       clear the whole 2-bit field first, then OR in the value.   */
    GPIOA_MODER &= ~(3UL << (2 * 5));       /* clear bits 11..10 */
    GPIOA_MODER |=  (1UL << (2 * 5));       /* bits now 01 = output */
}

void led_set(void)   { GPIOA_BSRR = LED_MASK; }        /* atomic set   */
void led_clear(void) { GPIOA_BSRR = LED_MASK << 16; }  /* atomic clear */

void led_toggle(void)   /* read, but write atomically via BSRR */
{
    if (GPIOA_ODR & LED_MASK)
        GPIOA_BSRR = LED_MASK << 16;        /* was 1 -> clear */
    else
        GPIOA_BSRR = LED_MASK;              /* was 0 -> set   */
}

int button_pressed(void)  /* active-low: pressed pin is at GND */
{
    return (GPIOA_IDR & BTN_MASK) == 0U;
}
```

## Common gotchas

- **Missing `volatile`.** Without it the compiler may cache a register read or delete your wait loop. Debug by reading the disassembly — the load disappears.
- **`=` instead of `\|=`.** One store rewrites the entire register and silently reconfigures every other pin or peripheral.
- **`1 << 31` on a 32-bit `int` is undefined behavior** (signed overflow). Always write `1UL << 31`.
- **RMW race.** An ISR changing ODR between your read and write gets clobbered. Use BSRR / RP2040 `_SET` registers, or wrap the RMW in a critical section.
- **Multi-bit fields.** MODER has 2 bits per pin; setting only the top bit yields 10 (alternate function), not 01 (output). Clear the whole field with `&= ~mask` first.
- **W1C confusion.** Using `\|=` to "set" a pending flag in a write-1-to-clear register actually clears it.
- **Ambiguous tests.** `if (reg & 0x3)` passes when *either* bit is set; write `(reg & 0x3) == 0x3` when you need both.