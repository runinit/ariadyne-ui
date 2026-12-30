//! Live documentation guides, interactive inline examples, and dynamic Rust/RSX snippets
//! for all 15 original ARIADYNE `ariadyne_ui::ui` components (all `primitives`-only).

use super::{ComponentGuide, ExtraControl};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    theme::Rgb,
    ui::{
        ActivityCalendar, AnnotatedText, AnnotatedTextVariant, AppliedFilter, AppliedFilters,
        BorderBeam, Button, ButtonSize, CalendarDate, Card, CardSize, CardTitle, ChangeDirection,
        ChangeIndicator, CircuitBoard, CodeComparison, ColorContrast, ColorField, ColorSwatch,
        ColorSwatchPicker, Input, Meter, NumericAlign, NumericText, NumericTone, Rating,
        SearchHighlight, SwatchOption,
    },
};
use dioxus::prelude::*;

static ANNOTATED_EXTRAS: [ExtraControl; 0] = [];

static CHANGE_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "appearance",
    label: "Surface",
    options: &["plain", "soft"],
}];

static NUMERIC_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "appearance",
    label: "Alignment",
    options: &["end", "start"],
}];

static METER_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "appearance",
    label: "Usage",
    options: &["healthy", "near-limit", "full"],
}];

static RATING_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "appearance",
    label: "Mode",
    options: &["interactive", "read-only"],
}];

static ACTIVITY_CALENDAR_GUIDE: ComponentGuide = ComponentGuide {
    name: "activity-calendar",
    description: "Displays daily activity counts in a Monday-first heatmap table readable with or without color.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Supply a CalendarDate start and up to 366 consecutive daily counts; missing days remain distinct from explicit zero counts.",
        "Use short 4-to-12-week ranges for inline review cards, or allow horizontal keyboard scrolling for half-year archives.",
    ],
    accessibility: &[
        "Each cell renders an accessible date and count without relying solely on color fill.",
        "The scroll container supports keyboard navigation when wide date spans overflow narrow viewports.",
    ],
    related: &["calendar", "code-comparison", "circuit-board"],
    rust_exports: &["ActivityCalendar", "CalendarDate"],
    artwork_shape: "flower-8",
};

static ANNOTATED_TEXT_GUIDE: ComponentGuide = ComponentGuide {
    name: "annotated-text",
    description: "Marks author-selected inline phrases with an underline, circle, or bracket treatment that wraps cleanly across lines.",
    variants: &["underline", "circle", "brackets"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &ANNOTATED_EXTRAS,
    usage: &[
        "Use AnnotatedText for editorial emphasis chosen by the author; use SearchHighlight for dynamic query matches.",
        "Choose Underline for multi-line phrases, Circle for a single focal word, or Brackets for short structured tokens.",
    ],
    accessibility: &[
        "Renders native semantic <em> text that remains selectable and readable by assistive technology.",
        "Decorative pen marks adapt to light, dark, and forced-colors modes without obscuring ink.",
    ],
    related: &["search-highlight", "typography", "code-comparison"],
    rust_exports: &["AnnotatedText", "AnnotatedTextVariant"],
    artwork_shape: "clover-soft",
};

static APPLIED_FILTERS_GUIDE: ComponentGuide = ComponentGuide {
    name: "applied-filters",
    description: "Lists active filter criteria as removable native buttons with locked-item support and deterministic focus restoration.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Keep filter state in the application; on_remove receives the criterion key and can accept, defer, or decline removal.",
        "Pass return_focus_id pointing to your search input or reset trigger so keyboard focus lands predictably when the last filter is removed.",
    ],
    accessibility: &[
        "Supports Enter, Space, Delete, and Backspace on each removable button without accidental key-repeat multi-deletes.",
        "Moves focus to the next enabled criterion, the previous criterion, or return_focus_id after removal; locked items stay visible.",
    ],
    related: &["saved-view-picker", "records-workspace", "search-highlight"],
    rust_exports: &["AppliedFilters", "AppliedFilter"],
    artwork_shape: "rounded-cross",
};

