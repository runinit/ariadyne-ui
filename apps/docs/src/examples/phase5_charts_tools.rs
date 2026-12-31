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
            variants: &["analysis", "brief", "ledger"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Chart mode",
                options: &["linear", "step", "stacked"],
            }],
            usage: &[
                "Pass a stable Vec<ChartPoint> and meaningful ChartSeries labels.",
                "Keep variant as AreaChartVariant::{Linear, Step, Stacked} for the plot geometry; the Chart mode control exposes all three independently from the reading approach.",
                "Use appearance as ChartAppearance::{Analysis, Brief, Ledger} for a full plot, a source-summary composition or a plot-and-values comparison. Supply an explicitly labelled ChartSummary for Brief; missing observations are excluded from observed totals, not treated as zero.",
                "Keep show_table enabled for exact values and assistive technology.",
            ],
            accessibility: &[
                "Provide a caption and description that explain the data.",
                "The keyboard inspector and optional data table expose values without relying on color or hover.",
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
            variants: &["decode", "deliberate"],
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
            variants: &["analysis", "brief", "ledger"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Chart mode",
                options: &["grouped", "stacked", "horizontal"],
            }],
            usage: &[
                "Pass a stable Vec<ChartPoint> and meaningful ChartSeries labels.",
                "Keep variant as BarChartVariant::{Grouped, Stacked, Horizontal} for the plot geometry; all three remain in the Chart mode control.",
                "Use appearance as ChartAppearance::Analysis to compare series, ChartAppearance::Brief to lead with a labelled ChartSummary measure, or ChartAppearance::Ledger for adjacent exact values. Never add geometry-changing decoration to the marks.",
                "Keep show_table enabled for exact values and assistive technology.",
            ],
            accessibility: &[
                "Provide a caption and description that explain the data.",
                "The keyboard inspector and optional data table expose values without relying on color or hover.",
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
            variants: &["thought", "memory"],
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
            variants: &["scatter", "gentle"],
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
                options: &["moving", "scroll-only", "still"],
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
            variants: &["analysis", "brief", "ledger"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Chart mode",
                options: &["linear", "smooth", "step"],
            }],
            usage: &[
                "Pass a stable Vec<ChartPoint> and meaningful ChartSeries labels.",
                "Keep variant as LineChartVariant::{Linear, Smooth, Step} in the independent Chart mode control. Missing observations (None) remain disconnected even when interpolation is enabled.",
                "Use appearance as ChartAppearance::Analysis for trend comparison, ChartAppearance::Brief to foreground the explicitly labelled latest ChartSummary observation, or ChartAppearance::Ledger to read the curve beside its values. A missing final observation must not silently become an earlier value.",
                "Keep show_table enabled for exact values and assistive technology.",
            ],
            accessibility: &[
                "Provide a caption and description that explain the data.",
                "The keyboard inspector and optional data table expose values without relying on color or hover.",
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
            variants: &["gather", "fine"],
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
            variants: &["analysis", "brief", "ledger"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Chart mode",
                options: &["pie", "donut"],
            }],
            usage: &[
                "Pass a stable Vec<ChartSlice> and meaningful slice labels.",
                "Keep variant as PieChartVariant::{Pie, Donut} in the independent Chart mode control. Shares are derived from finite positive values; an all-zero dataset is not a fabricated full slice.",
                "Use appearance as ChartAppearance::Analysis for a share disc, ChartAppearance::Brief to lead with an explicitly labelled ChartSummary total, or ChartAppearance::Ledger to keep contribution values alongside the graphic. Legend filters do not change an explicitly supplied source-summary total.",
                "Keep show_table enabled for exact values and assistive technology.",
            ],
            accessibility: &[
                "Provide a caption and description that explain the data.",
                "The keyboard inspector and optional data table expose values without relying on color or hover.",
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
            variants: &["analysis", "brief", "ledger"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Chart mode",
                options: &["polygon", "rounded", "grid"],
            }],
            usage: &[
                "Pass a stable Vec<ChartPoint> and meaningful ChartSeries labels.",
                "Keep variant as RadarChartVariant::{Polygon, Rounded, Grid} in the independent Chart mode control. Keep a shared max across profiles; missing axes (None) break the path and remove its fill rather than becoming zero-valued vertices.",
                "Use appearance as ChartAppearance::Analysis for profile comparison, ChartAppearance::Brief for an explicitly labelled ChartSummary measure, or ChartAppearance::Ledger for legible companion values. The sample mean names how many observations it includes.",
                "Keep show_table enabled for exact values and assistive technology.",
            ],
            accessibility: &[
                "Provide a caption and description that explain the data.",
                "The keyboard inspector and optional data table expose values without relying on color or hover.",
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
            variants: &["analysis", "brief", "ledger"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Chart mode",
                options: &["full", "semicircle"],
            }],
            usage: &[
                "Pass a stable Vec<ChartSlice> and meaningful ring labels.",
                "Keep variant as RadialChartVariant::{Full, Semicircle} in the independent Chart mode control. Each goal is measured against max; independent goal percentages must not be added into a shared total.",
                "Use appearance as ChartAppearance::Analysis for independent goals, ChartAppearance::Brief to foreground one named goal with ChartSummary, or ChartAppearance::Ledger to compare exact values. The sample Brief explicitly labels Weekly review and its target of 100.",
                "Keep show_table enabled for exact values and assistive technology.",
            ],
            accessibility: &[
                "Provide a caption and description that explain the data.",
                "The keyboard inspector and optional data table expose values without relying on color or hover.",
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
                options: &["pink", "ink", "olive", "blue", "yellow"],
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
            variants: &["orbit", "focused"],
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
            variants: &["liquid", "gentle"],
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
                    options: &["grapheme", "word", "phrase"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["pink", "olive", "blue", "yellow", "inherit"],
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
            variants: &["flow", "calm"],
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
            variants: &["close", "wide"],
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

fn chart_appearance(value: &str) -> &'static str {
    match value {
        "brief" => "Brief",
        "ledger" => "Ledger",
        _ => "Analysis",
    }
}

fn chart_mode(config: &PreviewConfig) -> &str {
    if config.secondary.is_empty() || config.secondary == "default" {
        config.variant.as_str()
    } else {
        config.secondary.as_str()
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
        style: "width:100%;max-width:420px;margin-inline:auto",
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
        "area-chart" => r##"let data = [
    ("Mon", 18.0, 10.0),
    ("Tue", 26.0, 14.0),
    ("Wed", 22.0, 18.0),
    ("Thu", 38.0, 16.0),
    ("Fri", 32.0, 24.0),
    ("Sat", 46.0, 28.0),
    ("Sun", 42.0, 22.0),
]
.into_iter()
.map(|(day, notes, ideas)| ChartPoint::new(day, [("notes", Some(notes)), ("ideas", Some(ideas))]))
.collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
    ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
];

rsx! {
    AreaChart {
        data,
        series,
        variant: VAR,
        appearance: Some(APP),
        summary: Some(ChartSummary {
            label: "Notes gathered this week".into(),
            value: rsx! { "224" },
            detail: Some("7 of 7 source observations. Missing values are not counted.".into()),
        }),
        caption: "A week of useful ideas",
        description: "Explore the trend, lead with a weekly total, or compare the plot with its exact values.",
        show_table: true,
    }
}"##
            .replace("VAR", &format!("AreaChartVariant::{}", area_chart_variant(chart_mode(config))))
            .replace("APP", &format!("ChartAppearance::{}", chart_appearance(&config.variant))),
        "article-headings" => r##"let deliberate = ALTERNATE;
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
        size: SIZE, paused: paused(), replay_key: replay(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("ALTERNATE", &(config.variant == "deliberate").to_string()),
        "bar-chart" => r##"let data = [
    ("Mon", 18.0, 10.0),
    ("Tue", 26.0, 14.0),
    ("Wed", 22.0, 18.0),
    ("Thu", 38.0, 16.0),
    ("Fri", 32.0, 24.0),
    ("Sat", 46.0, 28.0),
    ("Sun", 42.0, 22.0),
]
.into_iter()
.map(|(day, notes, ideas)| ChartPoint::new(day, [("notes", Some(notes)), ("ideas", Some(ideas))]))
.collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
    ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
];

