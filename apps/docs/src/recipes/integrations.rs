//! Integrations block recipes: filterable directory grid and featured spotlight summary.

use super::Recipe;
use ariadyne_ui::ui::{
    Badge, BadgeSize, BadgeVariant, Button, ButtonGroup, ButtonGroupItem, ButtonSize,
    ButtonVariant, Card, CardContent, CardDescription, CardFooter, CardHeader, CardSize, CardTitle,
    CardVariant, Container, ContainerSize, Grid, GridStackBelow, Icon, IconSize, Inline,
    LayoutAlign, LayoutJustify, Separator, Space, Stack, Switch, icons,
};
use dioxus::prelude::*;

/// Curated integrations layout recipes (docs-only editable RSX).
pub(crate) const RECIPES: &[Recipe] = &[
    Recipe {
        id: "integrations-grid",
        family: "Integrations",
        title: "Integrations directory grid",
        summary: "Auto-fit Card Grid with category filter pills, live connection Switch toggles, and status Badges.",
        code: GRID_CODE,
    },
    Recipe {
        id: "integrations-spotlight",
        family: "Integrations",
        title: "Featured integration spotlight",
        summary: "Highlighted integration Card alongside a connected stack summary tracking active counts locally.",
        code: SPOTLIGHT_CODE,
    },
];

/// Renders the live preview for an integrations recipe by `id`.
pub(crate) fn render(id: &str) -> Element {
    match id {
        "integrations-grid" => rsx! { DirectoryGridPreview {} },
        "integrations-spotlight" => rsx! { SpotlightPreview {} },
        _ => rsx! {},
    }
}

const GRID_CODE: &str = r#"use ariadyne_ui::ui::{
    Badge, BadgeSize, BadgeVariant, ButtonGroup, ButtonGroupItem, Card, CardContent,
    CardDescription, CardHeader, CardSize, CardTitle, Container, ContainerSize, Grid, Inline,
    LayoutAlign, LayoutJustify, Space, Stack, Switch,
};
use dioxus::prelude::*;

let mut category = use_signal(|| Some("all".to_string()));
let mut github = use_signal(|| true);
let mut slack = use_signal(|| false);

rsx! {
    Container { size: ContainerSize::Wide, padded: false,
        Stack { gap: Space::Md,
            ButtonGroup {
                value: category,
                on_value_change: move |next: Option<String>| {
                    if let Some(val) = next { category.set(Some(val)); }
                },
                ButtonGroupItem { value: "all", "All" }
                ButtonGroupItem { value: "code", "Code" }
                ButtonGroupItem { value: "alerts", "Alerts" }
            }
            Grid { min_item_width: Some("15rem".to_string()), gap: Space::Md,
                Card { size: CardSize::Sm,
                    CardHeader {
                        Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), wrap: false, style: "width:100%",
                            CardTitle { "GitHub" }
                            Switch { checked: github, aria_label: "Toggle GitHub", on_checked_change: move |next| github.set(next) }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Xs,
                            CardDescription { "Sync pull request checks locally." }
                            Badge {
                                variant: if github() { BadgeVariant::OliveSoft } else { BadgeVariant::Default },
                                size: BadgeSize::Sm,
                                if github() { "Connected" } else { "Available" }
                            }
                        }
                    }
                }
                Card { size: CardSize::Sm,
                    CardHeader {
                        Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), wrap: false, style: "width:100%",
                            CardTitle { "Slack" }
                            Switch { checked: slack, aria_label: "Toggle Slack", on_checked_change: move |next| slack.set(next) }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Xs,
                            CardDescription { "Route release alerts to team channels." }
                            Badge {
                                variant: if slack() { BadgeVariant::OliveSoft } else { BadgeVariant::Default },
                                size: BadgeSize::Sm,
                                if slack() { "Connected" } else { "Available" }
                            }
                        }
                    }
                }
            }
        }
    }
}"#;

const SPOTLIGHT_CODE: &str = r#"use ariadyne_ui::ui::{
    Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardDescription, CardFooter, CardHeader, CardTitle, CardVariant, Grid, GridStackBelow,
    Inline, LayoutAlign, LayoutJustify, Space, Stack,
};
use dioxus::prelude::*;

let mut primary_enabled = use_signal(|| false);
let mut connected_count = use_signal(|| 2_usize);

rsx! {
    Grid { columns: Some(2), stack_below: Some(GridStackBelow::Md), gap: Space::Lg, align: Some(LayoutAlign::Stretch),
        Card { variant: CardVariant::Featured,
            CardHeader {
                Stack { gap: Space::Xs,
                    Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Featured" }
                    CardTitle { "Webhook Relay" }
                    CardDescription { "Fan out signed deployment events with retry backoff." }
                }
            }
            CardFooter {
                Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), wrap: true, style: "width:100%",
                    span { if primary_enabled() { "Active" } else { "Not connected" } }
                    Button {
                        size: ButtonSize::Sm,
                        variant: if primary_enabled() { ButtonVariant::Outline } else { ButtonVariant::Accent },
                        onclick: move |_| {
                            let next = !primary_enabled();
                            primary_enabled.set(next);
                            let cur = connected_count();
                            connected_count.set(if next { cur + 1 } else { cur.saturating_sub(1) });
                        },
                        if primary_enabled() { "Disconnect" } else { "Connect" }
                    }
                }
            }
        }
        Card {
            CardHeader { CardTitle { "Connected stack" } }
            CardContent {
                Stack { gap: Space::Sm,
                    Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "{connected_count} active" }
                    p { "Counts update immediately in local component state." }
                }
            }
        }
    }
}"#;

