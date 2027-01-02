//! Live examples with persistent preview and source panels.

use super::{
    Align, AmbientBackground, AmbientBackgroundVariant, AnimatedIcon, BodySecondary, Button,
    ButtonShape, ButtonSize, ButtonVariant, CodeBlock, CopyButton, CopyResult, DepthBackground,
    DepthBackgroundVariant, Icon, IconSize, Padding, PatternBackground, PatternBackgroundVariant,
    PigmentField, Popover, PopoverContent, PopoverTrigger, Tabs, TabsContent, TabsList,
    TabsTrigger, TabsVariant, Title, icons,
};
use crate::{
    AsChild,
    attributes::{attributes, merge},
    controlled::use_controlled,
    motion::use_choreography,
};
use dioxus::prelude::*;

use PreviewBackgroundVariant as Background;

enum Paint {
    Plain,
    Pattern(PatternBackgroundVariant),
    Pigment,
    Depth(DepthBackgroundVariant),
    Ambient(AmbientBackgroundVariant),
}

// Keep the public names, accessible labels and renderers in one catalogue.
macro_rules! backgrounds {
    ($($(#[$attr:meta])* $variant:ident, $id:literal, $label:literal, $description:literal, $paint:expr;)*) => {
        /// Decoration behind a live example. Plain removes all background layers.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub enum PreviewBackgroundVariant {
            $(#[doc = $description] $(#[$attr])* $variant,)*
        }

        impl PreviewBackgroundVariant {
            /// Identifier used in markup and saved preferences.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $id,)* }
            }

            /// Look up a background by its exact identifier.
            pub fn parse(value: &str) -> Option<Self> {
                match value { $($id => Some(Self::$variant),)* _ => None }
            }

            /// Visible name of the picker choice.
            pub const fn label(self) -> &'static str {
                match self { $(Self::$variant => $label,)* }
            }

            /// Tooltip describing the paint.
            pub const fn description(self) -> &'static str {
                match self { $(Self::$variant => $description,)* }
            }

            fn paint(self) -> Paint {
                match self { $(Self::$variant => $paint,)* }
            }
        }
    };
}

backgrounds! {
    None, "none", "Plain", "No decorative background.", Paint::Plain;
    #[default] Dots, "dots", "Dots", "A quiet field of points.", Paint::Pattern(PatternBackgroundVariant::Dots);
    Grid, "grid", "Grid", "Light rules for gentle structure.", Paint::Pattern(PatternBackgroundVariant::Grid);
    Contours, "contours", "Contours", "Nested organic linework.", Paint::Pattern(PatternBackgroundVariant::Contours);
    Weave, "weave", "Weave", "Short interlaced strokes.", Paint::Pattern(PatternBackgroundVariant::Weave);
    Pebbles, "pebbles", "Pebbles", "Sparse hand-drawn outlines.", Paint::Pattern(PatternBackgroundVariant::Pebbles);
    Sunwash, "sunwash", "Sunwash", "A broad, soft paper wash.", Paint::Pattern(PatternBackgroundVariant::Sunwash);
    Folds, "folds", "Folds", "Low-contrast faceted paper.", Paint::Pattern(PatternBackgroundVariant::Folds);
    Sprouts, "sprouts", "Sprouts", "Paired seed leaves in open space.", Paint::Pattern(PatternBackgroundVariant::Sprouts);
    Pigment, "pigment", "Pigment wash", "Slowly blending color with a fine pigment texture.", Paint::Pigment;
    Pollen, "pollen", "Pollen", "Soft pieces floating at different depths.", Paint::Depth(DepthBackgroundVariant::Pollen);
    DepthContour, "depth-contour", "Depth contours", "Layered organic contours around the edges.", Paint::Depth(DepthBackgroundVariant::Contour);
    Orbital, "orbital", "Orbital", "Small orbiting shapes with perspective.", Paint::Depth(DepthBackgroundVariant::Orbital);
    AmbientDrift, "ambient-drift", "Ambient drift", "Sparse shapes drifting past the canvas edges.", Paint::Ambient(AmbientBackgroundVariant::Drift);
    AmbientOrbit, "ambient-orbit", "Ambient orbit", "A slow orbit of soft, colored shapes.", Paint::Ambient(AmbientBackgroundVariant::Orbit);
    AmbientContour, "ambient-contour", "Ambient contours", "Broad curved bands framing the content.", Paint::Ambient(AmbientBackgroundVariant::Contour);
}

