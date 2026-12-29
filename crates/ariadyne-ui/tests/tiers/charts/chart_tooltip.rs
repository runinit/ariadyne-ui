//! Server-rendered markup contract for ChartTooltip.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

fn sample_data() -> ChartTooltipData {
    ChartTooltipData::new(
        "Morning",
        vec![
            ChartTooltipItem::new("Notes", Some(18.0)).with_role(ChartRole::Series1),
            ChartTooltipItem::new("Ideas", Some(10.0)).with_role(ChartRole::Series2),
            ChartTooltipItem::new("Archive", None).with_role(ChartRole::Series3),
        ],
    )
}

#[test]
fn renders_nothing_when_inactive() {
    let html = render(|| rsx! { ChartTooltip {} });
    assert_lacks(
        &html,
        &[r#"role="tooltip""#, r#"data-slot="chart-tooltip""#],
    );
}

#[test]
fn renders_compare_tooltip_with_card_and_color_keys() {
    let html = render(|| {
        rsx! {
            ChartTooltip {
                id: "tip-1".to_string(),
                active: Some(sample_data()),
                position: PlotPoint { x: 40.0, y: 45.0 },
                bounds: ChartTooltipBounds { width: 320.0, height: 280.0 },
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="tip-1""#,
            r#"role="tooltip""#,
            r#"data-slot="chart-tooltip""#,
            r#"data-presentation="compare""#,
            r#"class="v-chart-tooltip""#,
            r#"class="v-card v-chart-tooltip__card""#,
            r#"data-morph="none""#,
            r#"class="v-chart-tooltip__label""#,
            "Morning",
            r#"class="v-chart-key""#,
            r#"aria-hidden="true""#,
            "var(--chart-1)",
            "var(--chart-2)",
            "var(--chart-3)",
            "Notes",
            "18",
            "Ideas",
            "10",
            "Archive",
            "No observation",
            "translateX(",
            "translateY(",
        ],
    );
    assert_lacks(&html, &["v-chart-tooltip__total", "v-chart-tooltip__rank"]);
}

#[test]
fn renders_summary_total_known_subtotal_and_not_observed() {
    let all_known = render(|| {
        rsx! {
            ChartTooltip {
                active: Some(ChartTooltipData::new(
                    "Tue",
                    vec![
                        ChartTooltipItem::new("Notes", Some(1200.0)),
                        ChartTooltipItem::new("Ideas", Some(34.0)),
                    ],
                )),
                presentation: ChartTooltipPresentation::Summary,
            }
        }
    });
    assert_has(
        &all_known,
        &[
            r#"data-presentation="summary""#,
            r#"class="v-chart-tooltip__total""#,
            "Total",
            "1,234",
        ],
    );

    let partial = render(|| {
        rsx! {
            ChartTooltip {
                active: Some(sample_data()),
                presentation: ChartTooltipPresentation::Summary,
            }
        }
    });
    assert_has(&partial, &["Known subtotal", "28"]);

    let none_known = render(|| {
        rsx! {
            ChartTooltip {
                active: Some(ChartTooltipData::new(
                    "Gap",
                    vec![ChartTooltipItem::new("Notes", None)],
                )),
                presentation: ChartTooltipPresentation::Summary,
            }
        }
    });
    assert_has(&none_known, &["Known subtotal", "Not observed"]);
}

#[test]
fn renders_ranked_order_with_rank_labels_and_missing_last() {
    let html = render(|| {
        rsx! {
            ChartTooltip {
                active: Some(ChartTooltipData::new(
                    "Wed",
                    vec![
                        ChartTooltipItem::new("Low", Some(5.0)),
                        ChartTooltipItem::new("Missing", None),
                        ChartTooltipItem::new("High", Some(42.0)),
                    ],
                )),
                presentation: ChartTooltipPresentation::Ranked,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-presentation="ranked""#,
            r#"class="v-chart-tooltip__rank""#,
            r#"aria-label="Rank 1""#,
            "01",
            r#"aria-label="Rank 2""#,
            "02",
            r#"aria-label="Rank 3""#,
            "03",
        ],
    );
    let high_pos = html.find("High");
    let low_pos = html.find("Low");
    let missing_pos = html.find("Missing");
    assert!(high_pos < low_pos && low_pos < missing_pos);
    // Ranked rows preserve original swatch indices (High was index 2 -> --chart-3).
    let high_row_pos = html.find("var(--chart-3)").expect("var(--chart-3) present");
    let low_row_pos = html.find("var(--chart-1)").expect("var(--chart-1) present");
    let missing_row_pos = html.find("var(--chart-2)").expect("var(--chart-2) present");
    assert!(high_row_pos < low_row_pos && low_row_pos < missing_row_pos);
}

#[test]
fn bounds_visible_rows_and_exposes_overflow_in_sr_only_text() {
    let html = render(|| {
        let items = (1..=8)
            .map(|i| ChartTooltipItem::new(format!("Series {i}"), Some(i as f64 * 10.0)))
            .collect();
        rsx! {
            ChartTooltip {
                active: Some(ChartTooltipData::new("Busy", items)),
                bounds: ChartTooltipBounds { width: 320.0, height: 280.0 },
            }
        }
    });
    assert_has(
        &html,
        &[
            "+2 more series",
            r#"class="sr-only""#,
            "Series 7: 70; Series 8: 80",
        ],
    );
}

#[test]
fn renders_empty_state_when_items_are_empty() {
    let html = render(|| {
        rsx! {
            ChartTooltip {
                active: Some(ChartTooltipData::new("Empty", vec![])),
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-chart-tooltip__empty""#,
            "No observations for this point.",
        ],
    );
}

#[test]
fn merges_caller_attributes_and_uses_custom_value_formatter() {
    let html = render(|| {
        let formatter = Callback::new(|v: f64| format!("{v:.0} pts"));
        rsx! {
            ChartTooltip {
                active: Some(ChartTooltipData::new(
                    "Thu",
                    vec![ChartTooltipItem::new("Notes", Some(26.0))],
                )),
                value_formatter: Some(formatter),
                class: "custom-tip",
                "data-testid": "my-tooltip",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-chart-tooltip custom-tip""#,
            r#"data-testid="my-tooltip""#,
            "26 pts",
        ],
    );
}
