//! Live documentation guide, interactive inline examples, and standalone RSX snippets for the
//! pure-Rust layout primitives (`Stack`, `Inline`, `Grid`, and `Container`).

use super::ComponentGuide;
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardDescription,
        CardSize, CardTitle, CardVariant, Container, ContainerSize, Grid, GridStackBelow, Inline,
        LayoutAlign, LayoutJustify, Space, Stack,
    },
};
use dioxus::prelude::*;

static LAYOUT_GUIDE: ComponentGuide = ComponentGuide {
    name: "layout",
    description: "Pure-Rust, zero-JS, SSR-safe layout primitives (Stack, Inline, Grid, Container) mapped directly to theme spacing tokens.",
    variants: &[
        "stack",
        "inline",
        "grid-auto-fit",
        "grid-fixed",
        "container",
    ],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Reach for Stack for vertical rhythm, Inline for wrapping rows, Grid for auto-fit or fixed-column tracks, and Container for max-width page regions.",
        "Every primitive sets min-width: 0 on itself (and children of Stack/Grid) so long text and nested flex items never blow out narrow viewports.",
        "Avoid generic Box wrappers or responsive prop DSLs; use GridStackBelow to collapse fixed tracks cleanly at standard breakpoints.",
    ],
    accessibility: &[
        "Pass r#as with a Callback<Slot, Element> to emit semantic landmarks such as <main>, <section>, <form>, or <fieldset>.",
        "Layout primitives emit pure HTML and CSS with zero client-side JavaScript or ResizeObserver dependencies.",
    ],
    related: &["card", "dashboard-block", "sidebar", "separator"],
    rust_exports: &[
        "Stack",
        "Inline",
        "Grid",
        "Container",
        "Space",
        "LayoutAlign",
        "LayoutJustify",
        "ContainerSize",
        "GridStackBelow",
    ],
    artwork_shape: "scalloped-square",
};

/// Looks up guide metadata for `"layout"`.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    (name == "layout").then_some(&LAYOUT_GUIDE)
}

/// Renders the interactive inline preview for `"layout"` using `config.variant`.
pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    if name != "layout" {
        return rsx! { p { "No live example registered for {name}." } };
    }
    match config.variant.as_str() {
        "inline" => rsx! { InlineDemo { compact } },
        "grid-auto-fit" => rsx! { GridAutoFitDemo { compact } },
        "grid-fixed" => rsx! { GridFixedDemo { compact } },
        "container" => rsx! { ContainerDemo { compact } },
        _ => rsx! { StackDemo { compact } },
    }
}

/// Returns standalone copyable RSX source for the active `"layout"` variant.
pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    if name != "layout" {
        return String::new();
    }
    match config.variant.as_str() {
        "inline" => r#"use ariadyne_ui::ui::{
    Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Inline, LayoutAlign,
    LayoutJustify, Space,
};
use dioxus::prelude::*;

rsx! {
    Inline {
        gap: Space::Sm,
        align: Some(LayoutAlign::Center),
        justify: Some(LayoutJustify::Between),
        wrap: true,
        Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true,
            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Healthy" }
            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "SSR-safe" }
        }
        Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
            Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, "Reset" }
            Button { size: ButtonSize::Sm, variant: ButtonVariant::Accent, "Apply" }
        }
    }
}"#
        .to_string(),
        "grid-auto-fit" => r#"use ariadyne_ui::ui::{
    Card, CardDescription, CardSize, CardTitle, Grid, Space,
};
use dioxus::prelude::*;

rsx! {
    Grid {
        min_item_width: Some("12rem".to_string()),
        gap: Space::Base,
        Card { size: CardSize::Sm,
            CardTitle { "Latency" }
            CardDescription { "12.4 ms p95" }
        }
        Card { size: CardSize::Sm,
            CardTitle { "Bundles" }
            CardDescription { "Zero JS layout" }
        }
        Card { size: CardSize::Sm,
            CardTitle { "Density" }
            CardDescription { "Follows ThemeScope" }
        }
    }
}"#
        .to_string(),
        "grid-fixed" => r#"use ariadyne_ui::ui::{
    Card, CardDescription, CardSize, CardTitle, Grid, GridStackBelow, LayoutAlign, Space,
};
use dioxus::prelude::*;

rsx! {
    Grid {
        columns: Some(2),
        stack_below: Some(GridStackBelow::Md),
        gap: Space::Md,
        align: Some(LayoutAlign::Stretch),
        Card { size: CardSize::Sm,
            CardTitle { "Primary column" }
            CardDescription { "Two equal tracks above 640px." }
        }
        Card { size: CardSize::Sm,
            CardTitle { "Secondary column" }
            CardDescription { "Stacks to one column below Md." }
        }
    }
}"#
        .to_string(),
        "container" => r#"use ariadyne_ui::{
    Slot,
    ui::{Card, CardDescription, CardSize, CardTitle, Container, ContainerSize, Space, Stack},
};
use dioxus::prelude::*;

