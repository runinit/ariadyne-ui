use super::EmbedConfig;
use ariadyne_ui::{
    theme::{
        ColorParseError, Density, MotionPolicy, ROSE_PINE_ATTRIBUTION, ThemeAccents, ThemeMode,
        ThemeSurfaces, grove_theme,
    },
    ui::{Meta, *},
};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

fn ambient_background_variant(value: &str) -> AmbientBackgroundVariant {
    match value {
        "orbit" => AmbientBackgroundVariant::Orbit,
        "contour" => AmbientBackgroundVariant::Contour,
        _ => AmbientBackgroundVariant::Drift,
    }
}

fn area_chart_variant(value: &str) -> AreaChartVariant {
    match value {
        "step" => AreaChartVariant::Step,
        "stacked" => AreaChartVariant::Stacked,
        _ => AreaChartVariant::Linear,
    }
}

fn reference_text_size(value: &str) -> ReferenceTextSize {
    match value {
        "sm" => ReferenceTextSize::Sm,
        "lg" => ReferenceTextSize::Lg,
        _ => ReferenceTextSize::Default,
    }
}

fn bar_chart_variant(value: &str) -> BarChartVariant {
    match value {
        "stacked" => BarChartVariant::Stacked,
        "horizontal" => BarChartVariant::Horizontal,
        _ => BarChartVariant::Grouped,
    }
}

fn chart_tooltip_presentation(value: &str) -> ChartTooltipPresentation {
    match value {
        "summary" => ChartTooltipPresentation::Summary,
        "ranked" => ChartTooltipPresentation::Ranked,
        _ => ChartTooltipPresentation::Compare,
    }
}

fn code_block_variant(value: &str) -> CodeBlockVariant {
    match value {
        "terminal" => CodeBlockVariant::Terminal,
        _ => CodeBlockVariant::Code,
    }
}

fn depth_background_variant(value: &str) -> DepthBackgroundVariant {
    match value {
        "contour" => DepthBackgroundVariant::Contour,
        "orbital" => DepthBackgroundVariant::Orbital,
        _ => DepthBackgroundVariant::Pollen,
    }
}

fn line_chart_variant(value: &str) -> LineChartVariant {
    match value {
        "smooth" => LineChartVariant::Smooth,
        "step" => LineChartVariant::Step,
        _ => LineChartVariant::Linear,
    }
}

fn pattern_background_variant(value: &str) -> PatternBackgroundVariant {
    match value {
        "grid" => PatternBackgroundVariant::Grid,
        "contours" => PatternBackgroundVariant::Contours,
        "weave" => PatternBackgroundVariant::Weave,
        "pebbles" => PatternBackgroundVariant::Pebbles,
        "sunwash" => PatternBackgroundVariant::Sunwash,
        "folds" => PatternBackgroundVariant::Folds,
        "sprouts" => PatternBackgroundVariant::Sprouts,
        "none" => PatternBackgroundVariant::None,
        _ => PatternBackgroundVariant::Dots,
    }
}

fn pie_chart_variant(value: &str) -> PieChartVariant {
    match value {
        "donut" => PieChartVariant::Donut,
        _ => PieChartVariant::Pie,
    }
}

fn radar_chart_variant(value: &str) -> RadarChartVariant {
    match value {
        "rounded" => RadarChartVariant::Rounded,
        "grid" => RadarChartVariant::Grid,
        _ => RadarChartVariant::Polygon,
    }
}

fn radial_chart_variant(value: &str) -> RadialChartVariant {
    match value {
        "semicircle" => RadialChartVariant::Semicircle,
        _ => RadialChartVariant::Full,
    }
}

fn semantic_bloom_tone(value: &str) -> SemanticBloomTone {
    match value {
        "memory" => SemanticBloomTone::Memory,
        "together" => SemanticBloomTone::Together,
        "ink" => SemanticBloomTone::Ink,
        _ => SemanticBloomTone::Signature,
    }
}

fn text_reveal_variant(value: &str) -> TextRevealVariant {
    match value {
        "fade" => TextRevealVariant::Fade,
        "soften" => TextRevealVariant::Soften,
        "fold" => TextRevealVariant::Fold,
        "bloom" => TextRevealVariant::Bloom,
        "scale" => TextRevealVariant::Scale,
        "settle" => TextRevealVariant::Settle,
        _ => TextRevealVariant::Rise,
    }
}

fn text_reveal_split(value: &str) -> TextRevealSplit {
    match value {
        "grapheme" => TextRevealSplit::Grapheme,
        "text" => TextRevealSplit::Text,
        "line" => TextRevealSplit::Line,
        _ => TextRevealSplit::Word,
    }
}

fn text_ribbon_shape(value: &str) -> TextRibbonShape {
    match value {
        "circle" => TextRibbonShape::Circle,
        "wave" => TextRibbonShape::Wave,
        "arch" => TextRibbonShape::Arch,
        "line" => TextRibbonShape::Line,
        "figure-eight" => TextRibbonShape::FigureEight,
        _ => TextRibbonShape::Loop,
    }
}

fn text_ribbon_tone(value: &str) -> TextRibbonTone {
    match value {
        "pink" => TextRibbonTone::Pink,
        "olive" => TextRibbonTone::Olive,
        "blue" => TextRibbonTone::Blue,
        "yellow" => TextRibbonTone::Yellow,
        _ => TextRibbonTone::Ink,
    }
}

fn variable_proximity_variant(value: &str) -> VariableProximityVariant {
    match value {
        "pressure" => VariableProximityVariant::Pressure,
        _ => VariableProximityVariant::Weight,
    }
}

fn word_relay_split(value: &str) -> WordRelaySplit {
    match value {
        "word" => WordRelaySplit::Word,
        "grapheme" => WordRelaySplit::Grapheme,
        _ => WordRelaySplit::Phrase,
    }
}

fn word_relay_tone(value: &str) -> WordRelayTone {
    match value {
        "pink" => WordRelayTone::Pink,
        "olive" => WordRelayTone::Olive,
        "blue" => WordRelayTone::Blue,
        "yellow" => WordRelayTone::Yellow,
        _ => WordRelayTone::Inherit,
    }
}

const CHART_WEEK: [(&str, f64, f64); 7] = [
    ("Mon", 18.0, 10.0),
    ("Tue", 26.0, 14.0),
    ("Wed", 22.0, 18.0),
    ("Thu", 38.0, 16.0),
    ("Fri", 32.0, 24.0),
    ("Sat", 46.0, 28.0),
    ("Sun", 42.0, 22.0),
];

const PIE_SLICES: [(&str, f64, ChartRole); 4] = [
    ("Making", 38.0, ChartRole::Series1),
    ("Reading", 27.0, ChartRole::Series2),
    ("Reflecting", 20.0, ChartRole::Series3),
    ("Exploring", 15.0, ChartRole::Series4),
];

const RADAR_DATA: [(&str, f64, f64); 5] = [
    ("Focus", 72.0, 56.0),
    ("Learning", 82.0, 64.0),
    ("Making", 60.0, 84.0),
    ("Rest", 58.0, 72.0),
    ("Connection", 76.0, 66.0),
];

const RADIAL_SLICES: [(&str, f64, ChartRole); 3] = [
    ("Weekly review", 82.0, ChartRole::Series1),
    ("Reading goal", 64.0, ChartRole::Series2),
    ("Project notes", 74.0, ChartRole::Series3),
];

fn week_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
        ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
    ]
}

fn radar_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("notes", "This month").with_role(ChartRole::Series1),
        ChartSeries::new("ideas", "Last month").with_role(ChartRole::Series3),
    ]
}

