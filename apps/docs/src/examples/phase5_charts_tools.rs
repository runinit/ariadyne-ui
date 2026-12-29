//! Live charts, motion studies and tools.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
pub(super) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    Some(match name {
        "adjuster" => &ComponentGuide {
            name: "adjuster",
            description: "Provides live controls for the shared motion settings and editable body profiles used across the library.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Initial state",
                options: &["open", "closed"],
            }],
            usage: &[
                "Use Adjuster to edit shared motion profiles. For a smaller settings panel, use MotionControls with show_preview. Changes affect other motion examples.",
            ],
            accessibility: &[
                "Retain labels, numeric alternatives to sliders and feedback about the current settings.",
            ],
            related: &["slider", "switch", "tabs"],
            rust_exports: &["Adjuster", "MotionControls"],
            artwork_shape: "pebble-soft",
        },
        "ambient-background" => &ComponentGuide {
            name: "ambient-background",
            description: "Adds a quiet animated composition around content, with decorative shapes kept behind a readable surface.",
            variants: &["drift", "orbit", "contour"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Place foreground content inside AmbientBackground. Give the decoration enough height and use paused to suspend motion.",
            ],
            accessibility: &[
                "Keep text on a legible surface. The decorative shapes stay out of the accessibility tree.",
            ],
            related: &["shape", "card", "adjuster"],
            rust_exports: &["AmbientBackground", "AmbientBackgroundVariant"],
            artwork_shape: "clover-soft",
        },
        "appearance" => &ComponentGuide {
            name: "appearance",
            description: "Choose a coordinated palette and adjust reading contrast with shared or local settings.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Mount AppearanceProvider once for the application and use ThemeScope to isolate nested light, dark, Rosé Pine, or custom ThemeSpec subtrees without remounting children.",
            ],
            accessibility: &[
                "Check text and control contrast in both themes. Keep the palette names and numeric contrast control visible.",
            ],
            related: &["theme-toggle", "select", "slider"],
            rust_exports: &[
                "AppearanceControls",
                "AppearanceMenu",
                "AppearanceProvider",
                "ChartRole",
                "Rgb",
                "Rgba",
                "RoleOverrides",
                "ThemePreferences",
                "ThemeScope",
                "ThemeSpec",
                "ThemeStorage",
                "ThemeVariant",
                "builtin_themes",
                "resolve_theme",
                "resolve_variant",
                "rose_pine_moon_theme",
                "rose_pine_theme",
                "use_theme",
            ],
            artwork_shape: "daisy-12",
        },
        "area-chart" => &ComponentGuide {
            name: "area-chart",
            description: "Layered area charts with shared series colors, responsive bounds and a keyboard data inspector.",
            variants: &["linear", "step", "stacked"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Choose stacked areas for cumulative totals. Match each series key to the corresponding value in every ChartPoint.",
            ],
            accessibility: &[
                "Include units in the caption and explain what the series measure. Keep the companion data table available for exact values.",
            ],
            related: &[
                "chart",
                "bar-chart",
                "line-chart",
                "pie-chart",
                "radar-chart",
                "radial-chart",
                "chart-tooltip",
            ],
            rust_exports: &["AreaChart", "AreaChartVariant"],
            artwork_shape: "aster-9",
        },
        "article-headings" => &ComponentGuide {
            name: "article-headings",
            description: "Semantic article headings resolve through a brief, grapheme-safe noise frontier.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give each item a stable ID and full title. Set heading_level from the surrounding article and supply href only for linked entries.",
            ],
            accessibility: &[
                "Keep full titles in the heading structure while decorative glyphs decode. Match the level to the page outline.",
            ],
            related: &["text-reveal", "word-relay", "writing-caret"],
            rust_exports: &["ArticleHeadings", "ArticleHeadingItem"],
            artwork_shape: "sunburst-24",
        },
        "bar-chart" => &ComponentGuide {
            name: "bar-chart",
            description: "Compare series with grouped, stacked or horizontal bars and a shared interactive tooltip.",
            variants: &["grouped", "stacked", "horizontal"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use grouped bars to compare series or stacked bars to compare totals. Horizontal bars leave more space for long labels.",
            ],
            accessibility: &[
                "Include units in the caption and explain what the series measure. Keep the companion data table available for exact values.",
            ],
            related: &[
                "chart",
                "area-chart",
                "line-chart",
                "pie-chart",
                "radar-chart",
                "radial-chart",
                "chart-tooltip",
            ],
            rust_exports: &["BarChart", "BarChartVariant"],
            artwork_shape: "cloud-3",
        },
        "caret-swap" => &ComponentGuide {
            name: "caret-swap",
            description: "A colored caret block consumes a phrase before typing its replacement in whole graphemes.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use two short phrases of comparable length. Increment replay_key to repeat the replacement.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["CaretSwap"],
            artwork_shape: "ribbon-soft",
        },
        "chart" => &ComponentGuide {
            name: "chart",
            description: "Compose an understandable chart from a frame, labelled series, inspectable plot and accessible values.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass labelled ChartDatum values for a compact plot. For custom marks, use ChartFrame with a series definition and a plot callback.",
            ],
            accessibility: &[
                "Keep the companion table or provide equivalent accessible values. Give the chart a caption with units.",
            ],
            related: &["table", "progress", "typography"],
            rust_exports: &[
                "Chart",
                "ChartAppearance",
                "ChartAxis",
                "ChartBar",
                "ChartBarVariant",
                "ChartContainer",
                "ChartDataTable",
                "ChartDatasetOption",
                "ChartDatasetSelect",
                "ChartDatum",
                "ChartFrame",
                "ChartInteraction",
                "ChartLegendMode",
                "ChartLine",
                "ChartLinePath",
                "ChartLinePathVariant",
                "ChartPlotState",
                "ChartRankedLabel",
                "ChartRankedRow",
                "ChartRankedValue",
                "ChartRing",
                "ChartRingCenter",
                "ChartRingRole",
                "ChartRingSegment",
                "ChartRole",
                "ChartSummary",
            ],
            artwork_shape: "pebble-soft",
        },
        "chart-tooltip" => &ComponentGuide {
            name: "chart-tooltip",
            description: "Compare a point, read its known subtotal or rank its series. Values update in place and keep their series colours.",
            variants: &["compare", "summary", "ranked"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use the same coordinate system for position and bounds. Supply None for missing observations and clear active when inspection ends.",
            ],
            accessibility: &[
                "Expose the values in a table or summary too. Make point selection available through keyboard controls.",
            ],
            related: &[
                "chart",
                "area-chart",
                "bar-chart",
                "line-chart",
                "pie-chart",
                "radar-chart",
                "radial-chart",
            ],
            rust_exports: &[
                "ChartTooltip",
                "ChartTooltipBounds",
                "ChartTooltipData",
                "ChartTooltipItem",
                "ChartTooltipPresentation",
            ],
            artwork_shape: "clover-soft",
        },
        "code-block" => &ComponentGuide {
            name: "code-block",
            description: "Displays a code snippet with an optional caption, language label, wrapping, and copy feedback.",
            variants: &["code", "terminal"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Long lines",
                options: &["wrap", "scroll"],
            }],
            usage: &[
                "Pass the original source as code and set language for highlighting. Use Terminal for commands and wrap for narrow panels.",
            ],
            accessibility: &["Keep copy feedback available so readers know when to copy manually."],
            related: &["preview", "kbd", "typography"],
            rust_exports: &["CodeBlock", "CodeBlockVariant", "CopyButton", "CopyResult"],
            artwork_shape: "daisy-12",
        },
        "depth-background" => &ComponentGuide {
            name: "depth-background",
            description: "Layered pollen, contours and orbital shapes with perspective, native-scroll depth and pointer response.",
            variants: &["pollen", "contour", "orbital"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use a positioned parent with a defined height. Set seed to keep the same arrangement and vary intensity to adjust depth.",
            ],
            accessibility: &[
                "Keep decorative layers hidden from assistive technology and make sure the foreground stays readable across the pattern.",
            ],
            related: &["float-layer", "shape-scene", "ambient-background"],
            rust_exports: &["DepthBackground", "DepthBackgroundVariant"],
            artwork_shape: "aster-9",
        },
        "falling-text" => &ComponentGuide {
            name: "falling-text",
            description: "Measured word rectangles fall, collide and settle inside a bounded stage.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use a short phrase so the words can settle within the stage. Adjust gravity and replay to compare the fall.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["FallingText"],
            artwork_shape: "sunburst-24",
        },
        "float-layer" => &ComponentGuide {
            name: "float-layer",
            description: "An entrance, scroll depth and gentle idle movement for a real component or a group of elements.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Motion",
                options: &["moving", "still"],
            }],
            usage: &[
                "Set depth and drift in pixels. Set both to zero to keep the foreground still after the entrance.",
            ],
            accessibility: &[
                "Keep content readable before hydration and avoid relying on movement to communicate a change.",
            ],
            related: &["depth-background", "presence", "card"],
            rust_exports: &["FloatLayer"],
            artwork_shape: "cloud-3",
        },
        "line-chart" => &ComponentGuide {
            name: "line-chart",
            description: "Track changes using linear, smooth or step lines with accessible point inspection.",
            variants: &["linear", "smooth", "step"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Keep points in time order. Use step lines for discrete changes and None for missing observations.",
            ],
            accessibility: &[
                "Include units in the caption and explain what the series measure. Keep the companion data table available for exact values.",
            ],
            related: &[
                "chart",
                "area-chart",
                "bar-chart",
                "pie-chart",
                "radar-chart",
                "radial-chart",
                "chart-tooltip",
            ],
            rust_exports: &["LineChart", "LineChartVariant"],
            artwork_shape: "ribbon-soft",
        },
        "particle-text" => &ComponentGuide {
            name: "particle-text",
            description: "Particles sampled from real glyph pixels gather into a readable phrase and repel the local pointer.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Start with a short word. Move the pointer across the glyphs to test repel_radius before increasing particle density.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["ParticleText"],
            artwork_shape: "pebble-soft",
        },
        "pattern-background" => &ComponentGuide {
            name: "pattern-background",
            description: "Eight distinct, lightweight backgrounds behind content, with a plain option and adjustable spacing, color and strength.",
            variants: &[
                "dots", "grid", "contours", "weave", "pebbles", "sunwash", "folds", "sprouts",
                "none",
            ],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Create an isolated, positioned parent. Tune spacing and opacity behind the foreground or choose None for a plain surface.",
            ],
            accessibility: &[
                "Keep decorative layers hidden from assistive technology and make sure the foreground stays readable across the pattern.",
            ],
            related: &["preview", "code-block"],
            rust_exports: &[
                "PatternBackground",
                "PatternBackgroundVariant",
                "SubtleBackgroundOption",
            ],
            artwork_shape: "clover-soft",
        },
        "pie-chart" => &ComponentGuide {
            name: "pie-chart",
            description: "Show proportions using themed pie and donut layouts, with readable totals and segment inspection.",
            variants: &["pie", "donut"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use labelled ChartSlice values for parts of one whole. Choose Donut to leave the centre open.",
            ],
            accessibility: &[
                "Include units in the caption and explain what the series measure. Keep the companion data table available for exact values.",
            ],
            related: &[
                "chart",
                "area-chart",
                "bar-chart",
                "line-chart",
                "radar-chart",
                "radial-chart",
                "chart-tooltip",
            ],
            rust_exports: &["PieChart", "PieChartVariant"],
            artwork_shape: "daisy-12",
        },
        "radar-chart" => &ComponentGuide {
            name: "radar-chart",
            description: "Compare several dimensions with a shared radar scale and contextual series highlighting.",
            variants: &["polygon", "rounded", "grid"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Keep dimensions in a stable order and compare series that share a common scale.",
            ],
            accessibility: &[
                "Include units in the caption and explain what the series measure. Keep the companion data table available for exact values.",
            ],
            related: &[
                "chart",
                "area-chart",
                "bar-chart",
                "line-chart",
                "pie-chart",
                "radial-chart",
                "chart-tooltip",
            ],
            rust_exports: &["RadarChart", "RadarChartVariant"],
            artwork_shape: "aster-9",
        },
        "radial-chart" => &ComponentGuide {
            name: "radial-chart",
            description: "Show progress against a shared maximum using full rings or semicircles.",
            variants: &["full", "semicircle"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Set max to the shared target for every ring. Each slice measures independent progress.",
            ],
            accessibility: &[
                "Include units in the caption and explain what the series measure. Keep the companion data table available for exact values.",
            ],
            related: &[
                "chart",
                "area-chart",
                "bar-chart",
                "line-chart",
                "pie-chart",
                "radar-chart",
                "chart-tooltip",
            ],
            rust_exports: &["RadialChart", "RadialChartVariant"],
            artwork_shape: "sunburst-24",
        },
        "scroll-reveal" => &ComponentGuide {
            name: "scroll-reveal",
            description: "Native scroll progress resolves word opacity and blur while leveling the phrase.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Omit progress for native scrolling or pass a value between zero and one for a controlled reveal. Set scroll_target for a nested viewport.",
            ],
            accessibility: &[
                "Keep the full phrase available to assistive technology and check readability in reduced motion.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["ScrollReveal"],
            artwork_shape: "cloud-3",
        },
        "semantic-bloom" => &ComponentGuide {
            name: "semantic-bloom",
            description: "A wordmark surrounded by particles that wander, connect and gather around the letters.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "tone",
                label: "Tone",
                options: &["signature", "memory", "together", "ink"],
            }],
            usage: &[
                "Choose a tone for the wordmark. Use a stable seed and adjust softness before changing particle physics.",
            ],
            accessibility: &[
                "Keep the wordmark as selectable text. Canvas and filter layers serve as decoration.",
            ],
            related: &[
                "word-relay",
                "agent-state",
                "organism-assembly",
                "pigment-field",
            ],
            rust_exports: &[
                "BloomOptions",
                "BloomParticle",
                "BloomPoint",
                "BloomSimulation",
                "SemanticBloom",
                "SemanticBloomControls",
                "SemanticBloomTone",
                "bloom_number",
                "normalize_bloom_options",
            ],
            artwork_shape: "ribbon-soft",
        },
        "text-reveal" => &ComponentGuide {
            name: "text-reveal",
            description: "Readable word, grapheme, phrase or measured-line arrivals with soft focus, fold and organic scale choices.",
            variants: &["rise", "fade", "soften", "fold", "bloom", "scale", "settle"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Split",
                options: &["word", "grapheme", "text", "line"],
            }],
            usage: &[
                "Choose how to split the phrase and then set the entrance variant. Increment replay_key to repeat the animation.",
            ],
            accessibility: &[
                "Expose the complete phrase once and keep animated fragments hidden from assistive technology.",
            ],
            related: &["typography", "shape", "animated-number"],
            rust_exports: &[
                "MeasuredGrapheme",
                "TEXT_LINE_LIMIT",
                "TextLine",
                "TextReveal",
                "TextRevealAs",
                "TextRevealDirection",
                "TextRevealSplit",
                "TextRevealVariant",
                "group_text_lines",
            ],
            artwork_shape: "pebble-soft",
        },
        "text-ribbon" => &ComponentGuide {
            name: "text-ribbon",
            description: "A measured phrase follows six original SVG paths, with direct manipulation and gentle changes of pace.",
            variants: &["loop", "circle", "wave", "arch", "line", "figure-eight"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "tone",
                label: "Tone",
                options: &["ink", "pink", "olive", "blue", "yellow"],
            }],
            usage: &[
                "Choose a path for the repeated phrase. Use speed and hover_behavior to adjust movement, and allow dragging for direct control.",
            ],
            accessibility: &[
                "Reserve the ribbon for decoration. Keep essential prose in straight, readable text and provide a way to pause.",
            ],
            related: &["marquee", "text-reveal", "word-relay"],
            rust_exports: &[
                "TextRibbon",
                "TextRibbonShape",
                "TextRibbonDirection",
                "TextRibbonHoverBehavior",
                "TextRibbonTone",
            ],
            artwork_shape: "clover-soft",
        },
        "typography-vortex" => &ComponentGuide {
            name: "typography-vortex",
            description: "Nested rotating glyph rings with a local dissolution lens and a finite suction pulse.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Choose a short word for the nested rings. Move the pointer over them or increment pulse to draw the letters inward.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["TypographyVortex"],
            artwork_shape: "daisy-12",
        },
        "variable-proximity" => &ComponentGuide {
            name: "variable-proximity",
            description: "Pointer distance changes the real variable-font weight of individual graphemes.",
            variants: &["weight", "pressure"],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Choose Weight or Pressure and move the pointer over the phrase. Set radius in pixels to adjust the reach.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["VariableProximity", "VariableProximityVariant"],
            artwork_shape: "aster-9",
        },
        "warp-text" => &ComponentGuide {
            name: "warp-text",
            description: "Rendered text deforms through a slowly changing noise displacement.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use a short display phrase. Adjust strength and speed separately to keep the letters recognizable.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["WarpText"],
            artwork_shape: "sunburst-24",
        },
        "word-relay" => &ComponentGuide {
            name: "word-relay",
            description: "Exchanges phrases, words or letters inside a stable wrapping footprint, with interruptible motion and explicit navigation.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Split",
                    options: &["phrase", "word", "grapheme"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["inherit", "pink", "olive", "blue", "yellow"],
                },
            ],
            usage: &[
                "Pass a vector of phrases. Use index and on_index_change for controlled navigation or enable auto for timed changes.",
            ],
            accessibility: &[
                "Only the current phrase should be exposed. Avoid announcing each decorative change in a live region.",
            ],
            related: &["text-reveal", "animated-number", "typography"],
            rust_exports: &[
                "RelayOrder",
                "RelayTiming",
                "WordRelay",
                "WordRelayDirection",
                "WordRelaySplit",
                "WordRelayTone",
                "relay_index",
                "relay_rank",
                "relay_timing",
            ],
            artwork_shape: "cloud-3",
        },
        "word-stream" => &ComponentGuide {
            name: "word-stream",
            description: "Phrases build word by word, drift left and run out before the final phrase holds.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Choose a short sentence. Tune word_gap and hold to leave readers time to follow each phrase.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["WordStream"],
            artwork_shape: "ribbon-soft",
        },
        "writing-caret" => &ComponentGuide {
            name: "writing-caret",
            description: "A quiet writing mark with a short, deliberate blink sequence.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Sequence",
                options: &["brief", "extended"],
            }],
            usage: &[
                "Place WritingCaret after display text and use replay_key to restart a finite blink sequence.",
            ],
            accessibility: &[
                "The caret is decorative. Keep the browser’s native insertion point in editable fields.",
            ],
            related: &["text-reveal", "guided-pointer", "input"],
            rust_exports: &["WritingCaret"],
            artwork_shape: "pebble-soft",
        },
        "zoom-words" => &ComponentGuide {
            name: "zoom-words",
            description: "An enlarged camera follows measured centers along a growing word line.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use a short line and tune zoom to keep each word in view. Replay after changing the size.",
            ],
            accessibility: &[
                "Keep the complete text readable with reduced motion. Provide a pause control and avoid putting essential information only in the effect.",
            ],
            related: &["text-ribbon", "text-reveal", "word-relay"],
            rust_exports: &["ZoomWords"],
            artwork_shape: "clover-soft",
        },
        _ => return None,
    })
}

