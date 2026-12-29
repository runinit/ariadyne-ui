//! Gallery specimen for `ChartTooltip`.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn point_data(key: &str) -> Option<ChartTooltipData> {
    match key {
        "morning" => Some(ChartTooltipData::new(
            "Morning",
            vec![
                ChartTooltipItem::new("Notes", Some(18.0)).with_role(ChartRole::Series1),
                ChartTooltipItem::new("Ideas", Some(10.0)).with_role(ChartRole::Series2),
                ChartTooltipItem::new("Archive", None).with_role(ChartRole::Series3),
            ],
        )),
        "afternoon" => Some(ChartTooltipData::new(
            "Afternoon",
            vec![
                ChartTooltipItem::new("Notes", Some(1240.0)).with_role(ChartRole::Series1),
                ChartTooltipItem::new("Ideas", Some(680.0)).with_role(ChartRole::Series2),
                ChartTooltipItem::new("Archive", Some(195.0)).with_role(ChartRole::Series3),
            ],
        )),
        "evening" => Some(ChartTooltipData::new(
            "Evening",
            vec![
                ChartTooltipItem::new("Notes", Some(42.0)).with_role(ChartRole::Series1),
                ChartTooltipItem::new("Ideas", Some(28.0)).with_role(ChartRole::Series2),
                ChartTooltipItem::new("Archive", Some(12.0)).with_role(ChartRole::Series3),
                ChartTooltipItem::new("Tasks", Some(31.0)).with_role(ChartRole::Series4),
                ChartTooltipItem::new("Links", Some(7.0)).with_role(ChartRole::Series5),
            ],
        )),
        "empty" => Some(ChartTooltipData::new("Empty", vec![])),
        _ => None,
    }
}

/// Interactive and static showcase of `ChartTooltip` presentations.
#[component]
pub fn Specimen() -> Element {
    let mut point = use_signal(|| "morning");
    let mut presentation = use_signal(|| ChartTooltipPresentation::Compare);
    let bounds = ChartTooltipBounds {
        width: 320.0,
        height: 210.0,
    };

    rsx! {
        div {
            style: "display: grid; gap: 12px; max-width: 660px;",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    point.set("none");
                }
            },
            div { style: "display: flex; flex-wrap: wrap; gap: 6px;",
                Button {
                    id: "ct-pres-compare",
                    size: ButtonSize::Sm,
                    variant: if presentation() == ChartTooltipPresentation::Compare {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(ChartTooltipPresentation::Compare),
                    "Compare"
                }
                Button {
                    id: "ct-pres-summary",
                    size: ButtonSize::Sm,
                    variant: if presentation() == ChartTooltipPresentation::Summary {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(ChartTooltipPresentation::Summary),
                    "Summary"
                }
                Button {
                    id: "ct-pres-ranked",
                    size: ButtonSize::Sm,
                    variant: if presentation() == ChartTooltipPresentation::Ranked {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(ChartTooltipPresentation::Ranked),
                    "Ranked"
                }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 6px;",
                Button {
                    id: "ct-pt-morning",
                    size: ButtonSize::Sm,
                    variant: if point() == "morning" {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Ghost
                    },
                    onclick: move |_| point.set("morning"),
                    "Morning"
                }
                Button {
                    id: "ct-pt-afternoon",
                    size: ButtonSize::Sm,
                    variant: if point() == "afternoon" {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Ghost
                    },
                    onclick: move |_| point.set("afternoon"),
                    "Afternoon"
                }
                Button {
                    id: "ct-pt-evening",
                    size: ButtonSize::Sm,
                    variant: if point() == "evening" {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Ghost
                    },
                    onclick: move |_| point.set("evening"),
                    "Evening"
                }
                Button {
                    id: "ct-pt-empty",
                    size: ButtonSize::Sm,
                    variant: if point() == "empty" {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Ghost
                    },
                    onclick: move |_| point.set("empty"),
                    "Empty"
                }
                Button {
                    id: "ct-pt-none",
                    size: ButtonSize::Sm,
                    variant: if point() == "none" {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Ghost
                    },
                    onclick: move |_| point.set("none"),
                    "Hide"
                }
            }
            div {
                class: "v-chart-tooltip-example__plot",
                style: "width: 320px; height: 210px;",
                ChartTooltip {
                    id: "ct-live".to_string(),
                    active: point_data(point()),
                    position: PlotPoint { x: 24.0, y: 12.0 },
                    bounds,
                    presentation: presentation(),
                }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 12px;",
                div {
                    class: "v-chart-tooltip-example__plot",
                    style: "width: 320px; height: 200px;",
                    ChartTooltip {
                        active: point_data("morning"),
                        position: PlotPoint { x: 24.0, y: 10.0 },
                        bounds: ChartTooltipBounds {
                            width: 320.0,
                            height: 200.0,
                        },
                        presentation: ChartTooltipPresentation::Summary,
                    }
                }
                div {
                    class: "v-chart-tooltip-example__plot",
                    style: "width: 320px; height: 200px;",
                    ChartTooltip {
                        active: point_data("afternoon"),
                        position: PlotPoint { x: 24.0, y: 10.0 },
                        bounds: ChartTooltipBounds {
                            width: 320.0,
                            height: 200.0,
                        },
                        presentation: ChartTooltipPresentation::Ranked,
                    }
                }
            }
        }
    }
}