static BORDER_BEAM_GUIDE: ComponentGuide = ComponentGuide {
    name: "border-beam",
    description: "Traces a finite highlight once around an existing panel on demand without remounting or blocking children.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Increment replay_key to a new positive integer to trigger a single border lap; mounting with a key already set stays at rest.",
        "Wrap existing cards or forms without altering child focus, drafts, or pointer input.",
    ],
    accessibility: &[
        "Purely decorative: pair every trace trigger with visible or screen-reader status text.",
        "Consumes requests silently when offscreen, hidden, or under prefers-reduced-motion / Motion Off with zero idle frames.",
    ],
    related: &["circuit-board", "card", "code-comparison"],
    rust_exports: &["BorderBeam"],
    artwork_shape: "oval-4",
};

static CHANGE_INDICATOR_GUIDE: ComponentGuide = ComponentGuide {
    name: "change-indicator",
    description: "Displays directional signed deltas with tabular numerals, semantic market tokens, and screen-reader direction prefixes.",
    variants: &["up", "down", "flat"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &CHANGE_EXTRAS,
    usage: &[
        "Pass ChangeDirection::Up, Down, or Flat (or derive it via from_i32/from_f64) alongside the formatted delta string.",
        "Enable soft: true for tinted pill-style deltas in watchlists and KPI summaries, and set min_chars to stop column jitter.",
    ],
    accessibility: &[
        "Prepends a concise screen-reader direction label alongside the explicit +/- sign and decorative arrow so direction never relies on color alone.",
        "Uses WCAG-validated --v-market-* tokens across every theme and contrast setting.",
    ],
    related: &["numeric-text", "virtual-table", "dashboard-block"],
    rust_exports: &["ChangeIndicator", "ChangeDirection"],
    artwork_shape: "aster-9",
};

static CIRCUIT_BOARD_GUIDE: ComponentGuide = ComponentGuide {
    name: "circuit-board",
    description: "Diagrams converging inputs, a central hub, and branching outputs in reading order with an optional one-shot signal pulse.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Name sources, hub, and destinations in plain text for one-hop fan-in/fan-out flows such as release or ingest pipelines.",
        "Increment replay_key to run a single decorative pulse along the routes without continuous looping.",
    ],
    accessibility: &[
        "Exposes the complete diagram label and node names in reading order without requiring SVG inspection.",
        "Skips decorative pulse animation under reduced motion or offscreen visibility with zero idle rAF work.",
    ],
    related: &["border-beam", "activity-calendar", "milestone-path"],
    rust_exports: &["CircuitBoard"],
    artwork_shape: "sun-16",
};

static CODE_COMPARISON_GUIDE: ComponentGuide = ComponentGuide {
    name: "code-comparison",
    description: "Compares plain-text before and after snippets with line numbers, +/- markers, and a Changes only toggle.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass plain before and after strings; content stays escaped with no HTML injection risk.",
        "Use for short configuration or code review diffs; large inputs fall back safely to bounded middle replacement.",
    ],
    accessibility: &[
        "Pairs insertion and deletion colors with explicit + and - prefixes plus old/new line numbers.",
        "The Changes only toggle is a native keyboard-focusable button preserving scroll and focus.",
    ],
    related: &["code-block", "activity-calendar", "annotated-text"],
    rust_exports: &["CodeComparison"],
    artwork_shape: "daisy-12",
};

static COLOR_CONTRAST_GUIDE: ComponentGuide = ComponentGuide {
    name: "color-contrast",
    description: "Measures opaque sRGB foreground and background pairs and reports exact WCAG AA text thresholds before rounding.",
    variants: &["normal", "large-only", "below"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass two opaque Rgb values; composite transparent layers in the application before calling ColorContrast.",
        "Read data-level (normal, large-only, below) computed from the unrounded ratio—4.50 passes AA normal, 4.49 is large-only.",
    ],
    accessibility: &[
        "Displays both the truncated numeric ratio and a clear text verdict so compliance never depends on badge color alone.",
        "Works alongside ColorSwatch and ColorField to validate custom brand or theme pairings in real time.",
    ],
    related: &["color-field", "color-swatch", "color-swatch-picker"],
    rust_exports: &["ColorContrast", "ColorContrastLevel"],
    artwork_shape: "clover-soft",
};

static COLOR_FIELD_GUIDE: ComponentGuide = ComponentGuide {
    name: "color-field",
    description: "Edits #RGB and #RRGGBB hex color codes with a live swatch preview while keeping partial or invalid drafts intact.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Uses Wave 10D Controlled<String> so controlled empty strings (\"\") are echoed faithfully; omit value for uncontrolled default_value use.",
        "Partial edits and pasted drafts stay visible after blur instead of snapping away user input; only valid hex paints the preview swatch.",
    ],
    accessibility: &[
        "Associates the visible label, native input attributes (name, id, required, readonly, aria_describedby), and native form reset behavior.",
        "Adopts pre-hydration native edits automatically when uncontrolled.",
    ],
    related: &["color-swatch-picker", "color-contrast", "color-swatch"],
    rust_exports: &["ColorField"],
    artwork_shape: "scallop-8",
};

