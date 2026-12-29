//! Server-rendered markup of `Icon`, `Disk` and `IconButton`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn an_icon_is_a_hidden_drawing_that_takes_caller_attributes() {
    let html = render(|| {
        rsx! {
            Icon { icon: icons::CHECK_CIRCLE, size: IconSize::Sm, stroke_width: 3.0, class: "mine", id: "a" }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-icon -sm mine""#,
            r#"id="a""#,
            r#"aria-hidden="true""#,
            r#"viewBox="0 0 24 24""#,
            r#"data-icon-name="check-circle""#,
            r#"data-icon-treatment="outline""#,
            "stroke-width:3",
            r#"<g data-icon-part="glyph">"#,
            r#"<circle cx="12" cy="12" r="10""#,
        ],
    );
    assert_lacks(
        &html,
        &["stroke-dash", "data-icon-accent", "data-icon-organic"],
    );
}

#[test]
fn treatments_add_ink_without_adding_parts() {
    let html = render(|| {
        rsx! {
            Icon { icon: icons::CAMERA, treatment: IconTreatment::Duotone, tone: IconTone::Pink }
            Icon { icon: icons::MENU, treatment: IconTreatment::Organic, tone: IconTone::Pink }
        }
    });
    assert_eq!(html.matches(r#"data-icon-part="glyph""#).count(), 2);
    assert_eq!(html.matches("data-icon-accent").count(), 2);
    assert_eq!(html.matches("data-icon-organic-line").count(), 3);
    assert_has(&html, &["color:var(--v-pink)", "stroke:var(--v-pink)"]);
}

#[test]
fn an_icon_button_is_a_plain_button() {
    let html = render(|| {
        rsx! {
            IconButton { variant: IconButtonVariant::Pink, size: IconButtonSize::Xl, aria_label: "Add",
                Icon { icon: icons::PLUS }
            }
            Disk { size: DiskSize::Lg }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-ibtn -pink -xl""#,
            r#"type="button""#,
            r#"aria-label="Add""#,
            r#"class="v-disk -lg""#,
        ],
    );
}