#[derive(Clone, Copy)]
struct IntegrationDef {
    id: &'static str,
    name: &'static str,
    category: &'static str,
    category_label: &'static str,
    summary: &'static str,
    initial_on: bool,
}

const INTEGRATIONS: &[IntegrationDef] = &[
    IntegrationDef {
        id: "github",
        name: "GitHub",
        category: "code",
        category_label: "Code",
        summary: "Sync branch status checks and release tags.",
        initial_on: true,
    },
    IntegrationDef {
        id: "slack",
        name: "Slack",
        category: "alerts",
        category_label: "Alerts",
        summary: "Deliver digest notifications to channel owners.",
        initial_on: false,
    },
    IntegrationDef {
        id: "postgres",
        name: "Postgres",
        category: "data",
        category_label: "Data",
        summary: "Read-only replica connector for quota snapshots.",
        initial_on: true,
    },
    IntegrationDef {
        id: "cloud",
        name: "Object Store",
        category: "data",
        category_label: "Data",
        summary: "Archive static bundle manifests and audit exports.",
        initial_on: false,
    },
    IntegrationDef {
        id: "webhooks",
        name: "Webhooks",
        category: "alerts",
        category_label: "Alerts",
        summary: "Signed event delivery with idempotent keys.",
        initial_on: true,
    },
    IntegrationDef {
        id: "metrics",
        name: "Telemetry",
        category: "code",
        category_label: "Code",
        summary: "Track build timings and hydration budgets.",
        initial_on: false,
    },
];

fn integration_icon(id: &str) -> ariadyne_ui::ui::IconData {
    match id {
        "github" => icons::GITHUB,
        "slack" => icons::SLACK,
        "postgres" => icons::DATABASE,
        "cloud" => icons::CLOUD,
        "webhooks" => icons::WEBHOOK,
        "metrics" => icons::BAR_CHART_3,
        _ => icons::PLUG,
    }
}