static COLOR_SWATCH_GUIDE: ComponentGuide = ComponentGuide {
    name: "color-swatch",
    description: "Renders an opaque sRGB color chip with a meaningful accessible name or decorative hiding next to text.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass an opaque Rgb value and a human-friendly label; omitting label falls back to the canonical lowercase hex string.",
        "Set aria_hidden: \"true\" when pairing a swatch directly beside an identical visible color name.",
    ],
    accessibility: &[
        "Provides a clear contrast border so near-white and near-black swatches stay legible on both light and dark surfaces.",
        "Avoids duplicate announcements when decorative swatches are hidden from the accessibility tree.",
    ],
    related: &["color-swatch-picker", "color-field", "color-contrast"],
    rust_exports: &["ColorSwatch"],
    artwork_shape: "blob-soft",
};

static COLOR_SWATCH_PICKER_GUIDE: ComponentGuide = ComponentGuide {
    name: "color-swatch-picker",
    description: "Selects one named color from a small palette using accessible radio-group semantics and touch-friendly labels.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Construct options with SwatchOption::new(label, color); uses Controlled<Option<Rgb>> so unlisted colors remain unchecked.",
        "Supports reactive disabled, per-option disabled state, RTL Direction inheritance, and lowercase hex native form submission.",
    ],
    accessibility: &[
        "Built on RadioGroup: Tab enters and leaves the group, arrow keys move and select, Space selects, and Home/End jump to ends.",
        "Shows visible swatch names alongside borders, focus outlines, and strikethrough disabled styling.",
    ],
    related: &["color-swatch", "color-field", "color-contrast"],
    rust_exports: &["ColorSwatchPicker", "SwatchOption"],
    artwork_shape: "flower-8",
};

static METER_GUIDE: ComponentGuide = ComponentGuide {
    name: "meter",
    description: "Displays a bounded scalar measurement such as storage quota or seat allocation using native HTML <meter> semantics.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &METER_EXTRAS,
    usage: &[
        "Use Meter for bounded capacity or utilization readings; use Progress for tasks advancing toward completion.",
        "Pass human-readable value_text (for example \"7.5 of 10 GB\"); finite values clamp safely and invalid ranges fall back to 0..=100.",
    ],
    accessibility: &[
        "Renders a native <meter> element paired with a visible label and readable value text for screen readers.",
        "Forwards caller attributes cleanly onto the underlying meter element.",
    ],
    related: &["capacity-inspector", "progress", "records-workspace"],
    rust_exports: &["Meter"],
    artwork_shape: "pill-wave",
};

static NUMERIC_TEXT_GUIDE: ComponentGuide = ComponentGuide {
    name: "numeric-text",
    description: "Formats tabular lining numbers with optional semantic market tones and fixed minimum character widths for jitter-free tables.",
    variants: &["default", "muted", "up", "down", "flat", "bid", "ask"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &NUMERIC_EXTRAS,
    usage: &[
        "Use NumericText in tables, quotes, and totals where live updates must never shift column alignment.",
        "Updates immediately without rolling animation; use AnimatedNumber when you want spring-interpolated counter motion.",
    ],
    accessibility: &[
        "Uses tabular-nums lining figures and high-contrast --v-market-* semantic roles across light and dark modes.",
        "Supports r#as slot composition when rendering inside semantic cells or links.",
    ],
    related: &["change-indicator", "typography", "virtual-table"],
    rust_exports: &["NumericText", "NumericAlign", "NumericTone"],
    artwork_shape: "aster-9",
};

static RATING_GUIDE: ComponentGuide = ComponentGuide {
    name: "rating",
    description: "Captures a 1-to-5 whole-star score with keyboard radio semantics or displays a clean read-only score summary.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &RATING_EXTRAS,
    usage: &[
        "Uses Controlled<u8> where 0 represents unrated and values above 5 clamp to 5; omit value for uncontrolled default_value state.",
        "Set read_only: true to render a non-interactive text summary without form controls or submitted payload.",
    ],
    accessibility: &[
        "Backed by RadioGroup with full arrow-key, Space, Home/End navigation, RTL Direction inheritance, and native form reset.",
        "Provides 44px touch targets and explicit per-star accessible labels.",
    ],
    related: &["radio-group", "color-swatch-picker", "slider"],
    rust_exports: &["Rating"],
    artwork_shape: "daisy-12",
};

static SEARCH_HIGHLIGHT_GUIDE: ComponentGuide = ComponentGuide {
    name: "search-highlight",
    description: "Marks non-overlapping literal ASCII case-insensitive search matches in plain text using native <mark> elements.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Share matches_search(text, query) for filtering and SearchHighlight for rendering so filter logic and visible marks always agree.",
        "Empty queries match everything and emit zero <mark> elements; no regex parsing or raw HTML injection.",
    ],
    accessibility: &[
        "Uses semantic <mark> elements while preserving the original character casing and exact Unicode characters.",
        "Maintains readable highlight contrast in light, dark, and forced-colors themes.",
    ],
    related: &["records-workspace", "applied-filters", "annotated-text"],
    rust_exports: &["SearchHighlight", "matches_search"],
    artwork_shape: "rounded-cross",
};

