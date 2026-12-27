use super::EmbedConfig;
use ariadyne_ui::ui::*;
use dioxus::prelude::*;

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

fn activity_series() -> (Vec<ChartPoint>, Vec<ChartSeries>) {
    let data = [
        ("Mon", 12.0, 8.0),
        ("Tue", 20.0, 6.0),
        ("Wed", 14.0, 16.0),
        ("Thu", 24.0, 10.0),
    ]
    .into_iter()
    .map(|(day, read, write)| ChartPoint::new(day, [("read", Some(read)), ("write", Some(write))]))
    .collect::<Vec<_>>();
    let series = vec![
        ChartSeries::new("read", "Reading").with_color(ChartColor::Blue),
        ChartSeries::new("write", "Writing").with_color(ChartColor::Pink),
    ];
    (data, series)
}

fn activity_slices() -> Vec<ChartSlice> {
    vec![
        ChartSlice {
            label: "Reading".into(),
            value: Some(60.0),
            color: Some(ChartColor::Blue),
        },
        ChartSlice {
            label: "Writing".into(),
            value: Some(40.0),
            color: Some(ChartColor::Pink),
        },
    ]
}

pub(super) fn render(name: &str, config: &EmbedConfig, compact: bool) -> Element {
    let width = if compact { "320px" } else { "640px" };
    rsx! {
        div {
            style: "display:grid;grid-template-columns:minmax(0,1fr);gap:12px;width:100%;min-width:0;max-width:{width};margin-inline:auto;overflow-wrap:anywhere",
            Demo { key: "{name}-{config.revision}", name: name.to_owned(), config: config.clone() }
        }
    }
}