#[component]
fn DirectoryGridPreview() -> Element {
    let mut category = use_signal(|| Some("all".to_string()));
    let mut states = use_signal(|| {
        INTEGRATIONS
            .iter()
            .map(|item| item.initial_on)
            .collect::<Vec<_>>()
    });
    let active_cat = category().unwrap_or_else(|| "all".to_string());
    let connected_total = states.read().iter().filter(|on| **on).count();

    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Stack { gap: Space::Md,
                Inline {
                    justify: Some(LayoutJustify::Between),
                    align: Some(LayoutAlign::Center),
                    gap: Space::Sm,
                    wrap: true,
                    ButtonGroup {
                        aria_label: "Filter integrations by category",
                        value: category,
                        on_value_change: move |next: Option<String>| {
                            if let Some(val) = next {
                                category.set(Some(val));
                            }
                        },
                        ButtonGroupItem { value: "all", "All" }
                        ButtonGroupItem { value: "code", "Code" }
                        ButtonGroupItem { value: "alerts", "Alerts" }
                        ButtonGroupItem { value: "data", "Data" }
                    }
                    Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm,
                        "{connected_total} of {INTEGRATIONS.len()} connected"
                    }
                }
                Grid { min_item_width: Some("14rem".to_string()), gap: Space::Md,
                    for (idx, item) in INTEGRATIONS.iter().enumerate() {
                        if active_cat == "all" || item.category == active_cat {
                            {
                                let is_on = states.read().get(idx).copied().unwrap_or(false);
                                let switch_id = format!("recipe-integrations-grid-sw-{}", item.id);
                                rsx! {
                                    Card { key: "{item.id}", size: CardSize::Sm,
                                        CardHeader {
                                            Inline {
                                                justify: Some(LayoutJustify::Between),
                                                align: Some(LayoutAlign::Center),
                                                gap: Space::Sm,
                                                wrap: false,
                                                style: "width:100%",
                                                Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                                    Icon { icon: integration_icon(item.id), size: IconSize::Sm }
                                                    CardTitle { "{item.name}" }
                                                }
                                                Switch {
                                                    id: "{switch_id}",
                                                    checked: is_on,
                                                    aria_label: "Toggle {item.name} integration",
                                                    on_checked_change: move |next| {
                                                        if let Some(slot) = states.write().get_mut(idx) {
                                                            *slot = next;
                                                        }
                                                    },
                                                }
                                            }
                                        }
                                        CardContent {
                                            Stack { gap: Space::Sm,
                                                CardDescription { "{item.summary}" }
                                                Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true,
                                                    Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "{item.category_label}" }
                                                    Badge {
                                                        variant: if is_on { BadgeVariant::OliveSoft } else { BadgeVariant::Cream },
                                                        size: BadgeSize::Sm,
                                                        if is_on { "Connected" } else { "Available" }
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
        }
    }
}

const SPOTLIGHT_STACK: &[(&str, &str, bool)] = &[
    ("github", "GitHub Actions", true),
    ("webhooks", "Webhook Relay", false),
    ("postgres", "Read Replica", true),
    ("slack", "Slack Digest", false),
];

#[component]
fn SpotlightPreview() -> Element {
    let mut stack_on = use_signal(|| {
        SPOTLIGHT_STACK
            .iter()
            .map(|(_, _, initial)| *initial)
            .collect::<Vec<_>>()
    });
    let featured_on = stack_on.read().get(1).copied().unwrap_or(false);
    let connected_count = stack_on.read().iter().filter(|on| **on).count();
    let available_count = SPOTLIGHT_STACK.len().saturating_sub(connected_count);

    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Grid {
                columns: Some(2),
                stack_below: Some(GridStackBelow::Md),
                gap: Space::Lg,
                align: Some(LayoutAlign::Stretch),
                Card { variant: CardVariant::Featured,
                    CardHeader {
                        Stack { gap: Space::Sm,
                            Inline {
                                justify: Some(LayoutJustify::Between),
                                align: Some(LayoutAlign::Center),
                                gap: Space::Sm,
                                wrap: true,
                                style: "width:100%",
                                Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Featured" }
                                Badge {
                                    variant: if featured_on { BadgeVariant::OliveSoft } else { BadgeVariant::YellowSoft },
                                    size: BadgeSize::Sm,
                                    if featured_on { "Connected" } else { "Ready to enable" }
                                }
                            }
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                Icon { icon: icons::WEBHOOK, size: IconSize::Default }
                                CardTitle { "Webhook Relay" }
                            }
                            CardDescription {
                                "Deliver signed deployment and status events with deterministic replay queues."
                            }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Xs,
                            Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                Icon { icon: icons::CHECK_CIRCLE, size: IconSize::Sm }
                                span { style: "font-size:var(--fs-meta)", "Zero client secrets in browser storage" }
                            }
                            Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                Icon { icon: icons::CHECK_CIRCLE, size: IconSize::Sm }
                                span { style: "font-size:var(--fs-meta)", "Toggle locally to preview connected stack summary" }
                            }
                        }
                    }
                    CardFooter {
                        Inline {
                            justify: Some(LayoutJustify::Between),
                            align: Some(LayoutAlign::Center),
                            gap: Space::Sm,
                            wrap: true,
                            style: "width:100%",
                            span { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                if featured_on {
                                    "Relay enabled in local preview."
                                } else {
                                    "Relay currently paused."
                                }
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: if featured_on { ButtonVariant::Outline } else { ButtonVariant::Accent },
                                onclick: move |_| {
                                    if let Some(slot) = stack_on.write().get_mut(1) {
                                        *slot = !*slot;
                                    }
                                },
                                if featured_on { "Disconnect" } else { "Connect relay" }
                            }
                        }
                    }
                }
                Card { variant: CardVariant::Cream,
                    CardHeader {
                        Stack { gap: Space::Xs,
                            Inline {
                                justify: Some(LayoutJustify::Between),
                                align: Some(LayoutAlign::Center),
                                gap: Space::Sm,
                                wrap: true,
                                style: "width:100%",
                                CardTitle { "Connected stack" }
                                Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm,
                                    "{connected_count} active · {available_count} idle"
                                }
                            }
                            CardDescription { "Manage individual connectors right beside the spotlight card." }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Sm,
                            for (idx, (id, label, _)) in SPOTLIGHT_STACK.iter().enumerate() {
                                {
                                    let on = stack_on.read().get(idx).copied().unwrap_or(false);
                                    let switch_id = format!("recipe-integrations-spotlight-sw-{id}");
                                    rsx! {
                                        div { key: "{id}",
                                            Stack { gap: Space::Sm,
                                                Inline {
                                                    justify: Some(LayoutJustify::Between),
                                                    align: Some(LayoutAlign::Center),
                                                    gap: Space::Sm,
                                                    wrap: false,
                                                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                                        Icon { icon: integration_icon(id), size: IconSize::Sm }
                                                        span { style: "font-size:var(--fs-meta)", "{label}" }
                                                    }
                                                    Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                                        Badge {
                                                            variant: if on { BadgeVariant::OliveSoft } else { BadgeVariant::Default },
                                                            size: BadgeSize::Sm,
                                                            if on { "On" } else { "Off" }
                                                        }
                                                        Switch {
                                                            id: "{switch_id}",
                                                            checked: on,
                                                            aria_label: "Toggle {label}",
                                                            on_checked_change: move |next| {
                                                                if let Some(slot) = stack_on.write().get_mut(idx) {
                                                                    *slot = next;
                                                                }
                                                            },
                                                        }
                                                    }
                                                }
                                                if idx + 1 < SPOTLIGHT_STACK.len() {
                                                    Separator { decorative: true }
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
    }
}