/// Looks up guide metadata for any native ARIADYNE `ui` extension.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    match name {
        "activity-calendar" => Some(&ACTIVITY_CALENDAR_GUIDE),
        "annotated-text" => Some(&ANNOTATED_TEXT_GUIDE),
        "applied-filters" => Some(&APPLIED_FILTERS_GUIDE),
        "border-beam" => Some(&BORDER_BEAM_GUIDE),
        "change-indicator" => Some(&CHANGE_INDICATOR_GUIDE),
        "circuit-board" => Some(&CIRCUIT_BOARD_GUIDE),
        "code-comparison" => Some(&CODE_COMPARISON_GUIDE),
        "color-contrast" => Some(&COLOR_CONTRAST_GUIDE),
        "color-field" => Some(&COLOR_FIELD_GUIDE),
        "color-swatch" => Some(&COLOR_SWATCH_GUIDE),
        "color-swatch-picker" => Some(&COLOR_SWATCH_PICKER_GUIDE),
        "meter" => Some(&METER_GUIDE),
        "numeric-text" => Some(&NUMERIC_TEXT_GUIDE),
        "rating" => Some(&RATING_GUIDE),
        "search-highlight" => Some(&SEARCH_HIGHLIGHT_GUIDE),
        _ => None,
    }
}

/// Renders the interactive inline preview for a native ARIADYNE `ui` extension.
pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    match name {
        "activity-calendar" => rsx! { ActivityCalendarDemo { compact } },
        "annotated-text" => rsx! { AnnotatedTextDemo { variant: config.variant.clone() } },
        "applied-filters" => rsx! { AppliedFiltersDemo { compact } },
        "border-beam" => rsx! { BorderBeamDemo { compact } },
        "change-indicator" => rsx! {
            ChangeIndicatorDemo {
                variant: config.variant.clone(),
                soft: config.appearance == "soft",
            }
        },
        "circuit-board" => rsx! { CircuitBoardDemo { compact } },
        "code-comparison" => rsx! { CodeComparisonDemo { compact } },
        "color-contrast" => rsx! { ColorContrastDemo { variant: config.variant.clone() } },
        "color-field" => rsx! { ColorFieldDemo { compact } },
        "color-swatch" => rsx! { ColorSwatchDemo {} },
        "color-swatch-picker" => rsx! { ColorSwatchPickerDemo { compact } },
        "meter" => rsx! { MeterDemo { usage: config.appearance.clone() } },
        "numeric-text" => rsx! {
            NumericTextDemo {
                variant: config.variant.clone(),
                align: config.appearance.clone(),
            }
        },
        "rating" => rsx! { RatingDemo { read_only: config.appearance == "read-only" } },
        "search-highlight" => rsx! { SearchHighlightDemo { compact } },
        _ => rsx! { p { "No live example registered for {name}." } },
    }
}

/// Returns copyable Rust/RSX source reflecting `config`.
pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "activity-calendar" => r#"use ariadyne_ui::ui::{ActivityCalendar, CalendarDate};
use dioxus::prelude::*;

let start = CalendarDate { year: 2026, month: 6, day: 1 };
let counts = vec![2, 5, 7, 4, 3, 0, 0, 1, 3, 8, 6, 4, 2, 0];

