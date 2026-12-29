//! SSR markup contract tests for `AssemblyPart`.

use crate::common;

use ariadyne_ui::{
    Slot,
    ui::{AssemblyContour, AssemblyPart, AssemblyPartTone, AssemblyRect, Button, SignatureShape},
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

/// Ported from upstream `assembly-composition.test.ts`:
/// released native root has no assembly clip or motion locks and keeps caller semantics.
#[test]
fn released_native_root_has_no_clip_or_motion_locks_and_keeps_caller_semantics() {
    let html = render(|| {
        rsx! {
            AssemblyPart {
                identity: "action",
                rect: AssemblyRect::new(20.0, 30.0, 120.0, 40.0),
                release: true,
                r#as: move |slot: Slot| {
                    let mut attrs = slot.attributes;
                    attrs.push(Attribute::new("aria-label", "Owned native action", None, false));
                    rsx! {
                        Button {
                            disabled: true,
                            attributes: attrs,
                            {slot.children}
                        }
                    }
                },
                "Action"
            }
        }
    });
    assert_has(
        &html,
        &[
            "<button",
            r#"data-slot="button""#,
            r#"data-assembly-part="action""#,
            r#"data-assembly-released="true""#,
            r#"data-assembly-reveal="true""#,
            r#"data-assembly-revealing="true""#,
            r#"data-assembly-tone="pink""#,
            r#"aria-label="Owned native action""#,
            "disabled",
            "left:20px;",
            "top:30px;",
            "width:120px;",
            "height:40px;",
            "v-assembly-part",
            "Action",
        ],
    );
    assert_lacks(
        &html,
        &[
            "data-motion=",
            "data-flow=",
            "clip-path",
            "translate",
            "data-assembly-exiting",
            "aria-hidden",
        ],
    );
}

#[test]
fn travelling_part_locks_motion_and_applies_contour_and_tone() {
    let html = render(|| {
        rsx! {
            AssemblyPart {
                identity: "badge",
                rect: AssemblyRect::new(12.0, 24.0, 88.0, 88.0).with_rotate(-12.0),
                contour: AssemblyContour::Shape(SignatureShape::CloverSoft),
                tone: AssemblyPartTone::Olive,
                reveal: false,
                interactive: false,
                r#as: move |slot: Slot| rsx! {
                    div { "data-slot": "badge", ..slot.attributes, {slot.children} }
                },
                span { class: "v-assembly-content", "New" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="badge""#,
            r#"data-assembly-part="badge""#,
            r#"data-assembly-released="false""#,
            r#"data-assembly-reveal="false""#,
            r#"data-assembly-tone="olive""#,
            r#"data-motion="off""#,
            r#"data-flow="off""#,
            r#"aria-hidden="true""#,
            "inert",
            "clip-path:polygon(",
            "--assembly-rotation:-12deg;",
            "--assembly-content-opacity:0;",
            "--assembly-paint-bg:var(--v-olive);",
            "--assembly-paint-ink:var(--v-on-accent);",
        ],
    );
    assert_lacks(&html, &["data-assembly-exiting"]);
}

#[test]
fn exiting_part_overrides_release_and_uses_origin_geometry() {
    let html = render(|| {
        rsx! {
            AssemblyPart {
                identity: "note",
                rect: AssemblyRect::new(100.0, 40.0, 200.0, 60.0),
                from: AssemblyRect::new(10.0, 20.0, 64.0, 64.0).with_rotate(8.0),
                from_contour: AssemblyContour::Circle,
                contour: AssemblyContour::Rounded,
                present: false,
                release: true,
                tone: AssemblyPartTone::Blue,
                "Bye"
            }
        }
    });
    assert_has(
        &html,
        &[
            "<div",
            r#"data-assembly-part="note""#,
            r#"data-assembly-exiting="true""#,
            r#"data-assembly-released="false""#,
            r#"data-assembly-reveal="false""#,
            r#"data-assembly-tone="blue""#,
            r#"data-motion="off""#,
            r#"data-flow="off""#,
            r#"aria-hidden="true""#,
            "inert",
            "left:10px;",
            "top:20px;",
            "width:64px;",
            "height:64px;",
            "--assembly-rotation:8deg;",
            "clip-path:polygon(",
        ],
    );
}

#[test]
fn caller_class_and_style_override_cleanly() {
    let html = render(|| {
        rsx! {
            AssemblyPart {
                identity: "custom",
                rect: AssemblyRect::new(4.0, 8.0, 80.0, 40.0),
                tone: AssemblyPartTone::Yellow,
                class: "my-part",
                style: "z-index:5;",
                id: "custom-part",
                "Hello"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="custom-part""#,
            "v-assembly-part",
            "my-part",
            "z-index:5;",
            "left:4px;",
            r#"data-assembly-tone="yellow""#,
        ],
    );
}
