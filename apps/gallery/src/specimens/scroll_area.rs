use ariadyne_ui::ui::*;
use dioxus::prelude::*;
use web_sys::wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[component]
pub fn Specimen() -> Element {
    let mut native_el = use_signal(|| None::<HtmlElement>);
    let wrap = "display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:16px;width:100%";
    rsx! {
        div { style: wrap,
            ScrollArea {
                id: "default-area",
                style: "height:120px",
                "aria-label": "Scrollable notes",
                for i in 1..=12 {
                    p { key: "{i}", "Small discovery {i} — a useful thought worth keeping for later." }
                }
            }
            ScrollArea {
                id: "ink-area",
                variant: ScrollAreaVariant::Ink,
                style: "height:100px",
                "aria-label": "Ink scroll area",
                for i in 1..=8 {
                    p { key: "{i}", "Ink entry {i} — quiet contrast for long reading." }
                }
            }
            ScrollAreaList {
                id: "list-area",
                max_height: "96px".to_string(),
                for i in 1..=8 {
                    div { key: "{i}", style: "padding:8px 4px", "List option {i}" }
                }
            }
            ScrollbarProvider {
                scrollbar_size: 8.0,
                scrollbar_color: "#276b96".to_string(),
                scrollbar_variant: ScrollbarVariant::Rounded,
                div { style: "display:grid;gap:12px",
                    ScrollArea {
                        id: "rounded-area",
                        style: "height:92px",
                        "aria-label": "Rounded scrollbar area",
                        for i in 1..=8 {
                            p { key: "{i}", "Rounded rail item {i}" }
                        }
                    }
                    ScrollArea {
                        id: "minimal-area",
                        scrollbar_size: 10.0,
                        scrollbar_color: "#bd4c75".to_string(),
                        scrollbar_variant: ScrollbarVariant::Minimal,
                        style: "height:92px",
                        "aria-label": "Minimal scrollbar area",
                        for i in 1..=8 {
                            p { key: "{i}", "Minimal rail item {i}" }
                        }
                    }
                }
            }
            ScrollArea {
                id: "horizontal-area",
                style: "height:76px",
                "aria-label": "Horizontal scrollbar preview",
                viewport_wrapper: move |viewport| rsx! {
                    {viewport}
                    ScrollBar { orientation: ScrollOrientation::Horizontal }
                },
                div { style: "display:flex;gap:32px;width:max-content;padding:16px 24px",
                    for i in 1..=8 {
                        span { key: "{i}", style: "white-space:nowrap", "Make room {i}" }
                    }
                }
            }
            div { style: "position:relative",
                div {
                    id: "native-scroll-box",
                    tabindex: "0",
                    role: "region",
                    "aria-label": "Native scrollable box",
                    style: "height:100px;overflow-y:auto;padding:12px 32px 12px 12px;border:1px solid var(--v-border);border-radius:16px;background:var(--v-canvas);color:var(--v-text);font-size:14px;line-height:1.6",
                    onmounted: move |event: MountedEvent| {
                        native_el.set(
                            event
                                .data()
                                .downcast::<web_sys::Element>()
                                .map(|el| el.clone().unchecked_into()),
                        );
                    },
                    for i in 1..=10 {
                        div { key: "{i}", style: "padding:4px 0", "Native line {i} — adapted by ElementScrollBar." }
                    }
                }
                ElementScrollBar {
                    id: "element-rail",
                    scroll_element: native_el,
                    "aria-label": "Native box scroll position",
                }
            }
        }
    }
}
