//! Server-rendered markup of [`Separator`].

use ariadyne_ui::ui::{Separator, SeparatorOrientation};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn exposes_orientation_unless_decorative() {
    let html = render_element(rsx! {
        Separator { orientation: SeparatorOrientation::Vertical, class: "mine", id: "a" }
        Separator { decorative: true }
    });
    let (vertical, decorative) = html.split_once("/>").unwrap();

    for part in [
        r#"class="v-sep -v mine""#,
        r#"id="a""#,
        r#"role="separator""#,
        r#"aria-orientation="vertical""#,
    ] {
        assert!(vertical.contains(part), "missing {part} in {vertical}");
    }
    assert!(decorative.contains(r#"role="none""#), "{decorative}");
    assert!(!decorative.contains("aria-orientation"), "{decorative}");
}
