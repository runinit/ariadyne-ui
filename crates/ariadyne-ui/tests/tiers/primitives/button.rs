//! Server-rendered markup of `Button`.

use crate::common;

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

#[test]
fn action_surfaces_follow_the_scope_unclamped_and_allow_local_overrides() {
    let plain = render(|| {
        rsx! {
            Button { "Save" }
            Button { radius: ControlRadius::Soft, "Round" }
            ButtonGroup { ButtonGroupItem { value: "day", radius: ControlRadius::Square, "Day" } }
        }
    });
    assert_has(
        &plain,
        &["--v-control-radius:8px", r#"data-surface-corners="square""#],
    );
    assert_lacks(
        &plain,
        &[
            "data-surface-cut",
            "data-surface-role",
            r#"data-slot="surface-face""#,
        ],
    );

    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Button { "Save" }
                ButtonGroup { default_value: Some("day".to_string()),
                    ButtonGroupItem { value: "day", "Day" }
                }
            }
        }
    });
    let (_, controls) = html.split_once('>').unwrap();
    for marker in [
        r#"data-surface-role="action""#,
        r#"data-surface-cut="true""#,
        r#"data-morph="none""#,
        "--v-cut-se:32px",
    ] {
        assert_eq!(controls.matches(marker).count(), 3, "{controls}");
    }
    assert_has(controls, &[r#"aria-pressed="true""#]);
    assert_eq!(controls.matches(r#"data-slot="surface-face""#).count(), 2);

    let local = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Button { surface: SurfaceStyle::soft(), "Save" }
                ButtonGroup { surface: SurfaceStyle::cut_diagonal(6.0),
                    ButtonGroupItem { value: "a", "A" }
                    ButtonGroupItem { value: "b", surface: SurfaceStyle::square(), "B" }
                    ButtonGroupItem { value: "c", surface: SurfaceStyle::cut(3.0), "C" }
                }
            }
        }
    });
    let (_, controls) = local.split_once('>').unwrap();
    assert_has(
        controls,
        &["--v-control-radius:8px", r#"data-surface-corners="square""#],
    );
    assert_lacks(controls, &["--v-cut-se:32px"]);
    assert_eq!(controls.matches("--v-cut-se:6px").count(), 2);
    assert_eq!(controls.matches(r#"data-slot="surface-face""#).count(), 2);
    assert_eq!(controls.matches("data-local-cut").count(), 1);
    assert_has(controls, &["--v-cut-se:3px"]);
}

#[test]
fn button_types_form_attrs_and_blocked_states() {
    let html = render(|| {
        rsx! {
            Button { id: "default-btn", "Default" }
            Button {
                id: "submit-btn",
                r#type: ButtonType::Submit,
                form: "settings-form",
                name: "action",
                value: "save",
                "Save"
            }
            Button { id: "reset-btn", r#type: ButtonType::Reset, "Reset" }
            Button {
                id: "loading-submit",
                r#type: ButtonType::Submit,
                loading: true,
                "Saving"
            }
            Button {
                id: "loading-link",
                loading: true,
                r#as: |slot: Slot| rsx! { a { href: "/save", ..slot.attributes, {slot.children} } },
                "Go"
            }
            Button {
                id: "blocked-btn",
                disabled: true,
                loading: true,
                "Blocked"
            }
        }
    });
    let tags: Vec<&str> = html
        .split('<')
        .filter(|tag| tag.starts_with("button ") || tag.starts_with("a "))
        .collect();
    assert_eq!(tags.len(), 6, "{html}");
    assert_has(tags[0], &[r#"id="default-btn""#, r#"type="button""#]);
    assert_has(
        tags[1],
        &[
            r#"id="submit-btn""#,
            r#"type="submit""#,
            r#"form="settings-form""#,
            r#"name="action""#,
            r#"value="save""#,
        ],
    );
    assert_has(tags[2], &[r#"id="reset-btn""#, r#"type="reset""#]);
    assert_has(
        tags[3],
        &[
            r#"id="loading-submit""#,
            r#"type="submit""#,
            r#"aria-busy="true""#,
            r#"aria-disabled="true""#,
        ],
    );
    assert_lacks(tags[3], &[" disabled"]);
    assert_has(
        tags[4],
        &[
            r#"id="loading-link""#,
            r#"href="/save""#,
            r#"aria-busy="true""#,
            r#"aria-disabled="true""#,
        ],
    );
    assert_lacks(tags[4], &["type=", " disabled"]);
    assert_has(
        tags[5],
        &[
            r#"id="blocked-btn""#,
            r#"data-state="disabled""#,
            r#"aria-busy="true""#,
            r#"aria-disabled="true""#,
            " disabled",
        ],
    );
}