fn dataset_options() -> Vec<ChartDatasetOption> {
    vec![
        ChartDatasetOption::new("current", "This week"),
        ChartDatasetOption::new("updated", "Next week"),
        ChartDatasetOption::new("zero", "All zero"),
        ChartDatasetOption::new("missing", "Missing observations"),
        ChartDatasetOption::new("empty", "Empty dataset"),
    ]
}

fn dataset_status(mode: &str) -> &'static str {
    match mode {
        "updated" => "Next week loaded",
        "empty" => "No data loaded",
        "missing" => "Missing observations loaded",
        "zero" => "Zero values loaded",
        _ => "Sample data loaded",
    }
}

fn sample_points(mode: &str, source: &[(&str, f64, f64)], maximum: f64) -> Vec<ChartPoint> {
    if mode == "empty" {
        return Vec::new();
    }
    source
        .iter()
        .enumerate()
        .map(|(index, &(label, notes, ideas))| {
            let sample = |value: f64| match mode {
                "zero" => Some(0.0),
                "missing" if index % 3 == 1 => None,
                "updated" => Some(
                    (value * if index % 2 == 1 { 1.25 } else { 0.78 })
                        .round()
                        .min(maximum),
                ),
                _ => Some(value),
            };
            ChartPoint::new(label, [("notes", sample(notes)), ("ideas", sample(ideas))])
        })
        .collect()
}

fn sample_slices(mode: &str, source: &[(&str, f64, ChartRole)]) -> Vec<ChartSlice> {
    if mode == "empty" {
        return Vec::new();
    }
    source
        .iter()
        .enumerate()
        .map(|(index, &(label, value, role))| {
            let sampled = match mode {
                "zero" => Some(0.0),
                "missing" if index % 2 == 1 => None,
                "updated" => Some((value * if index % 2 == 1 { 1.3 } else { 0.7 }).round()),
                _ => Some(value),
            };
            ChartSlice {
                label: label.into(),
                value: sampled,
                role: Some(role),
            }
        })
        .collect()
}

fn format_summary_number(value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    let normalized = if rounded == 0.0 { 0.0 } else { rounded };
    if normalized.fract().abs() < 1e-9 {
        format!("{normalized:.0}")
    } else {
        format!("{normalized:.1}")
    }
}

fn observed_summary(values: &[Option<f64>], label: &str, average: bool) -> ChartSummary {
    let observed = values
        .iter()
        .copied()
        .filter_map(|value| value.filter(|v| v.is_finite()))
        .collect::<Vec<_>>();
    let total = observed.iter().sum::<f64>();
    let formatted = if observed.is_empty() {
        "—".to_string()
    } else {
        format_summary_number(if average {
            total / observed.len() as f64
        } else {
            total
        })
    };
    ChartSummary::new(label, rsx! { "{formatted}" }).with_detail(format!(
        "{} of {} source observations. Missing values are not counted.",
        observed.len(),
        values.len()
    ))
}

fn chart_appearance(value: &str) -> ChartAppearance {
    match value {
        "brief" => ChartAppearance::Brief,
        "ledger" => ChartAppearance::Ledger,
        _ => ChartAppearance::Analysis,
    }
}

fn chart_mode(config: &EmbedConfig) -> &str {
    if config.secondary.is_empty() || config.secondary == "default" {
        config.variant.as_str()
    } else {
        config.secondary.as_str()
    }
}

fn radar_chart_mode(variant: RadarChartVariant) -> &'static str {
    match variant {
        RadarChartVariant::Rounded => "rounded",
        RadarChartVariant::Grid => "grid",
        RadarChartVariant::Polygon => "polygon",
    }
}

#[component]
fn ChartDatasetToolbar(mode: String, on_change: Callback<String>) -> Element {
    let status = dataset_status(&mode);
    rsx! {
        div { class: "v-chart-example__tools",
            ChartDatasetSelect {
                value: mode,
                on_value_change: move |next| on_change.call(next),
                options: dataset_options(),
            }
            span { role: "status", "Local demonstration · {status}" }
        }
    }
}

#[component]
fn AreaChartDemo(variant: AreaChartVariant, appearance: ChartAppearance) -> Element {
    let mut dataset = use_signal(|| "current".to_string());
    let mode = dataset();
    let data = sample_points(&mode, &CHART_WEEK, f64::INFINITY);
    let notes = data
        .iter()
        .map(|point| point.finite("notes"))
        .collect::<Vec<_>>();
    let summary = observed_summary(&notes, "Notes gathered this week", false);
    rsx! {
        div { class: "v-chart-example", "data-chart-mode": variant.as_str(),
            ChartDatasetToolbar { mode, on_change: move |next| dataset.set(next) }
            AreaChart {
                data,
                series: week_series(),
                variant,
                appearance: Some(appearance),
                summary: Some(summary),
                caption: "A week of useful ideas",
                description: "Explore the trend, lead with a weekly total, or compare the plot with its exact values.",
                show_table: true,
            }
        }
    }
}

#[component]
fn BarChartDemo(variant: BarChartVariant, appearance: ChartAppearance) -> Element {
    let mut dataset = use_signal(|| "current".to_string());
    let mode = dataset();
    let data = sample_points(&mode, &CHART_WEEK, f64::INFINITY);
    let ideas = data
        .iter()
        .map(|point| point.finite("ideas"))
        .collect::<Vec<_>>();
    let summary = observed_summary(&ideas, "Ideas in the collection", false);
    rsx! {
        div { class: "v-chart-example", "data-chart-mode": variant.as_str(),
            ChartDatasetToolbar { mode, on_change: move |next| dataset.set(next) }
            BarChart {
                data,
                series: week_series(),
                variant,
                appearance: Some(appearance),
                summary: Some(summary),
                caption: "Small things, kept",
                description: "Compare collections with grouped bars, stacked contributions or a horizontal reading.",
                show_table: true,
            }
        }
    }
}

#[component]
fn LineChartDemo(variant: LineChartVariant, appearance: ChartAppearance) -> Element {
    let mut dataset = use_signal(|| "current".to_string());
    let mode = dataset();
    let data = sample_points(&mode, &CHART_WEEK, f64::INFINITY);
    let latest = data.last();
    let summary_label = latest.map_or_else(
        || "Latest observation".to_string(),
        |point| format!("Notes on {}", point.label),
    );
    let summary_value = latest
        .and_then(|point| point.finite("notes"))
        .map_or_else(|| "—".to_string(), format_summary_number);
    let summary = ChartSummary::new(summary_label, rsx! { "{summary_value}" })
        .with_detail("The final source observation, not a smoothed estimate.");
    rsx! {
        div { class: "v-chart-example", "data-chart-mode": variant.as_str(),
            ChartDatasetToolbar { mode, on_change: move |next| dataset.set(next) }
            LineChart {
                data,
                series: week_series(),
                variant,
                appearance: Some(appearance),
                summary: Some(summary),
                caption: "A rhythm taking shape",
                description: "Missing observations remain gaps. Use the ledger to compare exact values with the line.",
                show_table: true,
            }
        }
    }
}

#[component]
fn PieChartDemo(variant: PieChartVariant, appearance: ChartAppearance) -> Element {
    let mut dataset = use_signal(|| "current".to_string());
    let mode = dataset();
    let data = sample_slices(&mode, &PIE_SLICES);
    let values = data.iter().map(|slice| slice.value).collect::<Vec<_>>();
    let summary = observed_summary(&values, "Observed activity total", false);
    rsx! {
        div { class: "v-chart-example", "data-chart-mode": variant.as_str(),
            ChartDatasetToolbar { mode, on_change: move |next| dataset.set(next) }
            PieChart {
                data,
                variant,
                appearance: Some(appearance),
                summary: Some(summary),
                caption: "Room for different kinds of work",
                description: "A whole and its contributions. Keep exact amounts beside the share chart in Ledger.",
                show_table: true,
            }
        }
    }
}

