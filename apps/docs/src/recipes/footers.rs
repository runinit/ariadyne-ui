//! Footer block recipes: multi-column directory footer and newsletter signup CTA card footer.

use super::Recipe;
use crate::brand::BrandMark;
use ariadyne_ui::ui::{
    Alert, AlertBody, AlertDescription, AlertIcon, AlertTitle, AlertVariant, Button, ButtonSize,
    ButtonType, ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardSize, CardTitle,
    CardVariant, Container, ContainerSize, Grid, GridStackBelow, Icon, IconButton, IconButtonSize,
    IconButtonVariant, IconSize, Inline, Input, InputSize, Label, LabelSize, LayoutAlign,
    LayoutJustify, Separator, Space, Stack, icons,
};
use dioxus::prelude::*;

/// Curated footer layout recipes (docs-only editable RSX).
pub(crate) const RECIPES: &[Recipe] = &[
    Recipe {
        id: "footers-directory",
        family: "Footers",
        title: "Multi-column directory footer",
        summary: "Auto-fit link Grid, Separator rule, copyright metadata, and accessible social IconButton links.",
        code: DIRECTORY_CODE,
    },
    Recipe {
        id: "footers-newsletter",
        family: "Footers",
        title: "Newsletter CTA card footer",
        summary: "Two-column signup Card footer with local email validation status feedback and compact legal row.",
        code: NEWSLETTER_CODE,
    },
];

/// Renders the live preview for a footer recipe by `id`.
pub(crate) fn render(id: &str) -> Element {
    match id {
        "footers-directory" => rsx! { DirectoryFooterPreview {} },
        "footers-newsletter" => rsx! { NewsletterFooterPreview {} },
        _ => rsx! {},
    }
}

fn is_valid_email(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

const DIRECTORY_CODE: &str = r##"use ariadyne_ui::ui::{
    Card, Container, ContainerSize, Grid, Icon, IconButton, IconButtonSize, IconButtonVariant,
    IconSize, Inline, LayoutAlign, LayoutJustify, Separator, Space, Stack, icons,
};
use dioxus::prelude::*;

let columns = [
    ("Product", &["Primitives", "Layouts", "Themes"][..]),
    ("Developers", &["Docs", "Snippets", "Changelog"][..]),
    ("Company", &["About", "Careers", "Contact"][..]),
    ("Resources", &["Accessibility", "License", "Status"][..]),
];

rsx! {
    Container { size: ContainerSize::Wide, padded: false,
        Card {
            footer {
                Stack { gap: Space::Lg,
                    Grid { min_item_width: Some("10rem".to_string()), gap: Space::Lg,
                        for (heading, links) in columns {
                            Stack { key: "{heading}", gap: Space::Xs,
                                strong { "{heading}" }
                                for label in links {
                                    a { key: "{label}", href: "#directory", "{label}" }
                                }
                            }
                        }
                    }
                    Separator { decorative: true }
                    Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Md, wrap: true,
                        span { "Ariadyne UI · MIT licensed" }
                        Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                            IconButton { variant: IconButtonVariant::Beige, size: IconButtonSize::Sm, aria_label: "GitHub",
                                Icon { icon: icons::GITHUB, size: IconSize::Sm }
                            }
                            IconButton { variant: IconButtonVariant::Beige, size: IconButtonSize::Sm, aria_label: "Website",
                                Icon { icon: icons::GLOBE, size: IconSize::Sm }
                            }
                            IconButton { variant: IconButtonVariant::Beige, size: IconButtonSize::Sm, aria_label: "Email",
                                Icon { icon: icons::MAIL, size: IconSize::Sm }
                            }
                        }
                    }
                }
            }
        }
    }
}"##;

const NEWSLETTER_CODE: &str = r##"use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonType, ButtonVariant, Card, CardContent, CardDescription, CardHeader,
    CardTitle, CardVariant, Container, ContainerSize, Grid, GridStackBelow, Inline, Input,
    InputSize, Label, LayoutAlign, LayoutJustify, Separator, Space, Stack,
};
use dioxus::prelude::*;

let mut email = use_signal(String::new);
let mut status = use_signal(String::new);

