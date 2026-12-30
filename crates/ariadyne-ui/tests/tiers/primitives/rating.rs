//! Server-rendered rating semantics and caller attributes.

use crate::common;

use ariadyne_ui::ui::{Direction, Rating};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn editable_rating_has_one_selection_and_merges_attributes() {
    let html = render(|| {
        rsx! {
            Rating {
                label: "Quality", default_value: 3, id: "rating", class: "custom", style: "gap:8px",
                name: "quality", form: "survey", dir: Direction::Rtl,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="rating""#,
            r#"class="v-rating custom""#,
            r#"id="rating""#,
            r#"name="quality""#,
            r#"form="survey""#,
            r#"dir="rtl""#,
            "gap:8px",
            r#"role="radiogroup""#,
            r#"aria-label="Quality""#,
            r#"aria-label="1 star""#,
            r#"aria-label="3 stars""#,
            "3 out of 5 stars",
        ],
    );
    assert_eq!(html.matches(r#"role="radio""#).count(), 5);
    assert_eq!(html.matches(r#"aria-checked="true""#).count(), 1);
    assert_eq!(html.matches(r#"data-filled="true""#).count(), 3);
    let checked = html
        .split("<button")
        .find(|s| s.contains(r#"aria-checked="true""#))
        .unwrap();
    assert_has(checked, &[r#"value="3""#]);
    assert_lacks(&html, &["data-disabled", "data-readonly"]);
}

#[test]
fn controlled_empty_overrides_default_and_disables_every_star() {
    let html = render(|| {
        rsx! {
            Direction { Rating { label: "Pickup", value: 0, default_value: 5, disabled: true } }
        }
    });
    assert_has(
        &html,
        &["Not rated", r#"aria-disabled="true""#, r#"dir="rtl""#],
    );
    assert_lacks(&html, &[r#"aria-checked="true""#, "data-filled"]);
    assert_eq!(html.matches(r#"aria-checked="false""#).count(), 5);
    assert!(
        html.split("<button")
            .skip(1)
            .all(|s| s.split('>').next().unwrap().contains(" disabled"))
    );
}

#[test]
fn read_only_and_unselected_ratings_have_summaries() {
    let html = render(|| {
        rsx! {
            Rating { label: "Empty", read_only: true }
            Rating { label: "Bounded", read_only: true, value: 9, name: "bounded" }
        }
    });
    assert_has(
        &html,
        &["Not rated", "5 out of 5 stars", r#"data-readonly="true""#],
    );
    assert_lacks(&html, &["radiogroup", "<input", "<button"]);
}

#[test]
fn live_updates_can_clear_and_reenable_a_disabled_rating() {
    type Controls = (Signal<bool>, Signal<u8>);
    let mut dom = VirtualDom::new(|| {
        let disabled = use_signal(|| true);
        let score = use_signal(|| 4u8);
        provide_context((disabled, score));
        rsx! { Rating { label: "Delivery", disabled, value: score } }
    });
    dom.rebuild_in_place();
    let (mut disabled, mut score) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
    assert_has(
        &dioxus_ssr::render(&dom),
        &["4 out of 5 stars", "disabled=true"],
    );
    dom.in_runtime(|| {
        score.set(0);
        disabled.set(false);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert_has(&html, &["Not rated"]);
    assert_lacks(
        &html,
        &["data-disabled", "disabled=true", r#"aria-checked="true""#],
    );
}
