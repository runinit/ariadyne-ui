//! Live documentation guides, interactive examples, and dynamic Rust/RSX snippets
//! for batch D (10 components): card, collapsible, popover, alert, badge, empty,
//! progress, skeleton, spinner, and item-adornment.

use super::{ComponentGuide, ExtraControl};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        Alert, AlertActions, AlertBody, AlertClose, AlertDescription, AlertIcon, AlertKicker,
        AlertPresentation, AlertTitle, AlertVariant, Align, AsyncContent, Badge, BadgeAppearance,
        BadgeIndicator, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Card,
        CardAction, CardAppearance, CardContent, CardCover, CardDescription, CardFooter,
        CardHeader, CardSize, CardTitle, CardVariant, Checkbox, CheckboxState, Collapsible,
        CollapsibleAppearance, CollapsibleContent, CollapsibleTrigger, ControlRadius, Empty,
        EmptyDescription, EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant,
        EmptyTitle, Field, FieldControl, FieldLabel, Icon, IconData, IconSize, Input,
        ItemAdornment, ItemAdornmentConfig, ItemAdornmentSize, ItemAdornmentValue, MotionPresence,
        MotionSurface, Padding, Popover, PopoverAnchor, PopoverContent, PopoverPortal,
        PopoverTrigger, PresencePreset, Progress, ProgressAppearance, ProgressIndicator,
        ProgressSize, ProgressVariant, Shape, ShapeArtwork, ShapeArtworkTone, ShapeName, Side,
        SignatureShape, Skeleton, SkeletonEffect, SkeletonGroup, SkeletonVariant, Spinner,
        SpinnerAppearance, SpinnerVariant, icons,
    },
};
use dioxus::prelude::*;

// ---------------------------------------------------------------------------
// Static guide metadata
// ---------------------------------------------------------------------------

const CARD_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "tone",
    label: "Surface",
    options: &[
        "default", "pink", "yellow", "olive", "blue", "ink", "cream", "featured", "panel", "lift",
    ],
}];

const COLLAPSIBLE_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "appearance",
    label: "Appearance",
    options: &["inline", "default", "checklist", "inspector"],
}];

const POPOVER_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "appearance",
    label: "Align",
    options: &["start", "center", "end"],
}];

const ALERT_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "tone",
    label: "Tone",
    options: &["info", "default", "ok", "warn", "danger", "pink"],
}];

const BADGE_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "tone",
    label: "Treatment",
    options: &["default", "stamp", "tag", "counter"],
}];

const PROGRESS_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Shape",
        options: &["organic", "line", "segmented", "orbit"],
    },
    ExtraControl {
        key: "secondary",
        label: "Surface",
        options: &["default", "cream"],
    },
];

const SKELETON_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Effect",
        options: &["shimmer", "pulse", "ink"],
    },
    ExtraControl {
        key: "secondary",
        label: "Motion",
        options: &["active", "paused"],
    },
];

const SPINNER_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Shape",
        options: &["default", "point"],
    },
    ExtraControl {
        key: "secondary",
        label: "Motion",
        options: &["active", "paused"],
    },
];

const ITEM_ADORNMENT_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "tone",
        label: "Color",
        options: &["auto", "pink", "blue", "yellow", "olive"],
    },
    ExtraControl {
        key: "appearance",
        label: "Shape",
        options: &[
            "auto",
            "clover-soft",
            "daisy-12",
            "pebble-soft",
            "cushion",
            "cloud-3",
            "seed-wing",
        ],
    },
];

static CARD_GUIDE: ComponentGuide = ComponentGuide {
    name: "card",
    description: "Groups related content, metadata, and actions into a distinct surface.",
    variants: &["editorial", "project", "collection", "default"],
    sizes: &["default", "sm"],
    configurable_radius: true,
    extra_controls: CARD_EXTRAS,
    usage: &[
        "Compose CardHeader, CardTitle, CardDescription, CardContent, and CardFooter around one topic.",
        "Choose a CardVariant surface to establish hierarchy, and pass lift: true (or CardVariant::Lift) for opt-in pointer-relative depth.",
        "Set appearance to Some(CardAppearance::Editorial) to pair CardCover with reading detail, Project to group progress with the next step, or Collection for a browsable stack. Omit appearance to keep the standard layout.",
        "Surface, Size, and Corners remain independent controls. Corners inherit --v-control-radius, and CardAction wraps Button with stable 44px hit geometry. Changing appearance preserves local card state.",
    ],
    accessibility: &[
        "CardTitle renders an h3; fit it into the surrounding heading structure or supply the needed heading inside CardHeader.",
        "Keep interactive controls such as CardAction individually named and separate from the card surface.",
    ],
    related: &["item", "aspect-ratio", "typography"],
    rust_exports: &[
        "Card",
        "CardAction",
        "CardAppearance",
        "CardContent",
        "CardCover",
        "CardDescription",
        "CardFooter",
        "CardHeader",
        "CardSize",
        "CardTitle",
        "CardVariant",
        "CardWatermark",
    ],
    artwork_shape: "squircle",
};