fn ambient_background_variant(value: &str) -> &'static str {
    match value {
        "orbit" => "Orbit",
        "contour" => "Contour",
        _ => "Drift",
    }
}

fn area_chart_variant(value: &str) -> &'static str {
    match value {
        "step" => "Step",
        "stacked" => "Stacked",
        _ => "Linear",
    }
}

fn reference_text_size(value: &str) -> &'static str {
    match value {
        "sm" => "Sm",
        "lg" => "Lg",
        _ => "Default",
    }
}

fn bar_chart_variant(value: &str) -> &'static str {
    match value {
        "stacked" => "Stacked",
        "horizontal" => "Horizontal",
        _ => "Grouped",
    }
}

fn chart_tooltip_presentation(value: &str) -> &'static str {
    match value {
        "summary" => "Summary",
        "ranked" => "Ranked",
        _ => "Compare",
    }
}

fn code_block_variant(value: &str) -> &'static str {
    match value {
        "terminal" => "Terminal",
        _ => "Code",
    }
}

fn depth_background_variant(value: &str) -> &'static str {
    match value {
        "contour" => "Contour",
        "orbital" => "Orbital",
        _ => "Pollen",
    }
}

fn line_chart_variant(value: &str) -> &'static str {
    match value {
        "smooth" => "Smooth",
        "step" => "Step",
        _ => "Linear",
    }
}