rsx! {
    ActivityCalendar {
        label: "Design reviews",
        start,
        counts,
    }
}"#
        .to_string(),
        "annotated-text" => {
            let variant = match config.variant.as_str() {
                "circle" => "AnnotatedTextVariant::Circle",
                "brackets" => "AnnotatedTextVariant::Brackets",
                _ => "AnnotatedTextVariant::Underline",
            };
            format!(
                r#"use ariadyne_ui::ui::{{AnnotatedText, AnnotatedTextVariant}};
use dioxus::prelude::*;

rsx! {{
    p {{
        "Ship the candidate after "
        AnnotatedText {{
            variant: {variant},
            "accessibility review"
        }}
        " passes."
    }}
}}"#
            )
        }
        "applied-filters" => r#"use ariadyne_ui::ui::{AppliedFilter, AppliedFilters};
use dioxus::prelude::*;

let mut filters = use_signal(|| vec![
    AppliedFilter::new("region", "Region: Europe"),
    AppliedFilter { disabled: true, ..AppliedFilter::new("policy", "Policy: Required") },
    AppliedFilter::new("status", "Status: Active"),
]);

rsx! {
    AppliedFilters {
        label: "Applied filters",
        items: filters,
        return_focus_id: "records-search",
        on_remove: move |id| filters.write().retain(|f| f.id != id),
        on_clear: move |_| filters.write().retain(|f| f.disabled),
    }
}"#
        .to_string(),
        "border-beam" => r#"use ariadyne_ui::ui::{BorderBeam, Button, Card, CardTitle};
use dioxus::prelude::*;

let mut replay = use_signal(|| 0_u64);

rsx! {
    BorderBeam { replay_key: replay,
        Card {
            CardTitle { "Release candidate ready" }
            Button { onclick: move |_| replay += 1, "Highlight panel" }
        }
    }
}"#
        .to_string(),
        "change-indicator" => {
            let dir = match config.variant.as_str() {
                "down" => "ChangeDirection::Down",
                "flat" => "ChangeDirection::Flat",
                _ => "ChangeDirection::Up",
            };
            let val = match config.variant.as_str() {
                "down" => "1.42%",
                "flat" => "0.00%",
                _ => "2.84%",
            };
            let soft = if config.appearance == "soft" {
                "\n        soft: true,"
            } else {
                ""
            };
            format!(
                r#"use ariadyne_ui::ui::{{ChangeDirection, ChangeIndicator}};
use dioxus::prelude::*;

rsx! {{
    ChangeIndicator {{
        direction: {dir},
        value: "{val}",{soft}
        min_chars: 7,
    }}
}}"#
            )
        }
        "circuit-board" => r#"use ariadyne_ui::ui::{Button, CircuitBoard};
use dioxus::prelude::*;

let mut replay = use_signal(|| 0_u64);

rsx! {
    CircuitBoard {
        label: "Release pipeline",
        inputs: vec!["Tests".to_string(), "Docs".to_string()],
        hub: "Release".to_string(),
        outputs: vec!["Registry".to_string(), "Preview".to_string()],
        replay_key: replay,
    }
    Button { onclick: move |_| replay += 1, "Replay signal" }
}"#
        .to_string(),
        "code-comparison" => r#"use ariadyne_ui::ui::CodeComparison;
use dioxus::prelude::*;

let before = "fn delay(attempt: u32) -> u32 {\n    100 * attempt\n}";
let after = "fn delay(attempt: u32) -> u32 {\n    100 * (1 << attempt.min(6))\n}";

rsx! {
    CodeComparison {
        label: "retry.rs",
        before,
        after,
    }
}"#
        .to_string(),
        "color-contrast" => {
            let fg = match config.variant.as_str() {
                "large-only" => "Rgb::new(112, 120, 125)",
                "below" => "Rgb::new(182, 188, 194)",
                _ => "Rgb::new(38, 93, 131)",
            };
            format!(
                r#"use ariadyne_ui::{{theme::Rgb, ui::ColorContrast}};
use dioxus::prelude::*;

rsx! {{
    ColorContrast {{
        foreground: {fg},
        background: Rgb::WHITE,
    }}
}}"#
            )
        }
        "color-field" => r##"use ariadyne_ui::ui::ColorField;
use dioxus::prelude::*;

let mut accent = use_signal(|| "#265d83".to_string());

