//! Live documentation guides, interactive examples, and dynamic Rust/RSX snippets
//! for Batch A (11 Phase 0–2 components).

use super::{ComponentGuide, ExtraControl, icon_typecase::IconTypecase, shape_studio::ShapeStudio};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedNumber, AnimatedNumberTreatment, Button, ButtonGroup, ButtonGroupItem,
        ButtonGroupUtility, ButtonGroupUtilityItem, ButtonShape, ButtonSize, ButtonVariant,
        BuyMeCoffee, BuyMeCoffeeTone, Card, CardContent, CardDescription, CardTitle, ControlRadius,
        HeroButton, HeroButtonAppearance, HeroButtonShape, HeroButtonSize, HeroButtonVariant, Icon,
        IconButtonVariant, IconMotion, IconSize, IconTone, IconTreatment, MotionExit,
        MotionInitial, MotionPresence, MotionSurface, MotionTarget, MotionTransition,
        NumberFormatOptions, NumberFormatStyle, PresencePreset, Separator, SeparatorOrientation,
        ShapeArtworkTone, ShapeMorph, ShapeMorphVariant, SignatureShape, StateChevron,
        StateChevronDirection, SurfaceStyle, ThemeMode, ThemeScope, ThemeToggle, icons,
    },
};
use dioxus::prelude::*;

const NUMBER_PRESETS: [f64; 5] = [1240.75, 42.5, 9876.25, 0.64, -318.4];

static BUTTON_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "appearance",
    label: "Shape",
    options: &["pill", "card", "block"],
}];

static HERO_BUTTON_EXTRAS: [ExtraControl; 2] = [
    ExtraControl {
        key: "appearance",
        label: "Appearance",
        options: &[
            "liquid",
            "split-arrow",
            "paper-fold",
            "pressed-key",
            "ribbon",
            "ticket",
            "seal",
            "ink-sweep",
            "orbit",
            "sliding-window",
            "stacked-paper",
            "spotlight",
        ],
    },
    ExtraControl {
        key: "secondary",
        label: "Shape",
        options: &["organic", "capsule"],
    },
];

static ICON_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "tone",
    label: "Tone",
    options: &["pink", "current", "blue", "olive", "yellow"],
}];

static ANIMATED_ICON_EXTRAS: [ExtraControl; 2] = [
    ExtraControl {
        key: "appearance",
        label: "Treatment",
        options: &["outline", "duotone", "organic"],
    },
    ExtraControl {
        key: "tone",
        label: "Tone",
        options: &["pink", "current", "blue", "olive", "yellow"],
    },
];

static SHAPE_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "tone",
    label: "Tone",
    options: &["pink", "blue", "olive", "yellow"],
}];

static ANIMATED_NUMBER_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "appearance",
    label: "Format",
    options: &["currency", "decimal", "percent"],
}];

static BUTTON_GUIDE: ComponentGuide = ComponentGuide {
    name: "button",
    description: "Triggers an action with native button behavior and an optional busy indicator.",
    variants: &[
        "default",
        "accent",
        "secondary",
        "ghost",
        "outline",
        "danger",
    ],
    sizes: &["default", "sm", "lg"],
    configurable_radius: true,
    extra_controls: &BUTTON_EXTRAS,
    usage: &[
        "Handle activations with onclick, or pass r#type: \"submit\" when the button submits a surrounding form.",
        "Use shape: ButtonShape::Card for compact multiline choices with modest corners and wrapping; the default ButtonShape::Pill remains unchanged. Pass aria_pressed when a button acts as a toggle.",
        "Bind loading to a ReadSignal<bool> while an action is pending to prevent repeat clicks while keeping the button focusable and its treatment intact. Use disabled for unavailable actions.",
        "Render a button as another element such as a router link or anchor with r#as: move |slot: Slot| rsx! { a { ..slot.attributes, {slot.children} } }. Pass radius: ControlRadius::* to override the corner radius locally.",
    ],
    accessibility: &[
        "Give every button a clear action label, including aria_label for icon-only controls.",
        "Keep a meaningful label visible while loading; the busy state is exposed via aria_busy and clicks are suppressed without removing focus.",
    ],
    related: &["icon", "button-group", "spinner"],
    rust_exports: &[
        "Button",
        "ButtonIndicator",
        "ButtonVariant",
        "ButtonSize",
        "ButtonShape",
        "ControlRadius",
        "SurfaceStyle",
        "CornerSpec",
    ],
    artwork_shape: "pebble-soft",
};

static BUTTON_GROUP_GUIDE: ComponentGuide = ComponentGuide {
    name: "button-group",
    description: "Places related actions together and can track one selected button value.",
    variants: &["default", "pink"],
    sizes: &["sm", "default", "lg"],
    configurable_radius: true,
    extra_controls: &[],
    usage: &[
        "Give each ButtonGroupItem a distinct value. Pass an Option<String> signal to value and update it in on_value_change. Use default_value for local selection.",
        "Apply class: \"-pink\" on ButtonGroup to opt into the pink accent selection pill while keeping the shared flow indicator and morph motion.",
        "Use ButtonGroupUtility and ButtonGroupUtilityItem for adjacent icon actions that do not share selection state; set shapes: true for expressive organic silhouettes.",
    ],
    accessibility: &[
        "Name each ButtonGroup and ButtonGroupUtility with aria_label or aria_labelledby; selectable items expose their active state through aria_pressed and data-state.",
        "Give every ButtonGroupUtilityItem an explicit aria_label because utility items render icon-only buttons.",
    ],
    related: &["button", "toggle-group", "radio-group"],
    rust_exports: &[
        "ButtonGroup",
        "ButtonGroupItem",
        "ButtonGroupUtility",
        "ButtonGroupUtilityItem",
    ],
    artwork_shape: "clover-soft",
};