#[component]
fn RadarChartDemo(variant: RadarChartVariant, appearance: ChartAppearance) -> Element {
    let mut dataset = use_signal(|| "current".to_string());
    let mode = dataset();
    let data = sample_points(&mode, &RADAR_DATA, 100.0);
    let notes = data
        .iter()
        .map(|point| point.finite("notes"))
        .collect::<Vec<_>>();
    let summary = observed_summary(&notes, "This month · observed mean", true);
    rsx! {
        div { class: "v-chart-example", "data-chart-mode": radar_chart_mode(variant),
            ChartDatasetToolbar { mode, on_change: move |next| dataset.set(next) }
            RadarChart {
                data,
                series: radar_series(),
                max: Some(100.0),
                variant,
                appearance: Some(appearance),
                summary: Some(summary),
                caption: "A little more balance",
                description: "Five measures on a shared scale of one hundred. Inspect the table when an observation is missing.",
                show_table: true,
            }
        }
    }
}

#[component]
fn RadialChartDemo(variant: RadialChartVariant, appearance: ChartAppearance) -> Element {
    let mut dataset = use_signal(|| "current".to_string());
    let mode = dataset();
    let data = sample_slices(&mode, &RADIAL_SLICES);
    let weekly_value = data
        .first()
        .and_then(|slice| slice.value)
        .filter(|value| value.is_finite())
        .map_or_else(
            || "—".to_string(),
            |value| format!("{}%", format_summary_number(value)),
        );
    let summary = ChartSummary::new("Weekly review", rsx! { "{weekly_value}" })
        .with_detail("This goal has its own target of 100. Other rings are independent goals.");
    rsx! {
        div { class: "v-chart-example", "data-chart-mode": variant.as_str(),
            ChartDatasetToolbar { mode, on_change: move |next| dataset.set(next) }
            RadialChart {
                data,
                max: 100.0,
                variant,
                appearance: Some(appearance),
                summary: Some(summary),
                caption: "Progress with room to grow",
                description: "Three independent goals, each measured against one hundred; their percentages must not be added.",
                show_table: true,
            }
        }
    }
}

#[component]
fn PatternBackgroundDemo(pattern: PatternBackgroundVariant, compact: bool) -> Element {
    let mut spacing = use_signal(|| 24.0_f64);
    let mut strength = use_signal(|| 16.0_f64);
    let mut notes = use_signal(|| 0_u32);
    let disabled = pattern == PatternBackgroundVariant::None;
    let spacing_value = spacing();
    let strength_value = strength();
    let note_count = notes();
    let note_word = if note_count == 1 { "note" } else { "notes" };
    let min_height = if compact { "220px" } else { "280px" };
    let spacing_id = "pattern-background-spacing";
    let strength_id = "pattern-background-strength";

    rsx! {
        div { style: "display:grid;gap:24px;width:100%;min-width:0",
            div {
                aria_label: "Pattern sample",
                style: "position:relative;isolation:isolate;overflow:hidden;min-height:{min_height};display:grid;align-content:center;padding:clamp(20px, 5vw, 36px);border:1px solid var(--v-border);border-radius:var(--r-card-sm);background:var(--v-paper)",
                PatternBackground {
                    variant: pattern,
                    spacing: spacing_value,
                    opacity: strength_value / 100.0,
                }
                div { style: "position:relative;z-index:1;display:grid;justify-items:start;gap:12px;max-width:360px;min-width:0",
                    ariadyne_ui::ui::Title { style: "margin:0", "A quieter canvas." }
                    if !compact {
                        BodySecondary { style: "margin:0;color:var(--v-text-2)",
                            "Just enough texture to frame your work. The content stays in focus."
                        }
                    }
                    Button { size: ButtonSize::Sm, onclick: move |_| notes += 1,
                        Icon { icon: icons::PLUS, size: IconSize::Sm }
                        "Add a note"
                    }
                    ariadyne_ui::ui::Meta {
                        role: "status",
                        aria_live: "polite",
                        style: "display:block;min-height:20px;color:var(--v-text-2)",
                        "{note_count} {note_word} added."
                    }
                }
            }
            if !compact {
                SliderWrapper { style: "max-width:360px;width:100%",
                    SliderRow {
                        Label { id: spacing_id, "Pattern spacing" }
                        SliderOutput { "{spacing_value:.0} px" }
                    }
                    Slider {
                        aria_labelledby: spacing_id,
                        value: vec![spacing_value],
                        range: SliderRange::new(8.0, 80.0).with_step(4.0),
                        disabled,
                        on_value_change: move |values: Vec<f64>| {
                            if let Some(&value) = values.first() {
                                spacing.set(value);
                            }
                        },
                    }
                }
                SliderWrapper { style: "max-width:360px;width:100%",
                    SliderRow {
                        Label { id: strength_id, "Pattern strength" }
                        SliderOutput { "{strength_value:.0}%" }
                    }
                    Slider {
                        aria_labelledby: strength_id,
                        value: vec![strength_value],
                        range: SliderRange::new(0.0, 40.0).with_step(1.0),
                        disabled,
                        on_value_change: move |values: Vec<f64>| {
                            if let Some(&value) = values.first() {
                                strength.set(value);
                            }
                        },
                    }
                }
            }
        }
    }
}

fn botanical_custom_theme() -> ThemeSpec {
    let parsed = (|| -> Result<ThemeSpec, ColorParseError> {
        let accents = ThemeAccents {
            pink: Rgb::parse_hex("#c9899b")?,
            olive: Rgb::parse_hex("#7ea36d")?,
            blue: Rgb::parse_hex("#6a98a8")?,
            yellow: Rgb::parse_hex("#d8b96a")?,
        };
        Ok(ThemeSpec {
            id: "botanical-custom".to_string(),
            name: "Botanical (custom)".to_string(),
            description: "Custom Rust ThemeSpec built with checked Rgb::parse_hex".to_string(),
            attribution: Some("Local custom example theme".to_string()),
            light: ThemeVariant {
                id: "botanical-custom-light".to_string(),
                name: "Botanical Light".to_string(),
                mode: ThemeMode::Light,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#f3f7f2")?,
                    paper: Rgb::parse_hex("#ffffff")?,
                    inset: Rgb::parse_hex("#e1ebe0")?,
                },
                foreground_seed: Rgb::parse_hex("#4d5c50")?,
                ink_pole: None,
                accents,
                semantics: None,
                charts: None,
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            dark: ThemeVariant {
                id: "botanical-custom-dark".to_string(),
                name: "Botanical Dark".to_string(),
                mode: ThemeMode::Dark,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#131b15")?,
                    paper: Rgb::parse_hex("#1c271f")?,
                    inset: Rgb::parse_hex("#26352a")?,
                },
                foreground_seed: Rgb::parse_hex("#99ad9c")?,
                ink_pole: None,
                accents,
                semantics: None,
                charts: None,
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            extra_variants: Vec::new(),
        })
    })();
    parsed.unwrap_or_else(|_| grove_theme())
}

#[cfg(target_arch = "wasm32")]
struct PlotWidthObserver(
    web_sys::ResizeObserver,
    #[allow(dead_code)] wasm_bindgen::closure::Closure<dyn FnMut()>,
);

