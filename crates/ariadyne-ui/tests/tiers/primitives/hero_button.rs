//! Server-rendered markup of `HeroButton`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn defaults_emit_organic_liquid_lg_hero_markup() {
    let html = render(|| rsx! { HeroButton { "Start here" } });
    assert_has(
        &html,
        &[
            r#"class="v-btn -ghost -lg v-hero-button""#,
            r#"data-slot="hero-button""#,
            r#"data-hero-variant="default""#,
            r#"data-hero-size="lg""#,
            r#"data-hero-shape="organic""#,
            r#"data-hero-appearance="liquid""#,
            "data-motion-quiet=false",
            "data-arrow-active=false",
            r#"data-morph="both""#,
            r#"data-tier="pill""#,
            r#"data-lobes="3""#,
            r#"data-depth="0.024""#,
            r#"data-asym=".12""#,
            r#"data-sw="1""#,
            r#"data-slot="hero-button-label""#,
            r#"data-slot="hero-button-arrow""#,
            r#"data-slot="hero-button-stem""#,
            r#"data-slot="hero-button-head""#,
            r#"aria-hidden="true""#,
            r#"pathLength="1""#,
            r#"stroke-dasharray="1 1""#,
            r#"stroke-dashoffset="0""#,
            "Start here",
        ],
    );
    assert_lacks(
        &html,
        &[
            "data-r=",
            "v-hero-button__edition",
            "v-hero-button__echo",
            "-card",
        ],
    );
}