static BUY_ME_COFFEE_GUIDE: ComponentGuide = ComponentGuide {
    name: "buy-me-coffee",
    description: "A support poster reveals an inviting cup illustration and a real caller destination.",
    variants: &["pink", "olive", "blue", "yellow"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Supply a real destination URL with href (https:, http:, mailto:, root-relative /, or #fragment). Executable or empty URLs are rejected and render an unavailable disabled state.",
        "Pick an accent cup colour via BuyMeCoffeeTone (Yellow, Pink, Olive, or Blue) and customize title, description, and action_label for your project or studio.",
        "When target is \"_blank\", BuyMeCoffee automatically enforces rel=\"noopener noreferrer\" while merging any additional caller attributes.",
    ],
    accessibility: &[
        "Renders native anchor semantics and keyboard activation with decorative poster text and SVG artwork hidden via aria_hidden.",
        "Invalid or missing destinations expose aria_disabled=\"true\" and clear fallback copy; shared motion preferences keep essential content usable.",
    ],
    related: &["hero-button", "card"],
    rust_exports: &["BuyMeCoffee", "BuyMeCoffeeTone"],
    artwork_shape: "flower-5",
};

static HERO_BUTTON_GUIDE: ComponentGuide = ComponentGuide {
    name: "hero-button",
    description: "Twelve tactile calls to action: living ink, paper, keys, tickets and small moments of motion around one native button.",
    variants: &[
        "default",
        "accent",
        "secondary",
        "ghost",
        "outline",
        "danger",
    ],
    sizes: &["default", "sm", "lg"],
    configurable_radius: true,
    extra_controls: &HERO_BUTTON_EXTRAS,
    usage: &[
        "Select shape: HeroButtonShape::Organic (default living contour) or HeroButtonShape::Capsule (regular rim), and pass show_arrow: false to omit the animated trailing arrow.",
        "Use r#as: move |slot: Slot| rsx! { a { href: \"#go\", ..slot.attributes, {slot.children} } } for native link navigation while preserving loading, disabled, and arrow behaviors.",
        "Choose one of the 12 HeroButtonAppearance values (also enumerated in HERO_BUTTON_APPEARANCES): Liquid, SplitArrow, PaperFold, PressedKey, Ribbon, Ticket, Seal, InkSweep, Orbit, SlidingWindow, StackedPaper, or Spotlight.",
        "Variant controls the semantic surface independently from appearance and size; Spotlight tracks the pointer across the face via CSS custom properties.",
    ],
    accessibility: &[
        "Keyboard focus triggers the same arrow drawing feedback as hover, while Motion Off, Flow Off, and reduced motion settle to a static arrow.",
        "Decorative paint layers and the SlidingWindow echo span are pointer-transparent and hidden from assistive technology so the button label is announced once.",
    ],
    related: &["button", "animated-icon", "float-layer"],
    rust_exports: &[
        "HeroButton",
        "HeroButtonVariant",
        "HeroButtonSize",
        "HeroButtonShape",
        "HeroButtonAppearance",
        "HERO_BUTTON_APPEARANCES",
    ],
    artwork_shape: "sunburst-24",
};

static THEME_TOGGLE_GUIDE: ComponentGuide = ComponentGuide {
    name: "theme-toggle",
    description: "A controlled light/dark switch with a morphing sun and moon and a smooth organic page reveal.",
    variants: &["with-label", "icon-only", "custom-label"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass controlled mode (ReadSignal<ThemeMode>) and handle on_mode_change: move |(next, details)| { ... }. Keep persistence (such as localStorage) in your application.",
        "Call apply_theme(next, details) to update the document theme scope with an organic circular reveal originating from the clicked toggle, or update a local ThemeScope as shown in this preview.",
        "Pass show_label: false for a compact icon-only switch, responsive: true to collapse labels on small screens, or label: rsx! { ... } for custom copy.",
        "Shared motion settings automatically switch immediately when reduced motion or Motion Off is active.",
    ],
    accessibility: &[
        "Renders a native button with role=\"switch\", aria_label=\"Dark appearance\", and aria_checked synchronized to ThemeMode::Dark.",
        "Both Space and Enter activate the switch; calling event.prevent_default() inside onclick suppresses the mode change.",
    ],
    related: &["button", "animated-icon", "shape"],
    rust_exports: &[
        "ThemeToggle",
        "ThemeMode",
        "apply_theme",
        "ThemeChangeDetails",
        "ThemeRevealOrigin",
        "ThemeRevealOptions",
    ],
    artwork_shape: "crescent",
};

static ICON_GUIDE: ComponentGuide = ComponentGuide {
    name: "icon",
    description: "Strongly typed Lucide-derived icon constants with Cojeev micro-interactions, outline, duotone and organic treatments.",
    variants: &["outline", "duotone", "organic"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: &ICON_EXTRAS,
    usage: &[
        "Import specific constants from ariadyne_ui::ui::icons (such as icons::SEARCH or icons::HEART) so invalid names fail to compile and unused glyphs are excluded from your wasm bundle.",
        "Avoid importing or iterating over the full icon table in production apps; pass only the IconData constants your interface actually renders. The typecase above curates 96 authored marks with live replay and RSX copy.",
        "Set treatment to IconTreatment::Outline, Duotone, or Organic, and tone to Current, Pink, Blue, Olive, or Yellow. Organic reshapes the actual SVG stroke paths rather than painting a backdrop.",
        "Pair Icon with Disk for a circular tinted backdrop, or IconButton for an icon-only button action with morph and press physics.",
    ],
    accessibility: &[
        "Icon renders with aria_hidden=\"true\" by default; pair it with visible text or give a wrapping IconButton a descriptive aria_label.",
        "Default feedback motion responds once to the nearest enabled control and respects reduced motion and Motion Off settings.",
    ],
    related: &["button", "shape", "tooltip"],
    rust_exports: &[
        "Icon",
        "IconData",
        "IconSize",
        "IconTreatment",
        "IconTone",
        "IconEase",
        "Disk",
        "DiskVariant",
        "DiskSize",
        "IconButton",
        "IconButtonVariant",
        "IconButtonSize",
        "icons",
    ],
    artwork_shape: "star-4",
};

static ANIMATED_ICON_GUIDE: ComponentGuide = ComponentGuide {
    name: "animated-icon",
    description: "Replayable micro-interactions for Cojeev icons, with semantic motion families, optional treatments, and a state-aware disclosure chevron.",
    variants: &[
        "auto",
        "tremor",
        "draw",
        "spin",
        "bounce",
        "validation",
        "pulse",
        "none",
    ],
    sizes: &["lg", "default", "sm"],
    configurable_radius: false,
    extra_controls: &ANIMATED_ICON_EXTRAS,
    usage: &[
        "Place AnimatedIcon inside a named Button, link, or summary so hover, focus, and press events automatically replay its micro-interaction.",
        "Bind active (ReadSignal<Option<bool>>) to drive a processing state directly, or omit it to follow pointer and focus interaction. IconMotion::Auto picks a semantic action recipe by icon name; loader icons loop while active.",
        "Configure amplitude (0.0..=3.0; 0.0 suppresses motion), duration (0.08..=10.0 seconds), ease (IconEase), treatment, and tone independently.",
        "Use StateChevron inside disclosure triggers: omit open to follow the nearest ancestor's aria-expanded or data-state attribute, or bind open explicitly.",
    ],
    accessibility: &[
        "AnimatedIcon and StateChevron remain decorative beside a visible control label.",
        "Motion pauses offscreen, when the document is hidden, and under reduced motion or Motion Off.",
    ],
    related: &["icon", "button", "theme-toggle"],
    rust_exports: &[
        "AnimatedIcon",
        "IconMotion",
        "StateChevron",
        "StateChevronDirection",
    ],
    artwork_shape: "aster-9",
};

static SHAPE_GUIDE: ComponentGuide = ComponentGuide {
    name: "shape",
    description: "Static decorative mask silhouettes and twelve compatible living contours that smoothly morph from one shape into another.",
    variants: &["fill", "outline"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: &SHAPE_EXTRAS,
    usage: &[
        "Use Shape with any ShapeName variant for a CSS-masked decorative glyph sized to font-size. Override its fill color with the --c custom property or use r#as to render another tag.",
        "Use ShapeMorph with a SignatureShape variant to smoothly morph between any of the 12 compatible contours whenever name changes. Choose ShapeMorphVariant::Fill or ShapeMorphVariant::Outline and size via its container.",
        "Use ShapeName::ALL and SignatureShape::ALL when building pickers or cycling accents. Set label on ShapeMorph only when the silhouette conveys standalone meaning.",
    ],
    accessibility: &[
        "Shape is always decorative (aria_hidden=\"true\"). ShapeMorph is hidden by default and only exposes role=\"img\" and aria_label when a non-empty label is supplied.",
        "Under reduced motion, Motion Off, or offscreen visibility, ShapeMorph snaps immediately to the target contour.",
    ],
    related: &["icon", "badge", "avatar"],
    rust_exports: &[
        "Shape",
        "ShapeName",
        "ShapeMorph",
        "SignatureShape",
        "ShapeMorphVariant",
    ],
    artwork_shape: "daisy-12",
};

static PRESENCE_GUIDE: ComponentGuide = ComponentGuide {
    name: "presence",
    description: "MotionPresence keeps children mounted for their exits while MotionSurface coordinates arrival and departure transitions.",
    variants: &[
        "rise", "fade", "slide", "scale", "settle", "soften", "focus", "mask",
    ],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Keep MotionPresence mounted and toggle its present: ReadSignal<bool> prop instead of conditionally unmounting the boundary itself.",
        "Wrap content in MotionSurface and choose one of eight PresencePreset values: Fade, Rise, Slide, Scale, Settle, Soften, Focus, or Mask. Set initial: true on MotionPresence if initially visible children should animate on first mount.",
        "Tune timing with delay, exit_delay (clamped to 0.0..=0.6s), and exit_duration (clamped to 0.0..=2.0s). Settle, Soften, and Focus default to a gentler 420ms exit.",
        "Override individual pose or timing channels with typed initial (MotionInitial::Disabled or MotionTarget), animate (MotionTarget), exit (MotionExit or MotionTarget), and transition (MotionTransition::spring/tween/instant) props.",
        "Pass r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } } to preserve semantic elements instead of wrapping in a div.",
    ],
    accessibility: &[
        "Exiting surfaces automatically receive inert, aria_hidden=\"true\", and data-motion-exiting=\"true\" until their departure completes.",
        "Reduced motion and Motion Off settle immediately at the resolved animate pose with zero exit delay.",
    ],
    related: &["card", "button", "preview"],
    rust_exports: &[
        "MotionPresence",
        "MotionSurface",
        "PresencePreset",
        "MotionTarget",
        "MotionInitial",
        "MotionExit",
        "MotionTransition",
        "MotionCurve",
    ],
    artwork_shape: "cloud-3",
};

static SEPARATOR_GUIDE: ComponentGuide = ComponentGuide {
    name: "separator",
    description: "Divides adjacent content with a horizontal or vertical rule.",
    variants: &["horizontal", "vertical", "decorative"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Place Separator between groups of content that benefit from a clear structural boundary.",
        "Choose SeparatorOrientation::Horizontal (default) across blocks, or SeparatorOrientation::Vertical inside flex rows with a defined cross-axis height.",
        "Set decorative: true when the rule only adds visual rhythm and does not mark a thematic break.",
    ],
    accessibility: &[
        "Non-decorative separators render <hr role=\"separator\"> with aria_orientation matching the chosen orientation.",
        "Setting decorative: true switches to role=\"none\" and omits aria_orientation so screen readers skip purely visual dividers.",
    ],
    related: &["card", "marker", "resizable"],
    rust_exports: &["Separator", "SeparatorOrientation"],
    artwork_shape: "ribbon-soft",
};

static ANIMATED_NUMBER_GUIDE: ComponentGuide = ComponentGuide {
    name: "animated-number",
    description: "A smooth, interruptible number transition for totals, metrics and small moments of progress.",
    variants: &["count", "roll", "steps"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: &ANIMATED_NUMBER_EXTRAS,
    usage: &[
        "Pass value as a ReadSignal<f64>; updates animate interruptibly from the currently displayed number. Non-finite values (NaN, infinity) render fallback (an em dash by default) instead of a fabricated zero.",
        "Choose AnimatedNumberTreatment::Count (interpolated text), Roll (independent per-digit vertical tracks), or Steps (twelve hand-drawn poses before settling).",
        "Pass locale (BCP 47 tag, default \"en-US\") and NumberFormatOptions for currency, percent, decimal, compact notation, and digit bounds. On wasm32, formatting delegates to Intl.NumberFormat.",
        "Optionally set from to animate the first visible entrance from a starting number; SSR always outputs the final formatted value.",
    ],
    accessibility: &[
        "An accessible span always holds the final formatted value while the animated visual layer is marked aria_hidden=\"true\", preventing frame-by-frame screen reader chatter.",
        "Reduced motion, Motion Off, Flow Off, and offscreen updates settle immediately.",
    ],
    related: &["card", "progress", "typography"],
    rust_exports: &[
        "AnimatedNumber",
        "AnimatedNumberTreatment",
        "NumberFormatOptions",
        "NumberFormatStyle",
        "CompactDisplay",
        "CurrencySign",
        "NumberNotation",
        "SignDisplay",
        "UnitDisplay",
    ],
    artwork_shape: "squircle",
};

// ---------------------------------------------------------------------------
// Parsing helpers
// ---------------------------------------------------------------------------

fn button_variant(s: &str) -> (ButtonVariant, &'static str) {
    match s {
        "accent" => (ButtonVariant::Accent, "ButtonVariant::Accent"),
        "secondary" => (ButtonVariant::Secondary, "ButtonVariant::Secondary"),
        "ghost" => (ButtonVariant::Ghost, "ButtonVariant::Ghost"),
        "outline" => (ButtonVariant::Outline, "ButtonVariant::Outline"),
        "danger" => (ButtonVariant::Danger, "ButtonVariant::Danger"),
        _ => (ButtonVariant::Default, "ButtonVariant::Default"),
    }
}

fn button_size(s: &str) -> (ButtonSize, &'static str) {
    match s {
        "sm" => (ButtonSize::Sm, "ButtonSize::Sm"),
        "lg" => (ButtonSize::Lg, "ButtonSize::Lg"),
        _ => (ButtonSize::Default, "ButtonSize::Default"),
    }
}

fn button_shape(s: &str) -> (Option<ButtonShape>, &'static str) {
    if s == "card" {
        (Some(ButtonShape::Card), "ButtonShape::Card")
    } else {
        (None, "ButtonShape::Pill")
    }
}

fn radius_expr(radius: Option<ControlRadius>) -> Option<&'static str> {
    radius.map(|r| match r {
        ControlRadius::Square => "ControlRadius::Square",
        ControlRadius::Soft => "ControlRadius::Soft",
        ControlRadius::Round => "ControlRadius::Round",
        ControlRadius::Pill => "ControlRadius::Pill",
    })
}

fn buy_me_coffee_tone(s: &str) -> (BuyMeCoffeeTone, &'static str) {
    match s {
        "pink" => (BuyMeCoffeeTone::Pink, "BuyMeCoffeeTone::Pink"),
        "olive" => (BuyMeCoffeeTone::Olive, "BuyMeCoffeeTone::Olive"),
        "blue" => (BuyMeCoffeeTone::Blue, "BuyMeCoffeeTone::Blue"),
        _ => (BuyMeCoffeeTone::Yellow, "BuyMeCoffeeTone::Yellow"),
    }
}

fn hero_variant(s: &str) -> (HeroButtonVariant, &'static str) {
    match s {
        "accent" => (HeroButtonVariant::Accent, "HeroButtonVariant::Accent"),
        "secondary" => (HeroButtonVariant::Secondary, "HeroButtonVariant::Secondary"),
        "ghost" => (HeroButtonVariant::Ghost, "HeroButtonVariant::Ghost"),
        "outline" => (HeroButtonVariant::Outline, "HeroButtonVariant::Outline"),
        "danger" => (HeroButtonVariant::Danger, "HeroButtonVariant::Danger"),
        _ => (HeroButtonVariant::Default, "HeroButtonVariant::Default"),
    }
}

fn hero_size(s: &str) -> (HeroButtonSize, &'static str) {
    match s {
        "sm" => (HeroButtonSize::Sm, "HeroButtonSize::Sm"),
        "default" => (HeroButtonSize::Default, "HeroButtonSize::Default"),
        _ => (HeroButtonSize::Lg, "HeroButtonSize::Lg"),
    }
}

fn hero_shape(s: &str) -> (HeroButtonShape, &'static str) {
    if s == "capsule" {
        (HeroButtonShape::Capsule, "HeroButtonShape::Capsule")
    } else {
        (HeroButtonShape::Organic, "HeroButtonShape::Organic")
    }
}

fn hero_appearance(s: &str) -> (HeroButtonAppearance, &'static str) {
    match s {
        "split-arrow" => (
            HeroButtonAppearance::SplitArrow,
            "HeroButtonAppearance::SplitArrow",
        ),
        "paper-fold" => (
            HeroButtonAppearance::PaperFold,
            "HeroButtonAppearance::PaperFold",
        ),
        "pressed-key" => (
            HeroButtonAppearance::PressedKey,
            "HeroButtonAppearance::PressedKey",
        ),
        "ribbon" => (HeroButtonAppearance::Ribbon, "HeroButtonAppearance::Ribbon"),
        "ticket" => (HeroButtonAppearance::Ticket, "HeroButtonAppearance::Ticket"),
        "seal" => (HeroButtonAppearance::Seal, "HeroButtonAppearance::Seal"),
        "ink-sweep" => (
            HeroButtonAppearance::InkSweep,
            "HeroButtonAppearance::InkSweep",
        ),
        "orbit" => (HeroButtonAppearance::Orbit, "HeroButtonAppearance::Orbit"),
        "sliding-window" => (
            HeroButtonAppearance::SlidingWindow,
            "HeroButtonAppearance::SlidingWindow",
        ),
        "stacked-paper" => (
            HeroButtonAppearance::StackedPaper,
            "HeroButtonAppearance::StackedPaper",
        ),
        "spotlight" => (
            HeroButtonAppearance::Spotlight,
            "HeroButtonAppearance::Spotlight",
        ),
        _ => (HeroButtonAppearance::Liquid, "HeroButtonAppearance::Liquid"),
    }
}

fn icon_treatment(s: &str) -> (IconTreatment, &'static str) {
    match s {
        "duotone" => (IconTreatment::Duotone, "IconTreatment::Duotone"),
        "organic" => (IconTreatment::Organic, "IconTreatment::Organic"),
        _ => (IconTreatment::Outline, "IconTreatment::Outline"),
    }
}

fn icon_size(s: &str) -> (IconSize, &'static str) {
    match s {
        "sm" => (IconSize::Sm, "IconSize::Sm"),
        "lg" => (IconSize::Lg, "IconSize::Lg"),
        _ => (IconSize::Default, "IconSize::Default"),
    }
}

fn icon_tone(s: &str) -> (IconTone, &'static str) {
    match s {
        "pink" => (IconTone::Pink, "IconTone::Pink"),
        "blue" => (IconTone::Blue, "IconTone::Blue"),
        "olive" => (IconTone::Olive, "IconTone::Olive"),
        "yellow" => (IconTone::Yellow, "IconTone::Yellow"),
        _ => (IconTone::Current, "IconTone::Current"),
    }
}

fn icon_motion(s: &str) -> (IconMotion, &'static str) {
    match s {
        "tremor" => (IconMotion::Tremor, "IconMotion::Tremor"),
        "draw" => (IconMotion::Draw, "IconMotion::Draw"),
        "spin" => (IconMotion::Spin, "IconMotion::Spin"),
        "bounce" => (IconMotion::Bounce, "IconMotion::Bounce"),
        "validation" => (IconMotion::Validation, "IconMotion::Validation"),
        "pulse" => (IconMotion::Pulse, "IconMotion::Pulse"),
        "none" => (IconMotion::None, "IconMotion::None"),
        _ => (IconMotion::Auto, "IconMotion::Auto"),
    }
}

fn shape_morph_variant(s: &str) -> (ShapeMorphVariant, &'static str) {
    if s == "outline" {
        (ShapeMorphVariant::Outline, "ShapeMorphVariant::Outline")
    } else {
        (ShapeMorphVariant::Fill, "ShapeMorphVariant::Fill")
    }
}

fn shape_tone_var(s: &str) -> &'static str {
    match s {
        "pink" => "var(--v-pink)",
        "olive" => "var(--v-olive)",
        "yellow" => "var(--v-yellow)",
        "ink" => "var(--v-ink)",
        _ => "var(--v-blue)",
    }
}

fn shape_box_px(s: &str) -> &'static str {
    match s {
        "sm" => "88px",
        "lg" => "176px",
        _ => "128px",
    }
}

