//! Server-rendered markup of `LivingLink`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn living_link_preserves_native_link_and_disabled_semantics() {
    let active = render(|| {
        rsx! {
            LivingLink {
                href: "/notes",
                direction: LivingLinkDirection::Forward,
                treatment: LivingLinkTreatment::WashAcross,
                tone: LivingLinkTone::Pink,
                class: "mine",
                "Read notes"
            }
        }
    });
    assert_has(
        &active,
        &[
            r#"href="/notes""#,
            r#"class="v-living-link mine""#,
            r#"data-slot="living-link""#,
            r#"data-direction="forward""#,
            r#"data-treatment="wash-across""#,
            r#"data-tone="pink""#,
            "data-active=false",
            r#"M3 10H16M11 5L16 10L11 15"#,
        ],
    );
    assert_lacks(&active, &["aria-disabled", "tabindex"]);

    let disabled = render(|| {
        rsx! { LivingLink { href: "/secret", disabled: true, "Unavailable" } }
    });
    assert_lacks(&disabled, &["href="]);
    assert_has(
        &disabled,
        &[
            r#"role="link""#,
            r#"aria-disabled="true""#,
            r#"tabindex="-1""#,
        ],
    );
}