fn pattern_background_variant(value: &str) -> &'static str {
    match value {
        "grid" => "Grid",
        "contours" => "Contours",
        "weave" => "Weave",
        "pebbles" => "Pebbles",
        "sunwash" => "Sunwash",
        "folds" => "Folds",
        "sprouts" => "Sprouts",
        "none" => "None",
        _ => "Dots",
    }
}

fn pie_chart_variant(value: &str) -> &'static str {
    match value {
        "donut" => "Donut",
        _ => "Pie",
    }
}

fn radar_chart_variant(value: &str) -> &'static str {
    match value {
        "rounded" => "Rounded",
        "grid" => "Grid",
        _ => "Polygon",
    }
}

fn radial_chart_variant(value: &str) -> &'static str {
    match value {
        "semicircle" => "Semicircle",
        _ => "Full",
    }
}

fn semantic_bloom_tone(value: &str) -> &'static str {
    match value {
        "memory" => "Memory",
        "together" => "Together",
        "ink" => "Ink",
        _ => "Signature",
    }
}

fn text_reveal_variant(value: &str) -> &'static str {
    match value {
        "fade" => "Fade",
        "soften" => "Soften",
        "fold" => "Fold",
        "bloom" => "Bloom",
        "scale" => "Scale",
        "settle" => "Settle",
        _ => "Rise",
    }
}