fn presence_preset(s: &str) -> (PresencePreset, &'static str) {
    match s {
        "fade" => (PresencePreset::Fade, "PresencePreset::Fade"),
        "slide" => (PresencePreset::Slide, "PresencePreset::Slide"),
        "scale" => (PresencePreset::Scale, "PresencePreset::Scale"),
        "settle" => (PresencePreset::Settle, "PresencePreset::Settle"),
        "soften" => (PresencePreset::Soften, "PresencePreset::Soften"),
        "focus" => (PresencePreset::Focus, "PresencePreset::Focus"),
        "mask" => (PresencePreset::Mask, "PresencePreset::Mask"),
        _ => (PresencePreset::Rise, "PresencePreset::Rise"),
    }
}

fn number_treatment(s: &str) -> (AnimatedNumberTreatment, &'static str) {
    match s {
        "roll" => (
            AnimatedNumberTreatment::Roll,
            "AnimatedNumberTreatment::Roll",
        ),
        "steps" => (
            AnimatedNumberTreatment::Steps,
            "AnimatedNumberTreatment::Steps",
        ),
        _ => (
            AnimatedNumberTreatment::Count,
            "AnimatedNumberTreatment::Count",
        ),
    }
}

fn number_format(style_key: &str) -> (NumberFormatOptions, &'static str) {
    match style_key {
        "decimal" => (
            NumberFormatOptions {
                minimum_fraction_digits: Some(2),
                maximum_fraction_digits: Some(2),
                ..Default::default()
            },
            "NumberFormatOptions { minimum_fraction_digits: Some(2), maximum_fraction_digits: Some(2), ..Default::default() }",
        ),
        "percent" => (
            NumberFormatOptions {
                style: Some(NumberFormatStyle::Percent),
                maximum_fraction_digits: Some(1),
                ..Default::default()
            },
            "NumberFormatOptions { style: Some(NumberFormatStyle::Percent), maximum_fraction_digits: Some(1), ..Default::default() }",
        ),
        _ => (
            NumberFormatOptions {
                style: Some(NumberFormatStyle::Currency),
                currency: Some("USD".into()),
                ..Default::default()
            },
            "NumberFormatOptions { style: Some(NumberFormatStyle::Currency), currency: Some(\"USD\".into()), ..Default::default() }",
        ),
    }
}

