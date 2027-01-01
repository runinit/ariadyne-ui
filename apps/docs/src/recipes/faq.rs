//! FAQ block recipes: numbered 2-column FAQ grid and sticky sidebar FAQ with category jumps.

use super::Recipe;
use ariadyne_ui::ui::{
    Accordion, AccordionAppearance, AccordionContent, AccordionItem, AccordionMode,
    AccordionTrigger, Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Card,
    CardContent, CardDescription, CardHeader, CardSize, CardTitle, CardVariant, Container,
    ContainerSize, Grid, GridStackBelow, Inline, LayoutAlign, LayoutJustify, Space, Stack,
};
use dioxus::prelude::*;

/// Curated FAQ layout recipes (docs-only editable RSX).
pub(crate) const RECIPES: &[Recipe] = &[
    Recipe {
        id: "faq-grid",
        family: "FAQ",
        title: "Numbered 2-column FAQ grid",
        summary: "Fixed two-column Grid collapsing below 640px with numbered Accordion items and concise answers.",
        code: GRID_CODE,
    },
    Recipe {
        id: "faq-sidebar",
        family: "FAQ",
        title: "Sticky sidebar category FAQ",
        summary: "Sticky category jump buttons filtering Accordion entries inside a responsive two-pane layout.",
        code: SIDEBAR_CODE,
    },
];

/// Renders the live preview for an FAQ recipe by `id`.
pub(crate) fn render(id: &str) -> Element {
    match id {
        "faq-grid" => rsx! { GridFaqPreview {} },
        "faq-sidebar" => rsx! { SidebarFaqPreview {} },
        _ => rsx! {},
    }
}

const GRID_CODE: &str = r#"use ariadyne_ui::ui::{
    Accordion, AccordionAppearance, AccordionContent, AccordionItem, AccordionMode,
    AccordionTrigger, Badge, BadgeSize, BadgeVariant, Grid, GridStackBelow, Inline, LayoutAlign,
    Space, Stack,
};
use dioxus::prelude::*;

let items = [
    ("01", "q1", "Are layout primitives SSR-safe?", "Yes. Stack, Inline, Grid, and Container emit semantic HTML with zero JS."),
    ("02", "q2", "How do grids collapse?", "Pass stack_below: Some(GridStackBelow::Md) to collapse fixed columns below 640px."),
    ("03", "q3", "Do recipes ship in blocks?", "No. Recipes are editable RSX snippets kept inside the docs site."),
    ("04", "q4", "Can I swap surfaces?", "Every recipe inherits ThemeScope mode, density, and surface tokens."),
];

rsx! {
    Stack { gap: Space::Md,
        Accordion { mode: AccordionMode::Multiple, appearance: AccordionAppearance::Faq,
            Grid { columns: Some(2), stack_below: Some(GridStackBelow::Md), gap: Space::Md,
                for (num, value, question, answer) in items {
                    AccordionItem { key: "{value}", value: "{value}",
                        AccordionTrigger {
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "{num}" }
                                span { "{question}" }
                            }
                        }
                        AccordionContent {
                            p { "{answer}" }
                        }
                    }
                }
            }
        }
    }
}"#;

const SIDEBAR_CODE: &str = r#"use ariadyne_ui::ui::{
    Accordion, AccordionAppearance, AccordionContent, AccordionItem, AccordionMode,
    AccordionTrigger, Button, ButtonSize, ButtonVariant, Card, Inline, LayoutAlign, Space, Stack,
};
use dioxus::prelude::*;

let mut category = use_signal(|| "all");
let entries = [
    ("faq-1", "layout", "Why no Box primitive?", "Focused Stack, Inline, Grid, and Container keep markup explicit."),
    ("faq-2", "themes", "Do recipes honor Compact density?", "Yes. Spacing maps to theme CSS custom properties."),
];

