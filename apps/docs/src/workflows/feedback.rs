//! An editable pickup survey. The draft and response live in this tab only.

use ariadyne_ui::{
    Controlled,
    theme::{Rgb, WCAG_TEXT_MIN},
    ui::{
        Button, ButtonSize, ButtonType, ButtonVariant, Card, CardSize, CardTitle, ColorContrast,
        ColorField, ColorSwatch, ColorSwatchPicker, Icon, IconSize, Rating, SectionTitle,
        SurfaceStyle, SwatchOption, icons,
    },
};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

const HARBOR: Rgb = Rgb::new(38, 93, 131);

fn banner_ink(background: Rgb) -> Rgb {
    if background.contrast_ratio(Rgb::WHITE) >= WCAG_TEXT_MIN {
        Rgb::WHITE
    } else {
        Rgb::BLACK
    }
}

// Move focus before the action button disappears or becomes disabled.
fn focus_control(selector: &str) {
    if cfg!(target_arch = "wasm32")
        && let Some(element) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|doc| doc.query_selector(selector).ok().flatten())
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = element.focus();
    }
}

#[component]
pub(super) fn FeedbackWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let palette = use_signal(|| {
        vec![
            SwatchOption::new("Harbor", HARBOR),
            SwatchOption::new("Fern", Rgb::new(32, 101, 74)),
            SwatchOption::new("Saffron", Rgb::new(243, 189, 73)),
            SwatchOption::new("Berry", Rgb::new(155, 50, 94)),
            SwatchOption::new("Mist", Rgb::new(202, 223, 228)),
        ]
    });
    let mut draft = use_signal(|| HARBOR.to_hex());
    let mut banner = use_signal(|| HARBOR);
    let mut score = use_signal(|| 0u8);
    let mut receipt = use_signal(|| false);
    let color = banner();
    let ink = banner_ink(color);
    let invalid = Rgb::parse_hex(&draft.read()).is_err();

    rsx! {
        section { class: "wf-stack", "data-testid": "feedback", aria_label: "Feedback designer",
            SectionTitle { "Design a pickup survey" }
            div { class: "wf-feedback-grid",
                Card { class: "wf-card", size: CardSize::Sm,
                    CardTitle { "Brand colors" }
                    ColorSwatchPicker {
                        label: "Banner presets",
                        options: palette,
                        value: Controlled::Value(Some(color)),
                        on_value_change: move |next: Option<Rgb>| {
                            if let Some(next) = next {
                                banner.set(next);
                                draft.set(next.to_hex());
                            }
                        },
                    }
                    ColorField {
                        id: "feedback-hex",
                        label: "Banner hex",
                        required: true,
                        value: draft,
                        on_value_change: move |next: String| {
                            if let Ok(valid) = Rgb::parse_hex(&next) {
                                banner.set(valid);
                            }
                            draft.set(next);
                        },
                    }
                    if invalid {
                        div { class: "wf-row",
                            p { class: "wf-status-line", "Previewing the last valid color." }
                            Button {
                                size: ButtonSize::Lg,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| {
                                    focus_control("#feedback-hex");
                                    draft.set(color.to_hex());
                                },
                                "Restore color"
                            }
                        }
                    }
                    div { class: "wf-row",
                        ColorSwatch { color, aria_hidden: "true" }
                        span { "White text on {color}" }
                    }
                    ColorContrast { foreground: Rgb::WHITE, background: color }
                    p { class: "wf-status-line", role: "status",
                        if ink == Rgb::BLACK {
                            "The preview switches to black text for readability."
                        } else {
                            "White text works on this banner."
                        }
                    }
                }
                Card { class: "wf-card", size: CardSize::Sm,
                    CardTitle { "Customer preview" }
                    div {
                        class: "wf-feedback-banner",
                        "data-testid": "feedback-banner",
                        background_color: "{color}",
                        color: "{ink}",
                        Icon { icon: icons::COFFEE, size: IconSize::Lg, feedback: false }
                        "Northline Coffee"
                    }
                    form {
                        class: "wf-stack",
                        aria_label: "Pickup survey",
                        onsubmit: move |event| {
                            event.prevent_default();
                            if score() > 0 {
                                receipt.toggle();
                            }
                        },
                        Rating {
                            label: "How was your pickup?",
                            id: "feedback-score",
                            name: "pickup",
                            value: score,
                            on_value_change: move |next| score.set(next),
                            read_only: receipt(),
                        }
                        div { class: "wf-row",
                            Button {
                                size: ButtonSize::Lg,
                                "data-testid": "feedback-submit",
                                r#type: ButtonType::Submit,
                                surface: cut_primary().then(|| SurfaceStyle::cut_diagonal(8.0)),
                                disabled: score() == 0,
                                if receipt() { "Edit response" } else { "Preview receipt" }
                            }
                            if !receipt() {
                                Button {
                                    size: ButtonSize::Lg,
                                    variant: ButtonVariant::Outline,
                                    disabled: score() == 0,
                                    onclick: move |_| {
                                        focus_control("#feedback-score [role=radio]:enabled");
                                        score.set(0);
                                    },
                                    "Clear rating"
                                }
                            }
                        }
                        p { class: "wf-status-line", role: "status",
                            if receipt() { "Thank you for rating your pickup." }
                            else { "Try a star rating. This preview sends no data." }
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
    fn banner_text_stays_readable_on_both_sides_of_the_unrounded_cutoff() {
        for (hex, ink) in [
            ("#70787c", Rgb::WHITE),
            ("#70787d", Rgb::BLACK),
            ("#fff", Rgb::BLACK),
            ("#000", Rgb::WHITE),
        ] {
            let color = Rgb::parse_hex(hex).unwrap();
            assert_eq!(banner_ink(color), ink);
            assert!(ink.contrast_ratio(color) >= WCAG_TEXT_MIN);
        }
    }
}