static COLLAPSIBLE_GUIDE: ComponentGuide = ComponentGuide {
    name: "collapsible",
    description: "Shows or hides one optional section without leaving the surrounding layout.",
    variants: &["default", "open", "disabled"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: COLLAPSIBLE_EXTRAS,
    usage: &[
        "Pair CollapsibleTrigger and CollapsibleContent inside a shared Collapsible root.",
        "Pass a bool signal to open and update it in on_open_change to sync expansion with parent state. Use default_open for local state.",
        "Choose CollapsibleAppearance::Inline for a quiet hairline detail, Checklist for a short preparation list, or Inspector for labelled metadata. Omit appearance for the default treatment.",
        "The standard trigger appends CollapsibleIndicator (or a custom indicator Element). When using r#as with Slot, supply your own single button element; no extra sibling is inserted.",
    ],
    accessibility: &[
        "Keep the trigger keyboard-operable and use text that clearly describes the section it expands.",
        "Closed content is marked inert and aria-hidden immediately, even while the reversible height transition finishes. Reduced motion and Motion Off settle immediately.",
    ],
    related: &["accordion", "card", "button"],
    rust_exports: &[
        "Collapsible",
        "CollapsibleAppearance",
        "CollapsibleContent",
        "CollapsibleIndicator",
        "CollapsibleTrigger",
    ],
    artwork_shape: "pebble-tall",
};

static POPOVER_GUIDE: ComponentGuide = ComponentGuide {
    name: "popover",
    description: "Places a dismissible panel next to a trigger for a small contextual task or set of controls.",
    variants: &["bottom", "top", "right", "anchored"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: POPOVER_EXTRAS,
    usage: &[
        "Compose PopoverTrigger and PopoverContent inside one Popover root, wrapping with PopoverPortal and adding PopoverClose when an explicit close action helps.",
        "Pass a bool signal to open and update it in on_open_change for controlled state. Set modal: true to trap focus while open.",
        "Overlays render in the browser top layer via popover=\"manual\" with collision-aware Side, Align, Padding, and Sticky positioning.",
        "Add PopoverAnchor when the panel should position against a sibling element instead of the trigger button.",
    ],
    accessibility: &[
        "Give the trigger and PopoverContent clear accessible names (via aria_label or visible headings).",
        "Escape and outside pointer clicks dismiss the panel and return focus to the trigger when appropriate.",
    ],
    related: &["dialog", "hover-card", "date-picker"],
    rust_exports: &[
        "Align",
        "Padding",
        "Popover",
        "PopoverAnchor",
        "PopoverClose",
        "PopoverContent",
        "PopoverPortal",
        "PopoverTrigger",
        "Side",
        "Sticky",
    ],
    artwork_shape: "cloud-3",
};

static ALERT_GUIDE: ComponentGuide = ComponentGuide {
    name: "alert",
    description: "An authored note, attached-action banner or folded dispatch that makes the message and its next step clear.",
    variants: &["default", "note", "banner", "dispatch"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: ALERT_EXTRAS,
    usage: &[
        "Combine AlertIcon, AlertBody, AlertTitle, and AlertDescription to explain what happened and what the reader can do next.",
        "Choose a semantic AlertVariant (Default, Info, Ok, Warn, Danger, Pink) and wire AlertClose::onclick to your dismissal state when the message can be closed.",
        "Optional presentation selects AlertPresentation::Note, Banner, or Dispatch independently of the semantic tone. Omit it to keep the default stamped card.",
        "AlertClose and AlertActions retain stationary 44px hit targets; restore focus to an appropriate surviving control after dismissal.",
    ],
    accessibility: &[
        "The root defaults to role=\"alert\"; switch non-urgent informational messages to role=\"status\" when immediate interruption is not warranted.",
        "State the meaning in text instead of relying on the variant color or icon alone.",
    ],
    related: &["toast", "field", "empty"],
    rust_exports: &[
        "Alert",
        "AlertActions",
        "AlertBody",
        "AlertClose",
        "AlertDescription",
        "AlertIcon",
        "AlertKicker",
        "AlertPresentation",
        "AlertTitle",
        "AlertVariant",
    ],
    artwork_shape: "scalloped-square",
};

static BADGE_GUIDE: ComponentGuide = ComponentGuide {
    name: "badge",
    description: "Stamp a review state, attach a filing tag or count a collection. Three compact treatments with one clear meaning in text.",
    variants: &[
        "pink",
        "default",
        "yellow",
        "olive",
        "blue",
        "ink",
        "cream",
        "pink-soft",
        "yellow-soft",
        "olive-soft",
        "blue-soft",
        "danger",
        "pending",
        "count",
        "dashed",
        "caps",
        "test",
        "live",
    ],
    sizes: &["default", "sm", "lg"],
    configurable_radius: true,
    extra_controls: BADGE_EXTRAS,
    usage: &[
        "Use short text to distinguish a state or category without competing with the main content.",
        "Add BadgeIndicator when a small circular marker helps reinforce written status such as Live or Pending.",
        "Set appearance to Some(BadgeAppearance::Stamp), Tag, or Counter; BadgeVariant remains the independent colour/status axis.",
        "Pass radius: Some(ControlRadius::...) to override the badge corner treatment independently of size and appearance.",
    ],
    accessibility: &[
        "Include the status meaning in text; Badge renders a span and does not provide button behavior.",
        "BadgeIndicator sets aria-hidden=\"true\" so screen readers announce the text label cleanly.",
    ],
    related: &["button", "marker", "item"],
    rust_exports: &[
        "Badge",
        "BadgeAppearance",
        "BadgeIndicator",
        "BadgeSize",
        "BadgeVariant",
    ],
    artwork_shape: "star-6",
};

static EMPTY_GUIDE: ComponentGuide = ComponentGuide {
    name: "empty",
    description: "Explains an empty collection or unavailable result and creates space for a useful next step.",
    variants: &[],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Compose Empty, EmptyTitle, and EmptyDescription to distinguish a new collection from a search with no matches.",
        "Pass class: \"v-card\" to Empty to combine its centered spacing with the standard card surface rules.",
        "Use EmptyState with EmptyStateVariant (Default, Partial, Error, Filtered), EmptyStateTitle, and EmptyStateDescription for compact surface callouts.",
        "Include a clear next-step Button such as creating an item or clearing an active filter when available.",
    ],
    accessibility: &[
        "EmptyTitle renders an h3; align it with your page heading order and pair it with concise explanatory copy.",
        "Announce dynamically changing empty or filtered results separately when the workflow requires it.",
    ],
    related: &["data-table", "alert", "button"],
    rust_exports: &[
        "Empty",
        "EmptyDescription",
        "EmptyState",
        "EmptyStateDescription",
        "EmptyStateTitle",
        "EmptyStateVariant",
        "EmptyTitle",
    ],
    artwork_shape: "egg",
};

static PROGRESS_GUIDE: ComponentGuide = ComponentGuide {
    name: "progress",
    description: "One measured amount, explained as an inline task, a small report or connected milestones—with independent organic track geometry.",
    variants: &["default", "unavailable", "custom"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: PROGRESS_EXTRAS,
    usage: &[
        "Pass an Option<f64> or its signal to value and set max for known progress. Some(0.0) represents zero progress.",
        "Pass None (or ProgressVariant::Unavail) when completion cannot be measured, and supply nearby text explaining why.",
        "Choose ProgressAppearance::Organic, Line, Segmented (with segments in 3..=32), or Orbit independently of ProgressVariant::Default / Cream surface and ProgressSize.",
        "Supply a ProgressIndicator child with inline --p width and --c color variables when using the custom indicator composition API.",
    ],
    accessibility: &[
        "Always give Progress an accessible name via aria_label or aria_labelledby.",
        "The component exposes role=\"progressbar\", aria-valuemin, aria-valuemax, and either aria-valuenow or aria-valuetext=\"Unavailable\".",
    ],
    related: &["spinner", "chart"],
    rust_exports: &[
        "Progress",
        "ProgressAppearance",
        "ProgressIndicator",
        "ProgressSize",
        "ProgressVariant",
    ],
    artwork_shape: "ribbon-soft",
};

static SKELETON_GUIDE: ComponentGuide = ComponentGuide {
    name: "skeleton",
    description: "Give unavailable content a useful outline: a reading page, a person or a board of ideas, with three quiet-safe paint effects.",
    variants: &["default", "pill", "card", "disk", "line", "group", "async"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: SKELETON_EXTRAS,
    usage: &[
        "Choose SkeletonVariant (Default, Pill, Card, Disk, Line, SkelGroup) and stack lines inside SkeletonGroup to mirror incoming layout.",
        "Set SkeletonEffect to Shimmer, Pulse, or Ink independently of shape. Set paused: true to stop optional animation; reduced motion and offscreen visibility also freeze the sheen.",
        "Wrap real content inside AsyncContent with loading: ReadSignal<Option<bool>> to crossfade smoothly against a default or custom fallback placeholder while keeping content mounted so draft input edits survive.",
        "Pair AsyncRow and Quiet for compact inline status messages beside a paused placeholder disk.",
    ],
    accessibility: &[
        "Decorative sheen layers are marked aria-hidden=\"true\"; AsyncContent exposes aria-busy on the surrounding region once.",
        "Replace placeholders with completed content or an actionable error state as soon as loading finishes.",
    ],
    related: &["spinner", "card", "aspect-ratio"],
    rust_exports: &[
        "AsyncContent",
        "AsyncRow",
        "Quiet",
        "Skeleton",
        "SkeletonEffect",
        "SkeletonGroup",
        "SkeletonVariant",
    ],
    artwork_shape: "pebble-soft",
};

static SPINNER_GUIDE: ComponentGuide = ComponentGuide {
    name: "spinner",
    description: "Three indeterminate signals: a morphing Bloom, gathering Orbit or handing-off Relay. The original small seed stays the default.",
    variants: &["bloom", "orbit", "relay"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: SPINNER_EXTRAS,
    usage: &[
        "Set label to describe the work, such as loading notes or saving changes; without it the accessible name defaults to \"Working\".",
        "Choose SpinnerAppearance::Bloom, Orbit, or Relay. SpinnerVariant::Point changes Bloom's seed shape while Orbit and Relay keep their own geometry.",
        "Set paused: true for an explicit still state. Offscreen, hidden, reduced-motion, and Motion Off states automatically suspend animation.",
        "Use Progress instead when a meaningful completion percentage is available.",
    ],
    accessibility: &[
        "Spinner renders role=\"status\" with its label or default \"Working\" name.",
        "Avoid duplicate announcements when a parent button or region already describes the same busy state.",
    ],
    related: &["progress", "button", "skeleton"],
    rust_exports: &[
        "Spinner",
        "SpinnerAppearance",
        "SpinnerLabel",
        "SpinnerVariant",
    ],
    artwork_shape: "aster-9",
};

static ITEM_ADORNMENT_GUIDE: ComponentGuide = ComponentGuide {
    name: "item-adornment",
    description: "Coloured organic shapes for list items, with deterministic automatic selection and custom icon or no-icon options.",
    variants: &["auto", "shape-only", "icon-only", "custom", "none"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: ITEM_ADORNMENT_EXTRAS,
    usage: &[
        "Pass a stable identity string to ItemAdornment so FNV-1a hashing assigns a deterministic SignatureShape, palette colour, and keyword-matched AnimatedIcon.",
        "Use ItemAdornmentValue::Config(ItemAdornmentConfig { .. }) to override shape, color, foreground, icon, icon_node, show_icon, show_background, or effect independently.",
        "Use ItemAdornmentValue::Custom(rsx! { .. }) for an arbitrary icon node, or ItemAdornmentValue::None to suppress output entirely.",
        "Call adorn_item with an explicit has_visual: bool flag when composing custom list rows in Dioxus without element-tree inspection.",
    ],
    accessibility: &[
        "Decorative adornments always render aria-hidden=\"true\".",
        "Text labels remain the accessible item names; meaningful state should never rely on color or shape alone.",
    ],
    related: &["shape", "animated-icon", "select", "dropdown-menu"],
    rust_exports: &[
        "ItemAdornment",
        "ItemAdornmentColor",
        "ItemAdornmentConfig",
        "ItemAdornmentSize",
        "ItemAdornmentValue",
        "ResolvedItemAdornment",
        "adorn_item",
        "resolve_item_adornment",
    ],
    artwork_shape: "clover-soft",
};

// ---------------------------------------------------------------------------
// Config parsing helpers
// ---------------------------------------------------------------------------

fn card_variant_from(value: &str) -> CardVariant {
    match value {
        "pink" => CardVariant::Pink,
        "yellow" => CardVariant::Yellow,
        "olive" => CardVariant::Olive,
        "blue" => CardVariant::Blue,
        "ink" => CardVariant::Ink,
        "cream" => CardVariant::Cream,
        "featured" => CardVariant::Featured,
        "panel" => CardVariant::Panel,
        "lift" => CardVariant::Lift,
        _ => CardVariant::Default,
    }
}

fn card_variant_code(value: &str) -> &'static str {
    match value {
        "pink" => "CardVariant::Pink",
        "yellow" => "CardVariant::Yellow",
        "olive" => "CardVariant::Olive",
        "blue" => "CardVariant::Blue",
        "ink" => "CardVariant::Ink",
        "cream" => "CardVariant::Cream",
        "featured" => "CardVariant::Featured",
        "panel" => "CardVariant::Panel",
        "lift" => "CardVariant::Lift",
        _ => "CardVariant::Default",
    }
}

fn card_appearance_from(value: &str) -> Option<CardAppearance> {
    match value {
        "editorial" => Some(CardAppearance::Editorial),
        "project" => Some(CardAppearance::Project),
        "collection" => Some(CardAppearance::Collection),
        _ => None,
    }
}

fn collapsible_appearance_from(value: &str) -> Option<CollapsibleAppearance> {
    match value {
        "inline" => Some(CollapsibleAppearance::Inline),
        "checklist" => Some(CollapsibleAppearance::Checklist),
        "inspector" => Some(CollapsibleAppearance::Inspector),
        _ => None,
    }
}

fn popover_side_from(value: &str) -> Side {
    match value {
        "top" => Side::Top,
        "right" => Side::Right,
        _ => Side::Bottom,
    }
}

fn popover_align_from(value: &str) -> Align {
    match value {
        "center" => Align::Center,
        "end" => Align::End,
        _ => Align::Start,
    }
}

fn alert_variant_from(value: &str) -> AlertVariant {
    match value {
        "default" => AlertVariant::Default,
        "ok" => AlertVariant::Ok,
        "warn" => AlertVariant::Warn,
        "danger" => AlertVariant::Danger,
        "pink" => AlertVariant::Pink,
        _ => AlertVariant::Info,
    }
}

fn alert_variant_code(value: &str) -> &'static str {
    match value {
        "default" => "AlertVariant::Default",
        "ok" => "AlertVariant::Ok",
        "warn" => "AlertVariant::Warn",
        "danger" => "AlertVariant::Danger",
        "pink" => "AlertVariant::Pink",
        _ => "AlertVariant::Info",
    }
}

fn alert_icon_for(variant: AlertVariant) -> IconData {
    match variant {
        AlertVariant::Default | AlertVariant::Info => icons::INFO,
        AlertVariant::Ok => icons::CHECK,
        AlertVariant::Warn => icons::TRIANGLE_ALERT,
        AlertVariant::Danger => icons::OCTAGON_ALERT,
        AlertVariant::Pink => icons::SPARKLES,
    }
}

fn alert_presentation_from(value: &str) -> AlertPresentation {
    match value {
        "banner" => AlertPresentation::Banner,
        "dispatch" => AlertPresentation::Dispatch,
        _ => AlertPresentation::Note,
    }
}

fn badge_variant_from(value: &str) -> BadgeVariant {
    match value {
        "pink" => BadgeVariant::Pink,
        "yellow" => BadgeVariant::Yellow,
        "olive" => BadgeVariant::Olive,
        "blue" => BadgeVariant::Blue,
        "ink" => BadgeVariant::Ink,
        "cream" => BadgeVariant::Cream,
        "pink-soft" => BadgeVariant::PinkSoft,
        "yellow-soft" => BadgeVariant::YellowSoft,
        "olive-soft" => BadgeVariant::OliveSoft,
        "blue-soft" => BadgeVariant::BlueSoft,
        "danger" => BadgeVariant::Danger,
        "pending" => BadgeVariant::Pending,
        "count" => BadgeVariant::Count,
        "dashed" => BadgeVariant::Dashed,
        "caps" => BadgeVariant::Caps,
        "test" => BadgeVariant::Test,
        "live" => BadgeVariant::Live,
        _ => BadgeVariant::Default,
    }
}

fn badge_variant_code(value: &str) -> &'static str {
    match value {
        "pink" => "BadgeVariant::Pink",
        "yellow" => "BadgeVariant::Yellow",
        "olive" => "BadgeVariant::Olive",
        "blue" => "BadgeVariant::Blue",
        "ink" => "BadgeVariant::Ink",
        "cream" => "BadgeVariant::Cream",
        "pink-soft" => "BadgeVariant::PinkSoft",
        "yellow-soft" => "BadgeVariant::YellowSoft",
        "olive-soft" => "BadgeVariant::OliveSoft",
        "blue-soft" => "BadgeVariant::BlueSoft",
        "danger" => "BadgeVariant::Danger",
        "pending" => "BadgeVariant::Pending",
        "count" => "BadgeVariant::Count",
        "dashed" => "BadgeVariant::Dashed",
        "caps" => "BadgeVariant::Caps",
        "test" => "BadgeVariant::Test",
        "live" => "BadgeVariant::Live",
        _ => "BadgeVariant::Default",
    }
}

fn badge_label_for(variant: BadgeVariant, appearance: Option<BadgeAppearance>) -> &'static str {
    if appearance == Some(BadgeAppearance::Counter) {
        return "14";
    }
    match variant {
        BadgeVariant::Default => "Default",
        BadgeVariant::Pink => "Pink",
        BadgeVariant::Yellow => "Warn",
        BadgeVariant::Olive => "Ok",
        BadgeVariant::Blue => "Info",
        BadgeVariant::Ink => "Ink",
        BadgeVariant::Cream => "Cream",
        BadgeVariant::PinkSoft => "Reviewed",
        BadgeVariant::YellowSoft => "Pending",
        BadgeVariant::OliveSoft => "Verified",
        BadgeVariant::BlueSoft => "Filing",
        BadgeVariant::Danger => "Danger",
        BadgeVariant::Pending => "Pending",
        BadgeVariant::Count => "42",
        BadgeVariant::Dashed => "Draft",
        BadgeVariant::Caps => "Meta",
        BadgeVariant::Test => "Test",
        BadgeVariant::Live => "Live",
    }
}

fn badge_appearance_from(value: &str) -> Option<BadgeAppearance> {
    match value {
        "stamp" => Some(BadgeAppearance::Stamp),
        "tag" => Some(BadgeAppearance::Tag),
        "counter" => Some(BadgeAppearance::Counter),
        _ => None,
    }
}

fn radius_code(radius: Option<ControlRadius>) -> Option<&'static str> {
    match radius {
        None => None,
        Some(ControlRadius::Square) => Some("ControlRadius::Square"),
        Some(ControlRadius::Soft) => Some("ControlRadius::Soft"),
        Some(ControlRadius::Round) => Some("ControlRadius::Round"),
        Some(ControlRadius::Pill) => Some("ControlRadius::Pill"),
    }
}

fn progress_appearance_from(value: &str) -> ProgressAppearance {
    match value {
        "line" => ProgressAppearance::Line,
        "segmented" => ProgressAppearance::Segmented,
        "orbit" => ProgressAppearance::Orbit,
        _ => ProgressAppearance::Organic,
    }
}

fn skeleton_effect_from(value: &str) -> SkeletonEffect {
    match value {
        "pulse" => SkeletonEffect::Pulse,
        "ink" => SkeletonEffect::Ink,
        _ => SkeletonEffect::Shimmer,
    }
}

fn spinner_appearance_from(value: &str) -> SpinnerAppearance {
    match value {
        "orbit" => SpinnerAppearance::Orbit,
        "relay" => SpinnerAppearance::Relay,
        _ => SpinnerAppearance::Bloom,
    }
}

fn signature_shape_from(value: &str) -> Option<SignatureShape> {
    match value {
        "clover-soft" => Some(SignatureShape::CloverSoft),
        "daisy-12" => Some(SignatureShape::Daisy12),
        "pebble-soft" => Some(SignatureShape::PebbleSoft),
        "cushion" => Some(SignatureShape::Cushion),
        "cloud-3" => Some(SignatureShape::Cloud3),
        "seed-wing" => Some(SignatureShape::SeedWing),
        _ => None,
    }
}

fn signature_shape_code(value: &str) -> Option<&'static str> {
    match value {
        "clover-soft" => Some("SignatureShape::CloverSoft"),
        "daisy-12" => Some("SignatureShape::Daisy12"),
        "pebble-soft" => Some("SignatureShape::PebbleSoft"),
        "cushion" => Some("SignatureShape::Cushion"),
        "cloud-3" => Some("SignatureShape::Cloud3"),
        "seed-wing" => Some("SignatureShape::SeedWing"),
        _ => None,
    }
}