fn number_font_size(s: &str) -> &'static str {
    match s {
        "sm" => "clamp(24px, 5vw, 48px)",
        "lg" => "clamp(36px, 8vw, 80px)",
        _ => "clamp(30px, 7vw, 68px)",
    }
}

fn signature_shape_rust(shape: SignatureShape) -> &'static str {
    match shape {
        SignatureShape::Daisy12 => "SignatureShape::Daisy12",
        SignatureShape::Petal7 => "SignatureShape::Petal7",
        SignatureShape::Aster9 => "SignatureShape::Aster9",
        SignatureShape::Sunburst24 => "SignatureShape::Sunburst24",
        SignatureShape::CloverSoft => "SignatureShape::CloverSoft",
        SignatureShape::Cloud3 => "SignatureShape::Cloud3",
        SignatureShape::PebbleSoft => "SignatureShape::PebbleSoft",
        SignatureShape::PebbleTall => "SignatureShape::PebbleTall",
        SignatureShape::RibbonSoft => "SignatureShape::RibbonSoft",
        SignatureShape::ScallopedSquare => "SignatureShape::ScallopedSquare",
        SignatureShape::Cushion => "SignatureShape::Cushion",
        SignatureShape::SeedWing => "SignatureShape::SeedWing",
    }
}

fn shape_artwork_tone(raw: &str) -> ShapeArtworkTone {
    match raw {
        "blue" => ShapeArtworkTone::Blue,
        "olive" => ShapeArtworkTone::Olive,
        "yellow" => ShapeArtworkTone::Yellow,
        _ => ShapeArtworkTone::Pink,
    }
}

// ---------------------------------------------------------------------------
// Interactive examples
// ---------------------------------------------------------------------------

#[component]
fn ButtonExample(config: PreviewConfig, compact: bool) -> Element {
    let mut busy = use_signal(|| false);
    let mut clicks = use_signal(|| 0u32);
    let mut cut_clicks = use_signal(|| 0u32);
    let mut note_busy = use_signal(|| false);
    let mut notes = use_signal(|| 0u32);
    let mut fail = use_signal(|| false);
    let mut failed = use_signal(|| false);
    let (variant, _) = button_variant(&config.variant);
    let (size, _) = button_size(&config.size);
    let (shape, _) = button_shape(&config.appearance);
    let is_card = shape == Some(ButtonShape::Card);
    let block = config.appearance == "block";

    if compact {
        return rsx! {
            Button {
                variant,
                size,
                shape,
                full_width: block,
                radius: config.radius,
                onclick: move |_| clicks += 1,
                if is_card {
                    span { style: "display:grid;gap:2px;text-align:left",
                        strong { "Action" }
                        small { style: "color:var(--v-text-2);font-weight:400", "Multiline choice" }
                    }
                } else {
                    "Action"
                }
            }
        };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-4);width:100%;justify-items:start",
            div { style: "width:100%;display:grid;gap:var(--s-2);justify-items:start",
                Button {
                    full_width: block, variant, size, shape, radius: config.radius,
                    loading: note_busy,
                    onclick: move |_| async move {
                        if note_busy() { return; }
                        let should_fail = fail();
                        note_busy.set(true);
                        let _ = document::eval("await new Promise(resolve => setTimeout(resolve, 750)); return null;").await;
                        failed.set(should_fail);
                        if !should_fail { notes += 1; }
                        note_busy.set(false);
                    },
                    if note_busy() { "Adding…" } else if failed() { "Retry example" } else { "Add a note" }
                }
                if block {
                    Button { full_width: true, variant, size, radius: config.radius, disabled: true, "Disabled" }
                }
                Button {
                    size: ButtonSize::Sm, variant: ButtonVariant::Outline, disabled: note_busy,
                    aria_pressed: if fail() { "true" } else { "false" },
                    onclick: move |_| fail.toggle(),
                    if fail() { "Outcome: failure" } else { "Outcome: success" }
                }
                p { role: "status", style: "margin:0",
                    if note_busy() { "Running the local example… " }
                    else if failed() { "The example action failed. Choose success and retry. " }
                    if notes() == 1 { "1 note added in this example." }
                    else { "{notes()} notes added in this example." }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center",
                Button {
                    variant,
                    size,
                    shape,
                    radius: config.radius,
                    loading: busy,
                    onclick: move |_| clicks += 1,
                    if is_card {
                        span { style: "display:grid;gap:2px;text-align:left",
                            strong {
                                if busy() { "Saving changes…" } else { "Save changes" }
                            }
                            small { style: "color:var(--v-text-2);font-weight:400",
                                "Card-shaped multiline action"
                            }
                        }
                    } else if busy() {
                        "Saving…"
                    } else {
                        "Save changes"
                    }
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    size,
                    radius: config.radius,
                    aria_pressed: if busy() { "true" } else { "false" },
                    onclick: move |_| busy.toggle(),
                    if busy() { "Stop loading" } else { "Simulate loading" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size,
                    radius: config.radius,
                    disabled: true,
                    "Disabled"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size,
                    radius: config.radius,
                    r#as: move |slot: Slot| rsx! {
                        a { href: "#button-link-demo", ..slot.attributes, {slot.children} }
                    },
                    "Slotted link"
                }
            }
            p {
                role: "status",
                "aria-live": "polite",
                style: "margin:0;font-size:var(--fs-sm);color:var(--v-text-2)",
                "Activations: {clicks()} · State: "
                if busy() { "loading (aria-busy)" } else { "ready" }
            }
            div {
                "data-testid": "cut-surface-showcase",
                style: "display:grid;gap:var(--s-3);width:100%;justify-items:start;padding-top:var(--s-3);border-top:1px solid var(--v-border)",
                strong { style: "font-size:var(--fs-sm);color:var(--v-text-2)",
                    "Cut & asymmetric surfaces"
                }
                div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center",
                    Button {
                        "data-testid": "cut-btn-ltr",
                        variant,
                        size,
                        surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                        onclick: move |_| cut_clicks += 1,
                        "Cut 8px action"
                    }
                    Button {
                        "data-testid": "cut-btn-outline",
                        variant: ButtonVariant::Outline,
                        size,
                        surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                        onclick: move |_| cut_clicks += 1,
                        "Cut outline"
                    }
                    Button {
                        "data-testid": "cut-btn-clamped",
                        variant: ButtonVariant::Accent,
                        size: ButtonSize::Sm,
                        surface: Some(SurfaceStyle::cut_diagonal(24.0)),
                        onclick: move |_| cut_clicks += 1,
                        "Clamped"
                    }
                    div { dir: "rtl", "data-testid": "cut-btn-rtl-wrap",
                        Button {
                            "data-testid": "cut-btn-rtl",
                            variant: ButtonVariant::Secondary,
                            size,
                            surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                            onclick: move |_| cut_clicks += 1,
                            "RTL cut action"
                        }
                    }
                }
                p {
                    role: "status",
                    "aria-live": "polite",
                    style: "margin:0;font-size:var(--fs-sm);color:var(--v-text-2)",
                    "Cut surface clicks: "
                    span { "data-testid": "cut-clicks", "{cut_clicks()}" }
                }
            }
        }
    }
}

#[component]
fn ScheduleRange(
    range: Signal<Option<String>>,
    size: ButtonSize,
    radius: Option<ControlRadius>,
    class: Option<&'static str>,
    show_icons: bool,
) -> Element {
    let mut buttons = use_signal(|| [None::<std::rc::Rc<MountedData>>, None, None]);
    let items = [
        ("day", "Day", icons::SUN),
        ("week", "Week", icons::CALENDAR),
        ("month", "Month", icons::CLOCK),
    ];
    rsx! {
        ButtonGroup {
            style: "width:100%",
            class,
            value: range,
            on_value_change: move |next| range.set(next),
            aria_label: "Schedule range",
            for (index, (value, label, icon)) in items.into_iter().enumerate() {
                ButtonGroupItem {
                    key: "{value}",
                    value, size, radius,
                    tabindex: if range.read().as_deref() == Some(value) { "0" } else { "-1" },
                    attributes: vec![
                        dioxus::html::events::onmounted(move |event: MountedEvent| buttons.write()[index] = Some(event.data())),
                        dioxus::html::events::onkeydown(move |event: KeyboardEvent| {
                            let next = match event.key() {
                                Key::ArrowLeft => (index + 2) % 3,
                                Key::ArrowRight => (index + 1) % 3,
                                Key::Home => 0,
                                Key::End => 2,
                                _ => return,
                            };
                            event.prevent_default();
                            range.set(Some(items[next].0.to_string()));
                            let target = buttons.read()[next].clone();
                            if let Some(target) = target {
                                spawn(async move { let _ = target.set_focus(true).await; });
                            }
                        }),
                    ],
                    if show_icons { Icon { icon, size: IconSize::Sm, feedback: false } }
                    "{label}"
                }
            }
        }
    }
}

