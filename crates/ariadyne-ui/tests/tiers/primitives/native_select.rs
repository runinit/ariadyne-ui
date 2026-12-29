//! Server-rendered markup of `NativeSelect`, `NativeSelectOption` and `NativeSelectOptGroup`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn native_select_renders_variants_appearance_and_options() {
    let html = render(|| {
        rsx! {
            NativeSelect {
                variant: NativeSelectVariant::Ink,
                appearance: FieldAppearance::Editorial,
                radius: ControlRadius::Soft,
                aria_label: "Region",
                NativeSelectOptGroup { label: "Europe",
                    NativeSelectOption { value: "de", "Berlin" }
                    NativeSelectOption { value: "fr", disabled: true, "Paris" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<select"#,
            r#"class="v-native -ink""#,
            r#"data-slot="native-select""#,
            r#"data-stable-hit="true""#,
            r#"data-appearance="editorial""#,
            r#"data-motion="off""#,
            r#"aria-label="Region""#,
            "--v-control-radius:8px",
            r#"data-slot="native-select-optgroup""#,
            r#"data-slot="native-select-option""#,
        ],
    );
}
