//! Server-rendered markup of `Badge` and `BadgeIndicator`.

use crate::common;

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
    assert_lacks(&html, &["data-surface-role", "data-surface-corners"]);
}

#[test]
fn badge_cut_owns_the_stamp_face_and_caller_attributes_still_win() {
    let plain = render(|| rsx! { Badge { "Ready" } });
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
                Badge { variant: BadgeVariant::OliveSoft, appearance: BadgeAppearance::Stamp,
                    style: "margin:0", "Ready"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-surface-role="badge""#,
            r#"data-surface-cut="true""#,
            r#"data-slot="surface-face""#,
            r#"data-morph="none""#,
            "--v-cut-se:8px",
            "--badge-face:var(--v-olive-soft)",
            "margin:0",
        ],
    );
    assert_eq!(html.matches("data-morph=").count(), 1);

    let local = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Badge { surface: SurfaceStyle::pill(), radius: ControlRadius::Soft,
                    "data-morph": "stroke", "Ready"
                }
            }
        }
    });
    let (_, badge) = local.split_once('>').unwrap();
    assert_has(
        badge,
        &["--v-control-radius:999px", r#"data-morph="stroke""#],
    );
    assert_lacks(
        badge,
        &["data-surface-cut", "surface-face", "--v-control-radius:8px"],
    );
    assert_eq!(badge.matches("--v-control-radius:").count(), 1);
}
