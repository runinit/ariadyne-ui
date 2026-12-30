//! Server-rendered palette selection.

use crate::common;

use ariadyne_ui::{
    Controlled,
    theme::Rgb,
    ui::{ColorSwatchPicker, Direction, SwatchOption},
};
use common::*;
use dioxus::prelude::*;

fn palette() -> Vec<SwatchOption> {
    vec![
        SwatchOption::new("Snow", Rgb::WHITE),
        SwatchOption {
            disabled: true,
            ..SwatchOption::new("Ink", Rgb::BLACK)
        },
        SwatchOption::new("Duplicate", Rgb::WHITE),
    ]
}

#[test]
fn uncontrolled_palette_names_and_selects_one_radio_per_colour() {
    let html = render(|| {
        rsx! {
            Direction {
                ColorSwatchPicker {
                    label: "Accent", options: palette(), default_value: Rgb::WHITE,
                    id: "accent", class: "sample",
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="color-swatch-picker""#,
            r#"id="accent""#,
            "v-color-swatch-picker sample",
            r#"data-slot="radio-group""#,
            r#"role="radiogroup""#,
            r#"aria-label="Accent""#,
            r#"aria-label="Snow""#,
            ">Snow</span>",
            r#"aria-label="Ink""#,
            r#"dir="rtl""#,
            r#"data-slot="color-swatch""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_lacks(&html, &["Duplicate"]);
    let buttons: Vec<_> = html
        .split("<button")
        .skip(1)
        .map(|part| part.split('>').next().unwrap())
        .collect();
    assert_eq!(buttons.len(), 2);
    assert_has(
        buttons[0],
        &[
            r#"role="radio""#,
            r#"aria-checked="true""#,
            r##"value="#ffffff""##,
        ],
    );
    assert_lacks(buttons[0], &["disabled"]);
    assert_has(
        buttons[1],
        &[r#"aria-checked="false""#, r#"data-disabled="true""#],
    );
}

#[test]
fn custom_controlled_colour_overrides_default_and_disabling_reaches_each_choice() {
    let html = render(|| {
        rsx! {
            ColorSwatchPicker {
                label: "Accent", options: palette(), default_value: Rgb::WHITE,
                value: Some(Rgb::new(1, 2, 3)), disabled: true,
            }
        }
    });
    assert_has(&html, &[r#"aria-disabled="true""#]);
    assert_lacks(&html, &[r#"aria-checked="true""#]);
    assert_eq!(html.matches(r#"data-disabled="true""#).count(), 4);
    assert_eq!(html.matches(" disabled=true").count(), 2);
}

#[test]
fn controlled_empty_ignores_default_and_forwards_external_form_and_direction() {
    let html = render(|| {
        rsx! {
            ColorSwatchPicker {
                label: "Accent", options: palette(), default_value: Rgb::WHITE,
                value: None::<Rgb>, name: "accent", form: "profile", dir: Direction::Rtl,
            }
        }
    });
    assert_has(
        &html,
        &[r#"dir="rtl""#, r#"name="accent""#, r#"form="profile""#],
    );
    assert_eq!(html.matches(r#"aria-checked="false""#).count(), 2);
    assert_lacks(&html, &[r#"aria-checked="true""#, " checked=true"]);
}

#[test]
fn switching_ownership_preserves_local_selection_and_tracks_the_signal() {
    type Controls = (Signal<Controlled<Option<Rgb>>>, Signal<Option<Rgb>>);
    let mut dom = VirtualDom::new(|| {
        let prop = use_signal(Controlled::<Option<Rgb>>::uncontrolled);
        let color = use_signal(|| None::<Rgb>);
        provide_context((prop, color));
        rsx! {
            ColorSwatchPicker {
                label: "Accent", options: palette(), default_value: Rgb::WHITE,
                value: prop(),
            }
        }
    });
    dom.rebuild_in_place();
    let (mut prop, mut color) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
    let checked = |dom: &VirtualDom| {
        dioxus_ssr::render(dom)
            .matches(r#"aria-checked="true""#)
            .count()
    };
    assert_eq!(checked(&dom), 1);
    dom.in_scope(ScopeId::APP, || prop.set(Controlled::signal(color)));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(checked(&dom), 0);
    dom.in_runtime(|| color.set(Some(Rgb::WHITE)));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(checked(&dom), 1);
    dom.in_runtime(|| prop.set(Controlled::Value(None)));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(checked(&dom), 0);
    dom.in_runtime(|| prop.set(Controlled::Uncontrolled));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(checked(&dom), 1);
}