rsx! {
    Container { size: ContainerSize::Wide, padded: false,
        Card { variant: CardVariant::Cream,
            footer {
                Stack { gap: Space::Lg,
                    Card { variant: CardVariant::Panel,
                        Grid { columns: Some(2), stack_below: Some(GridStackBelow::Md), gap: Space::Lg, align: Some(LayoutAlign::Center),
                            CardHeader {
                                Stack { gap: Space::Xs,
                                    CardTitle { "Release notes, monthly" }
                                    CardDescription { "Local demo: validates email without sending network requests." }
                                }
                            }
                            CardContent {
                                form {
                                    novalidate: true,
                                    onsubmit: move |e: FormEvent| {
                                        e.prevent_default();
                                        let trimmed = email().trim().to_string();
                                        if trimmed.contains('@') && trimmed.contains('.') {
                                            status.set(format!("Subscribed {trimmed} locally."));
                                            email.set(String::new());
                                        } else {
                                            status.set("Enter a valid email address.".into());
                                        }
                                    },
                                    Stack { gap: Space::Xs,
                                        Label { r#for: "footer-newsletter-email", "Email address" }
                                        Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                            Input {
                                                id: "footer-newsletter-email",
                                                r#type: "email",
                                                size: InputSize::Sm,
                                                value: email,
                                                placeholder: "you@example.com",
                                                style: "flex:1 1 12rem;min-width:0",
                                                oninput: move |e: FormEvent| email.set(e.value()),
                                            }
                                            Button { r#type: ButtonType::Submit, variant: ButtonVariant::Accent, size: ButtonSize::Sm, "Subscribe" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !status().is_empty() {
                        p { role: "status", "{status}" }
                    }
                    Separator { decorative: true }
                    Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Sm, wrap: true,
                        span { "2026 Cojeev" }
                        Inline { gap: Space::Md, wrap: true,
                            a { href: "#privacy", "Privacy" }
                            a { href: "#terms", "Terms" }
                        }
                    }
                }
            }
        }
    }
}"##;

const DIRECTORY_COLUMNS: &[(&str, &[&str])] = &[
    ("Product", &["Primitives", "Layout engine", "Themes"]),
    ("Developers", &["Documentation", "RSX recipes", "Changelog"]),
    ("Company", &["About", "Handbook", "Contact"]),
    ("Resources", &["Accessibility", "MIT License", "Status"]),
];

#[component]
fn DirectoryFooterPreview() -> Element {
    let mut note =
        use_signal(|| "Select any link or social icon for a local preview note.".to_string());

    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Card { size: CardSize::Sm,
                footer {
                    Stack { gap: Space::Lg,
                        Inline {
                            justify: Some(LayoutJustify::Between),
                            align: Some(LayoutAlign::Start),
                            gap: Space::Lg,
                            wrap: true,
                            Stack { gap: Space::Xs, style: "max-width:16rem",
                                Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                    BrandMark {}
                                    strong { style: "font-size:var(--fs-body)", "Ariadyne UI" }
                                }
                                p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                                    "Tactile Rust & Dioxus components built around explicit layout tokens."
                                }
                            }
                            Grid {
                                min_item_width: Some("8.5rem".to_string()),
                                gap: Space::Lg,
                                style: "flex:999 1 24rem;min-width:0",
                                for (heading, links) in DIRECTORY_COLUMNS {
                                    Stack { key: "{heading}", gap: Space::Xs,
                                        strong { style: "font-size:var(--fs-meta)", "{heading}" }
                                        for label in *links {
                                            a {
                                                key: "{label}",
                                                href: "#recipe-footers-directory",
                                                style: "font-size:var(--fs-meta);color:var(--v-text-2);text-decoration:none",
                                                onclick: move |e: MouseEvent| {
                                                    e.prevent_default();
                                                    note.set(format!("Previewed {heading} -> {label}."));
                                                },
                                                "{label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Separator { decorative: true }
                        Inline {
                            justify: Some(LayoutJustify::Between),
                            align: Some(LayoutAlign::Center),
                            gap: Space::Md,
                            wrap: true,
                            Stack { gap: Space::Xs,
                                span { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                    "000h by Cojeev · MIT licensed · Local preview"
                                }
                                span { role: "status", style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                    "{note}"
                                }
                            }
                            Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                IconButton {
                                    variant: IconButtonVariant::Beige,
                                    size: IconButtonSize::Sm,
                                    aria_label: "GitHub profile preview",
                                    onclick: move |_| note.set("GitHub link preview (no navigation).".to_string()),
                                    Icon { icon: icons::GITHUB, size: IconSize::Sm }
                                }
                                IconButton {
                                    variant: IconButtonVariant::Beige,
                                    size: IconButtonSize::Sm,
                                    aria_label: "Social feed preview",
                                    onclick: move |_| note.set("Social link preview (no navigation).".to_string()),
                                    Icon { icon: icons::TWITTER, size: IconSize::Sm }
                                }
                                IconButton {
                                    variant: IconButtonVariant::Beige,
                                    size: IconButtonSize::Sm,
                                    aria_label: "Website preview",
                                    onclick: move |_| note.set("Website link preview (no navigation).".to_string()),
                                    Icon { icon: icons::GLOBE, size: IconSize::Sm }
                                }
                                IconButton {
                                    variant: IconButtonVariant::Beige,
                                    size: IconButtonSize::Sm,
                                    aria_label: "Email contact preview",
                                    onclick: move |_| note.set("Email link preview (no navigation).".to_string()),
                                    Icon { icon: icons::MAIL, size: IconSize::Sm }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum NewsletterState {
    #[default]
    Idle,
    Invalid,
    Subscribed(String),
}

#[component]
fn NewsletterFooterPreview() -> Element {
    let mut email = use_signal(String::new);
    let mut state = use_signal(NewsletterState::default);

    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Card { size: CardSize::Sm, variant: CardVariant::Cream,
                footer {
                    Stack { gap: Space::Lg,
                        Card { variant: CardVariant::Panel, size: CardSize::Sm,
                            Grid {
                                columns: Some(2),
                                stack_below: Some(GridStackBelow::Md),
                                gap: Space::Lg,
                                align: Some(LayoutAlign::Center),
                                CardHeader {
                                    Stack { gap: Space::Xs,
                                        CardTitle { "Release notes, monthly" }
                                        CardDescription {
                                            "One short note per release. Validated locally without any network call."
                                        }
                                    }
                                }
                                CardContent {
                                    form {
                                        novalidate: true,
                                        onsubmit: move |e: FormEvent| {
                                            e.prevent_default();
                                            let trimmed = email().trim().to_string();
                                            if is_valid_email(&trimmed) {
                                                state.set(NewsletterState::Subscribed(trimmed));
                                                email.set(String::new());
                                            } else {
                                                state.set(NewsletterState::Invalid);
                                            }
                                        },
                                        Stack { gap: Space::Sm,
                                            Label {
                                                r#for: "recipe-footers-newsletter-email",
                                                size: LabelSize::Sm,
                                                "Email address"
                                            }
                                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                                Input {
                                                    id: "recipe-footers-newsletter-email",
                                                    r#type: "email",
                                                    size: InputSize::Sm,
                                                    value: email,
                                                    placeholder: "you@example.com",
                                                    style: "flex:1 1 11rem;min-width:0",
                                                    aria_invalid: matches!(state(), NewsletterState::Invalid).then_some("true"),
                                                    aria_describedby: (!matches!(state(), NewsletterState::Idle))
                                                        .then_some("recipe-footers-newsletter-status"),
                                                    oninput: move |e: FormEvent| {
                                                        email.set(e.value());
                                                        if matches!(state(), NewsletterState::Invalid) {
                                                            state.set(NewsletterState::Idle);
                                                        }
                                                    },
                                                }
                                                Button {
                                                    r#type: ButtonType::Submit,
                                                    variant: ButtonVariant::Accent,
                                                    size: ButtonSize::Sm,
                                                    "Subscribe"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        match state() {
                            NewsletterState::Idle => rsx! {},
                            NewsletterState::Invalid => rsx! {
                                Alert {
                                    id: "recipe-footers-newsletter-status",
                                    variant: AlertVariant::Danger,
                                    AlertIcon { Icon { icon: icons::ALERT_CIRCLE, size: IconSize::Sm } }
                                    AlertBody {
                                        AlertTitle { "Invalid email" }
                                        AlertDescription { "Enter an address like name@example.com to test confirmation." }
                                    }
                                }
                            },
                            NewsletterState::Subscribed(addr) => rsx! {
                                Alert {
                                    id: "recipe-footers-newsletter-status",
                                    variant: AlertVariant::Ok,
                                    role: "status",
                                    AlertIcon { Icon { icon: icons::CHECK_CIRCLE, size: IconSize::Sm } }
                                    AlertBody {
                                        AlertTitle { "Subscribed locally" }
                                        AlertDescription { "Confirmed {addr} in preview state (no network request made)." }
                                    }
                                }
                            },
                        }
                        Separator { decorative: true }
                        Inline {
                            justify: Some(LayoutJustify::Between),
                            align: Some(LayoutAlign::Center),
                            gap: Space::Sm,
                            wrap: true,
                            span { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                "Ariadyne UI · Release digest"
                            }
                            Inline { gap: Space::Md, wrap: true,
                                span { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "Privacy" }
                                span { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "Accessibility" }
                                span { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "MIT" }
                            }
                        }
                    }
                }
            }
        }
    }
}