rsx! {
    Inline { align: Some(LayoutAlign::Stretch), gap: Space::Lg, wrap: true,
        Card { style: "flex:1 1 12rem;max-width:100%;min-width:0;position:sticky;top:var(--s-4);align-self:start",
            nav { aria_label: "FAQ categories",
                Stack { gap: Space::Xs,
                    for (id, label) in [("all", "All"), ("layout", "Layout"), ("themes", "Themes")] {
                        Button {
                            key: "{id}",
                            full_width: true,
                            size: ButtonSize::Sm,
                            variant: if category() == id { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            onclick: move |_| category.set(id),
                            "{label}"
                        }
                    }
                }
            }
        }
        div { style: "flex:999 1 18rem;min-width:0",
            Accordion { mode: AccordionMode::Single, collapsible: true, appearance: AccordionAppearance::Faq,
                for (id, cat, q, a) in entries {
                    if category() == "all" || category() == cat {
                        AccordionItem { key: "{id}", value: "{id}",
                            AccordionTrigger { "{q}" }
                            AccordionContent { p { "{a}" } }
                        }
                    }
                }
            }
        }
    }
}"#;

const GRID_FAQ_ITEMS: &[(&str, &str, &str, &str)] = &[
    (
        "01",
        "faq-grid-1",
        "Are layout primitives SSR-safe?",
        "Yes. Stack, Inline, Grid, and Container render pure HTML and CSS without client-side scripts or ResizeObserver.",
    ),
    (
        "02",
        "faq-grid-2",
        "How do fixed columns collapse on mobile?",
        "Set stack_below: Some(GridStackBelow::Md) to fold fixed columns cleanly into a single track below 640px.",
    ),
    (
        "03",
        "faq-grid-3",
        "Are recipes compiled into ariadyne_ui::blocks?",
        "No. Recipes are docs-only editable RSX examples meant to be copied and customized inside your application.",
    ),
    (
        "04",
        "faq-grid-4",
        "Do layout gaps adapt to Compact density?",
        "Yes. Every Space token resolves through the active ThemeScope custom properties, including Standard and Compact density.",
    ),
];

#[component]
fn GridFaqPreview() -> Element {
    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Stack { gap: Space::Md,
                Inline {
                    justify: Some(LayoutJustify::Between),
                    align: Some(LayoutAlign::Center),
                    gap: Space::Sm,
                    wrap: true,
                    h3 { style: "margin:0;font-size:var(--fs-title)", "Frequently asked questions" }
                    Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "4 answers" }
                }
                Accordion {
                    mode: AccordionMode::Multiple,
                    appearance: AccordionAppearance::Faq,
                    default_values: vec!["faq-grid-1".to_string()],
                    Grid {
                        columns: Some(2),
                        stack_below: Some(GridStackBelow::Md),
                        gap: Space::Md,
                        for (num, value, question, answer) in GRID_FAQ_ITEMS {
                            AccordionItem { key: "{value}", value: "{value}",
                                AccordionTrigger {
                                    Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                        Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "{num}" }
                                        span { style: "text-align:left", "{question}" }
                                    }
                                }
                                AccordionContent {
                                    p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                                        "{answer}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct FaqEntry {
    id: &'static str,
    category: &'static str,
    question: &'static str,
    answer: &'static str,
}

const SIDEBAR_FAQ_ENTRIES: &[FaqEntry] = &[
    FaqEntry {
        id: "faq-sb-1",
        category: "layout",
        question: "Why are there no sm_*/md_* prop DSLs?",
        answer: "Explicit CSS Grid auto-fit and stack_below breakpoints stay smaller, easier to read, and work natively under SSR.",
    },
    FaqEntry {
        id: "faq-sb-2",
        category: "layout",
        question: "Can I render Stack or Container as <section>?",
        answer: "Yes. Pass r#as with a Callback<Slot, Element> to preserve attributes and forward semantic landmarks.",
    },
    FaqEntry {
        id: "faq-sb-3",
        category: "themes",
        question: "How do light and dark modes apply?",
        answer: "Wrap any recipe subtree in ThemeScope with mode and density overrides without remounting stateful inputs.",
    },
    FaqEntry {
        id: "faq-sb-4",
        category: "themes",
        question: "Should recipes use raw hex colors?",
        answer: "No. Keep all fills, borders, and copy on --v-* and --status-* custom properties so every preset stays legible.",
    },
    FaqEntry {
        id: "faq-sb-5",
        category: "access",
        question: "Is keyboard navigation built into Accordion?",
        answer: "Yes. Accordion supports Arrow keys, Home/End, Enter, and Space with aria-expanded and aria-controls.",
    },
    FaqEntry {
        id: "faq-sb-6",
        category: "access",
        question: "What happens when multiple recipes share a page?",
        answer: "Every recipe assigns a unique DOM ID prefix so labels, inputs, and status alerts never collide.",
    },
];

#[component]
fn SidebarFaqPreview() -> Element {
    let mut category = use_signal(|| "all");
    let categories = [
        ("all", "All topics"),
        ("layout", "Layout"),
        ("themes", "Themes"),
        ("access", "Accessibility"),
    ];
    let visible_count = SIDEBAR_FAQ_ENTRIES
        .iter()
        .filter(|entry| category() == "all" || entry.category == category())
        .count();

    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Inline {
                align: Some(LayoutAlign::Stretch),
                gap: Space::Lg,
                wrap: true,
                Card {
                    size: CardSize::Sm,
                    variant: CardVariant::Cream,
                    style: "flex:1 1 12rem;max-width:100%;min-width:0;position:sticky;top:var(--s-4);align-self:start",
                    CardHeader {
                        Stack { gap: Space::Xs,
                            CardTitle { "Topics" }
                            CardDescription { "Jump to a section ({visible_count} shown)." }
                        }
                    }
                    CardContent {
                        nav { aria_label: "FAQ recipe categories",
                            Stack { gap: Space::Xs,
                                for (id, label) in categories {
                                    Button {
                                        key: "{id}",
                                        full_width: true,
                                        size: ButtonSize::Sm,
                                        variant: if category() == id {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        aria_pressed: if category() == id { "true" } else { "false" },
                                        onclick: move |_| category.set(id),
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
                Stack { gap: Space::Sm, style: "flex:999 1 18rem;min-width:0",
                    Accordion {
                        mode: AccordionMode::Single,
                        collapsible: true,
                        appearance: AccordionAppearance::Faq,
                        default_value: "faq-sb-1",
                        for entry in SIDEBAR_FAQ_ENTRIES {
                            if category() == "all" || entry.category == category() {
                                AccordionItem { key: "{entry.id}", value: "{entry.id}",
                                    AccordionTrigger { "{entry.question}" }
                                    AccordionContent {
                                        p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                                            "{entry.answer}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
