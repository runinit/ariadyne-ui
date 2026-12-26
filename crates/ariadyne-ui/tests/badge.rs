//! Server-rendered markup of `Badge` and `BadgeIndicator`.

mod common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn badge_renders_variant_size_appearance_and_indicator() {
    let html = render(|| {
        rsx! {
            Badge { variant: BadgeVariant::Live, class: "mine",
                BadgeIndicator {}
                "Online"
            }
            Badge {
                variant: BadgeVariant::OliveSoft,
                size: BadgeSize::Lg,
                appearance: BadgeAppearance::Stamp,
                radius: ControlRadius::Soft,
                "Approved"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-badge -live mine""#,
            r#"data-slot="badge""#,
            r#"data-state="rest""#,
            r#"class="v-dot""#,
            r#"data-slot="badge-indicator""#,
            r#"aria-hidden="true""#,
            r#"class="v-badge -olive-soft -lg""#,
            r#"data-appearance="stamp""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            r#"data-dash="2 3""#,
            "--badge-face:var(--v-olive-soft)",
            "--v-control-radius:8px",
        ],
    );
}