#[cfg(target_arch = "wasm32")]
impl Drop for PlotWidthObserver {
    fn drop(&mut self) {
        self.0.disconnect();
    }
}

#[cfg(target_arch = "wasm32")]
fn observe_plot_width(el: &web_sys::Element, mut width: Signal<f64>) -> Option<PlotWidthObserver> {
    use wasm_bindgen::closure::Closure;
    let node = el.clone();
    let initial = f64::from(node.client_width());
    if initial > 0.0 {
        width.set(initial);
    }
    let callback = Closure::wrap(Box::new(move || {
        let measured = f64::from(node.client_width());
        if measured > 0.0
            && let Ok(mut w) = width.try_write()
        {
            *w = measured;
        }
    }) as Box<dyn FnMut()>);
    let observer = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()).ok()?;
    observer.observe(el);
    Some(PlotWidthObserver(observer, callback))
}

#[cfg(target_arch = "wasm32")]
fn focus_point_button(host: &Signal<Option<web_sys::Element>>, index: usize) {
    if let Some(el) = host.peek().as_ref()
        && let Ok(buttons) = el.query_selector_all("button")
        && let Some(node) = buttons.item(index as u32)
        && let Ok(btn) = node.dyn_into::<web_sys::HtmlElement>()
    {
        let _ = btn.focus();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_point_button(_host: &Signal<Option<web_sys::Element>>, _index: usize) {}

#[component]
fn ChartDemo(variant: String, compact: bool) -> Element {
    let mut dataset = use_signal(|| "current".to_string());
    let mode = dataset();
    let appearance = match variant.as_str() {
        "brief" => ChartAppearance::Brief,
        "ledger" => ChartAppearance::Ledger,
        _ => ChartAppearance::Analysis,
    };

    let base_week: [(&str, f64); 5] = [
        ("Mon", 12.0),
        ("Tue", 28.0),
        ("Wed", 0.0),
        ("Thu", 36.0),
        ("Fri", 24.0),
    ];
    let data: Vec<ChartPoint> = if mode == "empty" {
        Vec::new()
    } else {
        base_week
            .iter()
            .enumerate()
            .map(|(index, &(label, minutes))| {
                let value = match mode.as_str() {
                    "zero" => Some(0.0),
                    "missing" if index == 2 => None,
                    "updated" => {
                        Some((minutes * if index % 2 == 1 { 0.85 } else { 1.15 }).min(40.0))
                    }
                    _ => Some(minutes),
                };
                ChartPoint::new(label, [("minutes", value)])
            })
            .collect()
    };

    let status = match mode.as_str() {
        "updated" => "Local demonstration · Next week loaded",
        "empty" => "Local demonstration · No data loaded",
        "missing" => "Local demonstration · Missing observations loaded",
        "zero" => "Local demonstration · Zero values loaded",
        _ => "Local demonstration · Sample data loaded",
    };

    let options = vec![
        ChartDatasetOption::new("current", "This week"),
        ChartDatasetOption::new("updated", "Next week"),
        ChartDatasetOption::new("zero", "All zero"),
        ChartDatasetOption::new("missing", "Missing observations"),
        ChartDatasetOption::new("empty", "Empty dataset"),
    ];

    let plot = use_callback(move |plot: ChartPlotState| {
        let plot_h = plot.bottom - plot.top;
        let plot_w = plot.right - plot.left;
        let count = plot.data.len().max(1) as f64;
        let cell = plot_w / count;
        let series_fill = chart_role_var(plot.series.first().and_then(|s| s.role), 1);
        rsx! {
            g { class: "v-chart-grid", "aria-hidden": "true",
                for tick in [0.0_f64, 20.0, 40.0] {
                    {
                        let y = plot.bottom - (tick / 40.0) * plot_h;
                        rsx! {
                            g { key: "{tick}",
                                line { x1: "{plot.left}", x2: "{plot.right}", y1: "{y}", y2: "{y}" }
                                text {
                                    x: "{plot.left - 8.0}",
                                    y: "{y + 4.0}",
                                    "text-anchor": "end",
                                    "{tick:.0}"
                                }
                            }
                        }
                    }
                }
            }
            for (index, point) in plot.data.iter().enumerate() {
                {
                    let x = plot.left + cell * index as f64;
                    let val = point.finite("minutes");
                    let bar_h = val.map_or(0.0, |v| (v.clamp(0.0, 40.0) / 40.0) * plot_h);
                    let opacity = if plot.active.is_none() || plot.active == Some(index) {
                        "1"
                    } else {
                        "0.35"
                    };
                    rsx! {
                        g { key: "{point.label}",
                            if val.is_some() {
                                rect {
                                    "data-slot": "chart-mark",
                                    x: "{x + cell * 0.2}",
                                    y: "{plot.bottom - bar_h}",
                                    width: "{cell * 0.6}",
                                    height: "{bar_h}",
                                    rx: "3",
                                    fill: "{series_fill}",
                                    opacity: "{opacity}",
                                }
                            }
                            text {
                                class: "v-chart-note",
                                x: "{x + cell / 2.0}",
                                y: "{plot.bottom + 22.0}",
                                "text-anchor": "middle",
                                "{point.label}"
                            }
                        }
                    }
                }
            }
        }
    });

    rsx! {
        div { class: "v-chart-example",
            if !compact {
                div { class: "v-chart-example__tools",
                    ChartDatasetSelect {
                        value: mode,
                        on_value_change: move |next| dataset.set(next),
                        options,
                    }
                    span { role: "status", "{status}" }
                }
            }
            div { class: "v-chart-introduction",
                if !compact {
                    ol { class: "v-chart-anatomy", aria_label: "Chart composition",
                        li {
                            span { "01" }
                            strong { "A frame with a purpose" }
                            p { "Start with a title, units and an honest scale." }
                        }
                        li {
                            span { "02" }
                            strong { "A plot you can inspect" }
                            p { "Toggle the legend; focus the plot and use the arrow keys." }
                        }
                        li {
                            span { "03" }
                            strong { "The values behind it" }
                            p { "Open the data table. Wednesday is a real zero." }
                        }
                    }
                }
                ChartFrame {
                    data,
                    series: vec![
                        ChartSeries::new("minutes", "Focus minutes").with_role(ChartRole::Series2),
                    ],
                    caption: "Focus minutes by weekday",
                    description: Some(
                        "One complete composition: frame, legend, plot, inspector and accessible data."
                            .to_string(),
                    ),
                    appearance: Some(appearance),
                    plot,
                }
            }
        }
    }
}

#[component]
fn ChartTooltipDemo(presentation: ChartTooltipPresentation) -> Element {
    let mut active = use_signal(|| None::<usize>);
    let mut focused = use_signal(|| None::<usize>);
    let width = use_signal(|| 320.0_f64);
    let mut host_el = use_signal(|| None::<web_sys::Element>);
    #[cfg(target_arch = "wasm32")]
    let mut width_observer = use_hook(|| CopyValue::new(None::<PlotWidthObserver>));
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        width_observer.set(None);
    });

    let moments: [(&str, Option<f64>, Option<f64>); 3] = [
        ("Morning", Some(12.0), Some(8.0)),
        ("Afternoon", Some(18.0), Some(14.0)),
        ("Evening", Some(8.0), None),
    ];
    let tooltip_id = "v-chart-tooltip-demo-tip".to_string();
    let active_idx = active();
    let plot_width = width();
    let active_data = active_idx.map(|index| {
        let (label, notes, ideas) = moments[index];
        ChartTooltipData::new(
            label,
            vec![
                ChartTooltipItem::new("Notes kept", notes).with_role(ChartRole::Series1),
                ChartTooltipItem::new("Ideas explored", ideas).with_role(ChartRole::Series2),
            ],
        )
    });
    let active_x = active_idx.map_or(30.0, |index| (plot_width * (index as f64 + 0.5)) / 3.0);
    let series1_stroke = ChartRole::Series1.css_var();
    let series2_stroke = ChartRole::Series2.css_var();

    rsx! {
        section { class: "v-chart-tooltip-example", aria_label: "Chart tooltip example",
            h3 { "Details that stay with the data." }
            p {
                "Focus or hover a moment. Left and right move between moments; Escape closes the detail. Evening includes a missing observation."
            }
            div {
                class: "v-chart-tooltip-example__plot",
                onmounted: move |event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(el) = event.data().downcast::<web_sys::Element>() {
                        width_observer.set(observe_plot_width(el, width));
                        host_el.set(Some(el.clone()));
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = (&event, &mut host_el, &width);
                    }
                },
                onpointerleave: move |_| {
                    if focused.peek().is_none() {
                        active.set(None);
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    let next = match event.key() {
                        Key::Escape => {
                            active.set(None);
                            return;
                        }
                        Key::Home => 0,
                        Key::End => 2,
                        Key::ArrowLeft => active.peek().unwrap_or(0).saturating_sub(1),
                        Key::ArrowRight => (active.peek().unwrap_or(0) + 1).min(2),
                        _ => return,
                    };
                    event.prevent_default();
                    focused.set(Some(next));
                    active.set(Some(next));
                    focus_point_button(&host_el, next);
                },
                div { class: "v-chart-tooltip-example__points",
                    for (index, &(label, _, _)) in moments.iter().enumerate() {
                        span {
                            key: "{label}",
                            style: "display:inline-flex",
                            onpointerenter: move |_| active.set(Some(index)),
                            onfocusin: move |_| {
                                focused.set(Some(index));
                                active.set(Some(index));
                            },
                            onfocusout: move |_| {
                                if *focused.peek() == Some(index) {
                                    focused.set(None);
                                    active.set(None);
                                }
                            },
                            Button {
                                variant: ButtonVariant::Ghost,
                                "data-morph": "none",
                                "data-flow": "off",
                                "data-stable-hit": "",
                                aria_describedby: (active_idx == Some(index)).then(|| tooltip_id.clone()),
                                onclick: move |_| active.set(Some(index)),
                                "{label}"
                            }
                        }
                    }
                }
                div { class: "v-chart-tooltip-example__guide", aria_hidden: "true",
                    svg { view_box: "0 0 400 100", preserve_aspect_ratio: "none",
                        path {
                            d: "M10 66L200 12L390 84",
                            fill: "none",
                            stroke: "{series1_stroke}",
                            stroke_width: "3",
                        }
                        path {
                            d: "M10 85L200 42",
                            fill: "none",
                            stroke: "{series2_stroke}",
                            stroke_width: "3",
                        }
                    }
                }
                ChartTooltip {
                    id: Some(tooltip_id),
                    presentation,
                    active: active_data,
                    position: PlotPoint { x: active_x, y: 74.0 },
                    bounds: ChartTooltipBounds { width: plot_width, height: 280.0 },
                }
            }
            p {
                "Compare keeps series order. Summary adds the known subtotal. Ranked orders observations by value without changing their colours."
            }
        }
    }
}

