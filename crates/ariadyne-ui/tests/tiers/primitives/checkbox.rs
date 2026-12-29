//! Server-rendered markup of `Checkbox`, `CheckboxGroup` and `CheckboxBody`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn checkbox_exposes_tri_state_aria_and_selector_attributes() {
    let html = render(|| {
        rsx! {
            CheckboxGroup {
                Checkbox {
                    default_checked: CheckboxState::Indeterminate,
                    shape: SelectorShape::Leaf,
                    tone: SelectorTone::Olive,
                    size: SelectorSize::Lg,
                    appearance: CheckboxAppearance::Card,
                    CheckboxBody {
                        b { "Weekly digest" }
                        small { "Friday afternoon summary" }
                    }
                }
                Checkbox { disabled: true, "Locked option" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="checkbox-group""#,
            r#"role="checkbox""#,
            r#"aria-checked="mixed""#,
            r#"data-state="indeterminate""#,
            r#"data-appearance="card""#,
            r#"data-selector-shape="leaf""#,
            "--selector-accent:var(--v-olive)",
            "--selector-size:36px",
            r#"data-slot="checkbox-body""#,
            r#"data-disabled=true"#,
        ],
    );
}