rsx! {
    ColorField {
        label: "Brand accent",
        name: "accent",
        value: accent,
        on_value_change: move |next| accent.set(next),
    }
}"##
        .to_string(),
        "color-swatch" => r#"use ariadyne_ui::{theme::Rgb, ui::ColorSwatch};
use dioxus::prelude::*;

rsx! {
    ColorSwatch { color: Rgb::new(38, 93, 131), label: "Ocean" }
    ColorSwatch { color: Rgb::new(54, 118, 96), label: "Grove" }
}"#
        .to_string(),
        "color-swatch-picker" => r#"use ariadyne_ui::{
    theme::Rgb,
    ui::{ColorSwatchPicker, SwatchOption},
};
use dioxus::prelude::*;

let mut color = use_signal(|| Some(Rgb::new(38, 93, 131)));
let options = vec![
    SwatchOption::new("Ocean", Rgb::new(38, 93, 131)),
    SwatchOption::new("Grove", Rgb::new(54, 118, 96)),
    SwatchOption::new("Saffron", Rgb::new(196, 132, 34)),
];

rsx! {
    ColorSwatchPicker {
        label: "Brand palette",
        options,
        value: color,
        on_value_change: move |next| color.set(next),
    }
}"#
        .to_string(),
        "meter" => {
            let (val, text) = match config.appearance.as_str() {
                "near-limit" => ("8.8", "8.8 of 10 GB"),
                "full" => ("10.0", "10.0 of 10 GB"),
                _ => ("6.2", "6.2 of 10 GB"),
            };
            format!(
                r#"use ariadyne_ui::ui::Meter;
use dioxus::prelude::*;

rsx! {{
    Meter {{
        label: "Storage allocation",
        value: {val},
        max: 10.0,
        value_text: "{text}",
    }}
}}"#
            )
        }
        "numeric-text" => {
            let tone = match config.variant.as_str() {
                "muted" => "NumericTone::Muted",
                "up" => "NumericTone::Up",
                "down" => "NumericTone::Down",
                "flat" => "NumericTone::Flat",
                "bid" => "NumericTone::Bid",
                "ask" => "NumericTone::Ask",
                _ => "NumericTone::Default",
            };
            let align = if config.appearance == "start" {
                "NumericAlign::Start"
            } else {
                "NumericAlign::End"
            };
            format!(
                r#"use ariadyne_ui::ui::{{NumericAlign, NumericText, NumericTone}};
use dioxus::prelude::*;

rsx! {{
    NumericText {{
        tone: {tone},
        align: {align},
        min_chars: 10,
        "14,820.50"
    }}
}}"#
            )
        }
        "rating" => {
            if config.appearance == "read-only" {
                r#"use ariadyne_ui::ui::Rating;
use dioxus::prelude::*;

rsx! {
    Rating {
        label: "Average customer score",
        default_value: 4,
        read_only: true,
    }
}"#
                .to_string()
            } else {
                r#"use ariadyne_ui::ui::Rating;
use dioxus::prelude::*;

let mut score = use_signal(|| 4_u8);

rsx! {
    Rating {
        label: "Release quality",
        name: "score",
        value: score,
        on_value_change: move |next| score.set(next),
    }
}"#
                .to_string()
            }
        }
        "search-highlight" => r#"use ariadyne_ui::ui::SearchHighlight;
use dioxus::prelude::*;

let query = use_signal(|| "ops".to_string());

rsx! {
    SearchHighlight {
        text: "Platform Ops and DevOps storage",
        query: query(),
    }
}"#
        .to_string(),
        _ => String::new(),
    }
}

#[component]
fn ActivityCalendarDemo(compact: bool) -> Element {
    let start = CalendarDate {
        year: 2026,
        month: 6,
        day: 1,
    };
    let counts = if compact {
        vec![2u32, 5, 7, 4, 3, 0, 0, 1, 3, 8, 6, 4, 2, 0]
    } else {
        vec![
            2u32, 5, 7, 4, 3, 0, 0, 1, 3, 8, 6, 4, 2, 0, 3, 6, 9, 8, 5, 0, 1, 4, 2, 6, 7, 3, 0, 0,
        ]
    };
    rsx! {
        div { style: "width:100%;max-width:460px;min-width:0",
            ActivityCalendar {
                label: "Release activity",
                start,
                counts,
            }
        }
    }
}