pub(super) fn render(name: &str, config: &EmbedConfig, _compact: bool) -> Element {
    let wide = matches!(
        name,
        "adjuster"
            | "ambient-background"
            | "appearance"
            | "area-chart"
            | "bar-chart"
            | "chart"
            | "chart-tooltip"
            | "code-block"
            | "depth-background"
            | "line-chart"
            | "particle-text"
            | "pattern-background"
            | "pie-chart"
            | "radar-chart"
            | "radial-chart"
            | "semantic-bloom"
            | "text-ribbon"
    );
    let max_width = if matches!(
        name,
        "area-chart"
            | "bar-chart"
            | "line-chart"
            | "pie-chart"
            | "radar-chart"
            | "radial-chart"
            | "chart"
            | "semantic-bloom"
            | "code-block"
            | "article-headings"
            | "caret-swap"
            | "falling-text"
            | "float-layer"
            | "particle-text"
            | "scroll-reveal"
            | "typography-vortex"
            | "variable-proximity"
            | "warp-text"
            | "word-stream"
            | "writing-caret"
            | "zoom-words"
    ) {
        "100%"
    } else if name == "text-ribbon" {
        "720px"
    } else {
        "680px"
    };
    let class = if wide {
        "embed-demo embed-demo--wide"
    } else {
        "embed-demo"
    };
    rsx! {
        div {
            class: "{class}",
            style: "max-width:{max_width}",
            Demo { key: "{name}-{config.revision}", name: name.to_owned(), config: config.clone() }
        }
    }
}

