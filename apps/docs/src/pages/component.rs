//! Component guides and summaries for ports without an interactive guide.

use crate::{
    code_panel::CodePanel,
    examples,
    inventory::{ComponentStatus, display_title, find_entry, phase_label},
    pages::not_found::NotFound,
    preview::ComponentPreview,
    route::{Route, route_href, route_slot},
};
use ariadyne_ui::{
    Slot,
    ui::{
        Alert, AlertBody, AlertDescription, AlertPresentation, AlertTitle, AlertVariant,
        AnimatedIcon, ArticleHeadingItem, ArticleHeadings, Badge, BadgeSize, BadgeVariant,
        BodySecondary, Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
        BreadcrumbSeparator, Button, ButtonSize, ButtonVariant, Card, CardVariant, FloatLayer,
        IconSize, LivingLink, LivingLinkDirection, LivingLinkTreatment, ReadingTrail,
        ReadingTrailItem, Separator, ShapeArtwork, SignatureShape, Table, TableBody, TableCell,
        TableHead, TableHeader, TableRow, icons,
    },
};
use dioxus::prelude::*;

fn shape_for(name: &str) -> SignatureShape {
    SignatureShape::ALL
        .iter()
        .copied()
        .find(|s| s.name() == name)
        .unwrap_or(SignatureShape::Daisy12)
}

#[component]
pub(crate) fn Component(name: String) -> Element {
    let Some(entry) = find_entry(&name) else {
        return rsx! { NotFound { segments: vec!["docs".to_string(), name] } };
    };

    let title = display_title(entry.name);

    let Some(guide) = examples::guide(entry.name) else {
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
                        ariadyne_ui::ui::Display { "{title}" }
                        Badge { variant: BadgeVariant::Cream, "{phase_label(entry.phase)}" }
                        Badge { variant: BadgeVariant::BlueSoft, "{entry.category}" }
                    }
                }
                Card { variant: CardVariant::Panel, class: "docs-upcoming-card",
                    Alert {
                        variant: AlertVariant::Info,
                        presentation: Some(AlertPresentation::Note),
                        AlertBody {
                            AlertTitle { "Ported in " code { "ariadyne-ui" } }
                            AlertDescription {
                                "Interactive playground coming in Docs M5."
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
                            h2 { style: "font-size:var(--fs-title);margin-bottom:var(--s-3)", "Exports" }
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
    };

    let imports_line = if guide.rust_exports.is_empty() {
        "use ariadyne_ui::ui::*;".to_string()
    } else {
        format!(
            "use ariadyne_ui::ui::{{{}}};",
            guide.rust_exports.join(", ")
        )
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
                        ariadyne_ui::ui::Display { "{title}" }
                        Badge { variant: BadgeVariant::PinkSoft, "{entry.category}" }
                        Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "{phase_label(entry.phase)}" }
                    }
                    BodySecondary { "{guide.description}" }
                    span { class: "docs-intro-meta",
                        "Rust & Dioxus · ariadyne_ui::ui · light & dark themes · reduced motion ready"
                    }
                    DocsIntroArtwork { shape:shape_for(guide.artwork_shape) }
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
                    div { id:"usage-heading",
                        ArticleHeadings { heading_level:2, label:"Usage", items:vec![ArticleHeadingItem {
                            id:format!("usage-{name}"),title:format!("Using {title}"),meta:None,href:None
                        }] }
                    }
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
                        code { "ariadyne_ui::ui" }
                        ". Every root forwards global and element attributes via "
                        code { "attributes::merge" }
                        ", chaining event listeners rather than overwriting them."
                    }
                    CodePanel {
                        label: format!("crates/ariadyne-ui/src/ui/{}.rs", entry.name.replace('-', "_")),
                        code: imports_line,
                    }
                    Table { aria_label:"Rust API exports",
                        TableHeader { TableRow { TableHead { "Export" } TableHead { "Module" } } }
                        TableBody {
                            for sym in guide.rust_exports {
                                TableRow { key:"{sym}", TableCell { code { "{sym}" } } TableCell { "ariadyne_ui::ui" } }
                            }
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
                        "Toggle light and dark themes from the sidebar or inside the preview toolbar, and adjust global flow presets or morph categories via the Motion sheet. When "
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

#[component]
fn DocsIntroArtwork(shape: SignatureShape) -> Element {
    rsx! {
        div { class:"docs-intro-art", aria_hidden:"true", inert:true,
            FloatLayer { depth:0.0, drift:4.0, reveal_distance:0.0,
                ShapeArtwork { name:shape, ambient:true, morph_to:Some(SignatureShape::Daisy12), shadow:false, echo:true }
            }
        }
    }
}
