//! Shared modal shell: dimmed backdrop plus a centered `dialog` element.

use dioxus::prelude::*;

/// `style` is appended to the base positioning (each dialog adds its own size/overflow rules).
/// A click on the backdrop calls `on_close`; the caller owns the `open` signal.
#[component]
pub fn Dialog(
    id: &'static str,
    #[props(default)] style: &'static str,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "dialog-backdrop",
            style: "position: fixed; inset: 0; background: rgba(0, 0, 0, 0.65); z-index: 999; backdrop-filter: blur(2px);",
            onclick: move |_| on_close.call(()),
        }

        dialog {
            id: id,
            open: true,
            style: "position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); z-index: 1000; margin: 0; box-shadow: 0 16px 48px rgba(0, 0, 0, 0.7); {style}",
            {children}
        }
    }
}