// The parent keys each demo by slug so its hooks stay in a fixed order.
#[component]
fn Demo(name: String, config: EmbedConfig) -> Element {
    match name.as_str() {
        "adjuster" => {
            let open = config.appearance != "closed";
            rsx! {
                Adjuster { key: "{config.appearance}", default_open: open }
            }
        }
        "ambient-background" => {
            let variant = ambient_background_variant(&config.variant);
            let mut paused = use_signal(|| false);

            rsx! {
                div { class: "embed-field-frame",
                    AmbientBackground { variant, paused: paused(), style: "min-height:220px;display:grid;place-items:center", strong { "Reading room" } }
                }
                div { class: "embed-actions",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                }
            }
        }
        "appearance" => rsx! { AppearanceShowcase {} },
        "area-chart" => {
            let variant = area_chart_variant(chart_mode(&config));
            let appearance = chart_appearance(&config.variant);

            rsx! {
                AreaChartDemo { variant, appearance }
            }
        }
        "article-headings" => {
            let size = reference_text_size(&config.size);
            let deliberate = config.variant == "deliberate";
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                ArticleHeadings {
                    heading_level: 3,
                    items: vec![
                        ArticleHeadingItem {
                            id: "context".into(), title: "Ideas need a place to return to".into(),
                            meta: Some("Product notes · 6 min read".into()), href: None,
                        },
                        ArticleHeadingItem {
                            id: "finish".into(), title: "Small promises, carefully kept".into(),
                            meta: Some("Field guide · 8 min read".into()), href: None,
                        },
                    ],
                    duration: if deliberate { 1200.0 } else { 650.0 },
                    stagger: if deliberate { 220.0 } else { 140.0 },
                    scramble_length: if deliberate { 7.0 } else { 12.0 },
                    tail_chance: if deliberate { 0.06 } else { 0.16 },
                    size, paused: paused(), replay_key: replay(),
                }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        "bar-chart" => {
            let variant = bar_chart_variant(chart_mode(&config));
            let appearance = chart_appearance(&config.variant);

            rsx! {
                BarChartDemo { variant, appearance }
            }
        }
        "caret-swap" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                CaretSwap {
                    from_text: "Another open tab?",
                    to_text: if config.variant == "memory" { "A place to remember." } else { "A little room to think." },
                    size, paused: paused(), replay_key: replay(),
                }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        "chart" => {
            rsx! {
                ChartDemo { variant: config.variant.clone(), compact: config.compact }
            }
        }
        "chart-tooltip" => {
            let presentation = chart_tooltip_presentation(&config.variant);
            rsx! {
                ChartTooltipDemo { presentation }
            }
        }
        "code-block" => {
            let variant = code_block_variant(&config.variant);
            let appearance = config.appearance != "scroll";
            let (code, language) = if variant == CodeBlockVariant::Terminal {
                (
                    "cargo test --workspace --locked --no-fail-fast --all-targets --features full -- --show-output",
                    "sh",
                )
            } else {
                (
                    r#"let titles = notes.iter().filter(|note| note.is_published()).map(|note| note.title.as_str()).collect::<Vec<_>>();"#,
                    "rust",
                )
            };
            rsx! {
                CodeBlock { variant, code, language, wrap: appearance }
            }
        }
        "depth-background" => {
            let variant = depth_background_variant(&config.variant);
            rsx! {
                div { class: "embed-field-frame", style: "display:grid;place-items:center;min-height:220px",
                    DepthBackground { variant: variant }
                    span { style: "position:relative;background:var(--v-paper);padding:var(--s-2) var(--s-4);border-radius:var(--r-pill);border:1px solid var(--v-border)", "Field journal" }
                }
            }
        }
        "falling-text" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                FallingText {
                    text: "Let the rigid ways of working fall away.",
                    gravity: if config.variant == "gentle" { 500.0 } else { 1200.0 },
                    size, paused: paused(), replay_key: replay(),
                }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        "float-layer" => {
            let still = config.appearance == "still";
            let moving = config.appearance == "moving";

            rsx! {
                div { style: "display:grid;place-items:center;min-height:310px;padding:40px;width:100%;box-sizing:border-box",
                    FloatLayer { depth: if still { 0.0 } else { 80.0 }, drift: if moving { 9.0 } else { 0.0 },
                        Card { variant: CardVariant::Pink, style: "width:min(100%,260px)",
                            CardContent {
                                Shape { name: ShapeName::CloverSoft, style: "--c:var(--v-on-accent);width:56px;height:56px" }
                                CardTitle { "A different plane." }
                                p { "Scroll to feel the depth. The card keeps its own hover response." }
                            }
                        }
                    }
                }
            }
        }
        "line-chart" => {
            let variant = line_chart_variant(chart_mode(&config));
            let appearance = chart_appearance(&config.variant);

            rsx! {
                LineChartDemo { variant, appearance }
            }
        }
        "particle-text" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                ParticleText {
                    text: "Made of ideas",
                    density: if config.variant == "fine" { 3.0 } else { 5.0 },
                    particle_size: if config.variant == "fine" { 1.0 } else { 1.7 },
                    size, paused: paused(), replay_key: replay(),
                }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        "pattern-background" => {
            let pattern = pattern_background_variant(&config.variant);
            rsx! {
                PatternBackgroundDemo { pattern, compact: config.compact }
            }
        }
        "pie-chart" => {
            let variant = pie_chart_variant(chart_mode(&config));
            let appearance = chart_appearance(&config.variant);

            rsx! {
                PieChartDemo { variant, appearance }
            }
        }
        "radar-chart" => {
            let variant = radar_chart_variant(chart_mode(&config));
            let appearance = chart_appearance(&config.variant);

            rsx! {
                RadarChartDemo { variant, appearance }
            }
        }
        "radial-chart" => {
            let variant = radial_chart_variant(chart_mode(&config));
            let appearance = chart_appearance(&config.variant);

            rsx! {
                RadialChartDemo { variant, appearance }
            }
        }
        "scroll-reveal" => {
            let size = reference_text_size(&config.size);
            rsx! { ScrollRevealDemo { size } }
        }
        "semantic-bloom" => {
            let tone = semantic_bloom_tone(&config.tone);
            let mut word = use_signal(|| "Ariadyne".to_string());
            let mut paused = use_signal(|| false);

            rsx! {
                Input { aria_label: "Wordmark", maxlength: 24, value: word, oninput: move |e: FormEvent| word.set(e.value()) }
                SemanticBloom { text: word(), tone, paused: paused() }
                div { class: "embed-actions",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                }
            }
        }
        "text-reveal" => {
            let mut replay = use_signal(|| 0u64);

            rsx! {
                div { style: "display:grid;gap:24px;max-width:560px",
                    Meta { "A thought finding its form" }
                    TextReveal {
                        as_tag: TextRevealAs::H2, text: "Good things take shape.",
                        variant: text_reveal_variant(&config.variant), split: text_reveal_split(&config.appearance), duration: 800.0, replay_key: replay(),
                        style: "font:500 clamp(36px,8vw,64px)/1.15 var(--font-display);letter-spacing:-.03em;margin:0",
                    }
                    BodySecondary { "A gentle reveal with readable text, natural wrapping and a still state whenever you need it." }
                    Button { style: "justify-self:start", onclick: move |_| replay += 1, "Replay" }
                }
            }
        }
        "text-ribbon" => {
            let variant = text_ribbon_shape(&config.variant);
            let tone = text_ribbon_tone(&config.tone);
            let mut paused = use_signal(|| false);

            rsx! {
                TextRibbon { text: "A little room for wonder", guide: true, draggable: true, shape: variant, tone, paused: paused() }
                div { class: "embed-actions",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                }
            }
        }
        "typography-vortex" => {
            let size = reference_text_size(&config.size);
            let mut pulse = use_signal(|| 0u64);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                TypographyVortex {
                    key: "{replay}",
                    text: "Ideas find their orbit",
                    rings: if config.variant == "focused" { 4.0 } else { 8.0 },
                    size, paused: paused(), pulse: pulse(),
                }
                Button { variant: ButtonVariant::Secondary, size: ButtonSize::Sm, onclick: move |_| pulse += 1, "Gather rings" }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        "variable-proximity" => {
            let size = reference_text_size(&config.size);
            let variant = variable_proximity_variant(&config.variant);
            let mut paused = use_signal(|| false);

            rsx! {
                VariableProximity {
                    text: if config.variant == "pressure" { "Give ideas room" } else { "Closer feels different" }, variant,
                    size, paused: paused(),
                }
                div { class: "embed-actions",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                }
            }
        }
        "warp-text" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                WarpText {
                    key: "{replay}",
                    text: "A little less rigid.",
                    strength: if config.variant == "gentle" { 7.0 } else { 20.0 },
                    size, paused: paused(),
                }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        "word-relay" => {
            let mut index = use_signal(|| 0usize);
            let mut auto = use_signal(|| false);

            rsx! {
                div { style: "display:grid;gap:24px;width:100%;max-width:600px",
                    Meta { "Words with a little room to move" }
                    h2 { style: "font:500 clamp(32px,7vw,48px)/1.45 var(--font-display);margin:0;letter-spacing:-.025em",
                        "Make "
                        WordRelay {
                            words: vec!["room to think".into(), "a little wonder".into(), "space to grow".into()],
                            index: Some(index()), on_index_change: move |i| index.set(i), auto: auto(),
                            split: word_relay_split(&config.appearance), tone: word_relay_tone(&config.tone),
                        }
                        "."
                    }
                    BodySecondary { "Each phrase settles into the same space. Hover to hold a thought, or move at your own pace." }
                    div { class: "embed-actions",
                        Button { variant: ButtonVariant::Secondary, onclick: move |_| index.with_mut(|i| *i = (*i + 2) % 3), "Previous" }
                        Button { onclick: move |_| index.with_mut(|i| *i = (*i + 1) % 3), "Next thought" }
                        Button { variant: ButtonVariant::Ghost, onclick: move |_| index.set(0), "Reset" }
                        Switch { checked: auto, on_checked_change: move |next| auto.set(next), aria_label: "Cycle automatically" }
                        "Cycle automatically"
                    }
                }
            }
        }
        "word-stream" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                WordStream {
                    text: "One clear thought | room to explore | work that feels yours",
                    drift: if config.variant == "calm" { 3.0 } else { 12.0 },
                    word_gap: if config.variant == "calm" { 400.0 } else { 250.0 },
                    size, paused: paused(), replay_key: replay(),
                }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        "writing-caret" => {
            let mut replay = use_signal(|| 0u64);
            let mut active = use_signal(|| false);
            let brief = config.appearance != "extended";

            rsx! {
                p { style: "margin:0;padding:24px;border-radius:24px;background:var(--v-beige);font:400 clamp(22px,4vw,32px)/1.4 var(--font-display);width:100%;box-sizing:border-box",
                    "A thoughtful beginning"
                    WritingCaret { active: active(), replay_key: replay(), blink_count: if brief { 2.0 } else { 5.0 }, style: "margin-inline-start:.14em" }
                }
                div { class: "embed-actions",
                    Button { onclick: move |_| { active.set(true); replay += 1; }, "Replay" }
                    Button { variant: ButtonVariant::Secondary, aria_pressed: if active() { "false" } else { "true" },
                        onclick: move |_| active.set(false), "Keep it still"
                    }
                }
                p { role: "status", class: "embed-status",
                    if active() { "A brief writing cue · replay {replay}" } else { "A still writing mark" }
                }
            }
        }
        "zoom-words" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                ZoomWords {
                    text: "Small steps make room",
                    zoom: if config.variant == "wide" { 1.15 } else { 1.7 },
                    size, paused: paused(), replay_key: replay(),
                }
                div { class: "embed-actions",
                    Button {
                        variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        aria_pressed: if paused() { "true" } else { "false" },
                        onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" }
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        onclick: move |_| { paused.set(false); replay += 1; }, "Replay"
                    }
                }
            }
        }
        _ => rsx! {},
    }
}

