use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, ReferenceTextSize, ScrollArea, ScrollAreaVariant,
    ScrollReveal,
};
use dioxus::prelude::*;
use web_sys::HtmlElement;
#[cfg(target_arch = "wasm32")]
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut progress = use_signal(|| 0.55_f64);
    let mut size = use_signal(|| ReferenceTextSize::Default);
    let mut scroll_el = use_signal(|| None::<HtmlElement>);
    let controlled_progress = use_memo(move || Some(progress()));
    let pct = (progress() * 100.0).round() as i64;

    let viewport_attrs = vec![
        Attribute::new("aria-label", "Scrollable story preview", None, false),
        Attribute::new("style", "height:180px", None, false),
    ];

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            ScrollArea {
                id: "sr-story",
                variant: ScrollAreaVariant::Plain,
                style: "--h:180px;height:180px;border-radius:24px",
                viewport_attributes: viewport_attrs,
                div {
                    style: "height:150px;display:grid;place-items:center;font-size:14px",
                    onmounted: move |event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        {
                            let vp = event
                                .data()
                                .downcast::<web_sys::Element>()
                                .and_then(|el| {
                                    el.closest("[data-radix-scroll-area-viewport]")
                                        .ok()
                                        .flatten()
                                })
                                .and_then(|el| el.dyn_into::<HtmlElement>().ok());
                            scroll_el.set(vp);
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            let _ = (event, &mut scroll_el);
                        }
                    },
                    "A thought, coming into focus ↓"
                }
                ScrollReveal {
                    id: "sr-native",
                    text: "Make room for meaningful work.",
                    scroll_target: scroll_el,
                    paused,
                    size: ReferenceTextSize::Sm,
                }
                div { style: "height:170px" }
            }
            ScrollReveal {
                id: "sr-controlled",
                text: "Make room for meaningful work.",
                progress: controlled_progress,
                paused,
                size: size(),
            }
            div { style: "display:flex;flex-wrap:wrap;gap:8px;align-items:center;min-width:0",
                Button {
                    id: "sr-pause",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    "aria-pressed": if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume motion" } else { "Pause motion" }
                }
                Button {
                    id: "sr-size-sm",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "aria-pressed": if size() == ReferenceTextSize::Sm { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Sm),
                    "Sm"
                }
                Button {
                    id: "sr-size-default",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "aria-pressed": if size() == ReferenceTextSize::Default { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Default),
                    "Default"
                }
                Button {
                    id: "sr-size-lg",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "aria-pressed": if size() == ReferenceTextSize::Lg { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Lg),
                    "Lg"
                }
                label { r#for: "sr-range", style: "font-size:13px;color:var(--v-text-2)",
                    "Reveal · {pct}%"
                }
                input {
                    id: "sr-range",
                    r#type: "range",
                    min: "0",
                    max: "100",
                    initial_value: "{pct}",
                    value: "{pct}",
                    style: "min-width:120px;flex:1 1 120px",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<f64>() {
                            progress.set((v / 100.0).clamp(0.0, 1.0));
                        }
                    },
                }
            }
            ScrollReveal {
                id: "sr-still",
                text: "Readable even when still.",
                paused: true,
                size: ReferenceTextSize::Sm,
            }
        }
    }
}
