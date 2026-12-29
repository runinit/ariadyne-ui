//! Server-rendered markup of `BuyMeCoffee`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

/// Ported from `upstream/tests/reference-layouts.test.ts`.
#[test]
fn support_link_uses_caller_destination_and_becomes_unavailable_without_safe_href() {
    let real = render(|| {
        rsx! { BuyMeCoffee { href: "/help#support", action_label: "Ways to help", target: "_blank" } }
    });
    assert_has(
        &real,
        &[
            r#"href="/help#support""#,
            r#"rel="noopener noreferrer""#,
            "Ways to help",
        ],
    );
    assert_lacks(&real, &["aria-disabled"]);

    let unavailable = render(|| rsx! { BuyMeCoffee { href: "javascript:alert(1)" } });
    assert_lacks(&unavailable, &["href="]);
    assert_has(
        &unavailable,
        &[r#"aria-disabled="true""#, "Support link unavailable"],
    );
}