// The parent keys each demo by slug so its hooks stay in a fixed order.
#[component]
fn Demo(name: String, config: EmbedConfig) -> Element {
    match name.as_str() {
        "adjuster" => {
            let appearance = config.appearance == "open";
            rsx! {
                Adjuster { key: "{config.appearance}", default_open: appearance }
            }
        }
        "ambient-background" => {
            let variant = ambient_background_variant(&config.variant);
            let mut paused = use_signal(|| false);

            rsx! {
                AmbientBackground { variant, paused: paused(), style: "min-height:180px", "Reading room" }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
            }
        }
        "appearance" => {
            let mut settings = use_signal(default_appearance);

            rsx! {
                AppearanceControls {
                    value: Some(settings()),
                    on_value_change: move |next| settings.set(next),
                }
            }
        }
        "area-chart" => {
            let variant = area_chart_variant(&config.variant);
            let (data, series) = activity_series();

            rsx! {
                AreaChart {
                    data, series, variant,
                    caption: "Minutes by day",
                    description: "Time spent reading and writing.", show_table: true,
                }
            }
        }
        "article-headings" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                ArticleHeadings {
                    heading_level: 3,
                    items: vec![ArticleHeadingItem {
                        id: "coast".into(), title: "Along the coast".into(),
                        meta: Some("4 min read".into()), href: None,
                    }],
                    size, paused: paused(), replay_key: replay(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        "bar-chart" => {
            let variant = bar_chart_variant(&config.variant);
            let (data, series) = activity_series();

            rsx! {
                BarChart {
                    data, series, variant,
                    caption: "Minutes by day",
                    description: "Time spent reading and writing.", show_table: true,
                }
            }
        }
        "caret-swap" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                CaretSwap {
                    from_text: "First draft", to_text: "Final copy",
                    size, paused: paused(), replay_key: replay(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        "chart" => {
            let mut pages = use_signal(|| 12u32);
            let data = vec![
                ChartDatum::new("Mon", Some(8.0)),
                ChartDatum::new("Tue", Some(16.0)),
                ChartDatum::new("Wed", Some(f64::from(pages()))),
            ];

            rsx! {
                Chart { data, caption: "Pages read this week", show_table: true }
                Button { onclick: move |_| pages += 1, "Log a page" }
            }
        }
        "chart-tooltip" => {
            let variant = chart_tooltip_presentation(&config.variant);
            let mut later = use_signal(|| false);
            let point = ChartTooltipData::new(
                if later() { "Tuesday" } else { "Monday" },
                vec![
                    ChartTooltipItem::new("Reading", Some(if later() { 20.0 } else { 12.0 }))
                        .with_color(ChartColor::Blue),
                    ChartTooltipItem::new("Writing", Some(8.0)).with_color(ChartColor::Pink),
                ],
            );

            rsx! {
                div { style: "position:relative;height:190px;max-width:260px",
                    ChartTooltip {
                        active: Some(point), presentation: variant,
                        position: PlotPoint { x: 8.0, y: 8.0 },
                        bounds: ChartTooltipBounds { width: 260.0, height: 190.0 },
                    }
                }
                Button { onclick: move |_| later.toggle(), if later() { "Show Monday" } else { "Show Tuesday" } }
            }
        }
        "code-block" => {
            let variant = code_block_variant(&config.variant);
            let appearance = config.appearance != "scroll";
            rsx! {
                CodeBlock { variant, code: "cargo test --workspace", language: "sh", wrap: appearance }
            }
        }
        "depth-background" => {
            let variant = depth_background_variant(&config.variant);
            rsx! {
                div { style: "position:relative;isolation:isolate;display:grid;place-items:center;min-height:200px;overflow:hidden",
                    DepthBackground { variant: variant }
                    span { style: "position:relative;background:var(--v-surface);padding:8px", "Field journal" }
                }
            }
        }
        "falling-text" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                FallingText {
                    text: "Ideas fall into place",
                    size, paused: paused(), replay_key: replay(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        "float-layer" => {
            let still = config.appearance == "still";

            rsx! {
                FloatLayer { depth: if still { 0.0 } else { 12.0 }, drift: if still { 0.0 } else { 4.0 },
                    p { "A note in the margin" }
                }
            }
        }
        "line-chart" => {
            let variant = line_chart_variant(&config.variant);
            let (data, series) = activity_series();

            rsx! {
                LineChart {
                    data, series, variant,
                    caption: "Minutes by day",
                    description: "Time spent reading and writing.", show_table: true,
                }
            }
        }
        "particle-text" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                ParticleText {
                    text: "Ink",
                    size, paused: paused(), replay_key: replay(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        "pattern-background" => {
            let variant = pattern_background_variant(&config.variant);
            rsx! {
                div { style: "position:relative;isolation:isolate;display:grid;place-items:center;min-height:200px;overflow:hidden",
                    PatternBackground { variant: variant }
                    span { style: "position:relative;background:var(--v-surface);padding:8px", "Field journal" }
                }
            }
        }
        "pie-chart" => {
            let variant = pie_chart_variant(&config.variant);
            let data = activity_slices();

            rsx! {
                PieChart {
                    data, variant,
                    caption: "Minutes by activity",
                    description: "Time spent reading and writing.", show_table: true,
                }
            }
        }
        "radar-chart" => {
            let variant = radar_chart_variant(&config.variant);
            let (data, series) = activity_series();

            rsx! {
                RadarChart {
                    data, series, variant,
                    caption: "Minutes by day",
                    description: "Time spent reading and writing.", show_table: true,
                }
            }
        }
        "radial-chart" => {
            let variant = radial_chart_variant(&config.variant);
            let data = activity_slices();

            rsx! {
                RadialChart {
                    data, max: 100.0, variant,
                    caption: "Minutes by activity",
                    description: "Time spent reading and writing.", show_table: true,
                }
            }
        }
        "scroll-reveal" => {
            let size = reference_text_size(&config.size);
            let mut progress = use_signal(|| 1.0);

            rsx! {
                ScrollReveal { text: "The river comes into focus", size, progress: Some(progress()) }
                label { "Reveal progress"
                    input { r#type: "range", min: "0", max: "1", step: "0.05", value: "{progress}",
                        style: "min-height:28px",
                        oninput: move |event| {
                            if let Ok(value) = event.value().parse::<f64>() { progress.set(value); }
                        },
                    }
                }
            }
        }
        "semantic-bloom" => {
            let tone = semantic_bloom_tone(&config.tone);
            let mut paused = use_signal(|| false);

            rsx! {
                SemanticBloom { text: "Bloom", tone, paused: paused() }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
            }
        }
        "text-reveal" => {
            let variant = text_reveal_variant(&config.variant);
            let appearance = text_reveal_split(&config.appearance);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                TextReveal { text: "Morning on the water", variant, split: appearance, replay_key: replay() }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        "text-ribbon" => {
            let variant = text_ribbon_shape(&config.variant);
            let tone = text_ribbon_tone(&config.tone);
            let mut paused = use_signal(|| false);

            rsx! {
                TextRibbon { text: "Around the garden", shape: variant, tone, paused: paused() }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
            }
        }
        "typography-vortex" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                TypographyVortex {
                    text: "Orbit",
                    size, paused: paused(), pulse: replay(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                Button { onclick: move |_| replay += 1, "Pulse" }
            }
        }
        "variable-proximity" => {
            let size = reference_text_size(&config.size);
            let variant = variable_proximity_variant(&config.variant);
            let mut paused = use_signal(|| false);

            rsx! {
                VariableProximity {
                    text: "Come closer", variant,
                    size, paused: paused(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
            }
        }
        "warp-text" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);

            rsx! {
                WarpText {
                    text: "Slow waves",
                    size, paused: paused(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
            }
        }
        "word-relay" => {
            let appearance = word_relay_split(&config.appearance);
            let tone = word_relay_tone(&config.tone);
            let mut paused = use_signal(|| false);

            rsx! {
                WordRelay {
                    words: vec!["Collect".to_string(), "Connect".to_string(), "Create".to_string()],
                    split: appearance, tone, auto: true, paused: paused(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
            }
        }
        "word-stream" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| true);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                WordStream {
                    text: "A note becomes a story",
                    size, paused: paused(), replay_key: replay(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        "writing-caret" => {
            let mut replay = use_signal(|| 0u64);
            let brief = config.appearance != "extended";

            rsx! {
                p { "A thought in progress" WritingCaret { replay_key: replay(), blink_count: if brief { 2.0 } else { 5.0 } } }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        "zoom-words" => {
            let size = reference_text_size(&config.size);
            let mut paused = use_signal(|| false);
            let mut replay = use_signal(|| 0u64);

            rsx! {
                ZoomWords {
                    text: "Take a closer look",
                    size, paused: paused(), replay_key: replay(),
                }
                Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                Button { onclick: move |_| replay += 1, "Replay" }
            }
        }
        _ => rsx! {},
    }
}
