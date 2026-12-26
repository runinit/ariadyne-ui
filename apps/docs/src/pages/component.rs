//! Per-component documentation page for live (Phase 0–2) and upcoming (Phase 3–7) components.

use crate::{
    code_panel::CodePanel,
    examples,
    inventory::{ComponentStatus, display_title, find_entry, phase_label},
    pages::not_found::NotFound,
    preview::ComponentPreview,
    route::{Route, route_href, route_slot},
};
use cojeev_ui::{
    Slot,
    ui::{
        Alert, AlertBody, AlertDescription, AlertPresentation, AlertTitle, AlertVariant,
        AnimatedIcon, Badge, BadgeSize, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink,
        BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator, Button, ButtonSize, ButtonVariant,
        Card, CardVariant, IconSize, LivingLink, LivingLinkDirection, LivingLinkTreatment,
        ReadingTrail, ReadingTrailItem, Separator, Shape, ShapeName, icons,
    },
};
use dioxus::prelude::*;

fn shape_for(name: &str) -> ShapeName {
    ShapeName::ALL
        .iter()
        .copied()
        .find(|s| s.name() == name)
        .unwrap_or(ShapeName::Daisy12)
}

#[component]
pub(crate) fn Component(name: String) -> Element {
    let Some(entry) = find_entry(&name) else {
        return rsx! { NotFound { segments: vec!["docs".to_string(), name] } };
    };

    let title = display_title(entry.name);

    if entry.status != ComponentStatus::Done {
        return rsx! {
            article { class: "docs-article",
                Breadcrumb {
                    BreadcrumbList {
                        BreadcrumbItem {
                            BreadcrumbLink {
                                r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                                "Components"
                            }
                        }
                        BreadcrumbSeparator {}
                        BreadcrumbItem { BreadcrumbPage { "{title}" } }
                    }
                }
                header { class: "docs-intro",
                    div { class: "docs-title-row",
                        h1 { "{title}" }
                        Badge { variant: BadgeVariant::Cream, "{phase_label(entry.phase)}" }
                        Badge { variant: BadgeVariant::BlueSoft, "{entry.category}" }
                    }
                    p {
                        "This component is tracked in docs/inventory.json and scheduled for Phase {entry.phase}, Wave {entry.wave}."
                    }
                }
                Card { variant: CardVariant::Panel, class: "docs-upcoming-card",
                    Alert {
                        variant: AlertVariant::Info,
                        presentation: Some(AlertPresentation::Note),
                        AlertBody {
                            AlertTitle { "Scheduled for {phase_label(entry.phase)}, Wave {entry.wave}" }
                            AlertDescription {
                                "Tracked in docs/inventory.json and ready to slot in as Phase {entry.phase} lands."
                            }
                        }
                    }
                    div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2)",
                        Badge { variant: BadgeVariant::Default, "Wave {entry.wave}" }
                        if let Some(prim) = entry.primitive {
                            Badge { variant: BadgeVariant::OliveSoft, "primitives::{prim}" }
                        }
                    }
                    if !entry.exports.is_empty() {
                        div {
                            h2 { style: "font-size:var(--fs-title);margin-bottom:var(--s-3)", "Planned exports" }
                            div { class: "docs-exports",
                                for sym in entry.exports {
                                    Badge { key: "{sym}", variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{sym}" }
                                }
                            }
                        }
                    }
                    if !entry.deps.is_empty() {
                        div {
                            h2 { style: "font-size:var(--fs-title);margin-bottom:var(--s-3)", "Dependencies" }
                            div { class: "docs-related",
                                for dep in entry.deps {
                                    {
                                        let dep_slug = dep.to_string();
                                        let dep_title = display_title(dep);
                                        let dep_live = find_entry(dep)
                                            .is_some_and(|e| e.status == ComponentStatus::Done);
                                        rsx! {
                                            Button {
                                                key: "{dep}",
                                                variant: if dep_live { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                                size: ButtonSize::Sm,
                                                r#as: move |slot: Slot| {
                                                    route_slot(Route::Component { name: dep_slug.clone() }, slot, None)
                                                },
                                                "{dep_title}"
                                                if dep_live {
                                                    AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div {
                        Button {
                            variant: ButtonVariant::Secondary,
                            r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                            AnimatedIcon { icon: icons::ARROW_LEFT, size: IconSize::Sm }
                            "Back to catalog"
                        }
                    }
                }
            }
        };
    }

    let Some(guide) = examples::guide(entry.name) else {
        return rsx! {
            article { class: "docs-article",
                h1 { "{title}" }
                p { "Live example registration is pending for {entry.name}." }
            }
        };
    };

    let imports_line = if guide.rust_exports.is_empty() {
        "use cojeev_ui::ui::*;".to_string()
    } else {
        format!("use cojeev_ui::ui::{{{}}};", guide.rust_exports.join(", "))
    };

    let toc_items = vec![
        ReadingTrailItem {
            id: "example-heading".to_string(),
            label: rsx! { "Try it" },
            description: None,
        },
        ReadingTrailItem {
            id: "usage-heading".to_string(),
            label: rsx! { "Usage" },
            description: None,
        },
        ReadingTrailItem {
            id: "api-heading".to_string(),
            label: rsx! { "Rust API" },
            description: None,
        },
        ReadingTrailItem {
            id: "accessibility-heading".to_string(),
            label: rsx! { "Accessibility" },
            description: None,
        },
        ReadingTrailItem {
            id: "states-heading".to_string(),
            label: rsx! { "States & motion" },
            description: None,
        },
        ReadingTrailItem {
            id: "related-heading".to_string(),
            label: rsx! { "Works well with" },
            description: None,
        },
    ];

    let art_color = if entry.phase <= 1 {
        "color:var(--v-olive);--c:var(--v-olive)"
    } else {
        "color:var(--v-pink);--c:var(--v-pink)"
    };

    rsx! {
        div { class: "docs-page-grid",
            article { class: "docs-article",
                header { class: "docs-intro",
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                                    "Components"
                                }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbPage { "{title}" } }
                        }
                    }
                    div { class: "docs-title-row",
                        h1 { "{title}" }
                        Badge { variant: BadgeVariant::PinkSoft, "{entry.category}" }
                        Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "{phase_label(entry.phase)}" }
                    }
                    p { "{guide.description}" }
                    span { class: "docs-intro-meta",
                        "Rust & Dioxus · cojeev_ui::ui · light & dark themes · reduced motion ready"
                    }
                    div { class: "docs-intro-art", aria_hidden: "true",
                        Shape { name: shape_for(guide.artwork_shape), style: "{art_color}" }
                        Shape {
                            name: ShapeName::Star4,
                            class: "docs-intro-art-accent",
                            style: "color:var(--v-yellow);--c:var(--v-yellow)",
                        }
                    }
                }

                section { class: "docs-section docs-example-section", aria_labelledby: "example-heading",
                    h2 { id: "example-heading", "Try it" }
                    ComponentPreview {
                        key: "{entry.name}",
                        name: entry.name.to_string(),
                        guide,
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "usage-heading",
                    h2 { id: "usage-heading", "Using {title}" }
                    ul { class: "docs-guidance",
                        for note in guide.usage {
                            li { key: "{note}", "{note}" }
                        }
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "api-heading",
                    h2 { id: "api-heading", "Rust API" }
                    p {
                        "Import the exported components and configuration enums directly from "
                        code { "cojeev_ui::ui" }
                        ". Every root forwards global and element attributes via "
                        code { "attributes::merge" }
                        ", chaining event listeners rather than overwriting them."
                    }
                    CodePanel {
                        label: format!("crates/cojeev-ui/src/ui/{}.rs", entry.name.replace('-', "_")),
                        code: imports_line,
                    }
                    div { class: "docs-exports",
                        for sym in guide.rust_exports {
                            Badge { key: "{sym}", variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{sym}" }
                        }
                    }
                    if let Some(prim) = entry.primitive {
                        p { style: "font-size:var(--fs-small)",
                            "Backed by "
                            code { "dioxus_primitives::{prim}" }
                            " per D5 (or noted in module docs where Radix DOM parity diverges)."
                        }
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "accessibility-heading",
                    h2 { id: "accessibility-heading", "Accessibility" }
                    ul { class: "docs-guidance",
                        for note in guide.accessibility {
                            li { key: "{note}", "{note}" }
                        }
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "states-heading",
                    h2 { id: "states-heading", "States & motion" }
                    p {
                        "Toggle light and dark themes from the sidebar or inside the preview toolbar, and adjust global flow presets or morph categories via the Motion popover. When "
                        code { "prefers-reduced-motion: reduce" }
                        " or Motion Off is active, components settle immediately in their final state."
                    }
                    p {
                        "For conditional mounting and exit transitions, wrap keyed "
                        LivingLink {
                            href: route_href(&Route::Component { name: "presence".into() }),
                            direction: LivingLinkDirection::Forward,
                            treatment: LivingLinkTreatment::UnderlineStart,
                            onclick: move |e: MouseEvent| {
                                if e.modifiers().is_empty()
                                    && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                                {
                                    e.prevent_default();
                                    navigator().push(Route::Component { name: "presence".into() });
                                }
                            },
                            "MotionSurface"
                        }
                        " children inside "
                        code { "MotionPresence" }
                        "."
                    }
                }

                if !guide.related.is_empty() {
                    Separator { decorative: true, class: "docs-section-sep" }
                    nav { class: "docs-section", aria_labelledby: "related-heading",
                        h2 { id: "related-heading", "Works well with" }
                        div { class: "docs-related",
                            for &rel in guide.related {
                                {
                                    let rel_title = display_title(rel);
                                    let rel_slug = rel.to_string();
                                    let rel_done = find_entry(rel)
                                        .is_some_and(|e| e.status == ComponentStatus::Done);
                                    rsx! {
                                        Button {
                                            key: "{rel}",
                                            variant: if rel_done { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Default,
                                            r#as: move |slot: Slot| {
                                                route_slot(Route::Component { name: rel_slug.clone() }, slot, None)
                                            },
                                            "{rel_title}"
                                            if rel_done {
                                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                                            } else {
                                                Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "Soon" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            aside { class: "docs-contents",
                ReadingTrail { items: toc_items, offset: 64.0 }
            }
        }
    }
}
