//! Live documentation guides, interactive examples, and dynamic Rust/RSX snippets
//! for batch D (10 components): card, collapsible, popover, alert, badge, empty,
//! progress, skeleton, spinner, and item-adornment.

use super::{ComponentGuide, ExtraControl};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        Alert, AlertActions, AlertBody, AlertClose, AlertDescription, AlertIcon, AlertKicker,
        AlertPresentation, AlertTitle, AlertVariant, Align, AsyncContent, AsyncRow, Badge,
        BadgeAppearance, BadgeIndicator, BadgeSize, BadgeVariant, Button, ButtonSize,
        ButtonVariant, Card, CardAction, CardAppearance, CardContent, CardCover, CardDescription,
        CardFooter, CardHeader, CardSize, CardTitle, CardVariant, CardWatermark, Collapsible,
        CollapsibleAppearance, CollapsibleContent, CollapsibleTrigger, ControlRadius, Empty,
        EmptyDescription, EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant,
        EmptyTitle, Icon, IconData, IconSize, ItemAdornment, ItemAdornmentConfig,
        ItemAdornmentSize, ItemAdornmentValue, Padding, Popover, PopoverAnchor, PopoverClose,
        PopoverContent, PopoverPortal, PopoverTrigger, Progress, ProgressAppearance,
        ProgressIndicator, ProgressSize, ProgressVariant, Quiet, Side, SignatureShape, Skeleton,
        SkeletonEffect, SkeletonGroup, SkeletonVariant, Spinner, SpinnerAppearance, SpinnerVariant,
        icons,
    },
};
use dioxus::prelude::*;
use std::fmt::Write;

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
    options: &["default", "inline", "checklist", "inspector"],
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
    variants: &["default", "editorial", "project", "collection"],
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
        "Pass open (ReadSignal<Option<bool>>) and on_open_change when expansion must stay in sync with parent state, or use default_open for local state.",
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
        "Pass open (ReadSignal<Option<bool>>) and on_open_change for controlled state, or modal: true to trap focus while open.",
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
        "default",
        "pink",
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
    variants: &["default", "card", "partial", "error", "filtered"],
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
        "Pass value as ReadSignal<Option<f64>> and max for known progress; zero is a valid measurement and non-finite inputs clamp safely.",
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
        AlertVariant::Default => icons::BELL,
        AlertVariant::Info => icons::INFO,
        AlertVariant::Ok => icons::CHECK,
        AlertVariant::Warn => icons::TRIANGLE_ALERT,
        AlertVariant::Danger => icons::OCTAGON_ALERT,
        AlertVariant::Pink => icons::SPARKLES,
    }
}

