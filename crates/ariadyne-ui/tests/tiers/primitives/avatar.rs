//! Markup contract tests for `Avatar` and its subcomponents.

use crate::common;

use ariadyne_ui::ui::*;
use common::render;
use dioxus::prelude::*;

#[test]
fn avatar_root_matches_radix_markup_without_role_or_state() {
    let html = render(|| {
        rsx! {
            Avatar {
                AvatarFallback { "MS" }
            }
        }
    });
    assert!(html.contains(r#"class="v-avatar""#), "{html}");
    assert!(html.contains(r#"data-slot="avatar""#), "{html}");
    assert!(html.contains(r#"data-part="root""#), "{html}");
    assert!(html.contains(r#"data-slot="avatar-fallback""#), "{html}");
    assert!(html.contains(r#"data-part="fallback""#), "{html}");
    assert!(!html.contains(r#"role="img""#), "{html}");
    assert!(!html.contains("data-state="), "{html}");
    assert!(!html.contains("data-avatar-shape="), "{html}");
    assert!(!html.contains("??"), "{html}");
}

#[test]
fn avatar_variants_sizes_and_shapes_compose_independently() {
    let html = render(|| {
        rsx! {
            Avatar {
                variant: AvatarVariant::Pink,
                size: AvatarSize::Lg,
                shape: AvatarShape::Pebble,
                role: "img",
                aria_label: "Mira Sen",
                AvatarFallback { "MS" }
            }
        }
    });
    assert!(html.contains(r#"class="v-avatar -pink -lg""#), "{html}");
    assert!(html.contains(r#"data-avatar-shape="pebble""#), "{html}");
    assert!(html.contains(r#"role="img""#), "{html}");
    assert!(html.contains(r#"aria-label="Mira Sen""#), "{html}");

    let square = render(|| {
        rsx! {
            Avatar { variant: AvatarVariant::Square, size: AvatarSize::Sm, AvatarFallback { "DP" } }
        }
    });
    assert!(
        square.contains(r#"class="v-avatar -square -sm""#),
        "{square}"
    );

    let palette = render(|| {
        rsx! {
            Avatar { variant: AvatarVariant::Yellow, AvatarFallback { "Y" } }
            Avatar { variant: AvatarVariant::Olive, AvatarFallback { "O" } }
            Avatar { variant: AvatarVariant::Blue, AvatarFallback { "B" } }
            Avatar { variant: AvatarVariant::Ink, AvatarFallback { "I" } }
            Avatar { shape: AvatarShape::Circle, AvatarFallback { "C" } }
            Avatar { shape: AvatarShape::Rounded, AvatarFallback { "R" } }
        }
    });
    for class in ["-yellow", "-olive", "-blue", "-ink"] {
        assert!(palette.contains(class), "missing {class} in {palette}");
    }
    for value in ["circle", "rounded"] {
        assert!(
            palette.contains(&format!(r#"data-avatar-shape="{value}""#)),
            "{palette}"
        );
    }
}

#[test]
fn avatar_image_stays_unmounted_until_loaded_and_fallback_respects_delay() {
    let html = render(|| {
        rsx! {
            Avatar {
                AvatarImage { src: "data:image/svg+xml,%3Csvg/%3E", alt: "Portrait" }
                AvatarFallback { "AR" }
            }
        }
    });
    assert!(
        !html.contains("<img"),
        "SSR must not mount unloaded img: {html}"
    );
    assert!(html.contains("AR"), "{html}");

    let delayed = render(|| {
        rsx! {
            Avatar {
                AvatarFallback { delay_ms: 250, "DL" }
            }
        }
    });
    assert!(
        !delayed.contains("DL"),
        "delayed fallback must start hidden: {delayed}"
    );
}

#[test]
fn avatar_group_wrapper_edit_hex_and_more_emit_expected_contract() {
    let html = render(|| {
        rsx! {
            AvatarGroup { id: "grp", class: "extra",
                AvatarWrapper {
                    Avatar { AvatarFallback { "MS" } }
                    AvatarEdit { id: "edit-btn", aria_label: "Change artwork", disabled: true,
                        Icon { icon: icons::REFRESH, aria_hidden: "true" }
                    }
                }
            }
            AvatarHexGroup { aria_label: "Contributors",
                AvatarHex { "DP" }
                AvatarMore { "+3" }
            }
        }
    });
    assert!(html.contains(r#"data-slot="avatar-group""#), "{html}");
    assert!(html.contains(r#"data-part="group""#), "{html}");
    assert!(html.contains("v-avatar-stack extra"), "{html}");
    assert!(html.contains(r#"data-slot="avatar-wrapper""#), "{html}");
    assert!(html.contains(r#"data-part="wrapper""#), "{html}");
    assert!(html.contains(r#"data-slot="avatar-edit""#), "{html}");
    assert!(html.contains(r#"data-part="edit""#), "{html}");
    assert!(html.contains(r#"data-stable-hit="""#), "{html}");
    assert!(html.contains(r#"data-flow="off""#), "{html}");
    assert!(html.contains(r#"aria-label="Change artwork""#), "{html}");
    assert!(html.contains(r#"disabled="true""#), "{html}");
    assert!(html.contains("v-btn -secondary v-edit"), "{html}");
    assert!(html.contains(r#"data-slot="avatar-hex-group""#), "{html}");
    assert!(html.contains(r#"data-part="hex-group""#), "{html}");
    assert!(html.contains(r#"data-slot="avatar-hex""#), "{html}");
    assert!(html.contains(r#"data-part="hex""#), "{html}");
    assert!(html.contains(r#"data-slot="avatar-more""#), "{html}");
    assert!(html.contains(r#"data-part="more""#), "{html}");
    assert!(html.contains("+3"), "{html}");
}

#[test]
fn avatar_edit_defaults_label_and_forwards_overrides() {
    let html = render(|| {
        rsx! {
            AvatarEdit { class: "custom-edit", style: "margin:4px", "E" }
        }
    });
    assert!(html.contains(r#"aria-label="Edit avatar""#), "{html}");
    assert!(html.contains("custom-edit"), "{html}");
    assert!(html.contains("margin:4px"), "{html}");
    assert!(html.contains(r#"type="button""#), "{html}");
}

#[test]
fn avatar_base_styles_are_scoped_to_data_slot() {
    let css = include_str!("../../../assets/ariadyne.css");
    assert!(
        css.contains(r#".v-avatar:where([data-slot="avatar"]) {"#),
        "expected scoped Avatar base selector"
    );
    assert!(
        !css.contains("\n.v-avatar {"),
        "unexpected unscoped .v-avatar base rule in bundle"
    );
    assert!(
        css.contains(r#".v-avatar:where([data-slot="avatar"]).-lg {"#),
        "expected scoped Avatar .-lg modifier"
    );
    assert!(
        css.contains(r#".v-avatar-stack:where([data-slot="avatar-group"]) {"#),
        "expected scoped AvatarGroup base selector"
    );
    assert!(
        css.contains(r#".v-avatar-wrap:where([data-slot="avatar-wrapper"]) {"#),
        "expected scoped AvatarWrapper base selector"
    );
    assert!(
        css.contains(r#".v-hex:where([data-slot="avatar-hex"]) {"#),
        "expected scoped AvatarHex base selector"
    );
    assert!(
        css.contains(r#".v-hexgroup:where([data-slot="avatar-hex-group"]) {"#),
        "expected scoped AvatarHexGroup base selector"
    );
}
