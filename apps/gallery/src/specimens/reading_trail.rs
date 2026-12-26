use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Default,
    Spine,
    Bookmark,
    Overview,
}

impl Mode {
    fn presentation(self) -> Option<ReadingTrailPresentation> {
        match self {
            Self::Default => None,
            Self::Spine => Some(ReadingTrailPresentation::Spine),
            Self::Bookmark => Some(ReadingTrailPresentation::Bookmark),
            Self::Overview => Some(ReadingTrailPresentation::Overview),
        }
    }

    fn name(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Spine => Some("spine"),
            Self::Bookmark => Some("bookmark"),
            Self::Overview => Some("overview"),
        }
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut mode = use_signal(|| Mode::Spine);
    let current = mode();

    let items = vec![
        ReadingTrailItem {
            id: "trail-notice".to_owned(),
            label: rsx! { "Notice what matters" },
            description: Some(rsx! { "Start with one useful detail." }),
        },
        ReadingTrailItem {
            id: "trail-connect".to_owned(),
            label: rsx! { "Make a connection" },
            description: Some(rsx! { "Give the thought some context." }),
        },
        ReadingTrailItem {
            id: "trail-return".to_owned(),
            label: rsx! { "Leave a way back" },
            description: Some(rsx! { "Keep the next step in sight." }),
        },
    ];

    let sections = [
        (
            "trail-notice",
            "01",
            "Notice what matters",
            "A useful note starts with something specific: a question, an observation, a small detail you want to remember.",
            "Keep enough context for your future self.",
        ),
        (
            "trail-connect",
            "02",
            "Make a connection",
            "Ideas become more useful when they can find one another. Connect this thought to a project or decision.",
            "A short link carries more context than a long explanation.",
        ),
        (
            "trail-return",
            "03",
            "Leave a way back",
            "Finish with one next step. A clear place to return turns a passing thought into work you can continue.",
            "Scroll back or use the trail to move directly to a section.",
        ),
    ];

    let panel_style = "height:180px;overflow:auto;scroll-padding-block-start:24px;border:1px solid var(--v-border);border-radius:var(--r-card);background:var(--v-canvas);min-width:0";
    let section_style = "min-height:180px;padding:var(--s-4) var(--s-5);border-bottom:1px dashed var(--v-border);box-sizing:border-box";
    let last_section_style = "min-height:180px;padding:var(--s-4) var(--s-5);border-bottom:0;box-sizing:border-box";
    let row_style = "display:flex;flex-wrap:wrap;gap:8px;margin-bottom:12px";
    let root_style = "display:grid;gap:0;width:100%;max-width:760px;min-width:0";
    let edition_style = "display:flex;justify-content:space-between;align-items:center;gap:12px;margin-bottom:16px;color:var(--v-text-2);font-size:var(--fs-caps);letter-spacing:0.04em";
    let heading_style = "font-family:var(--font-display);font-size:var(--fs-section);line-height:1.2;font-weight:var(--fw-title);margin:0 0 12px";
    let body_style = "font-size:var(--fs-control);line-height:1.65;margin:0 0 12px;max-width:54ch";
    let note_style = "font-size:var(--fs-control);line-height:1.65;margin:0;max-width:54ch;color:var(--v-text-2);border-inline-start:2px solid var(--v-blue);padding-inline-start:var(--s-4)";

    let button_variant = |target: Mode| {
        if current == target {
            ButtonVariant::Accent
        } else {
            ButtonVariant::Outline
        }
    };

    rsx! {
        div { style: root_style,
            div { style: row_style,
                Button {
                    id: "mode-default",
                    size: ButtonSize::Sm,
                    variant: button_variant(Mode::Default),
                    onclick: move |_| mode.set(Mode::Default),
                    "Default"
                }
                Button {
                    id: "mode-spine",
                    size: ButtonSize::Sm,
                    variant: button_variant(Mode::Spine),
                    onclick: move |_| mode.set(Mode::Spine),
                    "Spine"
                }
                Button {
                    id: "mode-bookmark",
                    size: ButtonSize::Sm,
                    variant: button_variant(Mode::Bookmark),
                    onclick: move |_| mode.set(Mode::Bookmark),
                    "Bookmark"
                }
                Button {
                    id: "mode-overview",
                    size: ButtonSize::Sm,
                    variant: button_variant(Mode::Overview),
                    onclick: move |_| mode.set(Mode::Overview),
                    "Overview"
                }
            }
            div {
                class: "v-reading-example",
                "data-presentation": current.name(),
                div { class: "v-reading-example__layout",
                    ReadingTrail {
                        id: "trail",
                        presentation: current.presentation(),
                        items,
                        scroll_root: Some("trail-panel".to_owned()),
                        label: "In this note",
                    }
                    div {
                        id: "trail-panel",
                        role: "region",
                        "aria-label": "Example article",
                        tabindex: "0",
                        style: panel_style,
                        for (index, (id, num, title, text, detail)) in sections.iter().enumerate() {
                            section {
                                key: "{id}",
                                id: "{id}",
                                style: if index == sections.len() - 1 { last_section_style } else { section_style },
                                div { style: edition_style,
                                    span { "THE PRACTICE OF NOTICING" }
                                    span { style: "font-size:var(--fs-title);font-family:var(--font-mono);color:var(--v-text-2)", "{num}" }
                                }
                                h4 { style: heading_style, "{title}" }
                                p { style: body_style, "{text}" }
                                p { style: note_style, "{detail}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
