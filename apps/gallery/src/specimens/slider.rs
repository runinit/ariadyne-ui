use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut organic = use_signal(|| vec![45.0]);
    let mut line = use_signal(|| vec![60.0]);
    let mut segmented = use_signal(|| vec![50.0]);
    let mut rubber = use_signal(|| vec![30.0]);
    let mut range = use_signal(|| vec![20.0, 70.0]);
    let mut rtl = use_signal(|| vec![35.0]);
    let mut vertical = use_signal(|| vec![68.0]);

    let stack = "display:grid;gap:14px;width:100%;max-width:320px;min-width:0";
    let organic_out = organic()[0];
    let line_out = line()[0];
    let seg_out = segmented()[0];
    let rubber_out = rubber()[0];
    let range_vals = range();
    let range_lo = range_vals[0];
    let range_hi = range_vals[1];
    let rtl_out = rtl()[0];
    let vert_out = vertical()[0];

    rsx! {
        div { style: "margin-bottom:12px;display:flex;gap:8px;flex-wrap:wrap",
            button {
                id: "bump",
                onclick: move |_| {
                    organic.set(vec![80.0]);
                    rubber.set(vec![90.0]);
                    range.set(vec![15.0, 85.0]);
                },
                "Bump"
            }
            button {
                id: "reset",
                onclick: move |_| {
                    organic.set(vec![45.0]);
                    rubber.set(vec![30.0]);
                    range.set(vec![20.0, 70.0]);
                },
                "Reset"
            }
        }
        div { style: stack,
            SliderWrapper {
                SliderRow {
                    Label { "Organic" }
                    SliderOutput { "{organic_out}" "%" }
                }
                Slider {
                    id: "s-organic",
                    value: organic,
                    on_value_change: move |v| organic.set(v),
                    thumb_label: SliderThumbLabel::text("Organic"),
                }
            }
            SliderWrapper {
                SliderRow {
                    Label { "Pink line" }
                    SliderOutput { "{line_out}" "%" }
                }
                Slider {
                    id: "s-line",
                    variant: SliderVariant::Pink,
                    appearance: SliderAppearance::Line,
                    value: line,
                    on_value_change: move |v| line.set(v),
                    thumb_label: SliderThumbLabel::text("Pink line"),
                }
            }
            SliderWrapper {
                SliderRow {
                    Label { "Segmented" }
                    SliderOutput { "{seg_out}" "%" }
                }
                Slider {
                    id: "s-segmented",
                    appearance: SliderAppearance::Segmented,
                    range: SliderRange::default().with_step(25.0),
                    value: segmented,
                    on_value_change: move |v| segmented.set(v),
                    thumb_label: SliderThumbLabel::text("Segmented"),
                }
            }
            SliderWrapper {
                SliderRow {
                    Label { "Rubber" }
                    SliderOutput { "{rubber_out}" "%" }
                }
                Slider {
                    id: "s-rubber",
                    appearance: SliderAppearance::Rubber,
                    value: rubber,
                    on_value_change: move |v| rubber.set(v),
                    thumb_label: SliderThumbLabel::text("Rubber"),
                }
            }
            SliderWrapper {
                SliderRow {
                    Label { "Range" }
                    SliderOutput { "{range_lo}" "–" "{range_hi}" }
                }
                Slider {
                    id: "s-range",
                    min_steps_between_thumbs: 5.0,
                    value: range,
                    on_value_change: move |v| range.set(v),
                    thumb_label: SliderThumbLabel::by_index(|i| {
                        if i == 0 {
                            "Interval start".to_string()
                        } else {
                            "Interval end".to_string()
                        }
                    }),
                }
            }
            SliderWrapper {
                SliderRow {
                    Label { "RTL" }
                    SliderOutput { "{rtl_out}" "%" }
                }
                Slider {
                    id: "s-rtl",
                    dir: Direction::Rtl,
                    value: rtl,
                    on_value_change: move |v| rtl.set(v),
                    thumb_label: SliderThumbLabel::text("RTL"),
                }
            }
            SliderWrapper {
                SliderRow {
                    Label { "Disabled" }
                    SliderOutput { "40%" }
                }
                Slider {
                    id: "s-disabled",
                    default_value: vec![40.0],
                    disabled: true,
                    thumb_label: SliderThumbLabel::text("Disabled"),
                }
            }
            div { style: "display:flex;align-items:center;gap:16px",
                Slider {
                    id: "s-vertical",
                    orientation: SliderOrientation::Vertical,
                    value: vertical,
                    on_value_change: move |v| vertical.set(v),
                    thumb_label: SliderThumbLabel::text("Voice mix"),
                    style: "--h:120px",
                }
                div { style: "display:grid;gap:4px",
                    Label { "Voice mix" }
                    SliderOutput { "{vert_out}" "%" }
                }
            }
        }
    }
}