fn text_reveal_split(value: &str) -> &'static str {
    match value {
        "grapheme" => "Grapheme",
        "text" => "Text",
        "line" => "Line",
        _ => "Word",
    }
}

fn text_ribbon_shape(value: &str) -> &'static str {
    match value {
        "circle" => "Circle",
        "wave" => "Wave",
        "arch" => "Arch",
        "line" => "Line",
        "figure-eight" => "FigureEight",
        _ => "Loop",
    }
}

fn text_ribbon_tone(value: &str) -> &'static str {
    match value {
        "pink" => "Pink",
        "olive" => "Olive",
        "blue" => "Blue",
        "yellow" => "Yellow",
        _ => "Ink",
    }
}

fn variable_proximity_variant(value: &str) -> &'static str {
    match value {
        "pressure" => "Pressure",
        _ => "Weight",
    }
}

fn word_relay_split(value: &str) -> &'static str {
    match value {
        "word" => "Word",
        "grapheme" => "Grapheme",
        _ => "Phrase",
    }
}

fn word_relay_tone(value: &str) -> &'static str {
    match value {
        "pink" => "Pink",
        "olive" => "Olive",
        "blue" => "Blue",
        "yellow" => "Yellow",
        _ => "Inherit",
    }
}

pub(super) fn code(name: &str, config: &PreviewConfig) -> String {
    let body = match name {
        "adjuster" => r##"rsx! {
    Adjuster { default_open: APP }
}"##
            .replace("APP", &format!("{}", config.appearance == "open")),
        "ambient-background" => r##"let mut paused = use_signal(|| false);

rsx! {
    AmbientBackground { variant: VAR, paused: paused(), style: "min-height:180px", "Reading room" }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("VAR", &format!("AmbientBackgroundVariant::{}", ambient_background_variant(&config.variant))),
        "appearance" => r##"let mut settings = use_signal(ThemePreferences::default);
let mut inner_theme = use_signal(|| Some("tide".to_string()));
let mut custom = use_signal(|| None::<ThemeSpec>);

let botanical = (|| -> Result<ThemeSpec, ColorParseError> {
    let accents = ThemeAccents {
        pink: Rgb::parse_hex("#c9899b")?,
        olive: Rgb::parse_hex("#7ea36d")?,
        blue: Rgb::parse_hex("#6a98a8")?,
        yellow: Rgb::parse_hex("#d8b96a")?,
    };
    Ok(ThemeSpec {
        id: "botanical-custom".into(),
        name: "Botanical (custom)".into(),
        description: "Checked Rgb::parse_hex theme".into(),
        attribution: None,
        light: ThemeVariant {
            id: "botanical-custom-light".into(),
            name: "Botanical Light".into(),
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
            id: "botanical-custom-dark".into(),
            name: "Botanical Dark".into(),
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
})()
.unwrap_or_else(|_| grove_theme());

rsx! {
    AppearanceControls {
        value: Some(settings()),
        on_value_change: move |next| settings.set(next),
    }
    ThemeScope {
        theme_id: Some(rose_pine_theme().id),
        ThemeScope {
            theme: custom,
            theme_id: inner_theme,
            Button {
                onclick: move |_| {
                    custom.set(Some(botanical.clone()));
                    inner_theme.set(None);
                },
                "Botanical (custom)"
            }
        }
    }
    p { "{ROSE_PINE_ATTRIBUTION}" }
}"##.to_owned(),
        "area-chart" => r##"let data = [("Mon", 12.0, 8.0), ("Tue", 20.0, 6.0), ("Wed", 14.0, 16.0), ("Thu", 24.0, 10.0)]
    .into_iter()
    .map(|(day, read, write)| ChartPoint::new(day, [("read", Some(read)), ("write", Some(write))]))
    .collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("read", "Reading").with_role(ChartRole::Series2),
    ChartSeries::new("write", "Writing").with_role(ChartRole::Series1),
];

rsx! {
    AreaChart {
        data, series, variant: VAR,
        caption: "Minutes by day",
        description: "Time spent reading and writing.", show_table: true,
    }
}"##
            .replace("VAR", &format!("AreaChartVariant::{}", area_chart_variant(&config.variant))),
        "article-headings" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    ArticleHeadings {
        heading_level: 3,
        items: vec![ArticleHeadingItem {
            id: "coast".into(), title: "Along the coast".into(),
            meta: Some("4 min read".into()), href: None,
        }],
        size: SIZE, paused: paused(), replay_key: replay(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "bar-chart" => r##"let data = [("Mon", 12.0, 8.0), ("Tue", 20.0, 6.0), ("Wed", 14.0, 16.0), ("Thu", 24.0, 10.0)]
    .into_iter()
    .map(|(day, read, write)| ChartPoint::new(day, [("read", Some(read)), ("write", Some(write))]))
    .collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("read", "Reading").with_role(ChartRole::Series2),
    ChartSeries::new("write", "Writing").with_role(ChartRole::Series1),
];

rsx! {
    BarChart {
        data, series, variant: VAR,
        caption: "Minutes by day",
        description: "Time spent reading and writing.", show_table: true,
    }
}"##
            .replace("VAR", &format!("BarChartVariant::{}", bar_chart_variant(&config.variant))),
        "caret-swap" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    CaretSwap {
        from_text: "First draft", to_text: "Final copy",
        size: SIZE, paused: paused(), replay_key: replay(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "chart" => r##"let mut pages = use_signal(|| 12u32);
let data = vec![
    ChartDatum::new("Mon", Some(8.0)),
    ChartDatum::new("Tue", Some(16.0)),
    ChartDatum::new("Wed", Some(f64::from(pages()))),
];

rsx! {
    Chart { data, caption: "Pages read this week", show_table: true }
    Button { onclick: move |_| pages += 1, "Log a page" }
}"##.to_owned(),
        "chart-tooltip" => r##"let mut later = use_signal(|| false);
let point = ChartTooltipData::new(
    if later() { "Tuesday" } else { "Monday" },
    vec![
        ChartTooltipItem::new("Reading", Some(if later() { 20.0 } else { 12.0 })).with_role(ChartRole::Series2),
        ChartTooltipItem::new("Writing", Some(8.0)).with_role(ChartRole::Series1),
    ],
);

rsx! {
    div { style: "position:relative;height:190px;max-width:260px",
        ChartTooltip {
            active: Some(point), presentation: VAR,
            position: PlotPoint { x: 8.0, y: 8.0 },
            bounds: ChartTooltipBounds { width: 260.0, height: 190.0 },
        }
    }
    Button { onclick: move |_| later.toggle(), if later() { "Show Monday" } else { "Show Tuesday" } }
}"##
            .replace("VAR", &format!("ChartTooltipPresentation::{}", chart_tooltip_presentation(&config.variant))),
        "code-block" => r##"rsx! {
    CodeBlock { variant: VAR, code: "cargo test --workspace", language: "sh", wrap: APP }
}"##
            .replace("VAR", &format!("CodeBlockVariant::{}", code_block_variant(&config.variant)))
            .replace("APP", &format!("{}", config.appearance != "scroll")),
        "depth-background" => r##"rsx! {
    div { style: "position:relative;isolation:isolate;display:grid;place-items:center;min-height:200px;overflow:hidden",
        DepthBackground { variant: VAR }
        span { style: "position:relative;background:var(--v-surface);padding:8px", "Field journal" }
    }
}"##
            .replace("VAR", &format!("DepthBackgroundVariant::{}", depth_background_variant(&config.variant))),
        "falling-text" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    FallingText {
        text: "Ideas fall into place",
        size: SIZE, paused: paused(), replay_key: replay(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "float-layer" => r##"let still = APP;

rsx! {
    FloatLayer { depth: if still { 0.0 } else { 12.0 }, drift: if still { 0.0 } else { 4.0 },
        p { "A note in the margin" }
    }
}"##
            .replace("APP", &format!("{}", config.appearance == "still")),
        "line-chart" => r##"let data = [("Mon", 12.0, 8.0), ("Tue", 20.0, 6.0), ("Wed", 14.0, 16.0), ("Thu", 24.0, 10.0)]
    .into_iter()
    .map(|(day, read, write)| ChartPoint::new(day, [("read", Some(read)), ("write", Some(write))]))
    .collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("read", "Reading").with_role(ChartRole::Series2),
    ChartSeries::new("write", "Writing").with_role(ChartRole::Series1),
];

rsx! {
    LineChart {
        data, series, variant: VAR,
        caption: "Minutes by day",
        description: "Time spent reading and writing.", show_table: true,
    }
}"##
            .replace("VAR", &format!("LineChartVariant::{}", line_chart_variant(&config.variant))),
        "particle-text" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    ParticleText {
        text: "Ink",
        size: SIZE, paused: paused(), replay_key: replay(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "pattern-background" => r##"rsx! {
    div { style: "position:relative;isolation:isolate;display:grid;place-items:center;min-height:200px;overflow:hidden",
        PatternBackground { variant: VAR }
        span { style: "position:relative;background:var(--v-surface);padding:8px", "Field journal" }
    }
}"##
            .replace("VAR", &format!("PatternBackgroundVariant::{}", pattern_background_variant(&config.variant))),
        "pie-chart" => r##"let data = vec![
    ChartSlice { label: "Reading".into(), value: Some(60.0), role: Some(ChartRole::Series2) },
    ChartSlice { label: "Writing".into(), value: Some(40.0), role: Some(ChartRole::Series1) },
];

rsx! {
    PieChart {
        data, variant: VAR,
        caption: "Minutes by activity",
        description: "Time spent reading and writing.", show_table: true,
    }
}"##
            .replace("VAR", &format!("PieChartVariant::{}", pie_chart_variant(&config.variant))),
        "radar-chart" => r##"let data = [("Mon", 12.0, 8.0), ("Tue", 20.0, 6.0), ("Wed", 14.0, 16.0), ("Thu", 24.0, 10.0)]
    .into_iter()
    .map(|(day, read, write)| ChartPoint::new(day, [("read", Some(read)), ("write", Some(write))]))
    .collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("read", "Reading").with_role(ChartRole::Series2),
    ChartSeries::new("write", "Writing").with_role(ChartRole::Series1),
];

rsx! {
    RadarChart {
        data, series, variant: VAR,
        caption: "Minutes by day",
        description: "Time spent reading and writing.", show_table: true,
    }
}"##
            .replace("VAR", &format!("RadarChartVariant::{}", radar_chart_variant(&config.variant))),
        "radial-chart" => r##"let data = vec![
    ChartSlice { label: "Reading".into(), value: Some(60.0), role: Some(ChartRole::Series2) },
    ChartSlice { label: "Writing".into(), value: Some(40.0), role: Some(ChartRole::Series1) },
];

rsx! {
    RadialChart {
        data, max: 100.0, variant: VAR,
        caption: "Minutes by activity",
        description: "Time spent reading and writing.", show_table: true,
    }
}"##
            .replace("VAR", &format!("RadialChartVariant::{}", radial_chart_variant(&config.variant))),
        "scroll-reveal" => r##"let mut manual = use_signal(|| false);
let mut progress = use_signal(|| 0.5_f64);
let mut target = use_signal(|| None::<web_sys::HtmlElement>);

rsx! {
    div {
        role: "region",
        tabindex: "0",
        aria_label: "Scrollable reveal demo",
        style: "overflow-y:auto;height:220px;width:100%;padding:var(--s-4);border:1px solid var(--v-border);border-radius:var(--r-card);background:var(--v-paper);box-sizing:border-box",
        onmounted: move |event: MountedEvent| {
            use wasm_bindgen::JsCast;
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
            target.set(el);
        },
        div { style: "min-height:150px", "Scroll inside this box to bring the phrase into focus." }
        ScrollReveal {
            text: "The river comes into focus",
            size: SIZE,
            progress: manual().then_some(progress()),
            scroll_target: target,
        }
        div { style: "min-height:180px" }
    }
    Button { aria_pressed: if manual() { "true" } else { "false" }, onclick: move |_| manual.toggle(),
        if manual() { "Follow scroll" } else { "Manual progress" }
    }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "semantic-bloom" => r##"let mut paused = use_signal(|| false);

rsx! {
    SemanticBloom { text: "Bloom", tone: TONE, paused: paused() }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("TONE", &format!("SemanticBloomTone::{}", semantic_bloom_tone(&config.tone))),
        "text-reveal" => r##"let mut replay = use_signal(|| 0u64);

rsx! {
    TextReveal { text: "Morning on the water", variant: VAR, split: APP, replay_key: replay() }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("VAR", &format!("TextRevealVariant::{}", text_reveal_variant(&config.variant)))
            .replace("APP", &format!("TextRevealSplit::{}", text_reveal_split(&config.appearance))),
        "text-ribbon" => r##"let mut paused = use_signal(|| false);

rsx! {
    TextRibbon { text: "Around the garden", shape: VAR, tone: TONE, paused: paused() }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("VAR", &format!("TextRibbonShape::{}", text_ribbon_shape(&config.variant)))
            .replace("TONE", &format!("TextRibbonTone::{}", text_ribbon_tone(&config.tone))),
        "typography-vortex" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    TypographyVortex {
        text: "Orbit",
        size: SIZE, paused: paused(), pulse: replay(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
    Button { onclick: move |_| replay += 1, "Pulse" }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "variable-proximity" => r##"let mut paused = use_signal(|| false);

rsx! {
    VariableProximity {
        text: "Come closer", variant: VAR,
        size: SIZE, paused: paused(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("VAR", &format!("VariableProximityVariant::{}", variable_proximity_variant(&config.variant))),
        "warp-text" => r##"let mut paused = use_signal(|| false);

rsx! {
    WarpText {
        text: "Slow waves",
        size: SIZE, paused: paused(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "word-relay" => r##"let mut paused = use_signal(|| false);

rsx! {
    WordRelay {
        words: vec!["Collect".to_string(), "Connect".to_string(), "Create".to_string()],
        split: APP, tone: TONE, auto: true, paused: paused(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("APP", &format!("WordRelaySplit::{}", word_relay_split(&config.appearance)))
            .replace("TONE", &format!("WordRelayTone::{}", word_relay_tone(&config.tone))),
        "word-stream" => r##"let mut paused = use_signal(|| true);
let mut replay = use_signal(|| 0u64);

rsx! {
    WordStream {
        text: "A note becomes a story",
        size: SIZE, paused: paused(), replay_key: replay(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "writing-caret" => r##"let mut replay = use_signal(|| 0u64);
let brief = APP;

rsx! {
    p { "A thought in progress" WritingCaret { replay_key: replay(), blink_count: if brief { 2.0 } else { 5.0 } } }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("APP", &format!("{}", config.appearance != "extended")),
        "zoom-words" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    ZoomWords {
        text: "Take a closer look",
        size: SIZE, paused: paused(), replay_key: replay(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
    Button { onclick: move |_| replay += 1, "Replay" }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
_=>return String::new(), };
    let body = body
        .lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let imports = if name == "appearance" {
        "use ariadyne_ui::{\n    theme::{ColorParseError, ROSE_PINE_ATTRIBUTION, ThemeAccents, ThemeMode, ThemeSurfaces, grove_theme},\n    ui::*,\n};"
    } else {
        "use ariadyne_ui::ui::*;"
    };
    format!(
        "{imports}\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n{body}\n}}\n"
    )
}
