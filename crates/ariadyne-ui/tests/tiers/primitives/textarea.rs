//! Server-rendered markup contract for `Textarea`, `TextareaScrollArea`, `TextareaComposer`,
//! `TextareaComposerBar`, and `TextareaCount`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn textarea_renders_defaults_appearances_and_radius() {
    let html = render(|| {
        rsx! {
            Textarea { id: "plain", placeholder: "Write a note" }
            Textarea {
                id: "contour",
                appearance: FieldAppearance::Contour,
                radius: ControlRadius::Soft,
                name: "draft",
                "Keep this draft"
            }
            Textarea {
                id: "editorial",
                appearance: FieldAppearance::Editorial,
                radius: ControlRadius::Square,
            }
            Textarea {
                id: "inset",
                appearance: FieldAppearance::Inset,
                radius: ControlRadius::Round,
            }
            Textarea {
                id: "pill",
                radius: ControlRadius::Pill,
                disabled: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<textarea"#,
            r#"class="v-textarea""#,
            r#"data-slot="textarea""#,
            r#"data-part="root""#,
            r#"placeholder="Write a note""#,
            r#"data-appearance="contour""#,
            "--v-control-radius:8px",
            r#"name="draft""#,
            "Keep this draft",
            r#"data-appearance="editorial""#,
            "--v-control-radius:0px",
            r#"data-appearance="inset""#,
            "--v-control-radius:20px",
            "--v-control-radius:999px",
            "disabled",
        ],
    );
    assert_lacks(&html, &[r#" appearance=""#, r#" radius=""#]);
}

#[test]
fn textarea_scroll_area_renders_flat_dom_with_element_scrollbar() {
    let html = render(|| {
        rsx! {
            TextareaScrollArea {
                class: "custom-scroll",
                id: "scroll-wrap",
                Textarea {
                    id: "editor",
                    name: "body",
                    rows: 4,
                    "Line 1\nLine 2"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div"#,
            r#"class="v-textarea-scroll custom-scroll""#,
            r#"data-slot="textarea-scroll-area""#,
            r#"id="scroll-wrap""#,
            r#"<textarea"#,
            r#"id="editor""#,
            r#"name="body""#,
            r#"rows=4"#,
            r#"data-slot="element-scrollbar""#,
            r#"role="scrollbar""#,
            r#"data-overflow="false""#,
            r#"aria-hidden="true""#,
        ],
    );
}

#[test]
fn textarea_composer_bar_and_count_render_contract_and_overrides() {
    let html = render(|| {
        rsx! {
            TextareaComposer {
                appearance: FieldAppearance::Contour,
                radius: ControlRadius::Soft,
                class: "custom-composer",
                Textarea { id: "composer", "Hello" }
                TextareaComposerBar {
                    class: "custom-bar",
                    TextareaCount {
                        id: "count-max",
                        value: "a😀b",
                        max_length: 240,
                        class: "custom-count",
                    }
                    TextareaCount {
                        id: "count-plain",
                        value: "hello",
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="textarea-composer""#,
            r#"class="v-composer custom-composer""#,
            r#"data-appearance="contour""#,
            r#"data-part="root""#,
            "--v-control-radius:8px",
            r#"data-slot="textarea-composer-bar""#,
            r#"class="v-composer__bar custom-bar""#,
            r#"data-part="footer""#,
            r#"data-slot="textarea-count""#,
            r#"class="v-composer__count custom-count""#,
            r#"id="count-max""#,
            "4",
            " / 240",
            r#"id="count-plain""#,
            "5",
        ],
    );
    assert_lacks(&html, &["data-surface-role", "data-surface-corners"]);
}

#[test]
fn textarea_scopes_keep_a_stable_parent_and_composers_own_one_face() {
    let plain = render(|| rsx! { Textarea {} TextareaComposer { Textarea {} } });
    assert_lacks(
        &plain,
        &[
            "textarea-surface",
            "data-surface-cut",
            "data-surface-role",
            r#"data-slot="surface-face""#,
        ],
    );

    let neutral = render(|| rsx! { ThemeScope { Textarea {} } });
    let wrapper = neutral.split('>').nth(1).unwrap();
    assert_has(
        wrapper,
        &[
            r#"class="v-field-surface v-field-surface--textarea""#,
            r#"data-slot="textarea-surface""#,
        ],
    );
    assert_lacks(wrapper, &["style="]);
    assert_lacks(
        &neutral,
        &["data-surface-cut", "data-surface-role", "surface-face"],
    );

    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                TextareaScrollArea { Textarea { id: "draft", name: "body", "Keep this" } }
            }
        }
    });
    let (wrapper, native) = html.split_once("<textarea").unwrap();
    assert_has(
        wrapper,
        &[
            r#"data-slot="textarea-surface""#,
            r#"data-surface-role="field""#,
            r#"data-surface-cut="true""#,
            r#"data-morph="none""#,
            "--v-cut-se:12px",
        ],
    );
    assert_has(
        native,
        &[
            r#"id="draft""#,
            r#"name="body""#,
            "Keep this</textarea>",
            r#"data-slot="surface-face""#,
            r#"data-slot="element-scrollbar""#,
        ],
    );

    let composer = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                TextareaComposer {
                    TextareaScrollArea { Textarea { surface: SurfaceStyle::cut(4.0) } }
                }
                InputGroup { InputGroupTextarea {} }
            }
        }
    });
    assert_has(
        &composer,
        &[
            r#"data-slot="textarea-composer""#,
            r#"data-slot="input-group-textarea""#,
            "--v-cut-se:12px",
            "<textarea",
        ],
    );
    assert_lacks(&composer, &["textarea-surface", "--v-cut-se:4px"]);
    assert_eq!(composer.matches(r#"data-slot="surface-face""#).count(), 1);

    let local = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Textarea { surface: SurfaceStyle::soft() }
                TextareaComposer { surface: SurfaceStyle::round(), Textarea {} }
            }
        }
    });
    assert_has(
        &local,
        &["--v-control-radius:8px", "--v-control-radius:20px"],
    );
    assert_lacks(&local, &["data-surface-cut", "surface-face"]);
}