const GROUPS: &[(&str, &[Background])] = &[
    (
        "Atmosphere",
        &[
            Background::Pigment,
            Background::Pollen,
            Background::DepthContour,
            Background::Orbital,
            Background::AmbientDrift,
            Background::AmbientOrbit,
            Background::AmbientContour,
        ],
    ),
    (
        "Patterns",
        &[
            Background::Dots,
            Background::Grid,
            Background::Contours,
            Background::Weave,
            Background::Pebbles,
            Background::Sunwash,
            Background::Folds,
            Background::Sprouts,
        ],
    ),
];

/// A static swatch that never mounts a live field.
#[component]
pub fn PreviewBackgroundThumbnail(
    /// Background to illustrate.
    value: PreviewBackgroundVariant,
) -> Element {
    if let Paint::Pattern(variant) = value.paint() {
        return rsx! { PatternBackground { variant, spacing: 12.0, opacity: 0.25 } };
    }
    rsx! {
        span {
            class: "v-preview-background-thumbnail",
            "data-preview-thumbnail": value.as_str(),
            aria_hidden: "true",
        }
    }
}

/// Paint a single decorative layer behind the example.
#[component]
pub fn PreviewBackgroundPaint(
    /// Currently selected background.
    value: PreviewBackgroundVariant,
) -> Element {
    let choreography = use_choreography();
    let quiet = choreography().quiet;
    let content = match value.paint() {
        Paint::Plain => return rsx! {},
        Paint::Pattern(variant) => {
            let opacity = if variant == PatternBackgroundVariant::Dots {
                0.26
            } else {
                0.20
            };
            return rsx! { PatternBackground { variant, opacity } };
        }
        Paint::Pigment => rsx! { PigmentField { speed: 0.45, intensity: 0.8, paused: quiet } },
        Paint::Depth(variant) => rsx! {
            DepthBackground {
                variant,
                density: 0.6,
                intensity: if quiet { 0.0 } else { 0.45 },
                seed: "preview",
            }
        },
        Paint::Ambient(variant) => rsx! { AmbientBackground { variant, paused: quiet } },
    };
    rsx! {
        div {
            "data-preview-background": value.as_str(),
            class: "v-preview-background",
            aria_hidden: "true",
            inert: true,
            {content}
        }
    }
}

/// A popover of grouped, selectable background swatches.
#[component]
pub fn PreviewBackgroundPicker(
    /// Choice marked as pressed.
    value: PreviewBackgroundVariant,
    /// Report the selected background before closing the popover.
    on_value_change: Callback<PreviewBackgroundVariant>,
    /// Prevent the picker from opening.
    #[props(default)]
    disabled: ReadSignal<bool>,
) -> Element {
    let mut open = use_signal(|| false);
    let choice = |item: Background| {
        let selected = item == value;
        let id = item.as_str();
        rsx! {
            Button {
                key: "{id}",
                disabled,
                shape: ButtonShape::Card,
                variant: ButtonVariant::Ghost,
                class: "v-preview-background-picker__choice",
                aria_label: item.label(),
                aria_pressed: if selected { "true" } else { "false" },
                title: item.description(),
                onclick: move |_| {
                    on_value_change.call(item);
                    open.set(false);
                },
                span { class: "v-preview-background-picker__swatch", aria_hidden: "true",
                    if item == Background::None {
                        Icon { icon: icons::BAN, size: IconSize::Sm }
                    } else {
                        PreviewBackgroundThumbnail { value: item }
                    }
                }
                span { class: "v-preview-background-picker__label",
                    {item.label()}
                    span { class: "v-preview-background-picker__check", aria_hidden: "true",
                        if selected {
                            Icon { icon: icons::CHECK, size: IconSize::Sm }
                        }
                    }
                }
            }
        }
    };
    rsx! {
        Popover {
            open,
            on_open_change: move |next| open.set(next),
            PopoverTrigger {
                disabled,
                r#as: Some(AsChild::new(move |slot: crate::Slot| rsx! {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled,
                        attributes: merge(vec![slot.attributes, attributes!(button {
                            title: if disabled() { "Background is fixed here, or switch to Preview to change it." } else { "Choose a preview background" },
                        })]),
                        {slot.children}
                    }
                })),
                Icon { icon: icons::PAINTBRUSH, size: IconSize::Sm, "aria-hidden": "true" }
                "Background"
            }
            PopoverContent {
                align: Align::End,
                collision_padding: Padding::all(12.0),
                class: "v-preview-background-picker",
                aria_label: "Choose preview background",
                div { class: "v-preview-background-picker__heading",
                    strong { "Preview backgrounds" }
                    span { "Change the canvas. Keep your example." }
                }
                div { class: "v-preview-background-picker__plain", {choice(Background::None)} }
                for &(label, choices) in GROUPS {
                    div {
                        key: "{label}",
                        class: "v-preview-background-picker__group",
                        role: "group",
                        aria_label: label,
                        strong { class: "v-preview-background-picker__group-label", "{label}" }
                        div { class: "v-preview-background-picker__choices",
                            {choices.iter().copied().map(choice)}
                        }
                    }
                }
            }
        }
    }
}