#[component]
fn ButtonGroupExample(config: PreviewConfig, compact: bool) -> Element {
    let range = use_signal(|| Some("week".to_string()));
    let mut shaped = use_signal(|| false);
    let mut show_icons = use_signal(|| false);
    let mut utility_msg = use_signal(|| "No quick action run yet.".to_string());
    let mut local_radius = use_signal(|| None::<ControlRadius>);
    use_effect(use_reactive((&config.radius,), move |_| {
        local_radius.set(None)
    }));
    let (size, _) = button_size(&config.size);
    let group_class = (config.variant == "pink").then_some("-pink");
    let (overview, note_count) = match range.read().as_deref() {
        Some("day") => ("Day overview", "2 notes today"),
        Some("month") => ("Month overview", "38 notes this month"),
        _ => ("Week overview", "12 notes this week"),
    };
    let item_radius = local_radius()
        .or(config.radius)
        .or(Some(ControlRadius::Soft));

    if compact {
        return rsx! { ScheduleRange { range, size, radius: config.radius, class: group_class, show_icons: true } };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-5);width:100%;justify-items:center",
            div { style: "display:grid;gap:var(--s-2);width:100%",
                ScheduleRange { range, size, radius: item_radius, class: group_class, show_icons: show_icons() }
                Card { style: "width:100%", role: "status",
                    CardTitle { "{overview}" }
                    CardDescription { "{note_count}" }
                }
                div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2)",
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        aria_pressed: if show_icons() { "true" } else { "false" },
                        onclick: move |_| show_icons.toggle(),
                        "Show range icons"
                    }
                    Button {
                        "data-testid": "group-radius-toggle",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            let next = if item_radius == Some(ControlRadius::Square) {
                                ControlRadius::Soft
                            } else {
                                ControlRadius::Square
                            };
                            local_radius.set(Some(next));
                        },
                        match item_radius {
                            Some(ControlRadius::Square) => "Radius: Square (0px)",
                            Some(ControlRadius::Round) => "Radius: Round",
                            Some(ControlRadius::Pill) => "Radius: Pill",
                            _ => "Radius: Soft (8px)",
                        }
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;justify-content:center;gap:var(--s-3);align-items:center",
                ButtonGroupUtility {
                    shapes: shaped(),
                    aria_label: "Quick actions",
                    ButtonGroupUtilityItem {
                        aria_label: "Search",
                        onclick: move |_| utility_msg.set("Triggered: Search".to_string()),
                        Icon { icon: icons::SEARCH, size: IconSize::Sm, feedback: false }
                    }
                    ButtonGroupUtilityItem {
                        aria_label: "Add item",
                        onclick: move |_| utility_msg.set("Triggered: Add item".to_string()),
                        Icon { icon: icons::PLUS, size: IconSize::Sm, feedback: false }
                    }
                    ButtonGroupUtilityItem {
                        aria_label: "Share",
                        onclick: move |_| utility_msg.set("Triggered: Share".to_string()),
                        Icon { icon: icons::SHARE, size: IconSize::Sm, feedback: false }
                    }
                    ButtonGroupUtilityItem {
                        variant: IconButtonVariant::Ink,
                        aria_label: "Settings",
                        onclick: move |_| utility_msg.set("Triggered: Settings".to_string()),
                        Icon { icon: icons::SETTINGS, size: IconSize::Sm, feedback: false }
                    }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    aria_pressed: if shaped() { "true" } else { "false" },
                    onclick: move |_| shaped.toggle(),
                    if shaped() { "Organic shapes: On" } else { "Organic shapes: Off" }
                }
            }
            p {
                style: "margin:0;font-size:var(--fs-xs);color:var(--v-text-2)",
                "{utility_msg()}"
            }
        }
    }
}

#[component]
fn BuyMeCoffeeExample(config: PreviewConfig, compact: bool) -> Element {
    let mut unsafe_demo = use_signal(|| false);
    let (tone, _) = buy_me_coffee_tone(&config.variant);
    let scope = dioxus::core::current_scope_id();
    let support_id = format!("buy-me-coffee-support-{}", scope.0);
    let href = if unsafe_demo() {
        "javascript:alert(1)".into()
    } else {
        format!("#{support_id}")
    };

    rsx! {
        div { style: "display:grid;justify-items:center;gap:var(--s-6);width:100%;min-width:0",
            BuyMeCoffee {
                href,
                tone,
                action_label: "Ways to support",
            }
            section {
                id: support_id,
                tabindex: "-1",
                style: "padding:20px;border-radius:18px;background:var(--v-beige);max-width:420px",
                strong { "Help good work grow." }
                p { style: "font-size:14px;line-height:1.5;margin:0",
                    "Share feedback, contribute an improvement, or recommend the library. This demo opens support information without taking a payment."
                }
            }
            if !compact {
                div { style: "display:flex;flex-wrap:wrap;justify-content:center;gap:var(--s-3);align-items:center",
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        aria_pressed: if unsafe_demo() { "true" } else { "false" },
                        onclick: move |_| unsafe_demo.toggle(),
                        if unsafe_demo() { "Restore local support link" } else { "Test unsafe URL guard" }
                    }
                    span { role: "status", style: "font-size:var(--fs-xs);color:var(--v-text-2)",
                        if unsafe_demo() {
                            "Blocked javascript: URL → aria-disabled=\"true\""
                        }
                    }
                }
            }
        }
    }
}

fn hero_concept(appearance: &str, shape: HeroButtonShape) -> (&'static str, &'static str) {
    match appearance {
        "split-arrow" => ("Start something", "The arrow has its own sliding tab."),
        "paper-fold" => (
            "Open a new chapter",
            "A folded corner lifts from the paper.",
        ),
        "pressed-key" => ("Make it happen", "A raised key settles under your pointer."),
        "ribbon" => (
            "Follow your curiosity",
            "A directional ribbon pulls its trailing stripes.",
        ),
        "ticket" => (
            "Keep my place",
            "A perforated admission ticket with a moving stub.",
        ),
        "seal" => ("Made for you", "An organic seal turns its inner rim."),
        "ink-sweep" => ("Leave your mark", "A stroke of ink grows behind the words."),
        "orbit" => (
            "Explore an idea",
            "A small satellite follows the arrow's orbit.",
        ),
        "sliding-window" => (
            "A fresh perspective",
            "The words roll through a clipped window.",
        ),
        "stacked-paper" => (
            "Start a collection",
            "Two offset sheets fan beneath the top page.",
        ),
        "spotlight" => (
            "Find your focus",
            "A quiet pool of light follows the pointer.",
        ),
        _ if shape == HeroButtonShape::Capsule => (
            "Take the next step",
            "The same drawing arrow, inside a regular resting rim.",
        ),
        _ => (
            "Make something yours",
            "The original living contour and coiling arrow.",
        ),
    }
}

#[component]
fn HeroButtonExample(config: PreviewConfig, compact: bool) -> Element {
    let mut count = use_signal(|| 0u32);
    let mut show_arrow = use_signal(|| true);
    let mut busy = use_signal(|| false);
    let mut disabled = use_signal(|| false);
    let (variant, _) = hero_variant(&config.variant);
    let (size, _) = hero_size(&config.size);
    let (appearance, _) = hero_appearance(&config.appearance);
    let (shape, _) = hero_shape(&config.secondary);
    let (concept_label, concept_cue) = hero_concept(&config.appearance, shape);

    if compact {
        return rsx! {
            div { class: "v-hero-demo", "data-compact": "true",
                HeroButton {
                    variant,
                    size: HeroButtonSize::Sm,
                    appearance,
                    shape,
                    radius: config.radius,
                    onclick: move |_| count += 1,
                    "Explore"
                }
            }
        };
    }

    let status_text = match count() {
        0 => "Hover, focus or activate to try it.".to_string(),
        1 => "1 local action.".to_string(),
        n => format!("{n} local actions."),
    };

    rsx! {
        div { class: "v-hero-demo", style: "width:100%",
            HeroButton {
                variant,
                size,
                appearance,
                shape,
                radius: config.radius,
                show_arrow: show_arrow(),
                loading: busy,
                disabled,
                onclick: move |_| count += 1,
                "{concept_label}"
            }
            ariadyne_ui::ui::Meta { "{concept_cue}" }
            ariadyne_ui::ui::Meta {
                role: "status",
                "aria-live": "polite",
                "{status_text}"
            }
            div { style: "display:flex;flex-wrap:wrap;justify-content:center;gap:var(--s-2);align-items:center",
                HeroButton {
                    variant: HeroButtonVariant::Outline,
                    size: HeroButtonSize::Sm,
                    appearance,
                    shape,
                    radius: config.radius,
                    r#as: move |slot: Slot| rsx! {
                        a { href: "#hero-link-demo", ..slot.attributes, {slot.children} }
                    },
                    "As link"
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    style: "min-height:44px",
                    aria_pressed: if show_arrow() { "true" } else { "false" },
                    onclick: move |_| show_arrow.toggle(),
                    if show_arrow() { "Hide arrow" } else { "Show arrow" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    style: "min-height:44px",
                    aria_pressed: if busy() { "true" } else { "false" },
                    onclick: move |_| busy.toggle(),
                    if busy() { "Stop loading" } else { "Simulate loading" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    style: "min-height:44px",
                    aria_pressed: if disabled() { "true" } else { "false" },
                    onclick: move |_| disabled.toggle(),
                    if disabled() { "Enable action" } else { "Disable action" }
                }
            }
        }
    }
}

fn theme_toggle_dimensions(size: &str) -> (&'static str, &'static str) {
    match size {
        "sm" => ("40px", "96px"),
        "lg" => ("52px", "128px"),
        _ => ("44px", "112px"),
    }
}

#[component]
fn ThemeToggleExample(config: PreviewConfig, compact: bool) -> Element {
    let mut mode = use_signal(|| ThemeMode::Light);
    let show_label = config.variant != "icon-only";
    let custom_label = (config.variant == "custom-label").then(|| {
        if mode() == ThemeMode::Dark {
            rsx! { "Night" }
        } else {
            rsx! { "Day" }
        }
    });
    let (height, labelled_width) = theme_toggle_dimensions(&config.size);
    let width = if show_label { labelled_width } else { height };
    let scope_mode = if mode() == ThemeMode::Dark {
        "dark"
    } else {
        "light"
    };

    rsx! {
        ThemeScope {
            mode: Some(mode()),
            style: "display:grid;gap:var(--s-4);width:100%;color:var(--v-text)",
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center",
                ThemeToggle {
                    mode: mode(),
                    show_label,
                    label: custom_label,
                    style: "height:{height};width:{width};min-width:{width}",
                    on_mode_change: move |(next, _)| mode.set(next),
                }
                if !compact {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| mode.set(mode().toggled()),
                        "Flip mode"
                    }
                }
            }
            if !compact {
                Card { style: "width:100%;background:var(--v-canvas);color:var(--v-text)",
                    CardContent {
                        CardTitle { if mode() == ThemeMode::Dark { "A quieter evening" } else { "Room for a bright idea" } }
                        p { "Selected appearance: {scope_mode}. This preview keeps the choice local." }
                    }
                }
                p { style: "margin:0;font-size:var(--fs-sm);color:var(--v-text-2)",
                    "Use the page’s appearance switch for the full organic reveal."
                }
            }
        }
    }
}

