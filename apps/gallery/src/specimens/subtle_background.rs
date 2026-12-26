//! Shared gallery specimen layout mirroring upstream `SubtleBackgroundDemo`.

use std::sync::atomic::{AtomicUsize, Ordering};

use cojeev_ui::ui::{
    BodySecondary, Button, ButtonSize, Icon, IconSize, Label, Meta, Slider, SliderOutput,
    SliderRow, SliderWrapper, Title, icons,
};
use dioxus::prelude::*;

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

/// Renders one subtle background study with note counter, spacing, and strength controls.
#[allow(dead_code)]
#[component]
pub fn SubtleBackgroundDemo(
    name: &'static str,
    description: &'static str,
    background: Callback<(f64, f64), Element>,
) -> Element {
    let mut spacing = use_signal(|| 24.0_f64);
    let mut strength = use_signal(|| 16.0_f64);
    let mut notes = use_signal(|| 0usize);
    let id = use_hook(|| format!("sb-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let spacing_id = format!("{id}-spacing");
    let strength_id = format!("{id}-strength");
    let sample_label = format!("{name} background sample");
    let noun = if notes() == 1 { "note" } else { "notes" };

    rsx! {
        div {
            style: "display: grid; gap: 24px; width: 100%; min-width: 0;",
            section {
                aria_label: "{sample_label}",
                style: "position: relative; isolation: isolate; overflow: hidden; min-height: 280px; display: grid; align-content: center; padding: clamp(20px, 5vw, 36px); border: 1px solid var(--v-border); border-radius: var(--r-card-sm); background: var(--v-paper);",
                {background.call((spacing(), strength() / 100.0))}
                div {
                    style: "position: relative; z-index: 1; display: grid; justify-items: start; gap: 12px; max-width: 360px; min-width: 0;",
                    Title { style: "margin: 0;", "Room for your next thought." }
                    BodySecondary { style: "margin: 0; color: var(--v-text-2);", "{description}" }
                    Button {
                        size: ButtonSize::Sm,
                        onclick: move |_| notes.set(notes() + 1),
                        Icon { icon: icons::PLUS, size: IconSize::Sm, "aria-hidden": "true" }
                        "Add a note"
                    }
                    Meta {
                        role: "status",
                        aria_live: "polite",
                        style: "display: block; min-height: 20px; color: var(--v-text-2);",
                        "{notes()}"
                        " "
                        "{noun}"
                        " added."
                    }
                }
            }
            div {
                style: "display: flex; flex-wrap: wrap; gap: 24px;",
                SliderWrapper {
                    style: "flex: 1 1 200px; max-width: 360px; min-width: 0;",
                    SliderRow {
                        Label { id: "{spacing_id}", "Pattern spacing" }
                        SliderOutput {
                            "{spacing() as i64}"
                            " px"
                        }
                    }
                    Slider {
                        aria_labelledby: "{spacing_id}",
                        value: vec![spacing()],
                        min: 8.0,
                        max: 80.0,
                        step: 4.0,
                        on_value_change: move |v: Vec<f64>| {
                            if let Some(&x) = v.first() {
                                spacing.set(x);
                            }
                        },
                    }
                }
                SliderWrapper {
                    style: "flex: 1 1 200px; max-width: 360px; min-width: 0;",
                    SliderRow {
                        Label { id: "{strength_id}", "Pattern strength" }
                        SliderOutput {
                            "{strength() as i64}"
                            "%"
                        }
                    }
                    Slider {
                        aria_labelledby: "{strength_id}",
                        value: vec![strength()],
                        min: 0.0,
                        max: 40.0,
                        step: 1.0,
                        on_value_change: move |v: Vec<f64>| {
                            if let Some(&x) = v.first() {
                                strength.set(x);
                            }
                        },
                    }
                }
            }
        }
    }
}
