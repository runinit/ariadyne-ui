//! Server-rendered markup of `Shape` and `ShapeMorph`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn a_shape_is_a_hidden_mask() {
    let html =
        render(|| rsx! { Shape { name: ShapeName::Hex, class: "mine", style: "color:red" } });
    assert_has(
        &html,
        &[
            r#"class="v-shape -hex mine""#,
            r#"aria-hidden="true""#,
            "mask:var(--m) center / contain no-repeat;color:red",
            "data:image/svg+xml,%3Csvg",
        ],
    );
}

/// Upstream's `signature-shapes.test.ts`.
#[test]
fn a_morph_is_decoration_until_it_has_a_label() {
    let html = render(|| rsx! { ShapeMorph {} });
    assert_has(
        &html,
        &[r#"aria-hidden="true""#, r#"data-shape="daisy-12""#],
    );
    assert_lacks(&html, &["role="]);
    let html = render(|| {
        rsx! {
            ShapeMorph { name: SignatureShape::Cloud3, label: "Ideas", variant: ShapeMorphVariant::Outline }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="img""#,
            r#"aria-label="Ideas""#,
            r#"fill="none""#,
            r#"d="M"#,
        ],
    );
    assert_lacks(&html, &["aria-hidden"]);
}