/// Pair a live example with its source and a copy action.
#[component]
pub fn Preview(
    /// Original source used by the code panel and clipboard.
    code: String,
    /// Language label and highlighting mode for the code panel.
    #[props(default = "tsx".to_string())]
    language: String,
    /// Optional heading and accessible name for the view switcher.
    title: Option<String>,
    /// Supporting text below the heading.
    description: Option<String>,
    /// Controls shown above the live example.
    controls: Option<Element>,
    /// Extra actions beside the background picker.
    actions: Option<Element>,
    /// Controlled background. Omit the change handler to fix this choice.
    pattern: ReadSignal<Option<PreviewBackgroundVariant>>,
    /// Initial background for an uncontrolled example.
    #[props(default)]
    default_pattern: PreviewBackgroundVariant,
    /// Report a background choice.
    on_pattern_change: Option<Callback<PreviewBackgroundVariant>>,
    /// Show the background chooser in the toolbar.
    #[props(default = true)]
    show_background_picker: bool,
    /// Report the result of copying the original source.
    on_copy_result: Option<EventHandler<CopyResult>>,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut view = use_signal(|| "preview".to_string());
    let fixed = pattern().is_some() && on_pattern_change.is_none();
    let (selected, change) = use_controlled(
        pattern,
        default_pattern,
        on_pattern_change.unwrap_or_default(),
    );
    let title = title.filter(|text| !text.is_empty());
    let label = title
        .as_ref()
        .map(|text| format!("{text} view"))
        .unwrap_or_else(|| "Example view".into());
    let base = attributes!(section { "data-slot": "preview", class: "v-preview" });
    let merged = merge(vec![base, attributes]);
    rsx! {
        section { ..merged,
            if let Some(text) = title {
                Title {
                    r#as: Some(AsChild::new(|slot: crate::Slot| rsx! { h3 { ..slot.attributes, {slot.children} } })),
                    "{text}"
                }
            }
            if let Some(text) = description.filter(|text| !text.is_empty()) {
                BodySecondary { "{text}" }
            }
            Tabs {
                value: view,
                on_value_change: move |next| view.set(next),
                variant: TabsVariant::Pills,
                class: "v-preview__frame",
                div { class: "v-preview__toolbar",
                    TabsList { aria_label: label,
                        TabsTrigger { value: "preview",
                            AnimatedIcon { icon: icons::EYE, size: IconSize::Sm, "aria-hidden": "true" }
                            "Preview"
                        }
                        TabsTrigger { value: "code",
                            AnimatedIcon { icon: icons::CODE, size: IconSize::Sm, "aria-hidden": "true" }
                            "Code"
                        }
                    }
                    div { class: "v-preview__actions", role: "group", aria_label: "Example tools",
                        if show_background_picker {
                            PreviewBackgroundPicker {
                                value: selected(),
                                on_value_change: change,
                                disabled: view() != "preview" || fixed,
                            }
                        }
                        {actions}
                    }
                    CopyButton { code: code.clone(), on_copy_result, "Copy code" }
                }
                TabsContent {
                    value: "preview",
                    force_mount: true,
                    hidden: view() != "preview",
                    class: "v-preview__panel",
                    if let Some(content) = controls {
                        div { class: "v-preview__controls", {content} }
                    }
                    div {
                        "data-slot": "preview-canvas",
                        class: "v-preview__canvas",
                        style: "--muted-foreground: var(--v-text-2)",
                        PreviewBackgroundPaint { value: selected() }
                        {children}
                    }
                }
                TabsContent {
                    value: "code",
                    force_mount: true,
                    hidden: view() != "code",
                    class: "v-preview__panel",
                    CodeBlock { embedded: true, code, language, title: "Example" }
                }
            }
        }
    }
}