#[component]
fn AnnotatedTextDemo(variant: String) -> Element {
    let kind = match variant.as_str() {
        "circle" => AnnotatedTextVariant::Circle,
        "brackets" => AnnotatedTextVariant::Brackets,
        _ => AnnotatedTextVariant::Underline,
    };
    rsx! {
        p { style: "max-width:34ch;line-height:1.9;font-size:var(--fs-lead)",
            "Promote the build once "
            AnnotatedText { variant: kind, "accessibility review" }
            " and hydration checks stay green."
        }
    }
}

#[component]
fn AppliedFiltersDemo(compact: bool) -> Element {
    let initial = || {
        vec![
            AppliedFilter::new("region", "Region: Europe"),
            AppliedFilter {
                disabled: true,
                ..AppliedFilter::new("policy", "Policy: Required")
            },
            AppliedFilter::new("status", "Status: At capacity"),
        ]
    };
    let mut filters = use_signal(initial);
    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;max-width:460px",
            AppliedFilters {
                label: "Applied filters",
                items: filters,
                return_focus_id: "docs-applied-filters-reset",
                on_remove: move |id| filters.write().retain(|f| f.id != id),
                on_clear: move |_| filters.write().retain(|f| f.disabled),
            }
            if !compact {
                div {
                    Button {
                        id: "docs-applied-filters-reset",
                        size: ButtonSize::Sm,
                        onclick: move |_| filters.set(initial()),
                        "Restore sample filters"
                    }
                }
            }
        }
    }
}

#[component]
fn BorderBeamDemo(compact: bool) -> Element {
    let mut replay = use_signal(|| 0_u64);
    rsx! {
        BorderBeam { replay_key: replay, style: "width:min(100%,24rem)",
            Card { size: CardSize::Sm, style: "display:grid;gap:var(--s-3)",
                CardTitle { "Release queue" }
                if !compact {
                    Input { aria_label: "Reviewer note", placeholder: "Draft survives border trace" }
                }
                Button {
                    size: ButtonSize::Sm,
                    onclick: move |_| replay += 1,
                    "Replay border trace"
                }
            }
        }
    }
}

#[component]
fn ChangeIndicatorDemo(variant: String, soft: bool) -> Element {
    let (direction, value) = match variant.as_str() {
        "down" => (ChangeDirection::Down, "1.42%"),
        "flat" => (ChangeDirection::Flat, "0.00%"),
        _ => (ChangeDirection::Up, "2.84%"),
    };
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-4)",
            ChangeIndicator { direction, value, soft, min_chars: 7 }
        }
    }
}

#[component]
fn CircuitBoardDemo(compact: bool) -> Element {
    let mut replay = use_signal(|| 0_u64);
    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:min(100%,38rem);min-width:0",
            CircuitBoard {
                label: "Release pipeline",
                inputs: vec!["Tests".to_string(), "Docs".to_string()],
                hub: "Release".to_string(),
                outputs: vec!["Registry".to_string(), "Preview".to_string()],
                replay_key: replay,
            }
            if !compact {
                Button {
                    size: ButtonSize::Sm,
                    style: "justify-self:center",
                    onclick: move |_| replay += 1,
                    "Replay signal"
                }
            }
        }
    }
}

#[component]
fn CodeComparisonDemo(compact: bool) -> Element {
    let before = "fn delay(attempt: u32) -> u32 {\n    100 * attempt\n}";
    let after = if compact {
        "fn delay(attempt: u32) -> u32 {\n    100 * (1 << attempt.min(6))\n}"
    } else {
        "fn delay(attempt: u32) -> u32 {\n    let capped = attempt.min(6);\n    100 * (1 << capped)\n}"
    };
    rsx! {
        div { style: "width:100%;max-width:520px;min-width:0",
            CodeComparison {
                label: "retry.rs",
                before,
                after,
            }
        }
    }
}

#[component]
fn ColorContrastDemo(variant: String) -> Element {
    let (label, fg) = match variant.as_str() {
        "large-only" => ("#70787d on white", Rgb::new(112, 120, 125)),
        "below" => ("#b6bcc2 on white", Rgb::new(182, 188, 194)),
        _ => ("#265d83 on white", Rgb::new(38, 93, 131)),
    };
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3)",
            ColorSwatch { color: fg, aria_hidden: "true" }
            span { "{label}" }
            ColorContrast { foreground: fg, background: Rgb::WHITE }
        }
    }
}