fn alert_presentation_from(value: &str) -> Option<AlertPresentation> {
    match value {
        "note" => Some(AlertPresentation::Note),
        "banner" => Some(AlertPresentation::Banner),
        "dispatch" => Some(AlertPresentation::Dispatch),
        _ => None,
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
    let collection_items = ["Field notes", "Motion study", "Token archive"];
    let current_item = collection_items[collection_idx() % collection_items.len()];
    let max_width = if compact { "100%" } else { "420px" };

    rsx! {
        div { style: "width:100%;max-width:{max_width};min-width:0",
            match appearance {
                None => rsx! {
                    Card { variant, size, lift, style: "width:100%",
                        CardWatermark { class: "-cross" }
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
                        CardCover { style: "min-height:84px",
                            span { class: "v-card__cover-orbit" }
                            span { class: "v-card__cover-label", "01" }
                        }
                        CardContent {
                            span { class: "v-card__eyebrow", "Editorial" }
                            CardTitle { "Quiet notes" }
                            CardDescription { "Pairs a visual cover with generous room for reading." }
                            if !compact {
                                CardAction {
                                    size: ButtonSize::Sm,
                                    style: "margin-top:var(--s-3)",
                                    aria_pressed: if saved() { "true" } else { "false" },
                                    onclick: move |_| saved.set(!saved()),
                                    if saved() { "Saved to list" } else { "Save note" }
                                }
                            }
                        }
                    }
                },
                Some(CardAppearance::Project) => rsx! {
                    Card { variant, size, lift, appearance: CardAppearance::Project, style: "width:100%",
                        div { class: "v-card__project-head",
                            CardTitle { "Field study" }
                            span { class: "v-card__project-number", "{project_step()}/3" }
                        }
                        CardDescription { "Tracks grouped progress and highlights the next step." }
                        if !compact {
                            CardFooter { style: "margin-top:var(--s-3);display:flex;align-items:center;justify-content:space-between;gap:var(--s-2)",
                                span { class: "v-meta", "Step {project_step()} active" }
                                CardAction {
                                    size: ButtonSize::Sm,
                                    onclick: move |_| project_step.set((project_step() % 3) + 1),
                                    "Next step"
                                }
                            }
                        }
                    }
                },
                Some(CardAppearance::Collection) => rsx! {
                    Card { variant, size, lift, appearance: CardAppearance::Collection, style: "width:100%",
                        CardCover { style: "min-height:84px",
                            span { class: "v-card__stack-page", style: "width:136px;height:48px;padding:var(--s-2)",
                                "{current_item}"
                            }
                        }
                        CardTitle { "Reading list" }
                        CardDescription { "A browsable stack of local references." }
                        if !compact {
                            CardFooter { style: "margin-top:var(--s-3);display:flex;align-items:center;justify-content:space-between;gap:var(--s-2)",
                                span { class: "v-meta", "Item {(collection_idx() % collection_items.len()) + 1} of {collection_items.len()}" }
                                CardAction {
                                    size: ButtonSize::Sm,
                                    onclick: move |_| collection_idx.set(collection_idx() + 1),
                                    "Browse next"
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
    let disabled = config.variant == "disabled";
    let max_width = if compact { "100%" } else { "480px" };

    let trigger_content = match appearance {
        Some(CollapsibleAppearance::Checklist) => rsx! {
            span { class: "v-collapsible__summary",
                span { "Before you share" }
                small { "A short preparation list" }
            }
        },
        Some(CollapsibleAppearance::Inspector) => rsx! {
            span { class: "v-collapsible__summary",
                span { "Behind this file" }
                small { "Labelled metadata" }
            }
        },
        _ => rsx! {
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
                li { span { "aria-hidden": "true", "02" } "Leave one concrete next step" }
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
            }
        },
        Some(CollapsibleAppearance::Inline) => rsx! {
            p { "A quiet section framed by top and bottom hairlines." }
        },
        None => rsx! {
            p { "Optional detail stays tucked away until toggled, then animates smoothly with interruptible height motion." }
        },
    };

    rsx! {
        div { style: "width:100%;max-width:{max_width};min-width:0",
            Collapsible {
                key: "{config.variant}-{compact}",
                default_open,
                disabled,
                appearance,
                CollapsibleTrigger { {trigger_content} }
                CollapsibleContent { {body_content} }
            }
        }
    }
}

#[component]
fn PopoverExample(config: PreviewConfig, compact: bool) -> Element {
    let side = popover_side_from(&config.variant);
    let align = popover_align_from(&config.appearance);
    let anchored = config.variant == "anchored";
    let trigger_label = match config.variant.as_str() {
        "top" => "Open above",
        "right" => "Open right",
        "anchored" => "Anchored panel",
        _ => "Open popover",
    };

    rsx! {
        div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center;justify-content:center",
            Popover {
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
                            "{trigger_label}"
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
                        "{trigger_label}"
                    }
                }
                PopoverPortal {
                    PopoverContent {
                        side,
                        align,
                        side_offset: 8.0,
                        collision_padding: Padding::all(12.0),
                        aria_label: "Project details",
                        div { style: "display:grid;gap:var(--s-2);min-width:200px",
                            h3 { style: "margin:0;font-size:var(--fs-body);font-weight:var(--fw-semibold)", "Project details" }
                            p { style: "margin:0;color:var(--v-text-2);font-size:var(--fs-small)",
                                if anchored {
                                    "Positioned against the dashed PopoverAnchor in the top layer."
                                } else {
                                    "Rendered on the browser top layer with Escape and outside-click dismissal."
                                }
                            }
                            div { style: "display:flex;justify-content:flex-end;margin-top:var(--s-1)",
                                PopoverClose {
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Outline,
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    "Done"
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
fn AlertExample(config: PreviewConfig, compact: bool) -> Element {
    let mut dismissed = use_signal(|| false);
    let variant = alert_variant_from(&config.tone);
    let presentation = alert_presentation_from(&config.variant);
    let icon = alert_icon_for(variant);
    let role = if variant == AlertVariant::Danger {
        "alert"
    } else {
        "status"
    };
    let max_width = if compact { "100%" } else { "480px" };

    let (kicker, title, description) = match presentation {
        Some(AlertPresentation::Note) => (
            Some("Note"),
            "Quiet reminder",
            "Local drafts stay on this device until you publish.",
        ),
        Some(AlertPresentation::Banner) => (
            None,
            "Ready to share",
            "All required sections have been reviewed.",
        ),
        Some(AlertPresentation::Dispatch) => (
            Some("Dispatch"),
            "Release ready",
            "Confirm your release notes before publishing.",
        ),
        None => (
            None,
            match variant {
                AlertVariant::Ok => "Changes saved",
                AlertVariant::Warn => "Check contrast",
                AlertVariant::Danger => "Action required",
                AlertVariant::Pink => "Featured update",
                AlertVariant::Default => "Notice",
                AlertVariant::Info => "Heads up",
            },
            "Explain what happened and suggest the clearest next step.",
        ),
    };

    rsx! {
        div { style: "width:100%;max-width:{max_width};min-width:0",
            if !dismissed() || compact {
                Alert { variant, presentation, role,
                    AlertIcon {
                        Icon { icon }
                    }
                    AlertBody {
                        if let Some(k) = kicker {
                            AlertKicker { "{k}" }
                        }
                        AlertTitle { "{title}" }
                        AlertDescription { "{description}" }
                        if !compact && matches!(presentation, Some(AlertPresentation::Banner | AlertPresentation::Dispatch)) {
                            AlertActions {
                                Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, "Review" }
                            }
                        }
                    }
                    if !compact {
                        AlertClose {
                            onclick: move |_| dismissed.set(true),
                            Icon { icon: icons::CLOSE }
                        }
                    }
                }
            } else {
                div {
                    style: "display:flex;align-items:center;justify-content:space-between;gap:var(--s-3);padding:var(--s-3) var(--s-4);border:1px dashed var(--v-border);border-radius:var(--r-card-sm);background:var(--v-beige-2)",
                    span { style: "font-size:var(--fs-small);color:var(--v-text-2)", "Alert dismissed." }
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| dismissed.set(false),
                        Icon { icon: icons::REFRESH_CW, size: IconSize::Sm }
                        "Restore alert"
                    }
                }
            }
        }
    }
}

#[component]
fn ProgressExample(config: PreviewConfig, compact: bool) -> Element {
    let mut value = use_signal(|| {
        if config.variant == "unavailable" {
            None::<f64>
        } else {
            Some(45.0_f64)
        }
    });
    let mut last_value = use_signal(|| 45.0f64);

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
    let effective_value = use_memo(move || {
        if is_unavailable_variant {
            None
        } else {
            value()
        }
    });
    let pct = effective_value().unwrap_or(0.0).round() as i64;
    let width = if compact { "100%" } else { "340px" };

    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;max-width:{width};justify-items:center",
            if is_custom {
                Progress {
                    value: effective_value,
                    variant: surface,
                    size,
                    appearance,
                    aria_label: "Custom progress indicator",
                    ProgressIndicator { style: "--p:{pct}%;--c:var(--v-pink)" }
                }
            } else {
                Progress {
                    value: effective_value,
                    variant: if is_unavailable_variant { ProgressVariant::Unavail } else { surface },
                    size,
                    appearance,
                    segments: 8,
                    aria_label: "Upload progress",
                }
            }
            if !compact {
                div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center;justify-content:center",
                    span { style: "font-size:var(--fs-small);color:var(--v-text-2);min-width:86px;text-align:center",
                        if let Some(v) = effective_value() {
                            "{v.round() as i64}% complete"
                        } else {
                            "Unavailable"
                        }
                    }
                    if !is_unavailable_variant {
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| {
                                let next = (value().unwrap_or(last_value()) - 15.0).clamp(0.0, 100.0);
                                last_value.set(next);
                                value.set(Some(next));
                            },
                            "−15"
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| {
                                let next = (value().unwrap_or(last_value()) + 15.0).clamp(0.0, 100.0);
                                last_value.set(next);
                                value.set(Some(next));
                            },
                            "+15"
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| {
                                if let Some(v) = value() {
                                    last_value.set(v);
                                    value.set(None);
                                } else {
                                    value.set(Some(last_value()));
                                }
                            },
                            if value().is_some() { "Indeterminate" } else { "Restore" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SkeletonExample(config: PreviewConfig, compact: bool) -> Element {
    let mut loading = use_signal(|| Some(true));
    let is_loading = loading().unwrap_or(false);
    let effect = skeleton_effect_from(&config.appearance);
    let paused = config.secondary == "paused";
    let max_width = if compact { "100%" } else { "420px" };

    let shape_preview = match config.variant.as_str() {
        "pill" => {
            rsx! { Skeleton { variant: SkeletonVariant::Pill, effect, paused, style: "width:120px;height:32px" } }
        }
        "card" => {
            rsx! { Skeleton { variant: SkeletonVariant::Card, effect, paused, style: "width:100%;max-width:220px;height:84px" } }
        }
        "disk" => {
            rsx! { Skeleton { variant: SkeletonVariant::Disk, effect, paused, style: "width:48px;height:48px" } }
        }
        "line" => {
            rsx! { Skeleton { variant: SkeletonVariant::Line, effect, paused, style: "width:100%;max-width:220px" } }
        }
        "group" => rsx! {
            SkeletonGroup { class: "v-card", style: "width:100%",
                Skeleton { variant: SkeletonVariant::Line, effect, paused, style: "width:88%" }
                Skeleton { variant: SkeletonVariant::Line, effect, paused, style: "width:68%" }
                Skeleton { variant: SkeletonVariant::Line, effect, paused, style: "width:48%" }
            }
        },
        _ => rsx! { Skeleton { effect, paused, style: "width:140px;height:32px" } },
    };

    rsx! {
        div { style: "display:grid;gap:var(--s-4);width:100%;max-width:{max_width};justify-items:center",
            if config.variant != "async" {
                {shape_preview}
            }
            if config.variant == "async" || !compact {
                div { style: "display:grid;gap:var(--s-3);width:100%",
                    if !compact {
                        div { style: "display:flex;align-items:center;justify-content:space-between;gap:var(--s-2)",
                            span { style: "font-size:var(--fs-small);color:var(--v-text-2)",
                                if is_loading { "AsyncContent: loading" } else { "AsyncContent: loaded" }
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Secondary,
                                onclick: move |_| loading.set(Some(!is_loading)),
                                if is_loading { "Show content" } else { "Show loading" }
                            }
                        }
                    }
                    AsyncContent {
                        loading,
                        fallback: rsx! {
                            AsyncRow {
                                Skeleton { variant: SkeletonVariant::Disk, effect, paused, style: "width:20px;height:20px;flex-shrink:0" }
                                Quiet { "Syncing notes…" }
                            }
                        },
                        input {
                            aria_label: "Draft note",
                            initial_value: "Edits survive loading toggles",
                            style: "width:100%;min-width:0;padding:var(--s-2) var(--s-3);border:1px solid var(--v-border);border-radius:var(--r-sm);background:var(--v-paper);color:var(--v-text);font:inherit;font-size:var(--fs-small)",
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SpinnerExample(config: PreviewConfig, compact: bool) -> Element {
    let mut local_paused = use_signal(|| false);
    let appearance = spinner_appearance_from(&config.variant);
    let variant = if config.appearance == "point" {
        SpinnerVariant::Point
    } else {
        SpinnerVariant::Default
    };
    let paused = config.secondary == "paused" || local_paused();
    let label = match appearance {
        SpinnerAppearance::Bloom => "Loading preview",
        SpinnerAppearance::Orbit => "Gathering updates",
        SpinnerAppearance::Relay => "Syncing notes",
    };

    rsx! {
        div { style: "display:grid;gap:var(--s-3);justify-items:center",
            Spinner {
                variant,
                appearance,
                label,
                paused,
            }
            if !compact {
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| local_paused.set(!local_paused()),
                    if paused { "Resume" } else { "Pause" }
                }
            }
        }
    }
}

#[component]
fn EmptyExample(config: PreviewConfig, compact: bool) -> Element {
    let mut count = use_signal(|| 0u32);
    let max_width = if compact { "100%" } else { "420px" };

    let action = if compact {
        rsx! {}
    } else {
        rsx! {
            div { style: "display:flex;align-items:center;gap:var(--s-2);margin-top:var(--s-3)",
                Button {
                    size: ButtonSize::Sm,
                    onclick: move |_| count.set(count() + 1),
                    if config.variant == "filtered" { "Clear filter" } else { "Create a note" }
                }
                if count() > 0 {
                    span { style: "font-size:var(--fs-small);color:var(--v-text-2)",
                        if config.variant == "filtered" {
                            "Filter cleared ({count()})"
                        } else {
                            "{count()} draft created"
                        }
                    }
                }
            }
        }
    };

    rsx! {
        div { style: "width:100%;max-width:{max_width};min-width:0",
            match config.variant.as_str() {
                "card" => rsx! {
                    Empty { class: "v-card",
                        EmptyTitle { "Saved as a card" }
                        EmptyDescription { "Combines empty spacing with the standard card surface." }
                        {action}
                    }
                },
                "partial" => rsx! {
                    EmptyState { variant: EmptyStateVariant::Partial,
                        EmptyStateTitle { "Partial" }
                        EmptyStateDescription { "Some notes are still syncing in the background." }
                        {action}
                    }
                },
                "error" => rsx! {
                    EmptyState { variant: EmptyStateVariant::Error,
                        EmptyStateTitle { "Error" }
                        EmptyStateDescription { "Could not load notes right now. Try again shortly." }
                        {action}
                    }
                },
                "filtered" => rsx! {
                    EmptyState { variant: EmptyStateVariant::Filtered,
                        EmptyStateTitle { "No matches" }
                        EmptyStateDescription { "Try a broader query or clear active filters." }
                        {action}
                    }
                },
                _ => rsx! {
                    Empty {
                        EmptyTitle { "Room for your first idea" }
                        EmptyDescription { "Add a note to start collecting what matters." }
                        {action}
                    }
                },
            }
        }
    }
}

fn render_item_adornment(config: &PreviewConfig, compact: bool) -> Element {
    let size = item_adornment_size_from(&config.size);
    let tone = match config.extra("tone") {
        "auto" => None,
        other => Some(other.to_string()),
    };
    let shape = signature_shape_from(config.extra("appearance"));

    let primary_value = match config.variant.as_str() {
        "shape-only" => ItemAdornmentValue::Config(ItemAdornmentConfig {
            shape,
            color: tone.clone(),
            show_icon: Some(false),
            ..Default::default()
        }),
        "icon-only" => ItemAdornmentValue::Config(ItemAdornmentConfig {
            shape,
            color: tone.clone(),
            show_background: Some(false),
            ..Default::default()
        }),
        "custom" => ItemAdornmentValue::Custom(rsx! { Icon { icon: icons::ZAP } }),
        "none" => ItemAdornmentValue::None,
        _ => {
            if tone.is_some() || shape.is_some() {
                ItemAdornmentValue::Config(ItemAdornmentConfig {
                    shape,
                    color: tone.clone(),
                    ..Default::default()
                })
            } else {
                ItemAdornmentValue::Auto
            }
        }
    };

    let sample_identities = [
        "Create project",
        "Save document",
        "Share link",
        "Open settings",
        "Visit GitHub",
    ];

    if compact {
        return rsx! {
            div { style: "display:flex;align-items:center;gap:var(--s-2)",
                if config.variant == "none" {
                    span { style: "display:inline-grid;place-items:center;width:30px;height:30px;border:1px dashed var(--v-border);border-radius:var(--r-sm)",
                        ItemAdornment { identity: "Save document", value: primary_value, size }
                    }
                    span { style: "font-size:var(--fs-small);color:var(--v-text-2)", "Hidden" }
                } else {
                    ItemAdornment { identity: "Save document", value: primary_value, size }
                    span { style: "font-size:var(--fs-small);color:var(--v-text)", "Save document" }
                }
            }
        };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-4);justify-items:center",
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-4);align-items:center;justify-content:center",
                for identity in sample_identities {
                    div {
                        key: "{identity}",
                        style: "display:flex;flex-direction:column;align-items:center;gap:var(--s-2);min-width:78px;text-align:center",
                        if config.variant == "none" {
                            span { style: "display:inline-grid;place-items:center;width:30px;height:30px;border:1px dashed var(--v-border);border-radius:var(--r-sm)",
                                ItemAdornment { identity, value: primary_value.clone(), size }
                            }
                        } else {
                            ItemAdornment { identity, value: primary_value.clone(), size }
                        }
                        span { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "{identity}" }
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
        "badge" => {
            let variant = badge_variant_from(&config.variant);
            let size = match config.size.as_str() {
                "sm" => BadgeSize::Sm,
                "lg" => BadgeSize::Lg,
                _ => BadgeSize::Default,
            };
            let appearance = badge_appearance_from(&config.tone);
            let label = badge_label_for(variant, appearance);
            rsx! {
                Badge { variant, size, appearance, radius: config.radius,
                    if matches!(variant, BadgeVariant::Live | BadgeVariant::Pending) {
                        BadgeIndicator {}
                    }
                    "{label}"
                }
            }
        }
        "empty" => rsx! { EmptyExample { config: config.clone(), compact } },
        "progress" => rsx! { ProgressExample { config: config.clone(), compact } },
        "skeleton" => rsx! { SkeletonExample { config: config.clone(), compact } },
        "spinner" => rsx! { SpinnerExample { config: config.clone(), compact } },
        "item-adornment" => render_item_adornment(config, compact),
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
    let mut props = Vec::new();
    if config.tone != "default" {
        props.push(format!("variant: {}", card_variant_code(&config.tone)));
    }
    if config.size == "sm" {
        props.push("size: CardSize::Sm".to_string());
    }
    match config.variant.as_str() {
        "editorial" => props.push("appearance: CardAppearance::Editorial".to_string()),
        "project" => props.push("appearance: CardAppearance::Project".to_string()),
        "collection" => props.push("appearance: CardAppearance::Collection".to_string()),
        _ => {}
    }
    if config.tone == "lift" {
        props.push("lift: true".to_string());
    }
    let prop_str = if props.is_empty() {
        String::new()
    } else {
        format!(" {},", props.join(", "))
    };
    let mut out = String::new();
    let _ = writeln!(out, "use ariadyne_ui::ui::*;");
    let _ = writeln!(out, "use dioxus::prelude::*;\n");
    if let Some(r) = radius_code(config.radius) {
        let _ = writeln!(
            out,
            "// Apply {r} via --v-control-radius on the card or ancestor."
        );
    }
    match config.variant.as_str() {
        "editorial" => {
            let _ = write!(
                out,
                "rsx! {{\n    Card {{{prop_str}\n        CardCover {{\n            span {{ class: \"v-card__cover-label\", \"01\" }}\n        }}\n        CardContent {{\n            span {{ class: \"v-card__eyebrow\", \"Editorial\" }}\n            CardTitle {{ \"Quiet notes\" }}\n            CardDescription {{ \"Pairs a cover with generous reading space.\" }}\n        }}\n    }}\n}}"
            );
        }
        "project" => {
            let _ = write!(
                out,
                "rsx! {{\n    Card {{{prop_str}\n        div {{ class: \"v-card__project-head\",\n            CardTitle {{ \"Field study\" }}\n            span {{ class: \"v-card__project-number\", \"1/3\" }}\n        }}\n        CardDescription {{ \"Tracks grouped progress and highlights the next step.\" }}\n        CardFooter {{\n            CardAction {{ size: ButtonSize::Sm, \"Next step\" }}\n        }}\n    }}\n}}"
            );
        }
        "collection" => {
            let _ = write!(
                out,
                "rsx! {{\n    Card {{{prop_str}\n        CardCover {{\n            span {{ class: \"v-card__stack-page\", \"Field notes\" }}\n        }}\n        CardTitle {{ \"Reading list\" }}\n        CardDescription {{ \"A browsable stack of local references.\" }}\n    }}\n}}"
            );
        }
        _ => {
            let _ = write!(
                out,
                "rsx! {{\n    Card {{{prop_str}\n        CardHeader {{\n            CardTitle {{ \"Release checklist\" }}\n            CardAction {{ \"Save\" }}\n        }}\n        CardContent {{\n            CardDescription {{ \"Group related copy, metadata, and one clear action.\" }}\n        }}\n        CardFooter {{\n            span {{ class: \"v-meta\", \"Updated today\" }}\n        }}\n    }}\n}}"
            );
        }
    }
    out
}

fn collapsible_code(config: &PreviewConfig) -> String {
    let mut props = Vec::new();
    if config.variant == "open" {
        props.push("default_open: true".to_string());
    }
    if config.variant == "disabled" {
        props.push("disabled: true".to_string());
    }
    match config.appearance.as_str() {
        "inline" => props.push("appearance: CollapsibleAppearance::Inline".to_string()),
        "checklist" => props.push("appearance: CollapsibleAppearance::Checklist".to_string()),
        "inspector" => props.push("appearance: CollapsibleAppearance::Inspector".to_string()),
        _ => {}
    }
    let prop_str = if props.is_empty() {
        String::new()
    } else {
        format!(" {},", props.join(", "))
    };
    format!(
        "use ariadyne_ui::ui::{{Collapsible, CollapsibleAppearance, CollapsibleContent, CollapsibleTrigger}};\nuse dioxus::prelude::*;\n\nrsx! {{\n    Collapsible {{{prop_str}\n        CollapsibleTrigger {{ \"Release notes\" }}\n        CollapsibleContent {{\n            p {{ \"Optional detail revealed smoothly with interruptible height motion.\" }}\n        }}\n    }}\n}}"
    )
}

fn popover_code(config: &PreviewConfig) -> String {
    let side = match config.variant.as_str() {
        "top" => "Side::Top",
        "right" => "Side::Right",
        _ => "Side::Bottom",
    };
    let align = match config.appearance.as_str() {
        "center" => "Align::Center",
        "end" => "Align::End",
        _ => "Align::Start",
    };
    let anchor = if config.variant == "anchored" {
        "        PopoverAnchor { \"Target\" }\n"
    } else {
        ""
    };
    format!(
        "use ariadyne_ui::ui::{{Align, Padding, Popover, PopoverAnchor, PopoverClose, PopoverContent, PopoverPortal, PopoverTrigger, Side}};\nuse dioxus::prelude::*;\n\nrsx! {{\n    Popover {{\n{anchor}        PopoverTrigger {{ \"Open popover\" }}\n        PopoverPortal {{\n            PopoverContent {{\n                side: {side},\n                align: {align},\n                side_offset: 8.0,\n                collision_padding: Padding::all(12.0),\n                aria_label: \"Project details\",\n                p {{ \"Rendered on the browser top layer.\" }}\n                PopoverClose {{ \"Done\" }}\n            }}\n        }}\n    }}\n}}"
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
        "note" => "\n        presentation: AlertPresentation::Note,",
        "banner" => "\n        presentation: AlertPresentation::Banner,",
        "dispatch" => "\n        presentation: AlertPresentation::Dispatch,",
        _ => "",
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
    let label = badge_label_for(variant, appearance);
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
    format!(
        "use ariadyne_ui::ui::{{Badge, BadgeAppearance, BadgeIndicator, BadgeSize, BadgeVariant, ControlRadius}};\nuse dioxus::prelude::*;\n\nrsx! {{\n    Badge {{{prop_str}{indicator} \"{label}\" }}\n}}"
    )
}

fn empty_code(config: &PreviewConfig) -> String {
    match config.variant.as_str() {
        "card" => "use ariadyne_ui::ui::{Button, ButtonSize, Empty, EmptyDescription, EmptyTitle};\nuse dioxus::prelude::*;\n\nrsx! {\n    Empty { class: \"v-card\",\n        EmptyTitle { \"Saved as a card\" }\n        EmptyDescription { \"Combines empty spacing with the standard card surface.\" }\n        Button { size: ButtonSize::Sm, \"Create a note\" }\n    }\n}".to_string(),
        "partial" => "use ariadyne_ui::ui::{EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant};\nuse dioxus::prelude::*;\n\nrsx! {\n    EmptyState { variant: EmptyStateVariant::Partial,\n        EmptyStateTitle { \"Partial\" }\n        EmptyStateDescription { \"Some notes are still syncing in the background.\" }\n    }\n}".to_string(),
        "error" => "use ariadyne_ui::ui::{EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant};\nuse dioxus::prelude::*;\n\nrsx! {\n    EmptyState { variant: EmptyStateVariant::Error,\n        EmptyStateTitle { \"Error\" }\n        EmptyStateDescription { \"Could not load notes right now.\" }\n    }\n}".to_string(),
        "filtered" => "use ariadyne_ui::ui::{EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant};\nuse dioxus::prelude::*;\n\nrsx! {\n    EmptyState { variant: EmptyStateVariant::Filtered,\n        EmptyStateTitle { \"No matches\" }\n        EmptyStateDescription { \"Try a broader query or clear active filters.\" }\n    }\n}".to_string(),
        _ => "use ariadyne_ui::ui::{Button, ButtonSize, Empty, EmptyDescription, EmptyTitle};\nuse dioxus::prelude::*;\n\nrsx! {\n    Empty {\n        EmptyTitle { \"Room for your first idea\" }\n        EmptyDescription { \"Add a note to start collecting what matters.\" }\n        Button { size: ButtonSize::Sm, \"Create a note\" }\n    }\n}".to_string(),
    }
}

fn progress_code(config: &PreviewConfig) -> String {
    let mut props = Vec::new();
    if config.variant == "unavailable" {
        props.push("variant: ProgressVariant::Unavail".to_string());
    } else {
        props.push("value: progress".to_string());
        if config.secondary == "cream" {
            props.push("variant: ProgressVariant::Cream".to_string());
        }
    }
    match config.size.as_str() {
        "sm" => props.push("size: ProgressSize::Sm".to_string()),
        "lg" => props.push("size: ProgressSize::Lg".to_string()),
        _ => {}
    }
    match config.appearance.as_str() {
        "line" => props.push("appearance: ProgressAppearance::Line".to_string()),
        "segmented" => {
            props.push("appearance: ProgressAppearance::Segmented".to_string());
            props.push("segments: 8".to_string());
        }
        "orbit" => props.push("appearance: ProgressAppearance::Orbit".to_string()),
        _ => {}
    }
    props.push("aria_label: \"Upload progress\"".to_string());
    let body = if config.variant == "custom" {
        "\n        ProgressIndicator { style: \"--p:45%;--c:var(--v-pink)\" }\n    "
    } else {
        ""
    };
    let sig = if config.variant == "unavailable" {
        ""
    } else {
        "let mut progress = use_signal(|| Some(45.0));\n"
    };
    format!(
        "use ariadyne_ui::ui::{{Progress, ProgressAppearance, ProgressIndicator, ProgressSize, ProgressVariant}};\nuse dioxus::prelude::*;\n\n{sig}rsx! {{\n    Progress {{ {},{body} }}\n}}",
        props.join(", ")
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
    let size = match config.size.as_str() {
        "sm" => ", size: ItemAdornmentSize::Sm",
        "lg" => ", size: ItemAdornmentSize::Lg",
        _ => "",
    };
    let mut cfg_fields = Vec::new();
    if let Some(shape) = signature_shape_code(config.extra("appearance")) {
        cfg_fields.push(format!("shape: Some({shape})"));
    }
    if config.extra("tone") != "auto" {
        cfg_fields.push(format!("color: Some(\"{}\".into())", config.extra("tone")));
    }
    match config.variant.as_str() {
        "shape-only" => cfg_fields.push("show_icon: Some(false)".to_string()),
        "icon-only" => cfg_fields.push("show_background: Some(false)".to_string()),
        _ => {}
    }
    let value = match config.variant.as_str() {
        "none" => "value: ItemAdornmentValue::None".to_string(),
        "custom" => {
            "value: ItemAdornmentValue::Custom(rsx! { Icon { icon: icons::ZAP } })".to_string()
        }
        _ if !cfg_fields.is_empty() => format!(
            "value: ItemAdornmentValue::Config(ItemAdornmentConfig {{\n        {},\n        ..Default::default()\n    }})",
            cfg_fields.join(",\n        ")
        ),
        _ => "value: ItemAdornmentValue::Auto".to_string(),
    };
    format!(
        "use ariadyne_ui::ui::{{Icon, ItemAdornment, ItemAdornmentConfig, ItemAdornmentSize, ItemAdornmentValue, SignatureShape, icons}};\nuse dioxus::prelude::*;\n\nrsx! {{\n    ItemAdornment {{\n        identity: \"Save document\",\n        {value}{size}\n    }}\n}}"
    )
}
