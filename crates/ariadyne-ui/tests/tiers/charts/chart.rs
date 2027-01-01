//! Server-rendered markup contract for Chart components.

use crate::common;

use ariadyne_ui::{
    theme::{ThemeMode, ThemeScope, builtin_themes, paper_theme},
    ui::*,
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn bars_distinguish_missing_from_zero_and_preserve_caller_attributes() {
    let html = render(|| {
        let data = vec![
            ChartDatum::new("Zero", Some(0.0)),
            ChartDatum::new("Unknown", None),
            ChartDatum::new("High", Some(24.0)),
        ];
        rsx! {
            ChartContainer { class: "caller",
                Chart { data, caption: "Hours", aria_label: "Custom hours" }
                ChartAxis { b { "Start" } span { "End" } }
                ChartBar { value: 150.0, variant: ChartBarVariant::Ink, style: "color:red", title: "Extra" }
            }
        }
    });
    assert_has(
        &html,
        &[
            "<figure",
            "chart-container",
            "caller",
            "v-bars",
            r#"role="img""#,
            r#"aria-label="Custom hours""#,
            r#"aria-label="Unknown: missing""#,
            r#"title="Zero: 0""#,
            "data-missing",
            "-dash",
            "-ink",
            "--p:100%",
            "color:red",
            "Extra",
            "chart-axis",
            r#"data-part="label""#,
            "chart-data-table",
            "v-sr",
            "Hours",
            "Not observed",
            "—",
        ],
    );
    assert_eq!(html.matches("data-missing").count(), 1);
    assert_lacks(&html, &["Unknown: 0", "NaN", "Infinity"]);
}

#[test]
fn line_title_paths_and_ranked_content_forward_attributes() {
    let html = render(|| {
        rsx! {
            ChartLine { caption: "Trend", data: vec![ChartDatum::new("April", Some(4.0))],
                view_box: "0 0 90 60",
                ChartLinePath { d: "M1 2L3 4", class: "trace" }
                ChartLinePath { variant: ChartLinePathVariant::Next, d: "M3 4L5 6" }
                ChartLinePath { variant: ChartLinePathVariant::Cross, d: "M3 0V8" }
            }
            ChartRankedRow { id: "first",
                ChartRankedLabel { b { "April" } }
                ChartRankedValue { "4" span { class: "u", "days" } }
            }
        }
    });
    assert_has(
        &html,
        &[
            "chart-line",
            r#"viewBox="0 0 90 60""#,
            r#"role="img""#,
            "aria-labelledby",
            "<title",
            "Trend",
            "chart-line-path",
            "-hist",
            "-next",
            "-cross",
            "trace",
            "M1 2L3 4",
            "chart-data-table",
            "chart-ranked-row",
            "first",
            "chart-ranked-label",
            "chart-ranked-value",
            "April",
            "days",
        ],
    );
    assert_lacks(&html, &["Not observed", ">Note<"]);
}

#[test]
fn ring_filters_invalid_amounts_clamps_width_and_supplies_percentages() {
    let html = render(|| {
        let segments = [
            ("Read", 3.0),
            ("Write", 1.0),
            ("Negative", -1.0),
            ("Invalid", f64::NAN),
        ]
        .into_iter()
        .map(|(name, value)| ChartRingSegment {
            label: name.into(),
            value,
            role: ChartRingRole::Track,
        })
        .collect::<Vec<_>>();
        rsx! { ChartRing { segments, draw: true, stroke_width: 90.0, unit: "h" } }
    });
    assert_has(
        &html,
        &[
            "chart-ring",
            "-draw",
            r#"data-sw="49""#,
            r#"data-segs="track:3,track:1""#,
            r#"stroke="var(--v-beige)""#,
            "Ring chart — total 4 h; a data table follows",
            "stroke-dasharray",
            "chart-ring-center",
            "data-total",
            "75%",
            "25%",
        ],
    );
    assert_lacks(&html, &["Negative", "Invalid", "NaN", "data-empty"]);
}

#[test]
fn ring_without_table_describes_shares_and_accepts_custom_center() {
    let html = render(|| {
        rsx! {
            ChartRing {
                segments: vec![ChartRingSegment { label: "Reading".into(), value: 2.5, role: ChartRingRole::Series2 }],
                unit: "h", show_table: false,
                ChartRingCenter { "Custom total" }
            }
            ChartRing { segments: Vec::new(), show_table: false }
        }
    });
    assert_has(
        &html,
        &[
            "total 2.5 h; Reading: 2.5 h",
            r#"stroke="var(--chart-2)""#,
            "Custom total",
            "data-empty",
            "No data to plot.",
        ],
    );
    assert_lacks(&html, &["chart-data-table"]);
}

#[test]
fn dataset_and_expanded_table_have_accessible_labels() {
    let html = render(|| {
        let disabled = use_signal(|| true);
        let options = vec![ChartDatasetOption {
            label: "Week".into(),
            value: "week".into(),
        }];
        let data = vec![ChartDatum {
            note: Some("Pending".into()),
            ..ChartDatum::new("Sun", None)
        }];
        rsx! {
            ChartDatasetSelect { value: "week", options, disabled, on_value_change: |_: String| {} }
            ChartDataTable { data, caption: "Minutes", visually_hidden: false }
        }
    });
    assert_has(
        &html,
        &[
            "v-chart-control",
            "Sample data",
            "for=",
            "aria-labelledby",
            r#"role="combobox""#,
            r#"data-disabled="true""#,
            "Week",
            "v-chart-values",
            r#"aria-label="Minutes values""#,
            "chart-data-table",
            "Pending",
            "—",
        ],
    );
    assert_lacks(&html, &["Not observed"]);
}

#[test]
fn frame_preserves_source_rows_and_exposes_measured_plot_contract() {
    let html = render(|| {
        let data = vec![ChartPoint::new(
            "Wed",
            [("a", Some(0.0)), ("b", Some(f64::INFINITY))],
        )];
        let series = vec![
            ChartSeries::new("a", "Read"),
            ChartSeries::new("b", "Write"),
        ];
        rsx! {
            ChartFrame {
                data, series, caption: "Minutes", description: "By day", appearance: ChartAppearance::Brief,
                class: "custom-frame",
                plot: |plot: ChartPlotState| rsx! { g { "data-count": "{plot.series.len()}" } },
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-chart-frame",
            "custom-frame",
            "aria-labelledby",
            "aria-describedby",
            "By day",
            r#"data-appearance="brief""#,
            "Source observations",
            "Includes rows with missing values.",
            "Minutes visible data",
            r#"aria-pressed="true""#,
            "chart-plot",
            "chart-svg",
            r#"viewBox="0 0 640 300""#,
            r#"role="group""#,
            r#"tabindex="0""#,
            "Use arrow keys",
            r#"data-count="2""#,
            r#"role="status""#,
            r#"aria-live="polite""#,
            "Show data",
            r#"aria-expanded="false""#,
            "aria-controls",
            r#"data-table-visible="false""#,
            "Wed · Read",
            "Wed · Write",
            "Not observed",
            ">0<",
        ],
    );
    assert_eq!(html.matches("<tr").count(), 3);
    assert_lacks(
        &html,
        &[
            "Infinity",
            "chart-empty",
            "role=\"tooltip\"",
            "chart-table-pagination",
            "Minutes (rows",
        ],
    );
}

fn observations(count: usize) -> (Vec<ChartPoint>, Vec<ChartSeries>) {
    let keys = ["A", "B", "C", "D"];
    let series = keys.map(|key| ChartSeries::new(key, key)).to_vec();
    let data = (0..count)
        .map(|i| ChartPoint::new(format!("Point {i}"), keys.map(|key| (key, Some(i as f64)))))
        .collect();
    (data, series)
}

#[test]
fn large_frame_and_bar_chart_only_mount_the_first_page_of_observations() {
    fn assert_first_page(html: &str, expanded: bool) {
        assert_eq!(html.matches("<tr").count(), 101);
        assert!(html.contains("Point 24 · D"));
        assert!(!html.contains("Point 25 · A"));
        assert!(html.contains("Readings (rows 1–100 of 40000, page 1 of 400)"));
        let controls = html
            .split_once(r#"data-slot="chart-table-pagination""#)
            .expect("pagination")
            .1;
        let class = if expanded {
            "v-chart-frame__footer"
        } else {
            "v-sr"
        };
        assert!(html.split('<').any(
            |tag| tag.contains(r#"data-slot="chart-table-pagination""#) && tag.contains(class)
        ));
        assert!(controls.contains(r#"aria-live="polite""#));
        assert!(controls.contains("Previous"));
        assert!(controls.contains("Next"));
        let (previous, next) = controls.split_once("Previous").unwrap();
        assert!(previous.contains(r#"aria-disabled="true""#));
        assert!(!next.contains(r#"aria-disabled="true""#));
    }

    let frame = render(|| {
        let (data, series) = observations(10_000);
        rsx! {
            ChartFrame {
                data, series, caption: "Readings",
                plot: |_: ChartPlotState| rsx! { g {} },
            }
        }
    });
    assert_first_page(&frame, false);
    let bars = render(|| {
        let (data, series) = observations(10_000);
        rsx! { BarChart { data, series, caption: "Readings", table_visible: true } }
    });
    assert_first_page(&bars, true);
}

#[test]
fn exactly_one_page_preserves_the_full_plain_table() {
    let html = render(|| {
        let (data, series) = observations(25);
        rsx! { BarChart { data, series, caption: "Readings", table_visible: true } }
    });
    assert_eq!(html.matches("<tr").count(), 101);
    assert_has(
        &html,
        &[
            "Point 0 · A",
            "Point 24 · D",
            ">Readings</caption>",
            r#"aria-label="Readings values""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            "chart-table-pagination",
            "Readings (rows",
            "Previous",
            "Next",
        ],
    );
}

#[test]
fn ledger_keeps_missing_rows_visible_when_no_marks_can_be_drawn() {
    let html = render(|| {
        rsx! {
            ChartFrame {
                data: vec![ChartPoint::new("Mon", [("a", None)])],
                series: vec![ChartSeries::new("a", "Hours")],
                appearance: ChartAppearance::Ledger, legend_mode: ChartLegendMode::Points,
                empty_message: "Nothing recorded",
                plot: |_: ChartPlotState| rsx! { g { id: "unexpected" } },
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-table-visible="true""#,
            "v-chart-empty",
            "Nothing recorded",
            "Mon",
            "v-chart-values",
            "Not observed",
            "chart-data-table",
        ],
    );
    assert_lacks(
        &html,
        &["unexpected", "chart-svg", "Show data", "Hide data"],
    );
}

#[test]
fn visible_data_table_preserves_v_table_and_bars_have_img_role() {
    let html = render(|| {
        rsx! {
            Chart {
                data: vec![ChartDatum::new("Mon", Some(12.0))],
                caption: "Hours",
            }
            ChartDataTable {
                data: vec![ChartDatum::new("Mon", Some(12.0))],
                caption: "Visible hours",
                visually_hidden: false,
            }
        }
    });
    assert_has(&html, &[r#"class="v-table""#, r#"role="img""#]);
    assert!(
        html.split('<')
            .any(|tag| tag.contains(r#"data-slot="chart-bar""#) && tag.contains(r#"role="img""#))
    );
    assert_lacks(&html, &[r#"class="v-sr""#]);
}

#[test]
fn all_eight_theme_scopes_propagate_chart_tokens_and_preserve_non_color_channels() {
    fn tag_by_id<'a>(html: &'a str, id: &str) -> &'a str {
        let needle = format!(r#"id="{id}""#);
        let pos = html.find(&needle).unwrap();
        let start = html[..pos].rfind('<').unwrap();
        let end = html[pos..].find('>').unwrap() + pos;
        &html[start..=end]
    }

    fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
        let needle = format!(r#"{name}=""#);
        let start = tag.find(&needle).unwrap() + needle.len();
        let end = tag[start..].find('"').unwrap() + start;
        &tag[start..end]
    }

    fn token<'a>(style: &'a str, name: &str) -> Option<&'a str> {
        style.split(';').find_map(|decl| {
            let (k, v) = decl.split_once(':')?;
            (k.trim() == name).then_some(v.trim())
        })
    }

    let html = render(|| {
        let make_points = || {
            vec![
                ChartPoint::new(
                    "Q1",
                    [
                        ("s1", Some(42.0)),
                        ("s2", Some(31.0)),
                        ("s3", Some(27.0)),
                        ("s4", Some(19.0)),
                        ("s5", Some(35.0)),
                    ],
                ),
                ChartPoint::new(
                    "Q2",
                    [
                        ("s1", Some(28.0)),
                        ("s2", Some(44.0)),
                        ("s3", Some(22.0)),
                        ("s4", Some(36.0)),
                        ("s5", Some(29.0)),
                    ],
                ),
                ChartPoint::new(
                    "Q3",
                    [
                        ("s1", Some(39.0)),
                        ("s2", Some(26.0)),
                        ("s3", Some(41.0)),
                        ("s4", Some(24.0)),
                        ("s5", Some(33.0)),
                    ],
                ),
            ]
        };
        let make_series = || {
            vec![
                ChartSeries::new("s1", "Alpha").with_role(ChartRole::Series1),
                ChartSeries::new("s2", "Beta").with_role(ChartRole::Series2),
                ChartSeries::new("s3", "Gamma").with_role(ChartRole::Series3),
                ChartSeries::new("s4", "Delta").with_role(ChartRole::Series4),
                ChartSeries::new("s5", "Epsilon").with_role(ChartRole::Series5),
            ]
        };
        let make_slices = || {
            vec![
                ChartSlice::new("Alpha", Some(32.0)).with_role(ChartRole::Series1),
                ChartSlice::new("Beta", Some(24.0)).with_role(ChartRole::Series2),
                ChartSlice::new("Gamma", Some(18.0)).with_role(ChartRole::Series3),
                ChartSlice::new("Delta", Some(14.0)).with_role(ChartRole::Series4),
                ChartSlice::new("Epsilon", Some(12.0)).with_role(ChartRole::Series5),
            ]
        };

        let themes = builtin_themes();
        rsx! {
            ThemeScope {
                id: "scope-outer",
                theme: Some(paper_theme()),
                mode: Some(ThemeMode::Light),
                contrast: Some(60.0),
                for spec in themes {
                    for mode in [ThemeMode::Light, ThemeMode::Dark] {
                        {
                            let id = format!("scope-{}-{}", spec.id, mode.as_str());
                            let full = matches!(spec.id.as_str(), "paper" | "clay" | "orchid" | "rose-pine-moon");
                            rsx! {
                                ThemeScope {
                                    key: "{id}",
                                    id: "{id}",
                                    theme: Some(spec.clone()),
                                    mode: Some(mode),
                                    contrast: Some(60.0),
                                    BarChart { data: make_points(), series: make_series(), caption: "Bars" }
                                    PieChart { data: make_slices(), variant: PieChartVariant::Donut, caption: "Donut" }
                                    if full {
                                        LineChart { data: make_points(), series: make_series(), caption: "Lines" }
                                        RadialChart { data: make_slices(), caption: "Radial" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    let expectations = [
        (
            "scope-paper-light",
            ["#b76e97", "#3d91dd", "#74964f", "#8d6804", "#775eba"],
            "#016766",
        ),
        (
            "scope-paper-dark",
            ["#f791ca", "#87c3ff", "#a7cc83", "#bb9549", "#a48cec"],
            "#a8bc75",
        ),
        (
            "scope-tide-light",
            ["#9250a0", "#0a88cc", "#0e8264", "#a88404", "#bc5146"],
            "#6a9589",
        ),
        (
            "scope-tide-dark",
            ["#b886c4", "#48b1f8", "#76d7b5", "#e2b842", "#f38275"],
            "#8bc3b2",
        ),
        (
            "scope-grove-light",
            ["#b04559", "#01769a", "#579d47", "#926f05", "#8469c7"],
            "#05685d",
        ),
        (
            "scope-grove-dark",
            ["#e47384", "#60d0fe", "#99cf8e", "#d8aa32", "#a88eef"],
            "#b1ca78",
        ),
        (
            "scope-clay-light",
            ["#b35025", "#497db7", "#3f7c45", "#a38131", "#109d97"],
            "#016670",
        ),
        (
            "scope-clay-dark",
            ["#f0875e", "#6a9fdb", "#94d398", "#e7b643", "#52c6c0"],
            "#b7c281",
        ),
        (
            "scope-orchid-light",
            ["#8152aa", "#018fa9", "#577832", "#a98738", "#ad4979"],
            "#85926d",
        ),
        (
            "scope-orchid-dark",
            ["#ac8ace", "#03d0f3", "#9dcc68", "#c39308", "#f3a1c4"],
            "#b7c993",
        ),
        (
            "scope-graphite-light",
            ["#ab4a7e", "#166eb9", "#5e9a61", "#94711f", "#9a80c5"],
            "#859078",
        ),
        (
            "scope-graphite-dark",
            ["#f58dc2", "#8fc6ff", "#77b378", "#c49209", "#aa85e4"],
            "#b4c3a0",
        ),
        (
            "scope-rose-pine-light",
            ["#ac4259", "#2676a5", "#159d98", "#b57d00", "#9a7ad9"],
            "#286983",
        ),
        (
            "scope-rose-pine-dark",
            ["#d7828f", "#58a4d5", "#55cac4", "#daab64", "#c9b2ff"],
            "#9ccfd8",
        ),
        (
            "scope-rose-pine-moon-light",
            ["#ac4259", "#2676a5", "#159d98", "#b57d00", "#9a7ad9"],
            "#286983",
        ),
        (
            "scope-rose-pine-moon-dark",
            ["#d7828f", "#58a4d5", "#55cac4", "#daab64", "#c9b2ff"],
            "#9ccfd8",
        ),
    ];
    for (id, expected, pos) in expectations {
        let style = attr(tag_by_id(&html, id), "style");
        for (idx, hex) in expected.into_iter().enumerate() {
            let key = format!("--chart-{}", idx + 1);
            assert_eq!(token(style, &key), Some(hex), "{id}: {key}");
        }
        assert_eq!(
            token(style, "--chart-positive"),
            Some(pos),
            "{id}: --chart-positive"
        );
    }

    assert_has(
        &html,
        &[
            "var(--chart-1)",
            "var(--chart-2)",
            "var(--chart-3)",
            "var(--chart-4)",
            "var(--chart-5)",
            "Alpha",
            "Beta",
            "Gamma",
            "Delta",
            "Epsilon",
            "Show data",
            r#"data-slot="chart-data-table""#,
            r#"aria-label="Bars visible data""#,
            r#"aria-label="Lines visible data""#,
            r#"aria-label="Donut visible data""#,
            r#"aria-label="Radial visible data""#,
        ],
    );
    assert_lacks(&html, &[r##"fill="#b76e97""##, r##"fill="#b35025""##]);
}
