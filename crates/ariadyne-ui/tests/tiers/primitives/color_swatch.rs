//! Server-rendered colour samples.

use crate::common;

use ariadyne_ui::{theme::Rgb, ui::ColorSwatch};
use common::*;
use dioxus::prelude::*;

#[test]
fn labels_and_styles_survive_caller_attributes() {
    let html = render(|| {
        rsx! {
            ColorSwatch { color: Rgb::WHITE, label: "Snow", class: "sample", style: "width:48px" }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="color-swatch""#,
            r#"role="img""#,
            r#"aria-label="Snow""#,
            "v-color-swatch sample",
            "background-color",
            "#ffffff",
            "width:48px",
        ],
    );
}

#[test]
fn hex_fallback_and_decorative_override() {
    let html = render(|| {
        rsx! {
            ColorSwatch { color: Rgb::new(38, 93, 131) }
            ColorSwatch { color: Rgb::BLACK, aria_label: "Ink", aria_hidden: "true" }
        }
    });
    assert_has(
        &html,
        &[
            r##"aria-label="#265d83""##,
            r#"aria-label="Ink""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_lacks(&html, &[r##"aria-label="#000000""##]);
}
