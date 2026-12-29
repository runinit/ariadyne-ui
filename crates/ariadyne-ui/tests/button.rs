//! Server-rendered markup of `Button`.

mod common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn styles_follow_props_and_the_caller_wins() {
    let html = render(|| {
        rsx! {
            Button {
                variant: ButtonVariant::Accent,
                size: ButtonSize::Lg,
                shape: ButtonShape::Card,
                full_width: true,
                class: "mine",
                "data-slot": "save",
                "Save"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-btn -accent -lg -card -block mine""#,
            r#"type="button""#,
            r#"data-slot="save""#,
            r#"data-state="rest""#,
            "Save</button>",
        ],
    );
    assert_lacks(&html, &["aria-busy", "aria-disabled"]);
}

#[test]
fn loading_is_announced_and_stays_focusable() {
    let html = render(|| rsx! { Button { loading: true, "Save" } });
    assert_has(
        &html,
        &[
            r#"aria-busy="true""#,
            r#"aria-disabled="true""#,
            r#"data-state="busy""#,
            r#"data-slot="button-loading""#,
        ],
    );
    assert_lacks(&html, &[" disabled"]);
}

#[test]
fn disabled_uses_the_native_attribute() {
    let html = render(|| rsx! { Button { disabled: true, "Save" } });
    assert_has(&html, &[" disabled", r#"data-state="disabled""#]);
}

#[test]
fn another_element_takes_the_attributes_but_not_the_native_ones() {
    let html = render(|| {
        rsx! {
            Button {
                disabled: true,
                r#as: |slot: Slot| rsx! { a { href: "/a", ..slot.attributes, {slot.children} } },
                "Go"
            }
        }
    });
    assert_has(
        &html,
        &[
            "<a ",
            r#"href="/a""#,
            r#"tabindex="-1""#,
            r#"aria-disabled="true""#,
        ],
    );
    assert_lacks(&html, &["type=", " disabled"]);
}

#[test]
fn cut_diagonal_surface_emits_rigid_polygon_face_and_clearance() {
    let html = render(|| {
        rsx! {
            Button {
                variant: ButtonVariant::Outline,
                surface: SurfaceStyle::cut_diagonal(8.0),
                "Cut"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-surface-corners="cut""#,
            r#"data-surface-cut="true""#,
            r#"data-morph="none""#,
            r#"data-stable-hit="""#,
            r#"data-slot="surface-face""#,
            r#"class="v-surface-face""#,
            r#"aria-hidden="true""#,
            r#"class="v-surface-face__fill""#,
            r#"class="v-surface-face__stroke""#,
            "--v-control-radius:0px",
            "--v-cut-se:8px",
            "--v-cut-es:8px",
            "--v-surface-pad-start:12px",
            "--v-surface-pad-end:12px",
        ],
    );
}

#[test]
fn asymmetric_and_square_surfaces_emit_expected_attributes() {
    let asym = render(|| {
        rsx! {
            Button {
                surface: SurfaceStyle::asymmetric(
                    Corner::rounded(16.0),
                    Corner::Square,
                    Corner::rounded(16.0),
                    Corner::rounded(4.0),
                ),
                "Asym"
            }
        }
    });
    assert_has(
        &asym,
        &[
            r#"data-surface-corners="asymmetric""#,
            r#"data-morph="none""#,
            r#"data-stable-hit="""#,
            "border-start-start-radius:16px",
            "border-end-start-radius:4px",
        ],
    );
    assert_lacks(&asym, &["data-surface-cut", "surface-face"]);

    let sq = render(|| {
        rsx! {
            Button {
                surface: SurfaceStyle::square(),
                "Square"
            }
        }
    });
    assert_has(
        &sq,
        &[r#"data-surface-corners="square""#, "--v-control-radius:0px"],
    );
    assert_lacks(&sq, &["data-surface-cut", "surface-face", "data-morph"]);
}
