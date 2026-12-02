//! WebView shell: custom head (styles, vendor scripts), window icon and geometry persistence.

use dioxus::prelude::*;

#[cfg(not(target_os = "android"))]
use dioxus::desktop::tao::dpi::LogicalSize;
#[cfg(not(target_os = "android"))]
use dioxus::desktop::WindowBuilder;

const STYLES_CSS: &str = include_str!("../assets/styles.css");
const KATEX_CSS: &str = include_str!("../assets/vendor/katex.min.css");
const PRISM_CSS: &str = include_str!("../assets/vendor/prism-okaidia.min.css");

const KATEX_JS: &str = include_str!("../assets/vendor/katex.min.js");
const KATEX_AUTO_RENDER_JS: &str = include_str!("../assets/vendor/katex-auto-render.min.js");
const MERMAID_JS: &str = include_str!("../assets/vendor/mermaid.min.js");
const WAVEDROM_JS: &str = include_str!("../assets/vendor/wavedrom.min.js");
const WAVEDROM_SKIN_JS: &str = include_str!("../assets/vendor/wavedrom-skin-dark.js");
const PRISM_JS: &str = include_str!("../assets/vendor/prism.js");
const PRISM_C_JS: &str = include_str!("../assets/vendor/prism-c.min.js");
const PRISM_CPP_JS: &str = include_str!("../assets/vendor/prism-cpp.min.js");
const PRISM_BASH_JS: &str = include_str!("../assets/vendor/prism-bash.min.js");
const PRISM_PYTHON_JS: &str = include_str!("../assets/vendor/prism-python.min.js");
const DIAGRAM_ENGINE_JS: &str = include_str!("../assets/vendor/diagram-engine.js");

pub fn custom_head() -> String {
    format!(
        r#"
        <style>
        {STYLES_CSS}
        {KATEX_CSS}
        {PRISM_CSS}
        </style>
        "#
    )
}

/// Taskbar/dock icon from the bundled asset; None keeps the default if decoding fails.
fn window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let img = image::load_from_memory(include_bytes!("../assets/icon_128.png"))
        .ok()?
        .to_rgba8();
    let (w, h) = img.dimensions();
    dioxus::desktop::tao::window::Icon::from_rgba(img.into_raw(), w, h).ok()
}

/// Desktop window: title, default size, icon, and the last saved geometry.
#[cfg(not(target_os = "android"))]
pub fn window_builder() -> WindowBuilder {
    let mut wb = WindowBuilder::new()
        .with_title("Embedded Systems Learner")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_window_icon(window_icon());

    // Reopen at the user's last size/position; defaults above on first run.
    if let Some(ws) = crate::state::load_window_state() {
        if ws.maximized {
            wb = wb.with_maximized(true);
        } else if ws.width > 0.0 {
            wb = wb.with_inner_size(dioxus::desktop::tao::dpi::PhysicalSize::new(
                ws.width, ws.height,
            ));
            if let Some((x, y)) = ws.pos {
                wb = wb.with_position(dioxus::desktop::tao::dpi::PhysicalPosition::new(x, y));
            }
        }
    }
    wb
}

/// Desktop only: persist window geometry. tao 0.34 has no per-window event hook, so poll
/// cheaply and write only when the signature changes.
#[cfg(not(target_os = "android"))]
pub fn use_window_geometry() {
    let tao_window = dioxus::desktop::use_window().window.clone();
    spawn(async move {
        let mut last = String::new();
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let maximized = tao_window.is_maximized();
            let size = tao_window.inner_size();
            let pos = tao_window
                .inner_position()
                .ok()
                .map(|p| (p.x as f64, p.y as f64));
            let sig = format!("{maximized}|{}x{}|{pos:?}", size.width, size.height);
            if sig != last {
                last = sig;
                    crate::state::save_window_state(&crate::state::WindowState {
                    width: size.width as f64,
                    height: size.height as f64,
                    pos,
                    maximized,
                });
            }
        }
    });
}

/// Injects the vendor engines (KaTeX, Mermaid, WaveDrom, Prism) once after mount.
pub fn use_vendor_scripts() {
    // Safely inject third-party JS engines into body after DOM mounts
    use_effect(move || {
        spawn(async move {
            let script = format!(
                r#"
                (function() {{
                    function injectScript(code) {{
                        const s = document.createElement('script');
                        s.textContent = code;
                        document.body.appendChild(s);
                    }}
                    try {{
                        if (!window.katex) injectScript({KATEX_JS:?});
                        if (!window.renderMathInElement) injectScript({KATEX_AUTO_RENDER_JS:?});
                        if (!window.mermaid) injectScript({MERMAID_JS:?});
                        if (!window.WaveDrom) injectScript({WAVEDROM_JS:?});
                        if (!window.WaveSkin) injectScript({WAVEDROM_SKIN_JS:?});
                        if (window.WaveSkin && !window.WaveSkin.default && window.WaveSkin.dark) {{
                            window.WaveSkin.default = window.WaveSkin.dark;
                        }}
                        if (!window.Prism) injectScript({PRISM_JS:?});
                        injectScript({PRISM_C_JS:?});
                        injectScript({PRISM_CPP_JS:?});
                        injectScript({PRISM_BASH_JS:?});
                        injectScript({PRISM_PYTHON_JS:?});
                        injectScript({DIAGRAM_ENGINE_JS:?});
                        if (window.mermaid) {{
                            window.mermaid.initialize({{
                                startOnLoad: false,
                                theme: 'base',
                                securityLevel: 'loose',
                                themeVariables: {{
                                    darkMode: true,
                                    background: '#12151a',
                                    primaryColor: '#2b3648',
                                    primaryTextColor: '#e6eaf0',
                                    primaryBorderColor: '#4fa3ff',
                                    lineColor: '#9aa7bb',
                                    secondaryColor: '#334155',
                                    tertiaryColor: '#1a2029',
                                    noteBkgColor: '#3a4557',
                                    noteTextColor: '#e6eaf0',
                                    noteBorderColor: '#4fa3ff',
                                    clusterBkg: '#1a2029',
                                    clusterBorder: '#2e3642',
                                    edgeLabelBackground: '#1a1f27',
                                    titleColor: '#e6eaf0',
                                    fontFamily: 'Inter, "Noto Sans", sans-serif',
                                    fontSize: '16px'
                                }}
                            }});
                            window.mermaidReady = true;
                        }}
                    }} catch(e) {{
                        console.error("deferred script injection failed:", e);
                    }}
                }})();
                "#
            );
            document::eval(&script);
        });
    });
}