fn item_adornment_size_from(value: &str) -> ItemAdornmentSize {
    match value {
        "sm" => ItemAdornmentSize::Sm,
        "lg" => ItemAdornmentSize::Lg,
        _ => ItemAdornmentSize::Default,
    }
}

// ---------------------------------------------------------------------------
// Interactive component demos
// ---------------------------------------------------------------------------

#[component]
fn CardExample(config: PreviewConfig, compact: bool) -> Element {
    let mut saved = use_signal(|| false);
    let mut project_step = use_signal(|| 1u8);
    let mut collection_idx = use_signal(|| 0usize);

    let variant = card_variant_from(&config.tone);
    let size = if config.size == "sm" {
        CardSize::Sm
    } else {
        CardSize::Default
    };
    let appearance = card_appearance_from(&config.variant);
    let lift = variant == CardVariant::Lift;
    let collection_items = [
        "Leave room for a little wonder",
        "Small things, carefully made",
        "An idea for tomorrow",
    ];
    let current_item = collection_items[collection_idx() % collection_items.len()];
    let max_width = if compact {
        "100%"
    } else {
        match appearance {
            Some(CardAppearance::Editorial) => "680px",
            Some(CardAppearance::Project) => "520px",
            Some(CardAppearance::Collection) => "460px",
            None => "420px",
        }
    };

    rsx! {
        div { style: "width:100%;max-width:{max_width};min-width:0",
            match appearance {
                None => rsx! {
                    Card { variant, size, lift, style: "width:100%",
                        CardHeader { style: "margin-bottom:var(--s-2)",
                            CardTitle { "Release checklist" }
                            if !compact {
                                CardAction {
                                    aria_pressed: if saved() { "true" } else { "false" },
                                    onclick: move |_| saved.set(!saved()),
                                    if saved() { "Saved" } else { "Save" }
                                }
                            }
                        }
                        CardContent {
                            CardDescription { "Group related copy, metadata, and one clear action inside a distinct surface." }
                        }
                        CardFooter { style: "margin-top:var(--s-3);display:flex;justify-content:space-between;gap:var(--s-2);flex-wrap:wrap",
                            span { class: "v-meta", "12 notes" }
                            span { class: "v-meta", if saved() { "Bookmarked locally" } else { "Updated today" } }
                        }
                    }
                },
                Some(CardAppearance::Editorial) => rsx! {
                    Card { variant, size, lift, appearance: CardAppearance::Editorial, style: "width:100%",
                        CardCover { aria_hidden: "true",
                            span { class: "v-card__cover-label", "FIELD" br {} "NOTES" }
                            span { class: "v-card__cover-orbit" }
                        }
                        CardContent {
                            span { class: "v-card__eyebrow", "On paying attention · 4 min read" }
                            CardTitle { "Small things," br {} "carefully made." }
                            CardDescription { "A collection of everyday details that make the work feel personal." }
                            if !compact {
                                CardFooter {
                                    CardAction {
                                        aria_pressed: if saved() { "true" } else { "false" },
                                        onclick: move |_| saved.toggle(),
                                        if saved() { "Article saved" } else { "Save article" }
                                    }
                                }
                            }
                        }
                    }
                },
                Some(CardAppearance::Project) => rsx! {
                    Card { variant, size, lift, appearance: CardAppearance::Project, style: "width:100%",
                        div { class: "v-card__project-head",
                            span { class: "v-card__eyebrow", "Your next small project" }
                            span { class: "v-card__project-number", aria_hidden: "true", "0{project_step()}" }
                        }
                        CardContent {
                            CardTitle { "A home for your ideas" }
                            CardDescription { "Turn a rough outline into something you can share." }
                        }
                        ol { class: "v-card__steps", aria_label: "Project progress",
                            for (index, title) in ["Find the idea", "Make a first draft", "Share the work"].iter().enumerate() {
                                li { key: "{title}", "data-complete": if index < project_step() as usize { "true" } else { "false" },
                                    span { aria_hidden: "true", if index < project_step() as usize { "✓" } else { {(index + 1).to_string()} } }
                                    "{title}"
                                    span { class: "sr-only", if index < project_step() as usize { " — complete" } else { " — remaining" } }
                                }
                            }
                        }
                        if !compact {
                            CardFooter {
                                span { role: "status", class: "v-card__eyebrow", "{project_step()} of 3 steps complete" }
                                CardAction { size: ButtonSize::Sm,
                                    onclick: move |_| project_step.set(if project_step() == 3 { 0 } else { project_step() + 1 }),
                                    if project_step() == 3 { "Start again" } else { "Complete next step" }
                                }
                            }
                        }
                    }
                },
                Some(CardAppearance::Collection) => rsx! {
                    Card { variant, size, lift, appearance: CardAppearance::Collection, style: "width:100%",
                        CardCover { aria_hidden: "true",
                            span { class: "v-card__stack-page", "A thought" br {} "worth keeping." }
                        }
                        CardContent {
                            span { class: "v-card__eyebrow", "Field note / 0{(collection_idx() % collection_items.len()) + 1}" }
                            CardTitle { "{current_item}" }
                            CardDescription {
                                match collection_idx() % collection_items.len() {
                                    0 => "An unexpected turn on the way home. A thought worth returning to.",
                                    1 => "A collection of everyday details that make the work feel personal.",
                                    _ => "One next step is enough. Keep it where you can find it again.",
                                }
                            }
                        }
                        if !compact {
                            CardFooter { style: "margin-top:var(--s-3);display:flex;align-items:center;justify-content:space-between;gap:var(--s-2)",
                                span { role: "status", class: "v-card__eyebrow", "Note {(collection_idx() % collection_items.len()) + 1} of {collection_items.len()}" }
                                CardAction {
                                    size: ButtonSize::Sm,
                                    onclick: move |_| collection_idx.set((collection_idx() + 1) % collection_items.len()),
                                    "Next note"
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn CollapsibleExample(config: PreviewConfig, compact: bool) -> Element {
    let appearance = collapsible_appearance_from(&config.appearance);
    let default_open = config.variant == "open";
    let mut open = use_signal(|| default_open);
    use_effect(use_reactive(&config.variant, move |variant| {
        ariadyne_ui::hooks::set_if_changed(open, variant == "open");
    }));
    let disabled = config.variant == "disabled";
    let max_width = if compact { "100%" } else { "640px" };

    let trigger_content = match appearance {
        Some(CollapsibleAppearance::Checklist) => rsx! {
            span { class: "v-collapsible__summary",
                span { "Before you share" }
                small { "A three-point handoff checklist" }
            }
        },
        Some(CollapsibleAppearance::Inspector) => rsx! {
            span { class: "v-collapsible__summary",
                span { "Behind this file" }
                small { "Details, without leaving your work" }
            }
        },
        Some(CollapsibleAppearance::Inline) => rsx! { "A little more about this note" },
        None => rsx! {
            if disabled {
                "Disabled section"
            } else if default_open {
                "Expanded by default"
            } else {
                "Release notes"
            }
        },
    };

    let body_content = match appearance {
        Some(CollapsibleAppearance::Checklist) => rsx! {
            ol { class: "v-collapsible__checklist",
                li { span { "aria-hidden": "true", "01" } "Give the work a clear title" }
                li { span { "aria-hidden": "true", "02" } "Add a little context for the reader" }
                li { span { "aria-hidden": "true", "03" } "Leave one useful next step" }
            }
        },
        Some(CollapsibleAppearance::Inspector) => rsx! {
            dl { class: "v-collapsible__inspector",
                div {
                    dt { "Document" }
                    dd { "Field notes.md" }
                }
                div {
                    dt { "Format" }
                    dd { "Plain Markdown" }
                }
                div { dt { "Location" } dd { "This example only" } }
                div { dt { "Visibility" } dd { "Local, not uploaded" } }
            }
        },
        Some(CollapsibleAppearance::Inline) => rsx! {
            p { "A useful note carries just enough context: what you noticed, why it matters, and one thing to try next. The rest can stay tucked away until you need it." }
        },
        None => rsx! {
            p { "Optional detail stays tucked away until toggled, then animates smoothly with interruptible height motion." }
        },
    };

    rsx! {
        div { style: "width:100%;max-width:{max_width};min-width:0",
            Collapsible {
                open,
                on_open_change: move |next| open.set(next),
                disabled,
                appearance,
                CollapsibleTrigger { {trigger_content} }
                CollapsibleContent {
                    {body_content}
                    a { class: "v-collapsible__link", href: "#usage-heading",
                        "Read the usage guide"
                        Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm, aria_hidden: "true" }
                    }
                }
            }
        }
    }
}

#[component]
fn PopoverExample(config: PreviewConfig, compact: bool) -> Element {
    let mut open = use_signal(|| false);
    let mut label = use_signal(|| "Personal".to_string());
    let mut draft = use_signal(|| "Personal".to_string());
    let mut select_label = use_signal(|| false);
    let side = popover_side_from(&config.variant);
    let align = popover_align_from(&config.appearance);
    let anchored = config.variant == "anchored";
    let trigger_label = match config.variant.as_str() {
        "top" => "Open above",
        "right" => "Open right",
        "anchored" => "Anchored panel",
        _ => "Label",
    };

    rsx! {
        div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center;justify-content:center",
            Popover {
                open,
                on_open_change: move |next| {
                    if next { draft.set(label()); select_label.set(true); }
                    open.set(next);
                },
                if anchored {
                    div { style: "display:inline-flex;align-items:center;gap:var(--s-2)",
                        PopoverAnchor {
                            style: "padding:var(--s-1) var(--s-2);border:1px dashed var(--v-border);border-radius:var(--r-sm);font-size:var(--fs-small);color:var(--v-text-2)",
                            "Target"
                        }
                        PopoverTrigger {
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: if compact { ButtonSize::Sm } else { ButtonSize::Default },
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            "{trigger_label}: {label()}"
                        }
                    }
                } else {
                    PopoverTrigger {
                        r#as: move |slot: Slot| rsx! {
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: if compact { ButtonSize::Sm } else { ButtonSize::Default },
                                attributes: slot.attributes,
                                {slot.children}
                            }
                        },
                        "{trigger_label}: {label()}"
                    }
                }
                PopoverPortal {
                    PopoverContent {
                        side,
                        align,
                        side_offset: 8.0,
                        collision_padding: Padding::all(12.0),
                        aria_label: "Edit note label",
                        style: "width:258px;max-width:calc(100vw - 24px)",
                        div { style: "display:grid;gap:var(--s-3)",
                            label { style: "display:grid;gap:var(--s-3);font-size:var(--fs-sm)",
                                "Note label"
                                Input {
                                    value: draft,
                                    onfocus: move |event: FocusEvent| {
                                        if !select_label() { return; }
                                        select_label.set(false);
                                        #[cfg(target_arch = "wasm32")]
                                        {
                                            use wasm_bindgen::JsCast;
                                            if let Some(input) = event.data().downcast::<web_sys::FocusEvent>()
                                                .and_then(|event| event.target())
                                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                            {
                                                input.select();
                                            }
                                        }
                                        #[cfg(not(target_arch = "wasm32"))]
                                        let _ = event;
                                    },
                                    oninput: move |event: FormEvent| draft.set(event.value()),
                                }
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Accent,
                                full_width: true,
                                onclick: move |_| { label.set(draft()); open.set(false); },
                                "Done"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AlertExample(config: PreviewConfig, compact: bool) -> Element {
    let mut visible = use_signal(|| true);
    let mut reviewed = use_signal(|| false);
    let mut pending_focus = use_signal(|| None::<&'static str>);
    #[cfg(target_arch = "wasm32")]
    let mut root_el = use_signal(|| None::<web_sys::Element>);

    let variant = alert_variant_from(&config.tone);
    let presentation = alert_presentation_from(&config.variant);
    let icon = alert_icon_for(variant);
    let role = if variant == AlertVariant::Danger {
        "alert"
    } else {
        "status"
    };

    let (kicker, title, description) = match variant {
        AlertVariant::Default => (
            "A small reminder",
            "Keep a little context",
            "A useful note has a title, a thought and a place to return to.",
        ),
        AlertVariant::Info => (
            "For your attention",
            "Your workspace is ready",
            "Three local notes are available to explore. Pick up a thought where you left it.",
        ),
        AlertVariant::Ok => (
            "All in place",
            "Three notes, safely kept",
            "This local sample is ready to review. Nothing has been sent or shared.",
        ),
        AlertVariant::Warn => (
            "Worth remembering",
            "Keep a second copy",
            "Local notes stay on this device. Remember to export a copy before moving your work.",
        ),
        AlertVariant::Danger => (
            "Error-message example",
            "Give the next step a little care",
            "A destructive action should explain what will be lost and offer a safe way back.",
        ),
        AlertVariant::Pink => (
            "An open invitation",
            "Make room for the next idea",
            "There is a good starting point in these three notes. Follow the one that catches your attention.",
        ),
    };

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let _ = visible();
        let _ = reviewed();
        if compact {
            return;
        }
        if let Some(target_kind) = pending_focus.take() {
            let selector = match target_kind {
                "restore" => "[data-alert-restore]",
                "panel" => "[data-alert-panel]",
                "notes" => ".v-message-example__notes",
                _ => return,
            };
            use wasm_bindgen::JsCast;
            if let Some(el) = root_el
                .peek()
                .as_ref()
                .and_then(|root| root.query_selector(selector).ok().flatten())
                .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let opts = web_sys::FocusOptions::new();
                opts.set_prevent_scroll(true);
                let _ = el.focus_with_options(&opts);
            }
        }
    });

    if compact {
        return rsx! {
            div { style: "width:100%;min-width:0",
                Alert { variant, presentation: Some(presentation), role,
                    AlertIcon {
                        Icon { icon }
                    }
                    AlertBody {
                        AlertTitle { "{title}" }
                        AlertDescription { "{description}" }
                    }
                }
            }
        };
    }

    let notes = [
        ("01", "A question worth following"),
        ("02", "The shape of a quieter morning"),
        ("03", "One small thing to try"),
    ];

    rsx! {
        div {
            class: "v-message-example",
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                root_el.set(event.data().downcast::<web_sys::Element>().cloned());
                #[cfg(not(target_arch = "wasm32"))]
                let _ = event;
            },
            if visible() {
                Alert {
                    variant,
                    presentation: Some(presentation),
                    role,
                    tabindex: "-1",
                    "data-alert-panel": "",
                    AlertIcon {
                        Icon { icon }
                    }
                    AlertBody {
                        AlertKicker { "{kicker}" }
                        AlertTitle { "{title}" }
                        AlertDescription { "{description}" }
                        AlertActions {
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| {
                                    if *reviewed.peek() {
                                        #[cfg(target_arch = "wasm32")]
                                        {
                                            use wasm_bindgen::JsCast;
                                            if let Some(el) = root_el
                                                .peek()
                                                .as_ref()
                                                .and_then(|root| {
                                                    root.query_selector(".v-message-example__notes")
                                                        .ok()
                                                        .flatten()
                                                })
                                                .and_then(|node| {
                                                    node.dyn_into::<web_sys::HtmlElement>().ok()
                                                })
                                            {
                                                let opts = web_sys::FocusOptions::new();
                                                opts.set_prevent_scroll(true);
                                                let _ = el.focus_with_options(&opts);
                                            }
                                        }
                                    } else {
                                        pending_focus.set(Some("notes"));
                                        reviewed.set(true);
                                    }
                                },
                                "Review notes"
                                Icon { icon: icons::ARROW_RIGHT }
                            }
                        }
                    }
                    AlertClose {
                        onclick: move |_| {
                            pending_focus.set(Some("restore"));
                            visible.set(false);
                        },
                        Icon { icon: icons::CLOSE }
                    }
                }
            } else {
                div { class: "v-message-example__restored",
                    p { "Message dismissed. Your notes are still here." }
                    Button {
                        variant: ButtonVariant::Secondary,
                        style: "min-height:44px",
                        "data-alert-restore": "",
                        onclick: move |_| {
                            pending_focus.set(Some("panel"));
                            visible.set(true);
                        },
                        "Show alert again"
                        Icon { icon: icons::REFRESH_CW }
                    }
                }
            }
            if reviewed() {
                div {
                    class: "v-message-example__notes",
                    role: "region",
                    aria_label: "Local notes",
                    tabindex: "-1",
                    h4 { "Three thoughts to pick up" }
                    ul {
                        for (num, note) in notes {
                            li { key: "{num}",
                                span { "{num}" }
                                "{note}"
                            }
                        }
                    }
                }
            }
            p { class: "v-message-example__hint",
                "Local message preview. Status changes the meaning; Approach changes how it sits in the page."
            }
        }
    }
}

#[component]
fn ProgressExample(config: PreviewConfig, compact: bool) -> Element {
    let mut value = use_signal(|| 45.0_f64);
    let mut unavailable = use_signal(|| false);

    let size = match config.size.as_str() {
        "sm" => ProgressSize::Sm,
        "lg" => ProgressSize::Lg,
        _ => ProgressSize::Default,
    };
    let appearance = progress_appearance_from(&config.appearance);
    let surface = if config.secondary == "cream" {
        ProgressVariant::Cream
    } else {
        ProgressVariant::Default
    };
    let is_custom = config.variant == "custom";
    let is_unavailable_variant = config.variant == "unavailable";
    let unknown = is_unavailable_variant || unavailable();
    let mut presentation = use_signal(|| "inline");

    let current = value().clamp(0.0, 100.0);
    let done = (current / 5.0).floor() as i64;
    let total = 20_i64;
    let remaining = total - done;
    let pct = current.round() as i64;
    let effective_value = (!unknown).then_some(current);
    let meter_variant = if unknown {
        ProgressVariant::Unavail
    } else {
        surface
    };
    let value_text = if unknown {
        "Measurement unavailable".to_string()
    } else {
        format!("{pct}% complete; {done} of {total} sample notes indexed")
    };

    let meter = if is_custom && !unknown && appearance == ProgressAppearance::Organic {
        rsx! {
            Progress {
                value: effective_value,
                variant: meter_variant,
                size,
                appearance,
                aria_label: "Example progress",
                aria_valuetext: value_text,
                ProgressIndicator { style: "--p:{pct}%;--c:var(--v-pink)" }
            }
        }
    } else {
        rsx! {
            Progress {
                // Organic and Line share SVG structure but need separate mounted paint controllers.
                key: "{config.appearance}",
                value: effective_value,
                variant: meter_variant,
                size,
                appearance,
                segments: 20,
                style: "--c:var(--v-pink)",
                aria_label: "Example progress",
                aria_valuetext: value_text,
            }
        }
    };

    if compact {
        return rsx! {
            div { style: "width:100%;max-width:320px;min-width:0;display:grid;place-items:center",
                {meter}
            }
        };
    }

    let milestones = ["Gather", "Read", "Connect", "Keep"];

    rsx! {
        div {
            class: "v-progress-example",
            "data-presentation": presentation(),
            "data-appearance": config.appearance.as_str(),
            div { role: "group", aria_label: "Progress presentation", style: "display:flex;flex-wrap:wrap;gap:8px",
                for (choice, label) in [("inline", "Inline"), ("report", "Report"), ("milestones", "Milestones")] {
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline,
                        style: "min-height:44px",
                        aria_pressed: if presentation() == choice { "true" } else { "false" },
                        onclick: move |_| presentation.set(choice), "{label}"
                    }
                }
            }
            div { class: "v-progress-example__paper",
                header { class: "v-progress-example__heading",
                    span { "THE LITTLE INDEX" }
                    span {
                        if unknown { "Awaiting a measurement" } else { "A measured amount" }
                    }
                }
                div { class: "v-progress-example__summary",
                    div {
                        h3 { "Putting thoughts in order." }
                        p {
                            if unknown {
                                "The amount completed is unknown, not zero."
                            } else {
                                "{done} of {total} sample notes indexed."
                            }
                        }
                    }
                    if appearance != ProgressAppearance::Orbit {
                        output { class: "v-progress-example__value", aria_hidden: "true",
                            if unknown { "—" } else { "{pct}%" }
                        }
                    }
                }
                div { class: "v-progress-example__meter",
                    {meter}
                }
                if presentation() == "report" {
                    div { class: "v-progress-example__totals",
                        div {
                            strong {
                                if unknown { "—" } else { "{done}" }
                            }
                            span { "in their place" }
                        }
                        div {
                            strong {
                                if unknown { "—" } else { "{remaining}" }
                            }
                            span { "still to go" }
                        }
                    }
                }
                if presentation() == "milestones" {
                    ol { class: "v-progress-example__milestones",
                        for (index, label) in milestones.iter().enumerate() {
                            {
                                let start = (index as f64) * 25.0;
                                let end = ((index + 1) as f64) * 25.0;
                                let start_i = start as i64;
                                let end_i = end as i64;
                                let step_num = format!("{:02}", index + 1);
                                let (status, state_attr) = if unknown {
                                    ("Unknown", "unknown")
                                } else if current >= end {
                                    ("Complete", "complete")
                                } else if current >= start {
                                    ("In progress", "in-progress")
                                } else {
                                    ("Next", "next")
                                };
                                rsx! {
                                    li { key: "{label}", "data-state": state_attr,
                                        span { class: "v-progress-example__checkpoint", aria_hidden: "true",
                                            if status == "Complete" {
                                                Icon { icon: icons::CHECK }
                                            } else {
                                                "{step_num}"
                                            }
                                        }
                                        span {
                                            strong { "{label}" }
                                            small { "{status} · {start_i}–{end_i}%" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "v-progress-example__controls",
                div {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        disabled: unknown || pct == 0,
                        onclick: move |_| value.set((value() - 10.0).clamp(0.0, 100.0)),
                        "Decrease"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Secondary,
                        disabled: unknown || pct == 100,
                        onclick: move |_| value.set((value() + 10.0).clamp(0.0, 100.0)),
                        "Increase"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled: unknown,
                        onclick: move |_| {
                            if value().round() as i64 == 100 {
                                value.set(0.0);
                            } else {
                                value.set(100.0);
                            }
                        },
                        if pct == 100 { "Reset" } else { "Complete" }
                    }
                }
                if !is_unavailable_variant {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| unavailable.set(!unavailable()),
                        if unavailable() { "Restore measurement" } else { "Make unavailable" }
                    }
                }
            }
            p { class: "v-progress-example__hint",
                "Sample data, changed by you. Track shape changes the drawing; the amount stays the same."
            }
        }
    }
}

#[component]
fn SkeletonExample(config: PreviewConfig, compact: bool) -> Element {
    let config_paused = config.secondary == "paused";
    let mut loading = use_signal(|| Some(true));
    let mut paused = use_signal(|| config_paused);
    let mut title = use_signal(|| "Make room for a thoughtful beginning.".to_string());

    use_effect(use_reactive(&config_paused, move |next| {
        ariadyne_ui::hooks::set_if_changed(paused, next);
    }));

    let is_loading = loading().unwrap_or(false);
    let is_paused = paused();
    let effect = skeleton_effect_from(&config.appearance);

    if compact {
        let shape_preview = match config.variant.as_str() {
            "pill" => {
                rsx! { Skeleton { variant: SkeletonVariant::Pill, effect, paused: is_paused, style: "width:120px;height:32px" } }
            }
            "card" => {
                rsx! { Skeleton { variant: SkeletonVariant::Card, effect, paused: is_paused, style: "width:100%;max-width:220px;height:84px" } }
            }
            "disk" => {
                rsx! { Skeleton { variant: SkeletonVariant::Disk, effect, paused: is_paused, style: "width:48px;height:48px" } }
            }
            "line" => {
                rsx! { Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, style: "width:100%;max-width:220px" } }
            }
            "group" => rsx! {
                SkeletonGroup { class: "v-card", style: "width:100%",
                    Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, style: "width:88%" }
                    Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, style: "width:68%" }
                    Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, style: "width:48%" }
                }
            },
            _ => rsx! { Skeleton { effect, paused: is_paused, style: "width:140px;height:32px" } },
        };
        return rsx! {
            div { style: "width:100%;min-width:0;display:grid;place-items:center",
                {shape_preview}
            }
        };
    }

    let layout = match config.variant.as_str() {
        "disk" => "profile",
        "card" | "group" => "board",
        _ => "article",
    };

    let heading_copy = match layout {
        "profile" => "A person, coming into focus",
        "board" => "Room for the next ideas",
        _ => "A page taking shape",
    };

    let fallback = rsx! {
        div { class: "v-loading-template", "data-layout": layout,
            if layout == "profile" {
                div { class: "v-loading-template__identity",
                    Skeleton { variant: SkeletonVariant::Disk, effect, paused: is_paused, class: "v-loading-template__portrait" }
                    SkeletonGroup {
                        Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__name" }
                        Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__short" }
                    }
                }
                Skeleton { variant: SkeletonVariant::Card, effect, paused: is_paused, class: "v-loading-template__field" }
                div { class: "v-loading-template__stats",
                    Skeleton { variant: SkeletonVariant::Pill, effect, paused: is_paused, class: "v-loading-template__stat" }
                    Skeleton { variant: SkeletonVariant::Pill, effect, paused: is_paused, class: "v-loading-template__stat" }
                }
            } else if layout == "board" {
                div { class: "v-loading-template__board-head",
                    Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__name" }
                    Skeleton { variant: SkeletonVariant::Disk, effect, paused: is_paused, class: "v-loading-template__seal" }
                }
                Skeleton { variant: SkeletonVariant::Card, effect, paused: is_paused, class: "v-loading-template__field" }
                div { class: "v-loading-template__tiles",
                    for n in 0..3 {
                        SkeletonGroup { key: "{n}", class: "v-loading-template__tile",
                            Skeleton { variant: SkeletonVariant::Card, effect, paused: is_paused, class: "v-loading-template__tile-art" }
                            Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__short" }
                            Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__name" }
                        }
                    }
                }
            } else {
                div { class: "v-loading-template__article-head",
                    Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__short" }
                    Skeleton { variant: SkeletonVariant::Disk, effect, paused: is_paused, class: "v-loading-template__seal" }
                }
                Skeleton { variant: SkeletonVariant::Card, effect, paused: is_paused, class: "v-loading-template__field" }
                div { class: "v-loading-template__article-body",
                    Skeleton { variant: SkeletonVariant::Card, effect, paused: is_paused, class: "v-loading-template__illustration" }
                    SkeletonGroup {
                        Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__name" }
                        Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__name" }
                        Skeleton { variant: SkeletonVariant::Line, effect, paused: is_paused, class: "v-loading-template__short" }
                    }
                }
            }
        }
    };

    let note_field = rsx! {
        Field {
            FieldLabel { "A note for later" }
            FieldControl {
                r#as: move |slot: Slot| rsx! {
                    Input {
                        value: title,
                        oninput: move |e: FormEvent| title.set(e.value()),
                        attributes: slot.attributes,
                    }
                },
            }
        }
    };

    let blocks = [
        ("default", "Default", SkeletonVariant::Default),
        ("pill", "Pill", SkeletonVariant::Pill),
        ("card", "Card", SkeletonVariant::Card),
        ("disk", "Disk", SkeletonVariant::Disk),
        ("line", "Line", SkeletonVariant::Line),
        ("skel-group", "Group", SkeletonVariant::SkelGroup),
    ];

    let board_tiles = [
        (
            "Notice",
            "Keep a small detail.",
            SignatureShape::Daisy12,
            ShapeArtworkTone::Pink,
        ),
        (
            "Connect",
            "Follow a shared thread.",
            SignatureShape::PebbleSoft,
            ShapeArtworkTone::Blue,
        ),
        (
            "Make",
            "Give an idea a form.",
            SignatureShape::CloverSoft,
            ShapeArtworkTone::Yellow,
        ),
    ];

    rsx! {
        div { class: "v-loading-example",
            div { class: "v-loading-example__heading",
                span { "{heading_copy}" }
                span { aria_live: "polite",
                    if is_loading { "Placeholder preview" } else { "Content ready" }
                }
            }
            AsyncContent {
                loading,
                fallback,
                class: "v-loading-example__surface",
                div { class: "v-loading-template", "data-layout": layout,
                    if layout == "profile" {
                        div { class: "v-loading-template__identity",
                            div { class: "v-loading-template__portrait v-loading-template__monogram", "SA" }
                            div {
                                strong { "Samira Arun" }
                                p { "Designer & careful observer" }
                            }
                        }
                        {note_field}
                        div { class: "v-loading-template__stats",
                            span {
                                strong { "12" }
                                " field notes"
                            }
                            span {
                                strong { "03" }
                                " collections"
                            }
                        }
                    } else if layout == "board" {
                        div { class: "v-loading-template__board-head",
                            strong { "Small discoveries" }
                            Icon { icon: icons::SPARKLES }
                        }
                        {note_field}
                        div { class: "v-loading-template__tiles",
                            for (name, desc, shape, tone) in board_tiles {
                                div { key: "{name}", class: "v-loading-template__tile",
                                    ShapeArtwork {
                                        name: shape,
                                        tone,
                                        class: "v-loading-template__tile-art",
                                        echo: false,
                                        shadow: false,
                                    }
                                    strong { "{name}" }
                                    p { "{desc}" }
                                }
                            }
                        }
                    } else {
                        div { class: "v-loading-template__article-head",
                            span { "FIELD NOTES · 01" }
                            Icon { icon: icons::SPARKLES }
                        }
                        {note_field}
                        div { class: "v-loading-template__article-body",
                            ShapeArtwork {
                                name: SignatureShape::Daisy12,
                                tone: ShapeArtworkTone::Pink,
                                class: "v-loading-template__illustration",
                                shadow: false,
                            }
                            div {
                                strong { "Good ideas begin with attention." }
                                p { "Keep a detail that caught your eye. A small beginning is still a beginning." }
                            }
                        }
                    }
                }
            }
            div { class: "v-loading-example__actions",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| loading.set(Some(!is_loading)),
                    if is_loading { "Show content" } else { "Show placeholder" }
                    Icon { icon: if is_loading { icons::ARROW_RIGHT } else { icons::REFRESH_CW } }
                }
                if is_loading {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| paused.set(!paused()),
                        if is_paused { "Resume effect" } else { "Pause effect" }
                    }
                }
            }
            section {
                class: "v-loading-example__blocks",
                aria_label: "Placeholder building blocks",
                div {
                    strong { "Six building blocks, still yours." }
                    p { "Combine these shapes to match your actual content." }
                }
                div { class: "v-loading-example__block-grid",
                    for (key, caption, skel_variant) in blocks {
                        {
                            let w = if skel_variant == SkeletonVariant::Disk { 32 } else { 72 };
                            let h = if skel_variant == SkeletonVariant::Line { 12 } else { 32 };
                            rsx! {
                                figure { key: "{key}", "data-building-block": key,
                                    Skeleton {
                                        variant: skel_variant,
                                        effect,
                                        paused: is_paused,
                                        style: "width:{w}px;height:{h}px",
                                    }
                                    figcaption { "{caption}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SpinnerExample(config: PreviewConfig, compact: bool) -> Element {
    let config_paused = config.secondary == "paused";
    let mut local_paused = use_signal(|| config_paused);
    let mut complete = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    let mut root_el = use_signal(|| None::<web_sys::Element>);

    use_effect(use_reactive(&config_paused, move |next| {
        ariadyne_ui::hooks::set_if_changed(local_paused, next);
    }));

    let appearance = spinner_appearance_from(&config.variant);
    let appearance_str = match appearance {
        SpinnerAppearance::Orbit => "orbit",
        SpinnerAppearance::Relay => "relay",
        SpinnerAppearance::Bloom => "bloom",
    };
    let variant = if config.appearance == "point" {
        SpinnerVariant::Point
    } else {
        SpinnerVariant::Default
    };
    let paused = local_paused();
    let (tag, title, text) = match appearance {
        SpinnerAppearance::Orbit => (
            "02 / GATHER",
            "Keeping things connected",
            "Three seeds circle a steady centre. A useful signal while related pieces come together.",
        ),
        SpinnerAppearance::Relay => (
            "03 / PASS",
            "One thought to the next",
            "A gentle hand-off from left to right. For work that moves through a sequence.",
        ),
        SpinnerAppearance::Bloom => (
            "01 / GROW",
            "An idea, unfolding",
            "A seed opens, gathers itself and begins again. For quiet, open-ended work.",
        ),
    };

    if compact {
        return rsx! {
            div { style: "display:grid;place-items:center",
                Spinner {
                    variant,
                    appearance,
                    paused,
                    aria_label: if paused { "Loading preview paused" } else { "Loading preview running" },
                }
            }
        };
    }

    rsx! {
        div {
            class: "v-loader-example",
            "data-appearance": appearance_str,
            "data-complete": if complete() { "true" } else { "false" },
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                root_el.set(event.data().downcast::<web_sys::Element>().cloned());
                #[cfg(not(target_arch = "wasm32"))]
                let _ = event;
            },
            div { class: "v-loader-example__stage",
                span { class: "v-loader-example__index", "{tag}" }
                div { class: "v-loader-example__drawing",
                    if complete() {
                        Icon { icon: icons::CHECK, class: "v-loader-example__done" }
                    } else {
                        Spinner {
                            appearance,
                            variant,
                            paused,
                            aria_label: if paused { "Loading preview paused" } else { "Loading preview running" },
                            style: "--pulse:80px",
                        }
                    }
                }
                div { class: "v-loader-example__copy",
                    h3 { if complete() { "Preview complete" } else { "{title}" } }
                    p {
                        if complete() {
                            "The local demonstration is finished. Restart whenever you like."
                        } else {
                            "{text}"
                        }
                    }
                }
                span { class: "v-loader-example__status", role: "status",
                    if complete() {
                        "Finished"
                    } else if paused {
                        "Paused"
                    } else {
                        "Local loading preview"
                    }
                }
            }
            div { class: "v-loading-example__actions",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    "data-spinner-action": "",
                    onclick: move |_| {
                        if complete() {
                            complete.set(false);
                            local_paused.set(false);
                        } else {
                            local_paused.set(!local_paused());
                        }
                    },
                    if complete() {
                        "Restart preview"
                    } else if paused {
                        "Resume preview"
                    } else {
                        "Pause preview"
                    }
                    Icon { icon: if complete() { icons::REFRESH_CW } else { icons::SPARKLES } }
                }
                if !complete() {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| {
                            complete.set(true);
                            #[cfg(target_arch = "wasm32")]
                            {
                                use wasm_bindgen::JsCast;
                                if let Some(el) = root_el
                                    .peek()
                                    .as_ref()
                                    .and_then(|root| {
                                        root.query_selector("[data-spinner-action]").ok().flatten()
                                    })
                                    .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
                                {
                                    let opts = web_sys::FocusOptions::new();
                                    opts.set_prevent_scroll(true);
                                    let _ = el.focus_with_options(&opts);
                                }
                            }
                        },
                        "Finish preview"
                        Icon { icon: icons::CHECK }
                    }
                }
            }
        }
    }
}

#[component]
fn BadgeExample(config: PreviewConfig, compact: bool) -> Element {
    let mut ready = use_signal(|| false);
    let mut count = use_signal(|| 3usize);

    let variant = badge_variant_from(&config.variant);
    let size = match config.size.as_str() {
        "sm" => BadgeSize::Sm,
        "lg" => BadgeSize::Lg,
        _ => BadgeSize::Default,
    };
    let appearance = badge_appearance_from(&config.tone);
    let layout = match config.tone.as_str() {
        "tag" => "tag",
        "counter" => "counter",
        _ => "stamp",
    };

    if compact {
        let label = badge_label_for(variant, appearance);
        return rsx! {
            Badge { variant, size, appearance, radius: config.radius,
                if matches!(variant, BadgeVariant::Live | BadgeVariant::Pending) {
                    BadgeIndicator {}
                }
                "{label}"
            }
        };
    }

    let status = if ready() {
        "Ready for review"
    } else {
        "Draft in progress"
    };
    let status_appearance = if layout == "counter" {
        None
    } else {
        appearance
    };
    let status_badge = rsx! {
        Badge {
            appearance: status_appearance,
            variant,
            size,
            radius: config.radius,
            if matches!(variant, BadgeVariant::Live | BadgeVariant::Pending) {
                BadgeIndicator {}
            } else {
                Icon {
                    icon: if ready() { icons::CHECK } else { icons::SPARKLES },
                    size: IconSize::Sm,
                    aria_hidden: "true",
                }
            }
            "{status}"
        }
    };

    let treatments = [
        ("default", BadgeVariant::Default, false, "default"),
        ("pending", BadgeVariant::Pending, true, "pending"),
        ("count", BadgeVariant::Count, false, "3"),
        ("dashed", BadgeVariant::Dashed, false, "dashed"),
        ("caps", BadgeVariant::Caps, false, "caps"),
        ("test", BadgeVariant::Test, false, "test"),
        ("live", BadgeVariant::Live, true, "live"),
    ];

    rsx! {
        section { class: "v-badge-example", aria_label: "Badge example",
            article { class: "v-badge-example__surface", "data-layout": layout,
                div { class: "v-badge-example__kicker",
                    span { "Field notes" }
                    span { "No. 024" }
                }
                if layout == "counter" {
                    div { class: "v-badge-example__counter", style: "margin-top:var(--s-6)",
                        h3 { "Little observations" }
                        Badge {
                            appearance: Some(BadgeAppearance::Counter),
                            variant,
                            size,
                            radius: config.radius,
                            aria_label: format!("{} local notes", count()),
                            span { "data-badge-count": "", "{count}" }
                        }
                    }
                    p { "A growing collection of small things worth noticing." }
                    {status_badge}
                } else {
                    h3 { "Little observations" }
                    p { "A growing collection of small things worth noticing." }
                    if layout == "stamp" {
                        div { class: "v-badge-example__stamp",
                            div { class: "v-badge-example__meta",
                                span { "Notebook status" }
                                strong {
                                    span { "data-badge-count": "", "{count}" }
                                    " local notes"
                                }
                            }
                            {status_badge}
                        }
                    } else {
                        dl { class: "v-badge-example__tags",
                            div {
                                dt { "Collection" }
                                dd {
                                    Badge {
                                        appearance: Some(BadgeAppearance::Tag),
                                        variant: BadgeVariant::Cream,
                                        size,
                                        radius: config.radius,
                                        "Studio journal"
                                    }
                                }
                            }
                            div {
                                dt { "Status" }
                                dd { {status_badge} }
                            }
                            div {
                                dt { "Contents" }
                                dd {
                                    span { "data-badge-count": "", "{count}" }
                                    " local notes"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "v-badge-example__actions",
                Button {
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    style: "min-height:44px",
                    onclick: move |_| ready.set(!ready()),
                    if ready() { "Return to draft" } else { "Mark ready" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    style: "min-height:44px",
                    onclick: move |_| count.set(count() + 1),
                    "Add a local note"
                }
            }
            span { class: "v-badge-example__eyebrow", role: "status",
                "{status} · {count} notes in this preview"
            }
            div { class: "v-badge-example__copy",
                span { class: "v-badge-example__eyebrow", "Original treatments · still available" }
                div { class: "v-badge-example__treatments",
                    for (key, tv, has_dot, text) in treatments {
                        Badge { key: "{key}", variant: tv,
                            if has_dot {
                                BadgeIndicator {}
                            }
                            "{text}"
                        }
                    }
                }
                small { "Choose an accent above. Status is written in text, never colour alone." }
            }
        }
    }
}

#[component]
fn EmptyExample(config: PreviewConfig, compact: bool) -> Element {
    let _ = (config, compact);
    let mut added = use_signal(|| false);

    rsx! {
        div { style: "display:grid;gap:24px;width:100%;min-width:0",
            MotionPresence { present: added,
                MotionSurface { preset: PresencePreset::Rise,
                    Card {
                        CardTitle { "Your first note" }
                        CardDescription { "A small beginning." }
                        Button {
                            size: ButtonSize::Sm,
                            onclick: move |_| added.set(false),
                            "Reset example"
                        }
                    }
                }
            }
            if !added() {
                MotionSurface { preset: PresencePreset::Scale,
                    Empty {
                        Shape { name: ShapeName::Star4, style: "width:48px;height:48px" }
                        EmptyTitle { "Room for your first idea" }
                        EmptyDescription { "Add a note to start collecting what matters." }
                        Button {
                            onclick: move |_| added.set(true),
                            "Create a note"
                        }
                    }
                }
            }
            for variant in [
                EmptyStateVariant::Partial,
                EmptyStateVariant::Error,
                EmptyStateVariant::Filtered,
            ] {
                {
                    let (title, description) = match variant {
                        EmptyStateVariant::Filtered => ("No matches", "Try another search."),
                        EmptyStateVariant::Error => (
                            "Could not load notes",
                            "This is an example of an empty state.",
                        ),
                        _ => (
                            "Some notes are still loading",
                            "This is an example of an empty state.",
                        ),
                    };
                    rsx! {
                        EmptyState {
                            key: "{variant:?}",
                            variant,
                            EmptyStateTitle { "{title}" }
                            EmptyStateDescription { "{description}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ItemAdornmentExample(config: PreviewConfig, compact: bool) -> Element {
    let show_icon = config.variant != "shape-only" && config.variant != "none";
    let show_background = !matches!(config.variant.as_str(), "icon-only" | "custom" | "none");
    let mut visibility = use_signal(|| None::<(bool, bool)>);
    let mut notes_open = use_signal(|| false);
    use_effect(use_reactive((&config.variant,), move |_| {
        ariadyne_ui::hooks::set_if_changed(visibility, None);
    }));
    let (show_icon, show_background) = visibility().unwrap_or((show_icon, show_background));
    let size = item_adornment_size_from(&config.size);
    let color = (config.extra("tone") != "auto").then(|| config.extra("tone").to_string());
    let shape = signature_shape_from(config.extra("appearance"));
    let custom = config.variant == "custom";
    let config_value = ItemAdornmentConfig {
        shape,
        color,
        icon_node: custom.then(|| rsx! { Icon { icon: icons::ZAP } }),
        show_icon: Some(show_icon),
        show_background: Some(show_background),
        ..Default::default()
    };
    let sample_value = match (show_icon, show_background) {
        (false, false) => ItemAdornmentValue::None,
        (true, false) if custom => ItemAdornmentValue::Custom(rsx! { Icon { icon: icons::ZAP } }),
        _ => ItemAdornmentValue::Config(config_value.clone()),
    };
    let row_value = if matches!(&sample_value, ItemAdornmentValue::Config(_)) {
        ItemAdornmentValue::Config(ItemAdornmentConfig {
            icon: Some(icons::FILE_TEXT),
            ..config_value
        })
    } else {
        sample_value.clone()
    };

    rsx! {
        div { style: "display:grid;gap:var(--s-4);width:100%;justify-items:start",
            if !compact {
                div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3)",
                    Checkbox {
                        checked: if show_icon { CheckboxState::Checked } else { CheckboxState::Unchecked },
                        on_checked_change: move |next| visibility.set(Some((next == CheckboxState::Checked, show_background))),
                        "Show icon"
                    }
                    Checkbox {
                        checked: if show_background { CheckboxState::Checked } else { CheckboxState::Unchecked },
                        on_checked_change: move |next| visibility.set(Some((show_icon, next == CheckboxState::Checked))),
                        "Show blob background"
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3);min-height:44px",
                ItemAdornment { identity: "Project notes", value: row_value, size }
                span { "Project notes" }
                if !compact {
                    Button {
                        size: ButtonSize::Sm, variant: ButtonVariant::Ghost,
                        "aria-expanded": if notes_open() { "true" } else { "false" },
                        onclick: move |_| notes_open.toggle(),
                        if notes_open() { "Close notes" } else { "Open notes" }
                    }
                }
            }
            if !compact {
                if notes_open() {
                    p { role: "status", "Project notes opened locally." }
                }
                p { class: "v-meta", "Choose both, either, or neither. The text and action stay available." }
                div { style: "display:flex;flex-wrap:wrap;gap:var(--s-4);align-items:center",
                    for identity in ["Create project", "Save document", "Share link", "Open settings", "Visit GitHub"] {
                        div {
                            key: "{identity}",
                            style: "display:grid;justify-items:center;gap:var(--s-2);min-width:78px;text-align:center",
                            ItemAdornment { identity, value: sample_value.clone(), size }
                            span { class: "v-meta", "{identity}" }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Public batch interface
// ---------------------------------------------------------------------------

pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    match name {
        "card" => Some(&CARD_GUIDE),
        "collapsible" => Some(&COLLAPSIBLE_GUIDE),
        "popover" => Some(&POPOVER_GUIDE),
        "alert" => Some(&ALERT_GUIDE),
        "badge" => Some(&BADGE_GUIDE),
        "empty" => Some(&EMPTY_GUIDE),
        "progress" => Some(&PROGRESS_GUIDE),
        "skeleton" => Some(&SKELETON_GUIDE),
        "spinner" => Some(&SPINNER_GUIDE),
        "item-adornment" => Some(&ITEM_ADORNMENT_GUIDE),
        _ => None,
    }
}

pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    match name {
        "card" => rsx! { CardExample { config: config.clone(), compact } },
        "collapsible" => rsx! { CollapsibleExample { config: config.clone(), compact } },
        "popover" => rsx! { PopoverExample { config: config.clone(), compact } },
        "alert" => rsx! { AlertExample { config: config.clone(), compact } },
        "badge" => rsx! { BadgeExample { config: config.clone(), compact } },
        "empty" => rsx! { EmptyExample { config: config.clone(), compact } },
        "progress" => rsx! { ProgressExample { config: config.clone(), compact } },
        "skeleton" => rsx! { SkeletonExample { config: config.clone(), compact } },
        "spinner" => rsx! { SpinnerExample { config: config.clone(), compact } },
        "item-adornment" => rsx! { ItemAdornmentExample { config: config.clone(), compact } },
        _ => rsx! {},
    }
}

pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "card" => card_code(config),
        "collapsible" => collapsible_code(config),
        "popover" => popover_code(config),
        "alert" => alert_code(config),
        "badge" => badge_code(config),
        "empty" => empty_code(config),
        "progress" => progress_code(config),
        "skeleton" => skeleton_code(config),
        "spinner" => spinner_code(config),
        "item-adornment" => item_adornment_code(config),
        _ => String::new(),
    }
}

// ---------------------------------------------------------------------------
// Dynamic Rust/RSX code generators
// ---------------------------------------------------------------------------

fn card_code(config: &PreviewConfig) -> String {
    let variant = card_variant_code(&config.tone);
    let size = if config.size == "sm" {
        "CardSize::Sm"
    } else {
        "CardSize::Default"
    };
    let lift = config.tone == "lift";
    let radius_style = config
        .radius
        .map(|radius| format!(";--v-control-radius:{}px", radius.px()))
        .unwrap_or_default();
    match config.variant.as_str() {
        "editorial" => format!(
            r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut saved = use_signal(|| false);
    rsx! {{
        div {{ style: "width:100%;max-width:680px;min-width:0{radius_style}",
            Card {{ variant: {variant}, size: {size}, lift: {lift}, appearance: CardAppearance::Editorial, style: "width:100%",
                CardCover {{ aria_hidden: "true",
                    span {{ class: "v-card__cover-label", "FIELD" br {{}} "NOTES" }}
                    span {{ class: "v-card__cover-orbit" }}
                }}
                CardContent {{
                    span {{ class: "v-card__eyebrow", "On paying attention · 4 min read" }}
                    CardTitle {{ "Small things," br {{}} "carefully made." }}
                    CardDescription {{ "A collection of everyday details that make the work feel personal." }}
                    CardFooter {{
                        CardAction {{
                            aria_pressed: if saved() {{ "true" }} else {{ "false" }},
                            onclick: move |_| saved.toggle(),
                            if saved() {{ "Article saved" }} else {{ "Save article" }}
                        }}
                    }}
                }}
            }}
        }}
    }}
}}"#
        ),
        "project" => format!(
            r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut project_step = use_signal(|| 1u8);
    rsx! {{
        div {{ style: "width:100%;max-width:480px;min-width:0{radius_style}",
            Card {{ variant: {variant}, size: {size}, lift: {lift}, appearance: CardAppearance::Project, style: "width:100%",
                div {{ class: "v-card__project-head",
                    span {{ class: "v-card__eyebrow", "Your next small project" }}
                    span {{ class: "v-card__project-number", aria_hidden: "true", "0{{project_step()}}" }}
                }}
                CardContent {{
                    CardTitle {{ "A home for your ideas" }}
                    CardDescription {{ "Turn a rough outline into something you can share." }}
                }}
                ol {{ class: "v-card__steps", aria_label: "Project progress",
                    for (index, title) in ["Find the idea", "Make a first draft", "Share the work"].iter().enumerate() {{
                        li {{ key: "{{title}}", "data-complete": if index < project_step() as usize {{ "true" }} else {{ "false" }},
                            span {{ aria_hidden: "true", if index < project_step() as usize {{ "✓" }} else {{ {{(index + 1).to_string()}} }} }}
                            "{{title}}"
                            span {{ class: "sr-only", if index < project_step() as usize {{ " — complete" }} else {{ " — remaining" }} }}
                        }}
                    }}
                }}
                CardFooter {{
                    span {{ role: "status", class: "v-card__eyebrow", "{{project_step()}} of 3 steps complete" }}
                    CardAction {{ size: ButtonSize::Sm,
                        onclick: move |_| project_step.set(if project_step() == 3 {{ 0 }} else {{ project_step() + 1 }}),
                        if project_step() == 3 {{ "Start again" }} else {{ "Complete next step" }}
                    }}
                }}
            }}
        }}
    }}
}}"#
        ),
        "collection" => format!(
            r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut collection_idx = use_signal(|| 0usize);
    let collection_items = [
        "Leave room for a little wonder",
        "Small things, carefully made",
        "An idea for tomorrow",
    ];
    let current_item = collection_items[collection_idx() % collection_items.len()];
    rsx! {{
        div {{ style: "width:100%;max-width:480px;min-width:0{radius_style}",
            Card {{ variant: {variant}, size: {size}, lift: {lift}, appearance: CardAppearance::Collection, style: "width:100%",
                CardCover {{ aria_hidden: "true",
                    span {{ class: "v-card__stack-page", "A thought" br {{}} "worth keeping." }}
                }}
                CardContent {{
                    span {{ class: "v-card__eyebrow", "Field note / 0{{(collection_idx() % collection_items.len()) + 1}}" }}
                    CardTitle {{ "{{current_item}}" }}
                    CardDescription {{
                        match collection_idx() % collection_items.len() {{
                            0 => "An unexpected turn on the way home. A thought worth returning to.",
                            1 => "A collection of everyday details that make the work feel personal.",
                            _ => "One next step is enough. Keep it where you can find it again.",
                        }}
                    }}
                }}
                CardFooter {{ style: "margin-top:var(--s-3);display:flex;align-items:center;justify-content:space-between;gap:var(--s-2)",
                    span {{ role: "status", class: "v-card__eyebrow", "Note {{(collection_idx() % collection_items.len()) + 1}} of {{collection_items.len()}}" }}
                    CardAction {{
                        size: ButtonSize::Sm,
                        onclick: move |_| collection_idx.set((collection_idx() + 1) % collection_items.len()),
                        "Next note"
                    }}
                }}
            }}
        }}
    }}
}}"#
        ),
        _ => format!(
            r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut saved = use_signal(|| false);
    rsx! {{
        div {{ style: "width:100%;max-width:420px;min-width:0{radius_style}",
            Card {{ variant: {variant}, size: {size}, lift: {lift}, style: "width:100%",
                CardHeader {{ style: "margin-bottom:var(--s-2)",
                    CardTitle {{ "Release checklist" }}
                    CardAction {{
                        aria_pressed: if saved() {{ "true" }} else {{ "false" }},
                        onclick: move |_| saved.set(!saved()),
                        if saved() {{ "Saved" }} else {{ "Save" }}
                    }}
                }}
                CardContent {{
                    CardDescription {{ "Group related copy, metadata, and one clear action inside a distinct surface." }}
                }}
                CardFooter {{ style: "margin-top:var(--s-3);display:flex;justify-content:space-between;gap:var(--s-2);flex-wrap:wrap",
                    span {{ class: "v-meta", "12 notes" }}
                    span {{ class: "v-meta", if saved() {{ "Bookmarked locally" }} else {{ "Updated today" }} }}
                }}
            }}
        }}
    }}
}}"#
        ),
    }
}

fn collapsible_code(config: &PreviewConfig) -> String {
    let (appearance, trigger, body) = match config.appearance.as_str() {
        "checklist" => (
            "Some(CollapsibleAppearance::Checklist)",
            r#"span { class: "v-collapsible__summary", span { "Before you share" } small { "A three-point handoff checklist" } }"#,
            r#"ol { class: "v-collapsible__checklist",
                li { span { aria_hidden: "true", "01" } "Give the work a clear title" }
                li { span { aria_hidden: "true", "02" } "Add a little context for the reader" }
                li { span { aria_hidden: "true", "03" } "Leave one useful next step" }
            }"#,
        ),
        "inspector" => (
            "Some(CollapsibleAppearance::Inspector)",
            r#"span { class: "v-collapsible__summary", span { "Behind this file" } small { "Details, without leaving your work" } }"#,
            r#"dl { class: "v-collapsible__inspector",
                div { dt { "Document" } dd { "Field notes.md" } }
                div { dt { "Format" } dd { "Plain Markdown" } }
                div { dt { "Location" } dd { "This example only" } }
                div { dt { "Visibility" } dd { "Local, not uploaded" } }
            }"#,
        ),
        "inline" => (
            "Some(CollapsibleAppearance::Inline)",
            r#""A little more about this note""#,
            r#"p { "A useful note carries just enough context: what you noticed, why it matters, and one thing to try next. The rest can stay tucked away until you need it." }"#,
        ),
        _ => (
            "None",
            match config.variant.as_str() {
                "disabled" => r#""Disabled section""#,
                "open" => r#""Expanded by default""#,
                _ => r#""Release notes""#,
            },
            r#"p { "Optional detail stays tucked away until toggled, then animates smoothly with interruptible height motion." }"#,
        ),
    };
    let default_open = config.variant == "open";
    let disabled = config.variant == "disabled";
    format!(
        r##"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    rsx! {{
        Collapsible {{
            style: "width:100%;max-width:640px;min-width:0",
            appearance: {appearance}, default_open: {default_open}, disabled: {disabled},
            CollapsibleTrigger {{ {trigger} }}
            CollapsibleContent {{
                {body}
                a {{ class: "v-collapsible__link", href: "#usage-heading",
                    "Read the usage guide"
                    Icon {{ icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm, aria_hidden: "true" }}
                }}
            }}
        }}
    }}
}}"##
    )
}

fn popover_code(config: &PreviewConfig) -> String {
    let side = popover_side_from(&config.variant);
    let align = popover_align_from(&config.appearance);
    let anchored = config.variant == "anchored";
    let trigger = match config.variant.as_str() {
        "top" => "Open above",
        "right" => "Open right",
        "anchored" => "Anchored panel",
        _ => "Label",
    };
    format!(
        r#"use ariadyne_ui::{{Slot, ui::*}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut open = use_signal(|| false);
    let mut label = use_signal(|| "Personal".to_string());
    let mut draft = use_signal(|| "Personal".to_string());
    let mut select_label = use_signal(|| false);
    let side = Side::{side:?};
    let align = Align::{align:?};
    let anchored = {anchored};
    let trigger_label = "{trigger}";

    rsx! {{
        div {{ style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center;justify-content:center",
            Popover {{
                open,
                on_open_change: move |next| {{
                    if next {{ draft.set(label()); select_label.set(true); }}
                    open.set(next);
                }},
                if anchored {{
                    div {{ style: "display:inline-flex;align-items:center;gap:var(--s-2)",
                        PopoverAnchor {{
                            style: "padding:var(--s-1) var(--s-2);border:1px dashed var(--v-border);border-radius:var(--r-sm);font-size:var(--fs-small);color:var(--v-text-2)",
                            "Target"
                        }}
                        PopoverTrigger {{
                            r#as: move |slot: Slot| rsx! {{
                                Button {{
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Default,
                                    attributes: slot.attributes,
                                    {{slot.children}}
                                }}
                            }},
                            "{{trigger_label}}: {{label()}}"
                        }}
                    }}
                }} else {{
                    PopoverTrigger {{
                        r#as: move |slot: Slot| rsx! {{
                            Button {{
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Default,
                                attributes: slot.attributes,
                                {{slot.children}}
                            }}
                        }},
                        "{{trigger_label}}: {{label()}}"
                    }}
                }}
                PopoverPortal {{
                    PopoverContent {{
                        side,
                        align,
                        side_offset: 8.0,
                        collision_padding: Padding::all(12.0),
                        aria_label: "Edit note label",
                        style: "width:258px;max-width:calc(100vw - 24px)",
                        div {{ style: "display:grid;gap:var(--s-3)",
                            label {{ style: "display:grid;gap:var(--s-3);font-size:var(--fs-sm)",
                                "Note label"
                                Input {{
                                    value: draft,
                                    onfocus: move |event: FocusEvent| {{
                                        if !select_label() {{ return; }}
                                        select_label.set(false);
                                        #[cfg(target_arch = "wasm32")]
                                        {{
                                            use wasm_bindgen::JsCast;
                                            if let Some(input) = event.data().downcast::<web_sys::FocusEvent>()
                                                .and_then(|event| event.target())
                                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                            {{
                                                input.select();
                                            }}
                                        }}
                                        #[cfg(not(target_arch = "wasm32"))]
                                        let _ = event;
                                    }},
                                    oninput: move |event: FormEvent| draft.set(event.value()),
                                }}
                            }}
                            Button {{
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Accent,
                                full_width: true,
                                onclick: move |_| {{ label.set(draft()); open.set(false); }},
                                "Done"
                            }}
                        }}
                    }}
                }}
            }}
        }}
    }}
}}"#
    )
}

fn alert_code(config: &PreviewConfig) -> String {
    let variant = alert_variant_code(&config.tone);
    let role = if config.tone == "danger" {
        "alert"
    } else {
        "status"
    };
    let pres = match config.variant.as_str() {
        "banner" => "\n        presentation: AlertPresentation::Banner,",
        "dispatch" => "\n        presentation: AlertPresentation::Dispatch,",
        _ => "\n        presentation: AlertPresentation::Note,",
    };
    format!(
        "use ariadyne_ui::ui::{{Alert, AlertBody, AlertClose, AlertDescription, AlertIcon, AlertPresentation, AlertTitle, AlertVariant, Icon, icons}};\nuse dioxus::prelude::*;\n\nlet mut dismissed = use_signal(|| false);\nrsx! {{\n    if !dismissed() {{\n        Alert {{\n            variant: {variant},{pres}\n            role: \"{role}\",\n            AlertIcon {{ Icon {{ icon: icons::INFO }} }}\n            AlertBody {{\n                AlertTitle {{ \"Release ready\" }}\n                AlertDescription {{ \"Confirm notes before publishing.\" }}\n            }}\n            AlertClose {{\n                onclick: move |_| dismissed.set(true),\n                Icon {{ icon: icons::CLOSE }}\n            }}\n        }}\n    }}\n}}"
    )
}

fn badge_code(config: &PreviewConfig) -> String {
    let mut props = Vec::new();
    let variant = badge_variant_from(&config.variant);
    if config.variant != "default" {
        props.push(format!("variant: {}", badge_variant_code(&config.variant)));
    }
    match config.size.as_str() {
        "sm" => props.push("size: BadgeSize::Sm".to_string()),
        "lg" => props.push("size: BadgeSize::Lg".to_string()),
        _ => {}
    }
    let appearance = badge_appearance_from(&config.tone);
    match appearance {
        Some(BadgeAppearance::Stamp) => {
            props.push("appearance: BadgeAppearance::Stamp".to_string())
        }
        Some(BadgeAppearance::Tag) => props.push("appearance: BadgeAppearance::Tag".to_string()),
        Some(BadgeAppearance::Counter) => {
            props.push("appearance: BadgeAppearance::Counter".to_string())
        }
        None => {}
    }
    if let Some(r) = radius_code(config.radius) {
        props.push(format!("radius: {r}"));
    }
    let prop_str = if props.is_empty() {
        String::new()
    } else {
        format!(" {},", props.join(", "))
    };
    let indicator = if matches!(variant, BadgeVariant::Live | BadgeVariant::Pending) {
        " BadgeIndicator {}"
    } else {
        ""
    };
    let content = if appearance == Some(BadgeAppearance::Counter) {
        r#""{count}""#
    } else {
        r#""{status}""#
    };
    format!(
        r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

let mut count = use_signal(|| 3_u32);
let mut ready = use_signal(|| false);
let status = if ready() {{ "Ready for review" }} else {{ "Draft in progress" }};

rsx! {{
    div {{ style: "display:grid;gap:12px;justify-items:start",
        Badge {{{prop_str}{indicator} {content} }}
        Button {{ onclick: move |_| ready.toggle(),
            if ready() {{ "Return to draft" }} else {{ "Mark ready" }}
        }}
        Button {{ onclick: move |_| count += 1, "Add a local note" }}
        p {{ role: "status", "{{status}} · {{count}} notes in this preview" }}
    }}
}}"#
    )
}

fn empty_code(_config: &PreviewConfig) -> String {
    "use ariadyne_ui::ui::{\n    Button, ButtonSize, Card, CardDescription, CardTitle, Empty, EmptyDescription,\n    EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant, EmptyTitle,\n    MotionPresence, MotionSurface, PresencePreset, Shape, ShapeName,\n};\nuse dioxus::prelude::*;\n\nlet mut added = use_signal(|| false);\nrsx! {\n    div { style: \"display:grid;gap:24px\",\n        MotionPresence { present: added,\n            MotionSurface { preset: PresencePreset::Rise,\n                Card {\n                    CardTitle { \"Your first note\" }\n                    CardDescription { \"A small beginning.\" }\n                    Button { size: ButtonSize::Sm, onclick: move |_| added.set(false), \"Reset example\" }\n                }\n            }\n        }\n        if !added() {\n            MotionSurface { preset: PresencePreset::Scale,\n                Empty {\n                    Shape { name: ShapeName::Star4, style: \"width:48px;height:48px\" }\n                    EmptyTitle { \"Room for your first idea\" }\n                    EmptyDescription { \"Add a note to start collecting what matters.\" }\n                    Button { onclick: move |_| added.set(true), \"Create a note\" }\n                }\n            }\n        }\n        for variant in [EmptyStateVariant::Partial, EmptyStateVariant::Error, EmptyStateVariant::Filtered] {\n            EmptyState { variant,\n                EmptyStateTitle {\n                    match variant {\n                        EmptyStateVariant::Filtered => \"No matches\",\n                        EmptyStateVariant::Error => \"Could not load notes\",\n                        _ => \"Some notes are still loading\",\n                    }\n                }\n                EmptyStateDescription {\n                    match variant {\n                        EmptyStateVariant::Filtered => \"Try another search.\",\n                        _ => \"This is an example of an empty state.\",\n                    }\n                }\n            }\n        }\n    }\n}".to_string()
}

fn progress_code(config: &PreviewConfig) -> String {
    let size = match config.size.as_str() {
        "sm" => "Sm",
        "lg" => "Lg",
        _ => "Default",
    };
    let track_name = config.appearance.as_str();
    let appearance = progress_appearance_from(track_name);
    let surface = if config.secondary == "cream" {
        "Cream"
    } else {
        "Default"
    };
    let is_custom = config.variant == "custom";
    let is_unavailable_variant = config.variant == "unavailable";
    format!(
        r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let mut value = use_signal(|| 45.0_f64);
    let mut unavailable = use_signal(|| false);

    let size = ProgressSize::{size};
    let appearance = ProgressAppearance::{appearance:?};
    let surface = ProgressVariant::{surface};
    let is_custom = {is_custom};
    let is_unavailable_variant = {is_unavailable_variant};
    let unknown = is_unavailable_variant || unavailable();
    let mut presentation = use_signal(|| "inline");

    let current = value().clamp(0.0, 100.0);
    let done = (current / 5.0).floor() as i64;
    let total = 20_i64;
    let remaining = total - done;
    let pct = current.round() as i64;
    let effective_value = (!unknown).then_some(current);
    let meter_variant = if unknown {{ ProgressVariant::Unavail }} else {{ surface }};
    let value_text = if unknown {{
        "Measurement unavailable".to_string()
    }} else {{
        format!("{{pct}}% complete; {{done}} of {{total}} sample notes indexed")
    }};

    let meter = if is_custom && !unknown && appearance == ProgressAppearance::Organic {{
        rsx! {{
            Progress {{
                value: effective_value,
                variant: meter_variant,
                size,
                appearance,
                aria_label: "Example progress",
                aria_valuetext: value_text,
                ProgressIndicator {{ style: "--p:{{pct}}%;--c:var(--v-pink)" }}
            }}
        }}
    }} else {{
        rsx! {{
            Progress {{
                value: effective_value,
                variant: meter_variant,
                size,
                appearance,
                segments: 20,
                style: "--c:var(--v-pink)",
                aria_label: "Example progress",
                aria_valuetext: value_text,
            }}
        }}
    }};

    let milestones = ["Gather", "Read", "Connect", "Keep"];

    rsx! {{
        div {{
            class: "v-progress-example",
            "data-presentation": presentation(),
            "data-appearance": "{track_name}",
            div {{ role: "group", aria_label: "Progress presentation", style: "display:flex;flex-wrap:wrap;gap:8px",
                for (choice, label) in [("inline", "Inline"), ("report", "Report"), ("milestones", "Milestones")] {{
                    Button {{ size: ButtonSize::Sm, variant: ButtonVariant::Outline,
                        style: "min-height:44px",
                        aria_pressed: if presentation() == choice {{ "true" }} else {{ "false" }},
                        onclick: move |_| presentation.set(choice), "{{label}}"
                    }}
                }}
            }}
            div {{ class: "v-progress-example__paper",
                header {{ class: "v-progress-example__heading",
                    span {{ "THE LITTLE INDEX" }}
                    span {{
                        if unknown {{ "Awaiting a measurement" }} else {{ "A measured amount" }}
                    }}
                }}
                div {{ class: "v-progress-example__summary",
                    div {{
                        h3 {{ "Putting thoughts in order." }}
                        p {{
                            if unknown {{
                                "The amount completed is unknown, not zero."
                            }} else {{
                                "{{done}} of {{total}} sample notes indexed."
                            }}
                        }}
                    }}
                    if appearance != ProgressAppearance::Orbit {{
                        output {{ class: "v-progress-example__value", aria_hidden: "true",
                            if unknown {{ "—" }} else {{ "{{pct}}%" }}
                        }}
                    }}
                }}
                div {{ class: "v-progress-example__meter",
                    {{meter}}
                }}
                if presentation() == "report" {{
                    div {{ class: "v-progress-example__totals",
                        div {{
                            strong {{
                                if unknown {{ "—" }} else {{ "{{done}}" }}
                            }}
                            span {{ "in their place" }}
                        }}
                        div {{
                            strong {{
                                if unknown {{ "—" }} else {{ "{{remaining}}" }}
                            }}
                            span {{ "still to go" }}
                        }}
                    }}
                }}
                if presentation() == "milestones" {{
                    ol {{ class: "v-progress-example__milestones",
                        for (index, label) in milestones.iter().enumerate() {{
                            {{
                                let start = (index as f64) * 25.0;
                                let end = ((index + 1) as f64) * 25.0;
                                let start_i = start as i64;
                                let end_i = end as i64;
                                let step_num = format!("{{:02}}", index + 1);
                                let (status, state_attr) = if unknown {{
                                    ("Unknown", "unknown")
                                }} else if current >= end {{
                                    ("Complete", "complete")
                                }} else if current >= start {{
                                    ("In progress", "in-progress")
                                }} else {{
                                    ("Next", "next")
                                }};
                                rsx! {{
                                    li {{ key: "{{label}}", "data-state": state_attr,
                                        span {{ class: "v-progress-example__checkpoint", aria_hidden: "true",
                                            if status == "Complete" {{
                                                Icon {{ icon: icons::CHECK }}
                                            }} else {{
                                                "{{step_num}}"
                                            }}
                                        }}
                                        span {{
                                            strong {{ "{{label}}" }}
                                            small {{ "{{status}} · {{start_i}}–{{end_i}}%" }}
                                        }}
                                    }}
                                }}
                            }}
                        }}
                    }}
                }}
            }}
            div {{ class: "v-progress-example__controls",
                div {{
                    Button {{
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        disabled: unknown || pct == 0,
                        onclick: move |_| value.set((value() - 10.0).clamp(0.0, 100.0)),
                        "Decrease"
                    }}
                    Button {{
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Secondary,
                        disabled: unknown || pct == 100,
                        onclick: move |_| value.set((value() + 10.0).clamp(0.0, 100.0)),
                        "Increase"
                    }}
                    Button {{
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled: unknown,
                        onclick: move |_| {{
                            if value().round() as i64 == 100 {{
                                value.set(0.0);
                            }} else {{
                                value.set(100.0);
                            }}
                        }},
                        if pct == 100 {{ "Reset" }} else {{ "Complete" }}
                    }}
                }}
                if !is_unavailable_variant {{
                    Button {{
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| unavailable.set(!unavailable()),
                        if unavailable() {{ "Restore measurement" }} else {{ "Make unavailable" }}
                    }}
                }}
            }}
            p {{ class: "v-progress-example__hint",
                "Sample data, changed by you. Track shape changes the drawing; the amount stays the same."
            }}
        }}
    }}
}}"#
    )
}

fn skeleton_code(config: &PreviewConfig) -> String {
    let effect = match config.appearance.as_str() {
        "pulse" => "SkeletonEffect::Pulse",
        "ink" => "SkeletonEffect::Ink",
        _ => "SkeletonEffect::Shimmer",
    };
    let paused = if config.secondary == "paused" {
        ", paused: true"
    } else {
        ""
    };
    match config.variant.as_str() {
        "async" => format!(
            "use ariadyne_ui::ui::{{AsyncContent, AsyncRow, Quiet, Skeleton, SkeletonEffect, SkeletonVariant}};\nuse dioxus::prelude::*;\n\nlet mut loading = use_signal(|| Some(true));\nrsx! {{\n    AsyncContent {{\n        loading,\n        fallback: rsx! {{\n            AsyncRow {{\n                Skeleton {{ variant: SkeletonVariant::Disk, effect: {effect}{paused}, style: \"width:20px;height:20px\" }}\n                Quiet {{ \"Syncing notes…\" }}\n            }}\n        }},\n        input {{ initial_value: \"Edits survive loading toggles\" }}\n    }}\n}}"
        ),
        "group" => format!(
            "use ariadyne_ui::ui::{{Skeleton, SkeletonEffect, SkeletonGroup, SkeletonVariant}};\nuse dioxus::prelude::*;\n\nrsx! {{\n    SkeletonGroup {{ class: \"v-card\",\n        Skeleton {{ variant: SkeletonVariant::Line, effect: {effect}{paused}, style: \"width:88%\" }}\n        Skeleton {{ variant: SkeletonVariant::Line, effect: {effect}{paused}, style: \"width:68%\" }}\n        Skeleton {{ variant: SkeletonVariant::Line, effect: {effect}{paused}, style: \"width:48%\" }}\n    }}\n}}"
        ),
        other => {
            let var_code = match other {
                "pill" => "variant: SkeletonVariant::Pill, ",
                "card" => "variant: SkeletonVariant::Card, ",
                "disk" => "variant: SkeletonVariant::Disk, ",
                "line" => "variant: SkeletonVariant::Line, ",
                _ => "",
            };
            format!(
                "use ariadyne_ui::ui::{{Skeleton, SkeletonEffect, SkeletonVariant}};\nuse dioxus::prelude::*;\n\nrsx! {{\n    Skeleton {{ {var_code}effect: {effect}{paused} }}\n}}"
            )
        }
    }
}

fn spinner_code(config: &PreviewConfig) -> String {
    let mut props = Vec::new();
    match config.variant.as_str() {
        "orbit" => props.push("appearance: SpinnerAppearance::Orbit".to_string()),
        "relay" => props.push("appearance: SpinnerAppearance::Relay".to_string()),
        _ => {}
    }
    if config.appearance == "point" {
        props.push("variant: SpinnerVariant::Point".to_string());
    }
    if config.secondary == "paused" {
        props.push("paused: true".to_string());
    }
    props.push("label: \"Loading notes\"".to_string());
    format!(
        "use ariadyne_ui::ui::{{Spinner, SpinnerAppearance, SpinnerVariant}};\nuse dioxus::prelude::*;\n\nrsx! {{\n    Spinner {{ {} }}\n}}",
        props.join(", ")
    )
}

fn item_adornment_code(config: &PreviewConfig) -> String {
    let show_icon = !matches!(config.variant.as_str(), "shape-only" | "none");
    let show_background = !matches!(config.variant.as_str(), "icon-only" | "custom" | "none");
    let size = item_adornment_size_from(&config.size);
    let color = match config.extra("tone") {
        "auto" => "None".to_string(),
        tone => format!("Some({tone:?}.into())"),
    };
    let shape = signature_shape_code(config.extra("appearance"))
        .map_or("None".to_string(), |shape| format!("Some({shape})"));
    let custom = config.variant == "custom";
    format!(
        r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {{
    let show_icon = {show_icon};
    let show_background = {show_background};
    let mut visibility = use_signal(|| None::<(bool, bool)>);
    let mut notes_open = use_signal(|| false);
    let (show_icon, show_background) = visibility().unwrap_or((show_icon, show_background));
    let size = ItemAdornmentSize::{size:?};
    let color = {color};
    let shape = {shape};
    let custom = {custom};
    let config_value = ItemAdornmentConfig {{
        shape,
        color,
        icon_node: custom.then(|| rsx! {{ Icon {{ icon: icons::ZAP }} }}),
        show_icon: Some(show_icon),
        show_background: Some(show_background),
        ..Default::default()
    }};
    let sample_value = match (show_icon, show_background) {{
        (false, false) => ItemAdornmentValue::None,
        (true, false) if custom => {{
            ItemAdornmentValue::Custom(rsx! {{ Icon {{ icon: icons::ZAP }} }})
        }}
        _ => ItemAdornmentValue::Config(config_value.clone()),
    }};
    let row_value = if matches!(&sample_value, ItemAdornmentValue::Config(_)) {{
        ItemAdornmentValue::Config(ItemAdornmentConfig {{
            icon: Some(icons::FILE_TEXT),
            ..config_value
        }})
    }} else {{
        sample_value.clone()
    }};

    rsx! {{
        div {{ style: "display:grid;gap:var(--s-4);width:100%;justify-items:start",
            div {{ style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3)",
                Checkbox {{
                    checked: if show_icon {{ CheckboxState::Checked }} else {{ CheckboxState::Unchecked }},
                    on_checked_change: move |next| visibility.set(Some((next == CheckboxState::Checked, show_background))),
                    "Show icon"
                }}
                Checkbox {{
                    checked: if show_background {{ CheckboxState::Checked }} else {{ CheckboxState::Unchecked }},
                    on_checked_change: move |next| visibility.set(Some((show_icon, next == CheckboxState::Checked))),
                    "Show blob background"
                }}
            }}
            div {{ style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3);min-height:44px",
                ItemAdornment {{ identity: "Project notes", value: row_value, size }}
                span {{ "Project notes" }}
                Button {{
                    size: ButtonSize::Sm, variant: ButtonVariant::Ghost,
                    "aria-expanded": if notes_open() {{ "true" }} else {{ "false" }},
                    onclick: move |_| notes_open.toggle(),
                    if notes_open() {{ "Close notes" }} else {{ "Open notes" }}
                }}
            }}
            if notes_open() {{
                p {{ role: "status", "Project notes opened locally." }}
            }}
            p {{ class: "v-meta", "Choose both, either, or neither. The text and action stay available." }}
            div {{ style: "display:flex;flex-wrap:wrap;gap:var(--s-4);align-items:center",
                for identity in ["Create project", "Save document", "Share link", "Open settings", "Visit GitHub"] {{
                    div {{
                        key: "{{identity}}",
                        style: "display:grid;justify-items:center;gap:var(--s-2);min-width:78px;text-align:center",
                        ItemAdornment {{ identity, value: sample_value.clone(), size }}
                        span {{ class: "v-meta", "{{identity}}" }}
                    }}
                }}
            }}
        }}
    }}
}}"#
    )
}