#[component]
fn IconExample(config: PreviewConfig, compact: bool) -> Element {
    let (size, _) = icon_size(&config.size);
    rsx! {
        IconTypecase {
            animated: false,
            size,
            initial_variant: config.variant,
            initial_tone_name: config.tone,
            compact,
        }
    }
}

#[component]
fn AnimatedIconExample(config: PreviewConfig, compact: bool) -> Element {
    let mut open = use_signal(|| false);
    let (preset, _) = icon_motion(&config.variant);
    let (size, _) = icon_size(&config.size);

    if compact {
        return rsx! {
            IconTypecase {
                animated: true,
                preset,
                size,
                initial_variant: config.appearance,
                initial_tone_name: config.tone,
                compact: true,
            }
        };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-6);width:100%",
            IconTypecase {
                animated: true,
                preset,
                size,
                initial_variant: config.appearance,
                initial_tone_name: config.tone,
                compact: false,
            }
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    aria_expanded: if open() { "true" } else { "false" },
                    onclick: move |_| open.toggle(),
                    "StateChevron (Down)"
                    StateChevron { direction: StateChevronDirection::Down }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "data-state": if open() { "open" } else { "closed" },
                    onclick: move |_| open.toggle(),
                    "StateChevron (Right)"
                    StateChevron { direction: StateChevronDirection::Right }
                }
                span { style: "font-size:var(--fs-xs);color:var(--v-text-2)",
                    if open() { "Open" } else { "Closed" }
                }
            }
        }
    }
}

#[component]
fn ShapeExample(config: PreviewConfig, compact: bool) -> Element {
    let (variant, _) = shape_morph_variant(&config.variant);
    let color = shape_tone_var(&config.tone);

    if compact {
        return rsx! {
            div { style: "width:72px;height:72px;color:{color}",
                ShapeMorph {
                    name: SignatureShape::Daisy12,
                    variant,
                    label: "Daisy silhouette",
                }
            }
        };
    }

    rsx! {
        ShapeStudio {
            eyebrow: "The shape studio",
            initial_filled: config.variant != "outline",
            initial_tone: shape_artwork_tone(&config.tone),
            initial_ambient: false,
        }
    }
}

#[component]
fn PresenceExample(config: PreviewConfig, compact: bool) -> Element {
    let mut shown = use_signal(|| true);
    let (preset, preset_rust) = presence_preset(&config.variant);

    if compact {
        return rsx! {
            div {
                style: "padding:var(--s-3) var(--s-4);border-radius:var(--r-md);background:var(--v-pink-soft);color:var(--v-ink);font-size:var(--fs-sm);font-weight:600",
                "{config.variant}"
            }
        };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-4);width:100%;max-width:460px;min-height:172px;align-content:start",
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Accent,
                    onclick: move |_| shown.toggle(),
                    if shown() { "Hide surface" } else { "Show surface" }
                }
                span { style: "font-size:var(--fs-xs);color:var(--v-text-2)",
                    code { "{preset_rust}" }
                }
            }
            if !shown() {
                p { role: "status", "The result has left the stage. Show it to play the entrance again." }
            }
            div { style: "display:grid;gap:var(--s-2);min-height:108px;align-content:start",
                MotionPresence { present: shown,
                    MotionSurface {
                        preset,
                        style: "padding:var(--s-4);border:1px solid var(--v-border);border-radius:var(--r-lg);background:var(--v-pink-soft);color:var(--v-ink)",
                        strong { "Mounted through exit" }
                        p { style: "margin:var(--s-1) 0 0;font-size:var(--fs-sm);color:var(--v-text-2)",
                            "Exiting surfaces receive inert and aria-hidden until their departure finishes."
                        }
                    }
                }
                MotionPresence { present: shown,
                    MotionSurface {
                        preset,
                        initial: MotionInitial::Target(MotionTarget::new().y(18.0)),
                        transition: MotionTransition::spring(260.0, 24.0, 1.0),
                        exit: MotionExit::new(MotionTarget::new().scale(0.96))
                            .transition(MotionTransition::tween(0.24, [0.4, 0.0, 1.0, 1.0])),
                        delay: 0.06,
                        exit_delay: 0.08,
                        exit_duration: 0.35,
                        r#as: move |slot: Slot| rsx! {
                            p {
                                style: "margin:0;font-size:var(--fs-xs);color:var(--v-text-2)",
                                ..slot.attributes,
                                {slot.children}
                            }
                        },
                        "Slotted paragraph using typed initial/transition/exit overrides."
                    }
                }
            }
        }
    }
}

#[component]
fn SeparatorExample(config: PreviewConfig, compact: bool) -> Element {
    let vertical = config.variant == "vertical";
    let decorative = config.variant == "decorative";

    if compact {
        if vertical {
            return rsx! {
                div { style: "display:flex;align-items:center;gap:var(--s-3);height:28px;font-size:var(--fs-sm)",
                    "Left"
                    Separator { orientation: SeparatorOrientation::Vertical }
                    "Right"
                }
            };
        }
        return rsx! {
            div { style: "display:grid;gap:var(--s-2);width:100%;max-width:180px",
                span { style: "font-size:var(--fs-xs);color:var(--v-text-2)", "Above" }
                Separator { decorative }
                span { style: "font-size:var(--fs-xs);color:var(--v-text-2)", "Below" }
            }
        };
    }

    if vertical {
        return rsx! {
            div { style: "display:grid;gap:var(--s-3);width:100%;justify-items:start",
                div { style: "display:flex;align-items:center;gap:var(--s-4);height:44px;font-size:var(--fs-sm);color:var(--v-ink)",
                    span { "Notes" }
                    Separator { orientation: SeparatorOrientation::Vertical }
                    span { "Ideas" }
                }
                p { style: "margin:0;font-size:var(--fs-xs);color:var(--v-text-2)",
                    "role=\"separator\" aria-orientation=\"vertical\""
                }
            }
        };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;max-width:420px",
            div {
                strong { "Design principles" }
                p { style: "margin:var(--s-1) 0 0;font-size:var(--fs-sm);color:var(--v-text-2)",
                    "Calm surfaces paired with responsive contour physics."
                }
            }
            Separator { decorative }
            div {
                strong { "Semantic structure" }
                p { style: "margin:var(--s-1) 0 0;font-size:var(--fs-sm);color:var(--v-text-2)",
                    if decorative {
                        "Rendered with role=\"none\" and no aria-orientation for purely visual rhythm."
                    } else {
                        "Rendered with role=\"separator\" and aria-orientation=\"horizontal\"."
                    }
                }
            }
        }
    }
}