rsx! {
    BarChart {
        data,
        series,
        variant: VAR,
        appearance: Some(APP),
        summary: Some(ChartSummary {
            label: "Ideas in the collection".into(),
            value: rsx! { "132" },
            detail: Some("7 of 7 source observations. Missing values are not counted.".into()),
        }),
        caption: "Small things, kept",
        description: "Compare collections with grouped bars, stacked contributions or a horizontal reading.",
        show_table: true,
    }
}"##
            .replace("VAR", &format!("BarChartVariant::{}", bar_chart_variant(chart_mode(config))))
            .replace("APP", &format!("ChartAppearance::{}", chart_appearance(&config.variant))),
        "caret-swap" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    CaretSwap {
        from_text: "Another open tab?",
        to_text: "PHRASE",
        size: SIZE, paused: paused(), replay_key: replay(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("PHRASE", if config.variant == "memory" { "A place to remember." } else { "A little room to think." }),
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
        "chart-tooltip" => r##"let mut active = use_signal(|| None::<usize>);
let moments = [
    ("Morning", 12.0, Some(8.0)),
    ("Afternoon", 18.0, Some(14.0)),
    ("Evening", 8.0, None),
];
let point = active().map(|i| {
    let (label, notes, ideas) = moments[i];
    ChartTooltipData::new(label, vec![
        ChartTooltipItem::new("Notes kept", Some(notes)).with_role(ChartRole::Series1),
        ChartTooltipItem::new("Ideas explored", ideas).with_role(ChartRole::Series2),
    ])
});

rsx! {
    div { style: "position:relative;height:280px;width:100%;max-width:420px",
        for (i, (label, _, _)) in moments.into_iter().enumerate() {
            span {
                key: "{label}",
                style: "display:inline-flex",
                onpointerenter: move |_| active.set(Some(i)),
                onpointerleave: move |_| active.set(None),
                onfocusin: move |_| active.set(Some(i)),
                onfocusout: move |_| active.set(None),
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Escape { active.set(None); }
                },
                Button { variant: ButtonVariant::Ghost, "{label}" }
            }
        }
        ChartTooltip {
            active: point, presentation: VAR,
            position: PlotPoint { x: 70.0 + 140.0 * active().unwrap_or(0) as f64, y: 74.0 },
            bounds: ChartTooltipBounds { width: 420.0, height: 280.0 },
        }
    }
}"##
            .replace("VAR", &format!("ChartTooltipPresentation::{}", chart_tooltip_presentation(&config.variant))),
        "code-block" => r##"let variant = VAR;
let (code, language) = if variant == CodeBlockVariant::Terminal {
    ("cargo test --workspace --locked --no-fail-fast --all-targets --features full -- --show-output", "sh")
} else {
    (r#"let titles = notes.iter().filter(|note| note.is_published()).map(|note| note.title.as_str()).collect::<Vec<_>>();"#, "rust")
};

rsx! {
    CodeBlock { variant, code, language, wrap: APP }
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
        text: "Let the rigid ways of working fall away.",
        gravity: GRAVITY,
        size: SIZE, paused: paused(), replay_key: replay(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("GRAVITY", if config.variant == "gentle" { "500.0" } else { "1200.0" }),
        "float-layer" => r##"let still = STILL;
let moving = MOVING;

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
}"##
            .replace("STILL", &(config.appearance == "still").to_string())
            .replace("MOVING", &(config.appearance == "moving").to_string()),
        "line-chart" => r##"let data = [
    ("Mon", 18.0, 10.0),
    ("Tue", 26.0, 14.0),
    ("Wed", 22.0, 18.0),
    ("Thu", 38.0, 16.0),
    ("Fri", 32.0, 24.0),
    ("Sat", 46.0, 28.0),
    ("Sun", 42.0, 22.0),
]
.into_iter()
.map(|(day, notes, ideas)| ChartPoint::new(day, [("notes", Some(notes)), ("ideas", Some(ideas))]))
.collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
    ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
];

rsx! {
    LineChart {
        data,
        series,
        variant: VAR,
        appearance: Some(APP),
        summary: Some(ChartSummary {
            label: "Notes on Sun".into(),
            value: rsx! { "42" },
            detail: Some("The final source observation, not a smoothed estimate.".into()),
        }),
        caption: "A rhythm taking shape",
        description: "Missing observations remain gaps. Use the ledger to compare exact values with the line.",
        show_table: true,
    }
}"##
            .replace("VAR", &format!("LineChartVariant::{}", line_chart_variant(chart_mode(config))))
            .replace("APP", &format!("ChartAppearance::{}", chart_appearance(&config.variant))),
        "particle-text" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    ParticleText {
        text: "Made of ideas",
        density: DENSITY,
        particle_size: MARK,
        size: SIZE, paused: paused(), replay_key: replay(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("DENSITY", if config.variant == "fine" { "3.0" } else { "5.0" })
            .replace("MARK", if config.variant == "fine" { "1.0" } else { "1.7" }),
        "pattern-background" => r##"let mut spacing = use_signal(|| 24.0_f64);
let mut strength = use_signal(|| 16.0_f64);
let mut notes = use_signal(|| 0_u32);
let pattern = VAR;
let disabled = pattern == PatternBackgroundVariant::None;
let spacing_value = spacing();
let strength_value = strength();
let note_count = notes();
let note_word = if note_count == 1 { "note" } else { "notes" };

rsx! {
    div { style: "display:grid;gap:24px;width:100%;min-width:0",
        div {
            aria_label: "Pattern sample",
            style: "position:relative;isolation:isolate;overflow:hidden;min-height:280px;display:grid;align-content:center;padding:clamp(20px, 5vw, 36px);border:1px solid var(--v-border);border-radius:var(--r-card-sm);background:var(--v-paper)",
            PatternBackground { variant: pattern, spacing: spacing_value, opacity: strength_value / 100.0 }
            div { style: "position:relative;z-index:1;display:grid;justify-items:start;gap:12px;max-width:360px;min-width:0",
                ariadyne_ui::ui::Title { style: "margin:0", "A quieter canvas." }
                BodySecondary { style: "margin:0;color:var(--v-text-2)",
                    "Just enough texture to frame your work. The content stays in focus."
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
        SliderWrapper { style: "max-width:360px;width:100%",
            SliderRow {
                Label { id: "pattern-background-spacing", "Pattern spacing" }
                SliderOutput { "{spacing_value:.0} px" }
            }
            Slider {
                aria_labelledby: "pattern-background-spacing",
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
                Label { id: "pattern-background-strength", "Pattern strength" }
                SliderOutput { "{strength_value:.0}%" }
            }
            Slider {
                aria_labelledby: "pattern-background-strength",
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
}"##
            .replace("VAR", &format!("PatternBackgroundVariant::{}", pattern_background_variant(&config.variant))),
        "pie-chart" => r##"let data = vec![
    ChartSlice { label: "Making".into(), value: Some(38.0), role: Some(ChartRole::Series1) },
    ChartSlice { label: "Reading".into(), value: Some(27.0), role: Some(ChartRole::Series2) },
    ChartSlice { label: "Reflecting".into(), value: Some(20.0), role: Some(ChartRole::Series3) },
    ChartSlice { label: "Exploring".into(), value: Some(15.0), role: Some(ChartRole::Series4) },
];

rsx! {
    PieChart {
        data,
        variant: VAR,
        appearance: Some(APP),
        summary: Some(ChartSummary {
            label: "Observed activity total".into(),
            value: rsx! { "100" },
            detail: Some("4 of 4 source observations. Missing values are not counted.".into()),
        }),
        caption: "Room for different kinds of work",
        description: "A whole and its contributions. Keep exact amounts beside the share chart in Ledger.",
        show_table: true,
    }
}"##
            .replace("VAR", &format!("PieChartVariant::{}", pie_chart_variant(chart_mode(config))))
            .replace("APP", &format!("ChartAppearance::{}", chart_appearance(&config.variant))),
        "radar-chart" => r##"let data = [
    ("Focus", 72.0, 56.0),
    ("Learning", 82.0, 64.0),
    ("Making", 60.0, 84.0),
    ("Rest", 58.0, 72.0),
    ("Connection", 76.0, 66.0),
]
.into_iter()
.map(|(dim, notes, ideas)| ChartPoint::new(dim, [("notes", Some(notes)), ("ideas", Some(ideas))]))
.collect::<Vec<_>>();
let series = vec![
    ChartSeries::new("notes", "This month").with_role(ChartRole::Series1),
    ChartSeries::new("ideas", "Last month").with_role(ChartRole::Series3),
];

rsx! {
    RadarChart {
        data,
        series,
        max: Some(100.0),
        variant: VAR,
        appearance: Some(APP),
        summary: Some(ChartSummary {
            label: "This month · observed mean".into(),
            value: rsx! { "69.6" },
            detail: Some("5 of 5 source observations. Missing values are not counted.".into()),
        }),
        caption: "A little more balance",
        description: "Five measures on a shared scale of one hundred. Inspect the table when an observation is missing.",
        show_table: true,
    }
}"##
            .replace("VAR", &format!("RadarChartVariant::{}", radar_chart_variant(chart_mode(config))))
            .replace("APP", &format!("ChartAppearance::{}", chart_appearance(&config.variant))),
        "radial-chart" => r##"let data = vec![
    ChartSlice { label: "Weekly review".into(), value: Some(82.0), role: Some(ChartRole::Series1) },
    ChartSlice { label: "Reading goal".into(), value: Some(64.0), role: Some(ChartRole::Series2) },
    ChartSlice { label: "Project notes".into(), value: Some(74.0), role: Some(ChartRole::Series3) },
];

rsx! {
    RadialChart {
        data,
        max: 100.0,
        variant: VAR,
        appearance: Some(APP),
        summary: Some(ChartSummary {
            label: "Weekly review".into(),
            value: rsx! { "82%" },
            detail: Some("This goal has its own target of 100. Other rings are independent goals.".into()),
        }),
        caption: "Progress with room to grow",
        description: "Three independent goals, each measured against one hundred; their percentages must not be added.",
        show_table: true,
    }
}"##
            .replace("VAR", &format!("RadialChartVariant::{}", radial_chart_variant(chart_mode(config))))
            .replace("APP", &format!("ChartAppearance::{}", chart_appearance(&config.variant))),
        "scroll-reveal" => r##"let mut manual = use_signal(|| false);
let mut progress = use_signal(|| 0.5_f64);
let mut target = use_signal(|| None::<web_sys::HtmlElement>);
let pct = format!("{:.0}", progress() * 100.0);

rsx! {
    if manual() {
        ScrollReveal {
            text: "Make room for meaningful work. Let the small things find their place.",
            size: SIZE, progress: Some(progress()),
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
            use wasm_bindgen::JsCast;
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
            size: SIZE, scroll_target: target,
        }
        div { style: "min-height:280px" }
    }
    Button { aria_pressed: if manual() { "true" } else { "false" }, onclick: move |_| manual.toggle(),
        if manual() { "Follow scroll" } else { "Manual progress" }
    }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size))),
        "semantic-bloom" => r##"let mut word = use_signal(|| "Ariadyne".to_string());
let mut paused = use_signal(|| false);

rsx! {
    Input { aria_label: "Wordmark", maxlength: 24, value: word, oninput: move |e: FormEvent| word.set(e.value()) }
    SemanticBloom { text: word(), tone: TONE, paused: paused() }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("TONE", &format!("SemanticBloomTone::{}", semantic_bloom_tone(&config.tone))),
        "text-reveal" => r##"let mut replay = use_signal(|| 0u64);

rsx! {
    div { style: "display:grid;gap:24px;max-width:560px",
        Meta { "A thought finding its form" }
        TextReveal {
            as_tag: TextRevealAs::H2, text: "Good things take shape.",
            variant: VAR, split: APP, duration: 800.0, replay_key: replay(),
            style: "font:500 clamp(36px,8vw,64px)/1.15 var(--font-display);letter-spacing:-.03em;margin:0",
        }
        BodySecondary { "A gentle reveal with readable text, natural wrapping and a still state whenever you need it." }
        Button { style: "justify-self:start", onclick: move |_| replay += 1, "Replay" }
    }
}"##
            .replace("VAR", &format!("TextRevealVariant::{}", text_reveal_variant(&config.variant)))
            .replace("APP", &format!("TextRevealSplit::{}", text_reveal_split(&config.appearance))),
        "text-ribbon" => r##"let mut paused = use_signal(|| false);

rsx! {
    TextRibbon { text: "A little room for wonder", guide: true, draggable: true, shape: VAR, tone: TONE, paused: paused() }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("VAR", &format!("TextRibbonShape::{}", text_ribbon_shape(&config.variant)))
            .replace("TONE", &format!("TextRibbonTone::{}", text_ribbon_tone(&config.tone))),
        "typography-vortex" => r##"let mut pulse = use_signal(|| 0u64);
let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    TypographyVortex {
        key: "{replay}",
        text: "Ideas find their orbit",
        rings: RINGS,
        size: SIZE, paused: paused(), pulse: pulse(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("RINGS", if config.variant == "focused" { "4.0" } else { "8.0" }),
        "variable-proximity" => r##"let mut paused = use_signal(|| false);

rsx! {
    VariableProximity {
        text: "PHRASE", variant: VAR,
        size: SIZE, paused: paused(),
    }
    Button { onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("PHRASE", if config.variant == "pressure" { "Give ideas room" } else { "Closer feels different" })
            .replace("VAR", &format!("VariableProximityVariant::{}", variable_proximity_variant(&config.variant))),
        "warp-text" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    WarpText {
        key: "{replay}",
        text: "A little less rigid.",
        strength: STRENGTH,
        size: SIZE, paused: paused(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("STRENGTH", if config.variant == "gentle" { "7.0" } else { "20.0" }),
        "word-relay" => r##"let mut index = use_signal(|| 0usize);
let mut auto = use_signal(|| false);

rsx! {
    div { style: "display:grid;gap:24px;width:100%;max-width:600px",
        Meta { "Words with a little room to move" }
        h2 { style: "font:500 clamp(32px,7vw,48px)/1.45 var(--font-display);margin:0;letter-spacing:-.025em",
            "Make "
            WordRelay {
                words: vec!["room to think".into(), "a little wonder".into(), "space to grow".into()],
                index: Some(index()), on_index_change: move |i| index.set(i), auto: auto(),
                split: APP, tone: TONE,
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
}"##
            .replace("APP", &format!("WordRelaySplit::{}", word_relay_split(&config.appearance)))
            .replace("TONE", &format!("WordRelayTone::{}", word_relay_tone(&config.tone))),
        "word-stream" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    WordStream {
        text: "One clear thought | room to explore | work that feels yours",
        drift: DRIFT,
        word_gap: WORD_GAP,
        size: SIZE, paused: paused(), replay_key: replay(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("DRIFT", if config.variant == "calm" { "3.0" } else { "12.0" })
            .replace("WORD_GAP", if config.variant == "calm" { "400.0" } else { "250.0" }),
        "writing-caret" => r##"let mut replay = use_signal(|| 0u64);
let mut active = use_signal(|| false);
let brief = SHORT;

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
}"##
            .replace("SHORT", &(config.appearance != "extended").to_string()),
        "zoom-words" => r##"let mut paused = use_signal(|| false);
let mut replay = use_signal(|| 0u64);

rsx! {
    ZoomWords {
        text: "Small steps make room",
        zoom: ZOOM,
        size: SIZE, paused: paused(), replay_key: replay(),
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
}"##
            .replace("SIZE", &format!("ReferenceTextSize::{}", reference_text_size(&config.size)))
            .replace("ZOOM", if config.variant == "wide" { "1.15" } else { "1.7" }),
_=>return String::new(), };
    let body = body
        .lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let imports = if name == "appearance" {
        "use ariadyne_ui::{\n    theme::{ColorParseError, ROSE_PINE_ATTRIBUTION, ThemeAccents, ThemeMode, ThemeSurfaces, grove_theme},\n    ui::*,\n};"
    } else if matches!(name, "text-reveal" | "word-relay") {
        "use ariadyne_ui::ui::{Meta, *};"
    } else {
        "use ariadyne_ui::ui::*;"
    };
    format!(
        "{imports}\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n{body}\n}}\n"
    )
}