#[component]
fn ColorFieldDemo(compact: bool) -> Element {
    let mut accent = use_signal(|| "#265d83".to_string());
    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:min(100%,20rem)",
            ColorField {
                label: "Brand accent",
                name: "docs-brand-accent",
                value: accent,
                on_value_change: move |next| accent.set(next),
            }
            if !compact {
                p { role: "status", style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                    "Draft: {accent}"
                }
            }
        }
    }
}

#[component]
fn ColorSwatchDemo() -> Element {
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-4)",
            div { style: "display:inline-flex;align-items:center;gap:var(--s-2)",
                ColorSwatch { color: Rgb::new(38, 93, 131), aria_hidden: "true" }
                "Ocean"
            }
            div { style: "display:inline-flex;align-items:center;gap:var(--s-2)",
                ColorSwatch { color: Rgb::new(54, 118, 96), aria_hidden: "true" }
                "Grove"
            }
            div { style: "display:inline-flex;align-items:center;gap:var(--s-2)",
                ColorSwatch { color: Rgb::new(196, 132, 34), aria_hidden: "true" }
                "Saffron"
            }
            ColorSwatch { color: Rgb::WHITE, label: "Snow" }
        }
    }
}

#[component]
fn ColorSwatchPickerDemo(compact: bool) -> Element {
    let ocean = Rgb::new(38, 93, 131);
    let mut selected = use_signal(|| Some(ocean));
    let options = vec![
        SwatchOption::new("Ocean", ocean),
        SwatchOption::new("Grove", Rgb::new(54, 118, 96)),
        SwatchOption::new("Saffron", Rgb::new(196, 132, 34)),
        SwatchOption {
            disabled: true,
            ..SwatchOption::new("Clay", Rgb::new(189, 100, 60))
        },
    ];
    rsx! {
        div { style: "display:grid;gap:var(--s-3);min-width:0",
            ColorSwatchPicker {
                label: "Brand palette",
                options,
                value: selected,
                on_value_change: move |next| selected.set(next),
            }
            if !compact {
                p { role: "status", style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                    "Selected: ",
                    {selected().map_or_else(|| "None".to_string(), Rgb::to_hex)}
                }
            }
        }
    }
}

#[component]
fn MeterDemo(usage: String) -> Element {
    let (value, value_text) = match usage.as_str() {
        "near-limit" => (8.8, "8.8 of 10 GB"),
        "full" => (10.0, "10.0 of 10 GB"),
        _ => (6.2, "6.2 of 10 GB"),
    };
    rsx! {
        div { style: "width:min(100%,24rem)",
            Meter {
                label: "Storage allocation",
                value,
                max: 10.0,
                value_text,
            }
        }
    }
}

#[component]
fn NumericTextDemo(variant: String, align: String) -> Element {
    let tone = match variant.as_str() {
        "muted" => NumericTone::Muted,
        "up" => NumericTone::Up,
        "down" => NumericTone::Down,
        "flat" => NumericTone::Flat,
        "bid" => NumericTone::Bid,
        "ask" => NumericTone::Ask,
        _ => NumericTone::Default,
    };
    let align = if align == "start" {
        NumericAlign::Start
    } else {
        NumericAlign::End
    };
    rsx! {
        div { style: "display:flex;align-items:baseline;gap:var(--s-4);font-size:var(--fs-title)",
            NumericText { tone, align, min_chars: 10, "14,820.50" }
        }
    }
}

#[component]
fn RatingDemo(read_only: bool) -> Element {
    let mut score = use_signal(|| 4_u8);
    rsx! {
        div { style: "display:grid;gap:var(--s-3)",
            if read_only {
                Rating {
                    label: "Average customer score",
                    default_value: 4,
                    read_only: true,
                }
            } else {
                Rating {
                    label: "Release quality",
                    name: "docs-rating",
                    value: score,
                    on_value_change: move |next| score.set(next),
                }
                p { role: "status", style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                    "Score: {score} / 5"
                }
            }
        }
    }
}

#[component]
fn SearchHighlightDemo(compact: bool) -> Element {
    let mut query = use_signal(|| "ops".to_string());
    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:min(100%,24rem)",
            if !compact {
                Input {
                    aria_label: "Highlight query",
                    value: query,
                    oninput: move |e: FormEvent| query.set(e.value()),
                }
            }
            p { style: "font-size:var(--fs-lead)",
                SearchHighlight {
                    text: "Platform Ops, Café Ops, and DevOps storage",
                    query: query(),
                }
            }
        }
    }
}
