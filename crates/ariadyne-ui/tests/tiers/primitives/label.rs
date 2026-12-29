//! Server-rendered markup of `Label`, `Stats` and `Stat`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn label_associates_with_control_and_supports_sizes_and_slot() {
    let html = render(|| {
        rsx! {
            Label { r#for: "email", class: "mine", "Email" }
            Label {
                size: LabelSize::Sm,
                r#as: |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                "Hint"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<label"#,
            r#"for="email""#,
            r#"class="v-label mine""#,
            r#"data-slot="label""#,
            r#"data-part="root""#,
            r#"<span"#,
            r#"class="v-label -sm""#,
        ],
    );
}

#[test]
fn stats_and_stat_preserve_variants_and_slots() {
    let html = render(|| {
        rsx! {
            Stats {
                Stat {
                    span { "Latency" }
                    b { "12" span { class: "u", "ms" } }
                }
                Stat { variant: StatVariant::Ul, class: "-dashed",
                    span { "Uptime" }
                    b { "99.9%" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-stats""#,
            r#"data-slot="label-stats""#,
            r#"class="v-stat""#,
            r#"class="v-stat -ul -dashed""#,
            r#"data-slot="label-stat""#,
        ],
    );
}
