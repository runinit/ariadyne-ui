use cojeev_ui::ui::{ClickSpark, ReferenceFieldTone};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn click_spark_default_markup() {
    let html = render_element(rsx! { ClickSpark {} });

    assert!(html.contains(r#"data-slot="click-spark""#), "{html}");
    assert!(
        html.contains(r#"class="v-reference-field v-click-spark""#),
        "{html}"
    );
    assert!(html.contains(r#"data-tone="pink""#), "{html}");
    assert!(html.contains(r#"data-running="false""#), "{html}");
    assert!(html.contains(r#"height:320px"#), "{html}");
    assert!(html.contains(r#"<canvas"#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
}

#[test]
fn click_spark_tone_and_height_clamping() {
    let low = render_element(rsx! {
        ClickSpark { tone: ReferenceFieldTone::Blue, height: 40.0 }
    });
    assert!(low.contains(r#"data-tone="blue""#), "{low}");
    assert!(low.contains(r#"height:120px"#), "{low}");

    let high = render_element(rsx! {
        ClickSpark { tone: ReferenceFieldTone::Olive, height: 2400.0 }
    });
    assert!(high.contains(r#"data-tone="olive""#), "{high}");
    assert!(high.contains(r#"height:1000px"#), "{high}");
}

#[test]
fn click_spark_children_and_caller_attributes() {
    let html = render_element(rsx! {
        ClickSpark {
            id: "spark-host",
            class: "extra",
            style: "margin-top: 8px",
            "data-test": "ok",
            button { "Trigger" }
        }
    });

    assert!(html.contains(r#"id="spark-host""#), "{html}");
    assert!(
        html.contains(r#"v-reference-field v-click-spark extra"#),
        "{html}"
    );
    assert!(html.contains("margin-top: 8px"), "{html}");
    assert!(html.contains(r#"height:320px"#), "{html}");
    assert!(html.contains(r#"data-test="ok""#), "{html}");
    assert!(html.contains(r#"<button>Trigger</button>"#), "{html}");
}
