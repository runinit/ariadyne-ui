//! Markup and background selection contracts for live examples.

use crate::common;

use ariadyne_ui::ui::{
    Preview, PreviewBackgroundPicker, PreviewBackgroundThumbnail,
    PreviewBackgroundVariant as Background,
};
use common::*;
use dioxus::prelude::*;

#[test]
fn default_view_keeps_the_source_mounted_but_hidden() {
    let html = render(|| rsx! { Preview { code: "exampleSource", "Live example" } });
    assert_has(
        &html,
        &[
            r#"data-slot="preview""#,
            r#"role="tablist""#,
            r#"aria-label="Example view""#,
            r#"aria-selected="true""#,
            r#"aria-selected="false""#,
            r#"role="group""#,
            r#"aria-label="Example tools""#,
            r#"aria-haspopup="dialog""#,
            r#"aria-expanded="false""#,
            "Choose a preview background",
            "Copy code",
            r#"data-slot="preview-canvas""#,
            "Live example",
            r#"data-pattern="dots""#,
            r#"data-embedded="true""#,
            "TSX",
            "exampleSource",
        ],
    );
    let panels: Vec<_> = html
        .split('<')
        .filter(|tag| tag.contains(r#"role="tabpanel""#))
        .collect();
    assert_eq!(panels.len(), 2);
    assert_has(panels[0], &[r#"data-state="active""#]);
    assert_lacks(panels[0], &[" hidden"]);
    assert_has(panels[1], &[r#"data-state="inactive""#, " hidden"]);
    assert_lacks(&html, &["data-tabs-managed", "v-preview__controls"]);
}

#[test]
fn explicit_language_labels_the_original_source() {
    let html = render(|| {
        let source = "rsx! { strong { label } }";
        rsx! { Preview { code: source, language: "rsx", strong { "Studio notes" } } }
    });

    assert_has(
        &html,
        &["RSX", "<code>rsx! { strong { label } }</code>", "Copy code"],
    );
    assert_lacks(&html, &["TSX"]);
}

#[test]
fn fixed_background_overrides_initial_choice_and_disables_picker() {
    let html = render(|| {
        rsx! {
            Preview {
                code: "example",
                pattern: Some(Background::Grid),
                default_pattern: Background::Weave,
                "Foreground"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-pattern="grid""#,
            r#"aria-disabled="true""#,
            "Background is fixed here, or switch to Preview to change it.",
        ],
    );
    assert_lacks(&html, &[r#"data-pattern="weave""#]);
}

#[test]
fn background_picker_updates_its_trigger_when_disabled() {
    let mut dom = VirtualDom::new(|| {
        let disabled = use_signal(|| false);
        provide_context(disabled);
        rsx! {
            PreviewBackgroundPicker {
                value: Background::Grid,
                on_value_change: |_: Background| {},
                disabled,
            }
        }
    });
    dom.rebuild_in_place();
    assert_has(&dioxus_ssr::render(&dom), &["Choose a preview background"]);
    let mut disabled = dom.in_scope(ScopeId::APP, consume_context::<Signal<bool>>);
    dom.in_runtime(|| disabled.set(true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_has(
        &dioxus_ssr::render(&dom),
        &[r#"aria-disabled="true""#, "Background is fixed here"],
    );
}

#[test]
fn controlled_choice_with_handler_keeps_the_picker_enabled() {
    let html = render(|| {
        rsx! {
            Preview {
                code: "example",
                pattern: Some(Background::None),
                on_pattern_change: |_| {},
                "Foreground"
            }
        }
    });
    assert_has(&html, &["Choose a preview background", "Foreground"]);
    assert_lacks(&html, &["data-preview-background", "pattern-background"]);
}

#[test]
fn uncontrolled_choice_slots_and_section_overrides_work_without_a_picker() {
    let html = render(|| {
        rsx! {
            Preview {
                title: "Sample",
                description: "Try this",
                code: "example",
                controls: rsx! { input { id: "size-control" } },
                actions: rsx! { button { "Reset" } },
                default_pattern: Background::Sprouts,
                show_background_picker: false,
                class: "extra",
                id: "demo",
                "data-slot": "custom",
                "Foreground"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-preview extra""#,
            r#"id="demo""#,
            r#"data-slot="custom""#,
            "<h3",
            "Sample",
            r#"aria-label="Sample view""#,
            "Try this",
            "v-preview__controls",
            "size-control",
            "Reset",
            r#"data-pattern="sprouts""#,
        ],
    );
    assert_lacks(&html, &[r#"data-slot="preview""#, "popover-trigger"]);
}

#[test]
fn live_fields_replace_dots_and_keep_the_foreground() {
    let html = render(|| {
        rsx! {
            Preview { code: "a", default_pattern: Background::Pigment, "First" }
            Preview { code: "b", default_pattern: Background::Pollen, "Second" }
            Preview { code: "c", default_pattern: Background::AmbientDrift, "Third" }
        }
    });
    for (id, slot) in [
        ("pigment", "pigment-field"),
        ("pollen", "depth-background"),
        ("ambient-drift", "ambient-background"),
    ] {
        let marker = format!(r#"data-preview-background="{id}""#);
        let Some(wrapper) = html.split('<').find(|tag| tag.contains(&marker)) else {
            panic!("missing {marker} in {html}");
        };
        assert_has(wrapper, &[r#"aria-hidden="true""#, " inert"]);
        assert_eq!(html.matches(&format!(r#"data-slot="{slot}""#)).count(), 1);
    }
    assert_has(&html, &["First", "Second", "Third"]);
    assert_lacks(&html, &[r#"data-slot="pattern-background""#]);
}

#[test]
fn swatches_use_static_paint_and_no_canvas() {
    let html = render(|| {
        rsx! {
            PreviewBackgroundThumbnail { value: Background::Pigment }
            PreviewBackgroundThumbnail { value: Background::Grid }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-preview-thumbnail="pigment""#,
            r#"data-pattern="grid""#,
            "12px",
            "0.25",
        ],
    );
    assert_lacks(&html, &["<canvas", "pigment-field"]);
}