#[test]
fn variants_sizes_shapes_and_arrow_toggle_map_to_expected_attributes() {
    let html = render(|| {
        rsx! {
            HeroButton { id: "v-default", variant: HeroButtonVariant::Default, "Act" }
            HeroButton { id: "v-accent", variant: HeroButtonVariant::Accent, "Act" }
            HeroButton { id: "v-secondary", variant: HeroButtonVariant::Secondary, "Act" }
            HeroButton { id: "v-ghost", variant: HeroButtonVariant::Ghost, "Act" }
            HeroButton { id: "v-outline", variant: HeroButtonVariant::Outline, "Act" }
            HeroButton { id: "v-danger", variant: HeroButtonVariant::Danger, "Act" }
            HeroButton { id: "s-sm", size: HeroButtonSize::Sm, "Act" }
            HeroButton { id: "s-default", size: HeroButtonSize::Default, "Act" }
            HeroButton { id: "s-lg", size: HeroButtonSize::Lg, "Act" }
        }
    });
    for (id, expected_hero, expected_btn_class) in [
        ("v-default", "default", "-ghost"),
        ("v-accent", "accent", "-accent"),
        ("v-secondary", "secondary", "-secondary"),
        ("v-ghost", "ghost", "-ghost"),
        ("v-outline", "outline", "-outline"),
        ("v-danger", "danger", "-danger"),
    ] {
        let marker = format!(r#"id="{id}""#);
        let segment = html
            .split("</button>")
            .find(|part| part.contains(&marker))
            .expect("missing button");
        assert_has(
            segment,
            &[
                &format!(r#"data-hero-variant="{expected_hero}""#),
                expected_btn_class,
            ],
        );
    }

    for (id, expected_size, expected_class) in [
        ("s-sm", "sm", "-sm"),
        ("s-default", "default", "v-btn"),
        ("s-lg", "lg", "-lg"),
    ] {
        let marker = format!(r#"id="{id}""#);
        let segment = html
            .split("</button>")
            .find(|part| part.contains(&marker))
            .expect("missing button");
        assert_has(
            segment,
            &[
                &format!(r#"data-hero-size="{expected_size}""#),
                expected_class,
            ],
        );
    }

    let capsule = render(|| {
        rsx! { HeroButton { shape: HeroButtonShape::Capsule, show_arrow: false, "Go" } }
    });
    assert_has(
        &capsule,
        &[
            r#"data-hero-shape="capsule""#,
            r#"data-lobes="0""#,
            r#"data-depth="0""#,
        ],
    );
    assert_lacks(&capsule, &[r#"data-slot="hero-button-arrow""#]);
}

#[test]
fn all_twelve_appearances_emit_expected_tier_contour_and_details() {
    let html = render(|| {
        rsx! {
            for appearance in HERO_BUTTON_APPEARANCES {
                HeroButton {
                    id: format!("a-{}", appearance.as_str()),
                    appearance,
                    "Explore"
                }
            }
        }
    });
    for appearance in HERO_BUTTON_APPEARANCES {
        let name = appearance.as_str();
        let marker = format!(r#"id="a-{name}""#);
        let segment = html
            .split("</button>")
            .find(|part| part.contains(&marker))
            .expect("missing appearance button");
        assert_has(segment, &[&format!(r#"data-hero-appearance="{name}""#)]);

        let is_card = matches!(
            appearance,
            HeroButtonAppearance::PaperFold
                | HeroButtonAppearance::PressedKey
                | HeroButtonAppearance::Ribbon
                | HeroButtonAppearance::Ticket
                | HeroButtonAppearance::StackedPaper
        );
        if is_card {
            assert_has(segment, &[r#"data-tier="card""#, r#"data-r="12""#]);
        } else {
            assert_has(segment, &[r#"data-tier="pill""#]);
            assert_lacks(segment, &["data-r="]);
        }

        if appearance == HeroButtonAppearance::Seal {
            assert_has(segment, &[r#"data-lobes="12""#, r#"data-depth="0.06""#]);
        } else {
            assert_has(segment, &[r#"data-lobes="3""#, r#"data-depth="0.024""#]);
        }

        if appearance == HeroButtonAppearance::Ticket {
            assert_has(segment, &["v-hero-button__edition", "ADMIT", "01"]);
        } else {
            assert_lacks(segment, &["v-hero-button__edition"]);
        }

        if appearance == HeroButtonAppearance::SlidingWindow {
            assert_has(segment, &["v-hero-button__echo"]);
            assert_eq!(segment.matches("Explore").count(), 2);
        } else {
            assert_lacks(segment, &["v-hero-button__echo"]);
            assert_eq!(segment.matches("Explore").count(), 1);
        }
    }
}

#[test]
fn disabled_loading_slotted_link_and_overrides_work() {
    let disabled = render(|| rsx! { HeroButton { disabled: true, "Off" } });
    assert_has(
        &disabled,
        &[
            " disabled",
            r#"data-state="disabled""#,
            "data-arrow-active=false",
        ],
    );

    let loading = render(|| rsx! { HeroButton { loading: true, "Wait" } });
    assert_has(
        &loading,
        &[
            r#"aria-busy="true""#,
            r#"aria-disabled="true""#,
            r#"data-state="busy""#,
        ],
    );
    assert_lacks(&loading, &[" disabled"]);

    let link = render(|| {
        rsx! {
            HeroButton {
                disabled: true,
                class: "custom",
                "data-slot": "cta",
                r#as: |slot: Slot| rsx! { a { href: "/start", ..slot.attributes, {slot.children} } },
                "Go"
            }
        }
    });
    assert_has(
        &link,
        &[
            "<a ",
            r#"href="/start""#,
            r#"tabindex="-1""#,
            r#"aria-disabled="true""#,
            r#"data-slot="cta""#,
            "v-hero-button custom",
        ],
    );
    assert_lacks(&link, &["type=", " disabled"]);
}

#[test]
fn arrow_wrapper_has_aria_hidden_true() {
    let html = render(|| rsx! { HeroButton { "Check" } });
    assert_has(
        &html,
        &[
            r#"<span class="v-hero-button__arrow" aria-hidden="true">"#,
            r#"<svg data-slot="hero-button-arrow""#,
        ],
    );
}