#[component]
fn AnimatedNumberExample(config: PreviewConfig, compact: bool) -> Element {
    let mut value = use_signal(|| {
        if config.appearance == "percent" {
            0.64
        } else {
            1240.75
        }
    });
    let mut preset_idx = use_signal(|| 0usize);
    let (treatment, _) = number_treatment(&config.variant);
    let (format, _) = number_format(&config.appearance);
    let font_size = number_font_size(&config.size);
    let is_percent = config.appearance == "percent";

    if compact {
        return rsx! {
            div { style: "font-size:{font_size};font-weight:700;font-variant-numeric:tabular-nums",
                AnimatedNumber {
                    value: if is_percent { 0.64 } else { 1240.75 },
                    treatment,
                    format,
                }
            }
        };
    }

    let step_small = if is_percent { 0.05 } else { 125.25 };
    let step_large = if is_percent { 0.15 } else { 375.50 };

    rsx! {
        div { style: "display:grid;gap:var(--s-4);width:100%;justify-items:start",
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-6);align-items:baseline",
                div { style: "font-size:{font_size};font-weight:700;font-variant-numeric:tabular-nums;color:var(--v-ink)",
                    AnimatedNumber {
                        value,
                        treatment,
                        format,
                    }
                }
                div { style: "display:grid;gap:2px;font-size:var(--fs-xs);color:var(--v-text-2)",
                    span { "Non-finite fallback" }
                    span { style: "font-size:var(--fs-md);font-weight:600;color:var(--v-ink)",
                        AnimatedNumber { value: f64::NAN, fallback: "—" }
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| value.set(value() - step_large),
                    if is_percent { "−15%" } else { "Subtract 375.50" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| value.set(value() - step_small),
                    if is_percent { "−5%" } else { "−125.25" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| value.set(value() + step_small),
                    if is_percent { "+5%" } else { "Add 125.25" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| value.set(value() + step_large),
                    if is_percent { "+15%" } else { "+375.50" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Accent,
                    onclick: move |_| {
                        let next_idx = (preset_idx() + 1) % NUMBER_PRESETS.len();
                        preset_idx.set(next_idx);
                        let raw = NUMBER_PRESETS[next_idx];
                        value.set(if is_percent {
                            ((next_idx as f64 + 1.0) * 0.19).min(1.0)
                        } else {
                            raw
                        });
                    },
                    "Next value"
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Public batch registry
// ---------------------------------------------------------------------------

pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    match name {
        "button" => Some(&BUTTON_GUIDE),
        "button-group" => Some(&BUTTON_GROUP_GUIDE),
        "buy-me-coffee" => Some(&BUY_ME_COFFEE_GUIDE),
        "hero-button" => Some(&HERO_BUTTON_GUIDE),
        "theme-toggle" => Some(&THEME_TOGGLE_GUIDE),
        "icon" => Some(&ICON_GUIDE),
        "animated-icon" => Some(&ANIMATED_ICON_GUIDE),
        "shape" => Some(&SHAPE_GUIDE),
        "presence" => Some(&PRESENCE_GUIDE),
        "separator" => Some(&SEPARATOR_GUIDE),
        "animated-number" => Some(&ANIMATED_NUMBER_GUIDE),
        _ => None,
    }
}

pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    match name {
        "button" => rsx! { ButtonExample { config: config.clone(), compact } },
        "button-group" => rsx! { ButtonGroupExample { config: config.clone(), compact } },
        "buy-me-coffee" => rsx! { BuyMeCoffeeExample { config: config.clone(), compact } },
        "hero-button" => rsx! { HeroButtonExample { config: config.clone(), compact } },
        "theme-toggle" => rsx! { ThemeToggleExample { config: config.clone(), compact } },
        "icon" => rsx! { IconExample { config: config.clone(), compact } },
        "animated-icon" => rsx! { AnimatedIconExample { config: config.clone(), compact } },
        "shape" => rsx! { ShapeExample { config: config.clone(), compact } },
        "presence" => rsx! { PresenceExample { config: config.clone(), compact } },
        "separator" => rsx! { SeparatorExample { config: config.clone(), compact } },
        "animated-number" => rsx! { AnimatedNumberExample { config: config.clone(), compact } },
        _ => rsx! {},
    }
}

pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "button" => {
            let (_, variant) = button_variant(&config.variant);
            let (_, size) = button_size(&config.size);
            let (shape, shape_label) = button_shape(&config.appearance);
            let shape = shape.map_or("None".to_string(), |_| format!("Some({shape_label})"));
            let radius = radius_expr(config.radius).map_or("None".to_string(), |r| format!("Some({r})"));
            let block = config.appearance == "block";
            format!(r#"use ariadyne_ui::ui::{{Button, ButtonShape, ButtonSize, ButtonVariant, ControlRadius}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut note_busy = use_signal(|| false);
    let mut notes = use_signal(|| 0u32);
    let mut fail = use_signal(|| false);
    let mut failed = use_signal(|| false);
    let variant = {variant};
    let size = {size};
    let shape: Option<ButtonShape> = {shape};
    let radius: Option<ControlRadius> = {radius};
    let block = {block};

    rsx! {{
        div {{ style: "width:100%;display:grid;gap:var(--s-2);justify-items:start",
            Button {{
                full_width: block, variant, size, shape, radius,
                loading: note_busy,
                onclick: move |_| async move {{
                    if note_busy() {{ return; }}
                    let should_fail = fail();
                    note_busy.set(true);
                    let _ = document::eval("await new Promise(resolve => setTimeout(resolve, 750)); return null;").await;
                    failed.set(should_fail);
                    if !should_fail {{ notes += 1; }}
                    note_busy.set(false);
                }},
                if note_busy() {{ "Adding…" }} else if failed() {{ "Retry example" }} else {{ "Add a note" }}
            }}
            if block {{
                Button {{ full_width: true, variant, size, radius, disabled: true, "Disabled" }}
            }}
            Button {{
                size: ButtonSize::Sm, variant: ButtonVariant::Outline, disabled: note_busy,
                aria_pressed: if fail() {{ "true" }} else {{ "false" }},
                onclick: move |_| fail.toggle(),
                if fail() {{ "Outcome: failure" }} else {{ "Outcome: success" }}
            }}
            p {{ role: "status", style: "margin:0",
                if note_busy() {{ "Running the local example… " }}
                else if failed() {{ "The example action failed. Choose success and retry. " }}
                if notes() == 1 {{ "1 note added in this example." }}
                else {{ "{{notes()}} notes added in this example." }}
            }}
        }}
    }}
}}"#)
        }
        "button-group" => {
            let (_, size) = button_size(&config.size);
            let radius = radius_expr(config.radius).unwrap_or("ControlRadius::Soft");
            let class = if config.variant == "pink" { r#"Some("-pink")"# } else { "None" };
            format!(r#"use ariadyne_ui::ui::{{Button, ButtonGroup, ButtonGroupItem, ButtonSize, ButtonVariant, Card, CardDescription, CardTitle, ControlRadius, Icon, IconSize, icons}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let range = use_signal(|| Some("week".to_string()));
    let mut show_icons = use_signal(|| false);
    let (overview, note_count) = match range.read().as_deref() {{
        Some("day") => ("Day overview", "2 notes today"),
        Some("month") => ("Month overview", "38 notes this month"),
        _ => ("Week overview", "12 notes this week"),
    }};
    rsx! {{
        div {{ style: "display:grid;gap:var(--s-2);width:100%",
            ScheduleRange {{ range, size: {size}, radius: {radius}, class: {class}, show_icons: show_icons() }}
            Card {{ style: "width:100%", role: "status",
                CardTitle {{ "{{overview}}" }}
                CardDescription {{ "{{note_count}}" }}
            }}
            Button {{
                size: ButtonSize::Sm, variant: ButtonVariant::Outline,
                aria_pressed: if show_icons() {{ "true" }} else {{ "false" }},
                onclick: move |_| show_icons.toggle(),
                "Show range icons"
            }}
        }}
    }}
}}

#[component]
fn ScheduleRange(
    range: Signal<Option<String>>,
    size: ButtonSize,
    radius: Option<ControlRadius>,
    class: Option<&'static str>,
    show_icons: bool,
) -> Element {{
    let mut buttons = use_signal(|| [None::<std::rc::Rc<MountedData>>, None, None]);
    let items = [("day", "Day", icons::SUN), ("week", "Week", icons::CALENDAR), ("month", "Month", icons::CLOCK)];
    rsx! {{
        ButtonGroup {{
            style: "width:100%",
            class,
            value: range,
            on_value_change: move |next| range.set(next),
            aria_label: "Schedule range",
            for (index, (value, label, icon)) in items.into_iter().enumerate() {{
                ButtonGroupItem {{
                    key: "{{value}}",
                    value, size, radius,
                    tabindex: if range.read().as_deref() == Some(value) {{ "0" }} else {{ "-1" }},
                    attributes: vec![
                        dioxus::html::events::onmounted(move |event: MountedEvent| buttons.write()[index] = Some(event.data())),
                        dioxus::html::events::onkeydown(move |event: KeyboardEvent| {{
                            let next = match event.key() {{
                                Key::ArrowLeft => (index + 2) % 3,
                                Key::ArrowRight => (index + 1) % 3,
                                Key::Home => 0,
                                Key::End => 2,
                                _ => return,
                            }};
                            event.prevent_default();
                            range.set(Some(items[next].0.to_string()));
                            let target = buttons.read()[next].clone();
                            if let Some(target) = target {{
                                spawn(async move {{ let _ = target.set_focus(true).await; }});
                            }}
                        }}),
                    ],
                    if show_icons {{ Icon {{ icon, size: IconSize::Sm, feedback: false }} }}
                    "{{label}}"
                }}
            }}
        }}
    }}
}}

"#)
        }
        "buy-me-coffee" => {
            let (_, tone_rs) = buy_me_coffee_tone(&config.variant);
            format!(
                r##"use ariadyne_ui::ui::{{BuyMeCoffee, BuyMeCoffeeTone}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let scope = dioxus::core::current_scope_id();
    let support_id = format!("buy-me-coffee-support-{{}}", scope.0);

    rsx! {{
        BuyMeCoffee {{
            href: format!("#{{support_id}}"),
            tone: {tone_rs},
            action_label: "Ways to support",
        }}
        section {{ id: support_id, tabindex: "-1",
            strong {{ "Help good work grow." }}
            p {{
                "Share feedback, contribute an improvement, or recommend the library. This demo opens support information without taking a payment."
            }}
        }}
    }}
}}
"##
            )
        }
        "hero-button" => {
            let (_, variant_rs) = hero_variant(&config.variant);
            let (_, size_rs) = hero_size(&config.size);
            let (_, appearance_rs) = hero_appearance(&config.appearance);
            let (_, shape_rs) = hero_shape(&config.secondary);
            let radius_rs = radius_expr(config.radius);
            let radius_line = radius_rs
                .map(|r| format!("\n            radius: {r},"))
                .unwrap_or_default();
            let radius_import = if radius_rs.is_some() {
                "ControlRadius, "
            } else {
                ""
            };
            format!(
                "use ariadyne_ui::ui::{{{radius_import}HeroButton, HeroButtonAppearance, HeroButtonShape, HeroButtonSize, HeroButtonVariant}};\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n    let mut clicks = use_signal(|| 0u32);\n\n    rsx! {{\n        HeroButton {{\n            variant: {variant_rs},\n            size: {size_rs},\n            appearance: {appearance_rs},\n            shape: {shape_rs},{radius_line}\n            onclick: move |_| clicks += 1,\n            \"Start building\"\n        }}\n    }}\n}}\n"
            )
        }
        "theme-toggle" => {
            let show_label = config.variant != "icon-only";
            let (height, labelled_width) = theme_toggle_dimensions(&config.size);
            let width = if show_label { labelled_width } else { height };
            let custom_label = if config.variant == "custom-label" {
                r#"Some(if mode() == ThemeMode::Dark { rsx! { "Night" } } else { rsx! { "Day" } })"#
            } else {
                "None"
            };
            format!(r#"use ariadyne_ui::ui::{{Button, ButtonSize, ButtonVariant, Card, CardContent, CardTitle, ThemeMode, ThemeScope, ThemeToggle}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut mode = use_signal(|| ThemeMode::Light);
    let show_label = {show_label};
    let custom_label: Option<Element> = {custom_label};
    let scope_mode = if mode() == ThemeMode::Dark {{ "dark" }} else {{ "light" }};

    rsx! {{
        ThemeScope {{
            mode: Some(mode()),
            style: "display:grid;gap:var(--s-4);width:100%;color:var(--v-text)",
            div {{ style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center",
                ThemeToggle {{
                    mode: mode(),
                    show_label,
                    label: custom_label,
                    style: "height:{height};width:{width};min-width:{width}",
                    on_mode_change: move |(next, _)| mode.set(next),
                }}
                Button {{
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| mode.set(mode().toggled()),
                    "Flip mode"
                }}
            }}
            Card {{ style: "width:100%;background:var(--v-canvas);color:var(--v-text)",
                CardContent {{
                    CardTitle {{ if mode() == ThemeMode::Dark {{ "A quieter evening" }} else {{ "Room for a bright idea" }} }}
                    p {{ "Selected appearance: {{scope_mode}}. This preview keeps the choice local." }}
                }}
            }}
            p {{ style: "margin:0;font-size:var(--fs-sm);color:var(--v-text-2)",
                "Use the page’s appearance switch for the full organic reveal."
            }}
        }}
    }}
}}"#)
        }
        "icon" => {
            let (_, treatment_rs) = icon_treatment(&config.variant);
            let (_, size_rs) = icon_size(&config.size);
            let (_, tone_rs) = icon_tone(&config.tone);
            format!(
                "use ariadyne_ui::ui::{{Icon, IconSize, IconTone, IconTreatment, icons}};\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n    rsx! {{\n        div {{ style: \"display:flex;gap:var(--s-3);align-items:center\",\n            Icon {{\n                icon: icons::SPARKLES,\n                size: {size_rs},\n                treatment: {treatment_rs},\n                tone: {tone_rs},\n            }}\n            Icon {{\n                icon: icons::HEART,\n                size: {size_rs},\n                treatment: {treatment_rs},\n                tone: {tone_rs},\n            }}\n        }}\n    }}\n}}\n"
            )
        }
        "animated-icon" => {
            let (preset, preset_rs) = icon_motion(&config.variant);
            let (_, size_rs) = icon_size(&config.size);
            let (_, treatment_rs) = icon_treatment(&config.appearance);
            let (_, tone_rs) = icon_tone(&config.tone);
            let sample_icon = if preset == IconMotion::Spin {
                "icons::LOADER"
            } else {
                "icons::BELL"
            };
            format!(
                "use ariadyne_ui::ui::{{AnimatedIcon, Button, IconMotion, IconSize, IconTone, IconTreatment, icons}};\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n    let active = use_signal(|| None::<bool>);\n\n    rsx! {{\n        Button {{\n            AnimatedIcon {{\n                icon: {sample_icon},\n                preset: {preset_rs},\n                active,\n                size: {size_rs},\n                treatment: {treatment_rs},\n                tone: {tone_rs},\n            }}\n            \"Replay\"\n        }}\n    }}\n}}\n"
            )
        }
        "shape" => {
            let (_, variant_rs) = shape_morph_variant(&config.variant);
            let color = shape_tone_var(&config.tone);
            let size_px = shape_box_px(&config.size);
            let target_rs = signature_shape_rust(SignatureShape::Daisy12);
            format!(
                "use ariadyne_ui::ui::{{ShapeMorph, ShapeMorphVariant, SignatureShape}};\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n    let mut index = use_signal(|| 0usize);\n    let name = SignatureShape::ALL[index() % SignatureShape::ALL.len()];\n\n    rsx! {{\n        div {{\n            style: \"width:{size_px};height:{size_px};color:{color}\",\n            onclick: move |_| index += 1,\n            ShapeMorph {{\n                name, // starts at {target_rs}\n                variant: {variant_rs},\n                label: \"Morphing silhouette\",\n            }}\n        }}\n    }}\n}}\n"
            )
        }
        "presence" => {
            let (_, preset_rs) = presence_preset(&config.variant);
            format!(
                "use ariadyne_ui::ui::{{Button, MotionExit, MotionInitial, MotionPresence, MotionSurface, MotionTarget, MotionTransition, PresencePreset}};\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n    let mut shown = use_signal(|| true);\n\n    rsx! {{\n        Button {{ onclick: move |_| shown.toggle(),\n            if shown() {{ \"Hide surface\" }} else {{ \"Show surface\" }}\n        }}\n        if !shown() {{ p {{ \"The result has left the stage. Show it to play the entrance again.\" }} }}\n        MotionPresence {{ present: shown,\n            MotionSurface {{\n                preset: {preset_rs},\n                initial: MotionInitial::Target(MotionTarget::new().y(18.0)),\n                transition: MotionTransition::spring(260.0, 24.0, 1.0),\n                exit: MotionExit::new(MotionTarget::new().scale(0.96))\n                    .transition(MotionTransition::tween(0.24, [0.4, 0.0, 1.0, 1.0])),\n                \"Mounted through exit\"\n            }}\n        }}\n    }}\n}}\n"
            )
        }
        "separator" => match config.variant.as_str() {
            "vertical" => "use ariadyne_ui::ui::{Separator, SeparatorOrientation};\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {\n    rsx! {\n        div { style: \"display:flex;align-items:center;gap:var(--s-4);height:44px\",\n            span { \"Notes\" }\n            Separator { orientation: SeparatorOrientation::Vertical }\n            span { \"Ideas\" }\n        }\n    }\n}\n".to_string(),
            "decorative" => "use ariadyne_ui::ui::Separator;\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {\n    rsx! {\n        Separator { decorative: true }\n    }\n}\n".to_string(),
            _ => "use ariadyne_ui::ui::Separator;\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {\n    rsx! {\n        Separator {}\n    }\n}\n".to_string(),
        },
        "animated-number" => {
            let (_, treatment_rs) = number_treatment(&config.variant);
            let (_, format_rs) = number_format(&config.appearance);
            let initial = if config.appearance == "percent" {
                "0.64"
            } else {
                "1240.75"
            };
            let delta = if config.appearance == "percent" {
                "0.05"
            } else {
                "125.25"
            };
            let (subtract, subtract_label, add_label) = if config.appearance == "percent" {
                ("0.15", "−15%", "+5%")
            } else {
                ("375.50", "Subtract 375.50", "Add 125.25")
            };
            let font_size = number_font_size(&config.size);
            let style_import = if config.appearance == "decimal" {
                ""
            } else {
                ", NumberFormatStyle"
            };
            format!(
                r#"use ariadyne_ui::ui::{{AnimatedNumber, AnimatedNumberTreatment, Button, ButtonSize, ButtonVariant, NumberFormatOptions{style_import}}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut value = use_signal(|| {initial});
    let format = {format_rs};

    rsx! {{
        div {{ style: "font-size:{font_size};font-weight:700;font-variant-numeric:tabular-nums",
            AnimatedNumber {{ value, treatment: {treatment_rs}, format }}
        }}
        Button {{
            size: ButtonSize::Sm, variant: ButtonVariant::Outline,
            onclick: move |_| value.set(value() - {subtract}),
            "{subtract_label}"
        }}
        Button {{
            size: ButtonSize::Sm, variant: ButtonVariant::Secondary,
            onclick: move |_| value.set(value() + {delta}),
            "{add_label}"
        }}
    }}
}}"#
            )
        }
        _ => String::new(),
    }
}