#[component]
fn AppearanceShowcase() -> Element {
    let mut settings = use_signal(ThemePreferences::default);
    let mut outer_theme_id = use_signal(|| Some("paper".to_string()));
    let mut outer_mode = use_signal(|| None::<ThemeMode>);
    let mut inner_theme_id = use_signal(|| Some("tide".to_string()));
    let mut inner_custom_theme = use_signal(|| None::<ThemeSpec>);
    let mut inner_density = use_signal(|| Some(Density::Standard));
    let mut inner_motion = use_signal(|| Some(MotionPolicy::Inherit));
    let parent_ctx = use_theme();

    let scope_data = vec![
        ChartPoint::new("Q1", [("a", Some(18.0)), ("b", Some(12.0))]),
        ChartPoint::new("Q2", [("a", Some(26.0)), ("b", Some(20.0))]),
        ChartPoint::new("Q3", [("a", Some(22.0)), ("b", Some(28.0))]),
    ];
    let scope_series = vec![
        ChartSeries::new("a", "Series A").with_role(ChartRole::Series1),
        ChartSeries::new("b", "Series B").with_role(ChartRole::Series2),
    ];

    rsx! {
        div {
            "data-testid": "theme-scope-showcase",
            style: "display:grid;gap:var(--s-4);width:100%;box-sizing:border-box",
            AppearanceControls {
                style: "width:100%;max-width:420px;margin-inline:auto",
                value: Some(settings()),
                on_value_change: move |next| settings.set(next),
            }
            ThemeScope {
                "data-testid": "scope-outer",
                theme_id: outer_theme_id,
                mode: outer_mode,
                style: "display:grid;gap:var(--s-3);padding:var(--s-4);border-radius:var(--r-card);background:var(--v-canvas);border:1px solid var(--v-border);color:var(--v-text)",
                div {
                    style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center",
                    Button {
                        "data-testid": "outer-paper",
                        size: ButtonSize::Sm,
                        variant: if outer_theme_id().as_deref() == Some("paper") { ButtonVariant::Accent } else { ButtonVariant::Outline },
                        onclick: move |_| outer_theme_id.set(Some("paper".to_string())),
                        "Paper"
                    }
                    Button {
                        "data-testid": "outer-rose-pine",
                        size: ButtonSize::Sm,
                        variant: if outer_theme_id().as_deref() == Some("rose-pine") { ButtonVariant::Accent } else { ButtonVariant::Outline },
                        onclick: move |_| outer_theme_id.set(Some("rose-pine".to_string())),
                        "Rosé Pine"
                    }
                    Button {
                        "data-testid": "outer-mode-toggle",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| {
                            let base = parent_ctx
                                .map(|ctx| *ctx.mode.peek())
                                .unwrap_or(ThemeMode::Light);
                            let current = outer_mode.peek().unwrap_or(base);
                            outer_mode.set(Some(current.toggled()));
                        },
                        "Toggle outer mode"
                    }
                }
                div {
                    "data-testid": "outer-surface-sample",
                    style: "padding:var(--s-3);border-radius:var(--r-md);background:var(--v-canvas);border:1px solid var(--v-border);color:var(--v-text)",
                    "Outer scope surface"
                }
                ThemeScope {
                    "data-testid": "scope-inner",
                    theme: inner_custom_theme,
                    theme_id: inner_theme_id,
                    density: inner_density,
                    motion: inner_motion,
                    style: "display:grid;gap:var(--s-3);padding:var(--s-4);border-radius:var(--r-card);background:var(--v-paper);border:1px solid var(--v-border);color:var(--v-text)",
                    div {
                        style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center",
                        Button {
                            "data-testid": "inner-tide",
                            size: ButtonSize::Sm,
                            variant: if inner_custom_theme().is_none() && inner_theme_id().as_deref() == Some("tide") { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            onclick: move |_| {
                                inner_custom_theme.set(None);
                                inner_theme_id.set(Some("tide".to_string()));
                            },
                            "Tide"
                        }
                        Button {
                            "data-testid": "inner-custom",
                            size: ButtonSize::Sm,
                            variant: if inner_custom_theme().is_some() { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            onclick: move |_| {
                                inner_custom_theme.set(Some(botanical_custom_theme()));
                                inner_theme_id.set(None);
                            },
                            "Botanical (custom)"
                        }
                        Button {
                            "data-testid": "inner-rose-pine-moon",
                            size: ButtonSize::Sm,
                            variant: if inner_custom_theme().is_none() && inner_theme_id().as_deref() == Some("rose-pine-moon") { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            onclick: move |_| {
                                inner_custom_theme.set(None);
                                inner_theme_id.set(Some("rose-pine-moon".to_string()));
                            },
                            "Rosé Pine Moon"
                        }
                        Button {
                            "data-testid": "inner-density-standard",
                            size: ButtonSize::Sm,
                            variant: if inner_density() != Some(Density::Compact) { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            onclick: move |_| inner_density.set(Some(Density::Standard)),
                            "Standard"
                        }
                        Button {
                            "data-testid": "inner-density-compact",
                            size: ButtonSize::Sm,
                            variant: if inner_density() == Some(Density::Compact) { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            onclick: move |_| inner_density.set(Some(Density::Compact)),
                            "Compact"
                        }
                        Button {
                            "data-testid": "inner-motion-inherit",
                            size: ButtonSize::Sm,
                            variant: if inner_motion() != Some(MotionPolicy::Reduced) { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            onclick: move |_| inner_motion.set(Some(MotionPolicy::Inherit)),
                            "Motion: Inherit"
                        }
                        Button {
                            "data-testid": "inner-motion-reduced",
                            size: ButtonSize::Sm,
                            variant: if inner_motion() == Some(MotionPolicy::Reduced) { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            onclick: move |_| inner_motion.set(Some(MotionPolicy::Reduced)),
                            "Motion: Reduced"
                        }
                    }
                    div {
                        style: "display:flex;flex-wrap:wrap;gap:var(--s-3);align-items:center",
                        Input {
                            id: "scope-retained-input",
                            "data-testid": "scope-retained-input",
                            aria_label: "Draft note",
                            placeholder: "Type a draft note...",
                        }
                        Popover {
                            PopoverTrigger {
                                "data-testid": "scope-popover-trigger",
                                "Scope popover"
                            }
                            PopoverContent {
                                "data-testid": "scope-popover-content",
                                "Popover inherits inner scope"
                            }
                        }
                    }
                    BarChart {
                        "data-testid": "scope-chart",
                        show_table: false,
                        caption: "Scope series",
                        data: scope_data,
                        series: scope_series,
                    }
                }
            }
            p {
                style: "font-size:var(--fs-meta);color:var(--v-text-2);margin:0",
                "{ROSE_PINE_ATTRIBUTION}"
            }
            div {
                "data-testid": "nested-mode-isolation",
                style: "display:grid;gap:var(--s-3);padding:var(--s-3);border-radius:var(--r-card);border:1px solid var(--v-border);background:var(--v-paper)",
                ThemeScope {
                    "data-testid": "ref-light-scope",
                    theme_id: Some("paper".to_string()),
                    mode: Some(ThemeMode::Light),
                    style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center;padding:var(--s-3);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text)",
                    Badge { "data-testid": "ref-badge-pink-soft", variant: BadgeVariant::PinkSoft, "Pink soft" }
                    Badge { "data-testid": "ref-badge-dashed", variant: BadgeVariant::Dashed, "Dashed" }
                    Card { "data-testid": "ref-card-cream", variant: CardVariant::Cream, "Cream card" }
                    EmptyState { "data-testid": "ref-empty-partial", variant: EmptyStateVariant::Partial, "Partial" }
                    ButtonGroup {
                        default_value: Some("a".to_string()),
                        ButtonGroupItem { "data-testid": "ref-btngroup-active", value: "a", "Active" }
                    }
                    Button { "data-testid": "ref-btn-primary", "Primary" }
                }
                ThemeScope {
                    "data-testid": "dark-outer-scope",
                    theme_id: Some("paper".to_string()),
                    mode: Some(ThemeMode::Dark),
                    style: "display:grid;gap:var(--s-2);padding:var(--s-3);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text)",
                    ThemeScope {
                        "data-testid": "light-in-dark-scope",
                        theme_id: Some("paper".to_string()),
                        mode: Some(ThemeMode::Light),
                        style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center;padding:var(--s-3);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text)",
                        Badge { "data-testid": "lid-badge-pink-soft", variant: BadgeVariant::PinkSoft, "Pink soft" }
                        Badge { "data-testid": "lid-badge-dashed", variant: BadgeVariant::Dashed, "Dashed" }
                        Card { "data-testid": "lid-card-cream", variant: CardVariant::Cream, "Cream card" }
                        EmptyState { "data-testid": "lid-empty-partial", variant: EmptyStateVariant::Partial, "Partial" }
                        ButtonGroup {
                            default_value: Some("a".to_string()),
                            ButtonGroupItem { "data-testid": "lid-btngroup-active", value: "a", "Active" }
                        }
                    }
                }
                ThemeScope {
                    "data-testid": "light-outer-scope",
                    theme_id: Some("paper".to_string()),
                    mode: Some(ThemeMode::Light),
                    style: "display:grid;gap:var(--s-2);padding:var(--s-3);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text)",
                    ThemeScope {
                        "data-testid": "dark-in-light-scope",
                        theme_id: Some("paper".to_string()),
                        mode: Some(ThemeMode::Dark),
                        style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center;padding:var(--s-3);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text)",
                        Badge { "data-testid": "dil-badge-pink-soft", variant: BadgeVariant::PinkSoft, "Pink soft" }
                        Card { "data-testid": "dil-card-cream", variant: CardVariant::Cream, "Cream card" }
                        Button { "data-testid": "dil-btn-primary", "Primary" }
                    }
                }
            }
            div {
                "data-testid": "persisted-scope-probe",
                style: "display:grid;gap:var(--s-2);padding:var(--s-3);border-radius:var(--r-card);border:1px solid var(--v-border);background:var(--v-paper)",
                ThemeScope {
                    "data-testid": "persisted-theme-scope",
                    storage: ThemeStorage::CustomKey("ariadyne-test-scope-prefs".to_string()),
                    style: "display:grid;gap:var(--s-2);padding:var(--s-3);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text)",
                    PersistedScopeReadout {}
                }
            }
        }
    }
}

#[component]
fn PersistedScopeReadout() -> Element {
    let ctx = use_theme();
    let active_theme = ctx
        .map(|c| (c.active_theme_id)())
        .unwrap_or_else(|| "paper".to_string());
    let active_density = ctx.map(|c| (c.density)().as_str()).unwrap_or("standard");
    let active_motion = ctx.map(|c| (c.motion)().as_str()).unwrap_or("inherit");
    rsx! {
        div {
            "data-testid": "persisted-scope-readout",
            style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center",
            Badge { "data-testid": "persisted-badge-theme", size: BadgeSize::Sm, "theme: {active_theme}" }
            Badge { "data-testid": "persisted-badge-density", size: BadgeSize::Sm, "density: {active_density}" }
            Badge { "data-testid": "persisted-badge-motion", size: BadgeSize::Sm, "motion: {active_motion}" }
        }
    }
}

#[component]
fn ScrollRevealDemo(size: ReferenceTextSize) -> Element {
    let mut manual = use_signal(|| false);
    let mut progress = use_signal(|| 0.5_f64);
    let mut target = use_signal(|| None::<web_sys::HtmlElement>);
    let pct = format!("{:.0}", progress() * 100.0);

    rsx! {
        div { style: "display:flex;flex-direction:column;align-items:center;gap:var(--s-4);width:100%;min-width:0;box-sizing:border-box;",
            if manual() {
                ScrollReveal {
                    text: "Make room for meaningful work. Let the small things find their place.",
                    size, progress: Some(progress()),
                }
                label { style: "display:grid;width:100%;gap:8px",
                    "Reveal progress ({pct}%)"
                    input {
                        r#type: "range", min: "0", max: "1", step: "0.01",
                        value: "{progress}", style: "width:100%;min-height:28px",
                        oninput: move |event| {
                            if let Ok(value) = event.value().parse::<f64>() {
                                progress.set(value);
                            }
                        }
                    }
                }
            }
            div {
                hidden: manual(), role: "region", tabindex: "0", aria_label: "Scrollable reveal demo",
                style: "overflow-y:auto;height:320px;width:100%;border-radius:var(--r-card)",
                onmounted: move |event: MountedEvent| {
                    let el = event
                        .data()
                        .downcast::<web_sys::Element>()
                        .cloned()
                        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
                    target.set(el);
                },
                div { style: "min-height:160px;display:grid;place-items:center", "A thought, coming into focus ↓" }
                ScrollReveal {
                    text: "Make room for meaningful work. Let the small things find their place.",
                    size, scroll_target: target,
                }
                div { style: "min-height:280px" }
            }
            div { class: "embed-actions",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_pressed: if manual() { "true" } else { "false" },
                    onclick: move |_| manual.toggle(),
                    if manual() { "Follow scroll" } else { "Manual progress" }
                }
            }
            p { class: "embed-status", role: "status",
                if manual() { "Manual progress: {pct}%" } else { "Scroll inside the box above to reveal the phrase." }
            }
        }
    }
}