rsx! {
    Container {
        size: ContainerSize::Reading,
        padded: true,
        r#as: Some(Callback::new(|slot: Slot| rsx! {
            section { aria_label: "Reading measure", ..slot.attributes, {slot.children} }
        })),
        Stack { gap: Space::Sm,
            Card { size: CardSize::Sm,
                CardTitle { "Reading container (68ch)" }
                CardDescription { "Semantic <section> forwarded through r#as." }
            }
        }
    }
}"#
        .to_string(),
        _ => r#"use ariadyne_ui::ui::{
    Card, CardDescription, CardSize, CardTitle, LayoutAlign, Space, Stack,
};
use dioxus::prelude::*;

rsx! {
    Stack {
        gap: Space::Md,
        align: Some(LayoutAlign::Stretch),
        Card { size: CardSize::Sm,
            CardTitle { "First item" }
            CardDescription { "Vertical rhythm driven by Space::Md." }
        }
        Card { size: CardSize::Sm,
            CardTitle { "Second item" }
            CardDescription { "Built-in min-width: 0 keeps long text safe." }
        }
    }
}"#
        .to_string(),
    }
}

#[component]
fn StackDemo(compact: bool) -> Element {
    rsx! {
        div { style: "width:min(100%,28rem)",
            Stack {
                gap: if compact { Space::Sm } else { Space::Md },
                align: Some(LayoutAlign::Stretch),
                Card { size: CardSize::Sm,
                    CardTitle { "Header region" }
                    CardDescription { "Consistent vertical gap using Space tokens." }
                }
                Card { size: CardSize::Sm, variant: CardVariant::Cream,
                    CardTitle { "Body region" }
                    CardDescription { "Nested children inherit min-width: 0 safely." }
                }
                if !compact {
                    Card { size: CardSize::Sm,
                        CardTitle { "Footer region" }
                        CardDescription { "Zero JS; updates seamlessly with density." }
                    }
                }
            }
        }
    }
}

#[component]
fn InlineDemo(compact: bool) -> Element {
    rsx! {
        div { style: "width:min(100%,30rem)",
            Card { size: CardSize::Sm, variant: CardVariant::Cream,
                Inline {
                    gap: if compact { Space::Xs } else { Space::Sm },
                    align: Some(LayoutAlign::Center),
                    justify: Some(LayoutJustify::Between),
                    wrap: true,
                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true,
                        Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Healthy" }
                        Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "SSR-safe" }
                    }
                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, "Reset" }
                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Accent, "Apply" }
                    }
                }
            }
        }
    }
}

#[component]
fn GridAutoFitDemo(compact: bool) -> Element {
    rsx! {
        div { style: "width:min(100%,36rem)",
            Grid {
                min_item_width: Some(if compact { "9rem".to_string() } else { "10.5rem".to_string() }),
                gap: if compact { Space::Sm } else { Space::Base },
                Card { size: CardSize::Sm,
                    CardTitle { "Latency" }
                    CardDescription { "12.4 ms p95" }
                }
                Card { size: CardSize::Sm, variant: CardVariant::Cream,
                    CardTitle { "Overflow" }
                    CardDescription { "Guarded with min(100%, min)" }
                }
                Card { size: CardSize::Sm,
                    CardTitle { "Density" }
                    CardDescription { "Follows ThemeScope" }
                }
            }
        }
    }
}

#[component]
fn GridFixedDemo(compact: bool) -> Element {
    rsx! {
        div { style: "width:min(100%,34rem)",
            Grid {
                columns: Some(2),
                stack_below: Some(GridStackBelow::Md),
                gap: if compact { Space::Sm } else { Space::Md },
                align: Some(LayoutAlign::Stretch),
                Card { size: CardSize::Sm,
                    CardTitle { "Track 1" }
                    CardDescription { "Two columns above 640px." }
                }
                Card { size: CardSize::Sm, variant: CardVariant::Cream,
                    CardTitle { "Track 2" }
                    CardDescription { "Collapses to one below Md." }
                }
            }
        }
    }
}

#[component]
fn ContainerDemo(compact: bool) -> Element {
    rsx! {
        Container {
            size: ContainerSize::Reading,
            padded: !compact,
            r#as: Some(Callback::new(|slot: Slot| rsx! {
                section { aria_label: "Container reading measure preview", ..slot.attributes, {slot.children} }
            })),
            Stack { gap: Space::Sm,
                Card { size: CardSize::Sm, variant: CardVariant::Cream,
                    CardTitle { "ContainerSize::Reading (68ch)" }
                    CardDescription {
                        "Renders a semantic <section> with max-width capped to comfortable reading length."
                    }
                }
            }
        }
    }
}
