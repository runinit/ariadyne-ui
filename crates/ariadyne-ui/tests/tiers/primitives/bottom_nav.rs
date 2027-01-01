//! Server-rendered markup contract for `BottomNav` and `BottomNavItem`.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::{
    Slot,
    ui::{BottomNav, BottomNavItem},
};
use dioxus::prelude::*;

#[test]
fn bottom_nav_defaults_and_fixed_mode() {
    let default_html = render(|| {
        rsx! {
            BottomNav {
                BottomNavItem { active: true, href: "/", "Home" }
                BottomNavItem { href: "/search", "Search" }
            }
        }
    });
    assert_has(
        &default_html,
        &[
            r#"<nav "#,
            r#"class="v-bottom-nav""#,
            r#"data-slot="bottom-nav""#,
            r#"aria-label="Primary navigation""#,
            r#"data-fixed="false""#,
            r#"<a "#,
            r#"href="/""#,
            r#"aria-current="page""#,
            r#"data-state="active""#,
            r#"href="/search""#,
            r#"data-state="rest""#,
        ],
    );
    assert_eq!(
        default_html.matches(r#"aria-current="page""#).count(),
        1,
        "{default_html}"
    );

    let fixed_html = render(|| {
        rsx! {
            BottomNav {
                aria_label: "App navigation",
                fixed: true,
                class: "shell-nav",
                BottomNavItem { "Menu" }
            }
        }
    });
    assert_has(
        &fixed_html,
        &[
            r#"class="v-bottom-nav shell-nav""#,
            r#"aria-label="App navigation""#,
            r#"data-fixed="true""#,
            r#"<button "#,
            r#"type="button""#,
            "Menu</button>",
        ],
    );
    assert_lacks(&fixed_html, &["aria-current", "href="]);
}

#[test]
fn bottom_nav_item_supports_disabled_badge_and_as_forwarding() {
    let html = render(|| {
        rsx! {
            BottomNav {
                BottomNavItem {
                    href: "/settings",
                    disabled: true,
                    badge: rsx! { span { "2" } },
                    "Settings"
                }
                BottomNavItem {
                    disabled: true,
                    "Locked action"
                }
                BottomNavItem {
                    active: true,
                    href: "/inbox",
                    class: "inbox-link",
                    badge: rsx! { span { "5" } },
                    r#as: move |slot: Slot| rsx! { a { "data-router": "true", ..slot.attributes, {slot.children} } },
                    "Inbox"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
            r#"tabindex="-1""#,
            " disabled",
            r#"data-slot="bottom-nav-badge""#,
            "<span>2</span>",
            "<span>5</span>",
            r#"data-router="true""#,
            r#"href="/inbox""#,
            r#"class="v-bottom-nav__item inbox-link""#,
            r#"aria-current="page""#,
        ],
    );
    assert_lacks(&html, &[r#"href="/settings""#]);
}
