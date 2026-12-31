//! Server-rendered markup contract for `ScrollArea`, `ScrollAreaList`, `ScrollBar`,
//! `ScrollbarProvider`, `PageScrollBar`, and `ElementScrollBar`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

/// Ported from `upstream/tests/scroll-appearance.test.ts`.
#[test]
fn one_scrollbar_provider_shares_appearance_across_scroll_area_and_page_rail() {
    let html = render(|| {
        rsx! {
            ScrollbarProvider {
                scrollbar_size: 4.0,
                scrollbar_color: "var(--v-brand)".to_string(),
                scrollbar_variant: ScrollbarVariant::Organic,
                ScrollArea { "aria-label": "Shared area",
                    div { "Scrollable content" }
                }
                PageScrollBar {}
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="scroll-area""#,
            r#"data-slot="page-scrollbar""#,
            r#"data-scrollbar-variant="organic""#,
            "--scrollbar-size:4px",
            "--scrollbar-color:var(--v-brand)",
            r#"aria-label="Shared area""#,
        ],
    );
    assert_eq!(
        html.matches(r#"data-scrollbar-variant="organic""#).count(),
        2
    );
    assert_eq!(html.matches("--scrollbar-size:4px").count(), 2);
    assert_eq!(html.matches("--scrollbar-color:var(--v-brand)").count(), 2);
}

/// Ported from `upstream/tests/scroll-appearance.test.ts`.
#[test]
fn local_scrollbar_appearance_overrides_provider_without_changing_sibling() {
    let html = render(|| {
        rsx! {
            ScrollbarProvider {
                scrollbar_size: 5.0,
                scrollbar_color: "teal".to_string(),
                scrollbar_variant: ScrollbarVariant::Rounded,
                ScrollArea {
                    scrollbar_size: 9.0,
                    scrollbar_variant: ScrollbarVariant::Minimal,
                    div { "Scrollable content" }
                }
                PageScrollBar {}
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="scroll-area""#,
            r#"data-scrollbar-variant="minimal""#,
            "--scrollbar-size:9px",
            "--scrollbar-color:teal",
            r#"data-slot="page-scrollbar""#,
            r#"data-scrollbar-variant="rounded""#,
            "--scrollbar-size:5px",
        ],
    );
}

#[test]
fn mounted_scroll_areas_update_local_and_inherited_appearance_on_both_rails() {
    let mut dom = VirtualDom::new(|| {
        let thumb = use_signal(|| Some(ScrollbarVariant::Organic));
        let inherited = use_signal(|| Some(ScrollbarVariant::Rounded));
        provide_context((thumb, inherited));
        let local = thumb();
        rsx! {
            ScrollbarProvider {
                scrollbar_variant: inherited,
                ScrollArea {
                    r#type: ScrollAreaType::Always,
                    scrollbar_variant: local,
                    viewport_wrapper: move |viewport| rsx! {
                        {viewport}
                        ScrollBar { orientation: ScrollOrientation::Horizontal }
                    },
                    p { "Notes" }
                }
                ScrollAreaList {
                    r#type: ScrollAreaType::Always,
                    scrollbar_variant: local,
                    p { "Local list" }
                }
                ScrollAreaList {
                    r#type: ScrollAreaType::Always,
                    p { "Inherited list" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    type Variant = Signal<Option<ScrollbarVariant>>;
    let (mut thumb, mut inherited) =
        dom.in_scope(ScopeId::APP, consume_context::<(Variant, Variant)>);

    use ScrollbarVariant::{Minimal, Organic, Rounded};
    for (value, parent, expected, other) in [
        (Some(Organic), Rounded, "organic", "rounded"),
        (Some(Rounded), Minimal, "rounded", "minimal"),
        (Some(Minimal), Organic, "minimal", "organic"),
        (Some(Organic), Minimal, "organic", "minimal"),
        (None, Rounded, "rounded", "rounded"),
        (None, Minimal, "minimal", "minimal"),
    ] {
        dom.in_runtime(|| {
            thumb.set(value);
            inherited.set(Some(parent));
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches(r#"data-slot="scroll-area""#).count(), 3);
        assert_eq!(
            html.matches(r#"data-slot="scroll-area-scrollbar""#).count(),
            4
        );
        assert_eq!(
            html.matches(&format!(r#"data-scrollbar-variant="{expected}""#))
                .count(),
            if value.is_some() { 5 } else { 7 }
        );
        if value.is_some() {
            assert_eq!(
                html.matches(&format!(r#"data-scrollbar-variant="{other}""#))
                    .count(),
                2
            );
        }
    }
}

/// Ported from `upstream/tests/scroll-appearance.test.ts`.
#[test]
fn scroll_appearance_clamps_minimum_size_to_2px() {
    let html = render(|| {
        rsx! {
            ScrollArea {
                scrollbar_size: 1.0,
                scrollbar_color: "rebeccapurple".to_string(),
                scrollbar_variant: ScrollbarVariant::Minimal,
                style: "height:160px",
                div { "Scrollable content" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="scroll-area""#,
            r#"data-scrollbar-variant="minimal""#,
            "--scrollbar-size:2px",
            "--scrollbar-color:rebeccapurple",
            "height:160px",
        ],
    );
}

/// Ported from `upstream/tests/scroll-appearance.test.ts`.
#[test]
fn page_scrollbar_exposes_default_organic_and_maximum_16px_clamp() {
    let html = render(|| {
        rsx! {
            PageScrollBar {
                scrollbar_size: 100.0,
                scrollbar_color: "#1256a8".to_string(),
                scrollbar_variant: ScrollbarVariant::Rounded,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="page-scrollbar""#,
            r#"data-scrollbar-variant="rounded""#,
            "--scrollbar-size:16px",
            "--scrollbar-color:#1256a8",
            r#"role="scrollbar""#,
            r#"aria-orientation="vertical""#,
            r#"data-overflow="false""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_lacks(&html, &["data-dragging", "data-native-fallback"]);
}

#[test]
fn scroll_area_variants_viewport_aria_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            ScrollArea {
                variant: ScrollAreaVariant::Ink,
                class: "custom-root",
                "aria-label": "Notes",
                viewport_class: "custom-vp",
                div { "Body" }
            }
            ScrollArea {
                variant: ScrollAreaVariant::Plain,
                div { "Plain body" }
            }
            ScrollAreaList {
                max_height: "200px".to_string(),
                div { "List item" }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-scroll -ink custom-root",
            "v-scroll -plain",
            "v-list-scroll",
            "--h:200px",
            r#"data-radix-scroll-area-viewport="""#,
            r#"data-slot="scroll-area-viewport""#,
            r#"data-part="viewport""#,
            r#"class="v-scroll__viewport custom-vp""#,
            r#"role="region""#,
            r#"aria-label="Notes""#,
            r#"aria-label="Scrollable content""#,
            r#"tabindex="0""#,
            r#"tabindex="-1""#,
            "min-width:100%;display:table",
        ],
    );
    // Scrollbar hiding lives in the static stylesheet so mounting does not invalidate document CSS.
    assert_lacks(&html, &["<style"]);
    // ScrollAreaList omits viewport role and aria-label.
    assert_eq!(html.matches(r#"role="region""#).count(), 2);
}

#[test]
fn element_scrollbar_with_none_stays_hidden_and_unmounted_from_document() {
    let html = render(|| {
        let el = use_signal(|| None);
        rsx! {
            ElementScrollBar {
                scroll_element: el,
                "aria-label": "Editor scroll",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="element-scrollbar""#,
            r#"data-overflow="false""#,
            r#"aria-label="Editor scroll""#,
            r#"aria-hidden="true""#,
            r#"tabindex="-1""#,
        ],
    );
    assert_lacks(&html, &["data-dragging", "data-native-fallback"]);
}

#[test]
fn viewport_scrolls_vertically_on_first_render_and_respects_override() {
    let html = render(|| {
        rsx! {
            ScrollArea { p { "Default" } }
            ScrollAreaList {
                viewport_attributes: vec![Attribute::new("overflow-y", "auto", Some("style"), false)],
                p { "Override" }
            }
        }
    });
    assert_eq!(html.matches("overflow-y:scroll").count(), 1, "{html}");
    assert_eq!(html.matches("overflow-y:auto").count(), 1, "{html}");
}
