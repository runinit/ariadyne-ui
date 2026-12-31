use ariadyne_ui::ui::*;
use dioxus::prelude::*;
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn Specimen() -> Element {
    let live_roving = crate::parity::query("fixture").as_deref() == Some("live-roving");
    let mut roving = use_signal(move || !live_roving);
    let mut tone = use_signal(|| Some("balanced".to_string()));
    let mut shape = use_signal(|| "daisy".to_string());
    let mut formats = use_signal(|| vec!["bold".to_string()]);
    let mut accent = use_signal(|| Some("one".to_string()));

    let stack = "display:grid;gap:16px";
    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center";
    let meta = "font-size:var(--fs-meta);color:var(--v-text-2)";

    let bold = formats().iter().any(|v| v == "bold");
    let italic = formats().iter().any(|v| v == "italic");
    let underline = formats().iter().any(|v| v == "underline");
    let preview_style = format!(
        "margin:0;font-size:var(--fs-small);font-weight:{};font-style:{};text-decoration:{}",
        if bold { 700 } else { 400 },
        if italic { "italic" } else { "normal" },
        if underline { "underline" } else { "none" },
    );
    let tone_label = tone().unwrap_or_else(|| "none".to_string());

    rsx! {
        div { style: stack,
            div { style: row,
                if live_roving {
                    button {
                        id: "toggle-roving", onclick: move |_| roving.toggle(),
                        "Toggle roving focus"
                    }
                }
                ToggleGroup {
                    id: "tone-group",
                    roving_focus: roving(),
                    mode: ToggleGroupMode::Single,
                    value: tone,
                    on_value_change: move |next| tone.set(next),
                    aria_label: "Tone",
                    ToggleGroupItem { id: "tone-balanced", value: "balanced", "Balanced" }
                    ToggleGroupItem { id: "tone-warm", value: "warm", "Warm" }
                    ToggleGroupItem { id: "tone-cool", value: "cool", disabled: true, "Cool" }
                }
                span { id: "tone-status", role: "status", style: meta, "Tone: {tone_label}" }
            }
            div { style: row,
                ToggleGroup {
                    id: "seg-group",
                    onmounted: move |event: MountedEvent| {
                        if live_roving
                            && let Some(el) = event.data().downcast::<web_sys::Element>()
                        {
                            let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
                        }
                    },
                    class: "v-seg",
                    mode: ToggleGroupMode::Single,
                    value: Some(shape()),
                    on_value_change: move |next| {
                        if let Some(next) = next {
                            shape.set(next);
                        }
                    },
                    aria_label: "Artwork shape",
                    ToggleGroupItem { id: "shape-daisy", value: "daisy", "Daisy" }
                    ToggleGroupItem { id: "shape-clover", value: "clover", "Clover" }
                    ToggleGroupItem { id: "shape-seed", value: "seed", "Seed" }
                }
                span { id: "shape-status", role: "status", style: meta, "Shape: {shape}" }
            }
            div { style: row,
                ToggleGroup {
                    id: "fmt-group",
                    mode: ToggleGroupMode::Multiple,
                    values: formats,
                    on_values_change: move |next| formats.set(next),
                    aria_label: "Text formatting",
                    ToggleGroupItem { id: "fmt-bold", value: "bold", aria_label: "Bold", "B" }
                    ToggleGroupItem { id: "fmt-italic", value: "italic", aria_label: "Italic", em { "I" } }
                    ToggleGroupItem { id: "fmt-underline", value: "underline", aria_label: "Underline", u { "U" } }
                }
                p { id: "fmt-preview", style: preview_style, "Quiet notes stay readable." }
            }
            div { style: row,
                ToggleGroup {
                    id: "variant-group",
                    mode: ToggleGroupMode::Single,
                    variant: ToggleVariant::Pink,
                    value: accent,
                    on_value_change: move |next| accent.set(next),
                    aria_label: "Accent choices",
                    ToggleGroupItem { id: "accent-one", value: "one", "Pink" }
                    ToggleGroupItem { id: "accent-two", value: "two", variant: ToggleVariant::Circle, aria_label: "Pin",
                        Icon { icon: icons::PIN }
                    }
                    ToggleGroupItem { id: "accent-three", value: "three", disabled: true, "Off" }
                }
            }
        }
    }
}
