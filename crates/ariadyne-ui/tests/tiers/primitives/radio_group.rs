//! Server-rendered markup of `RadioGroup`, `RadioGroupItem`, and `RadioGroupBody`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn radio_group_emits_radix_aria_and_omits_false_data_disabled() {
    let html = render(|| {
        rsx! {
            RadioGroup {
                default_value: "weekly",
                orientation: RadioGroupOrientation::Horizontal,
                aria_label: "Digest cadence",
                required: true,
                RadioGroupItem {
                    value: "daily",
                    RadioGroupBody {
                        b { "Daily" }
                        small { "Short note" }
                    }
                }
                RadioGroupItem { value: "weekly", "Weekly" }
                RadioGroupItem { value: "monthly", disabled: true, "Monthly" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="radiogroup""#,
            r#"aria-label="Digest cadence""#,
            r#"aria-required="true""#,
            r#"aria-orientation="horizontal""#,
            r#"data-orientation="horizontal""#,
            r#"data-slot="radio-group""#,
            r#"data-part="root""#,
            r#"data-flow="off""#,
            r#"role="radio""#,
            r#"aria-checked="true""#,
            r#"aria-checked="false""#,
            r#"data-state="checked""#,
            r#"data-state="unchecked""#,
            r#"data-disabled="true""#,
            r#"data-radix-collection-item="""#,
            r#"data-slot="radio-group-item""#,
            r#"data-part="item""#,
            r#"data-slot="radio-group-indicator""#,
            r#"data-slot="radio-group-body""#,
        ],
    );
    assert!(
        !html.contains(r#"data-disabled="false""#),
        "enabled radio items must omit data-disabled, got:\n{html}"
    );
}

#[test]
fn pictographic_mode_enables_flow_group_and_16px_default() {
    let html = render(|| {
        rsx! {
            RadioGroup {
                pictographic: true,
                default_value: "learn",
                shape: SelectorShape::Pebble,
                tone: SelectorTone::Blue,
                RadioGroupItem { value: "learn", "Learn" }
                RadioGroupItem { value: "make", appearance: RadioGroupAppearance::Chip, "Make" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"v-iradios"#,
            r#"data-flow-group="""#,
            r#"data-pictographic="true""#,
            r#"v-iradio"#,
            "--selector-size:16px",
            "--selector-accent:var(--v-blue)",
            r#"data-selector-shape="pebble""#,
            r#"data-appearance="chip""#,
        ],
    );
    // Item with explicit appearance overrides pictographic mode and reverts to default 28px.
    assert_has(&html, &["--selector-size:28px"]);
}

#[test]
fn appearance_overrides_pictographic_and_forwards_caller_attributes() {
    let html = render(|| {
        rsx! {
            RadioGroup {
                class: "custom-group",
                style: "gap:12px",
                pictographic: true,
                appearance: RadioGroupAppearance::Card,
                radius: ControlRadius::Soft,
                id: "mode-group",
                RadioGroupItem {
                    value: "a",
                    class: "custom-item",
                    indicator: SelectorIndicator::Check,
                    show_indicator: false,
                    "Alpha"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="mode-group""#,
            r#"data-appearance="card""#,
            r#"data-flow="off""#,
            "custom-group",
            "custom-item",
            "--v-control-radius:8px",
            "gap:12px",
            r#"data-selector-indicator="none""#,
        ],
    );
    assert!(
        !html.contains("v-iradios"),
        "appearance must override pictographic on the group, got:\n{html}"
    );
}

#[test]
fn changing_group_style_and_config_updates_items_without_losing_selection() {
    #[derive(Clone, Copy)]
    struct Controls {
        appearance: Signal<Option<RadioGroupAppearance>>,
        size: Signal<Option<SelectorSize>>,
        tone: Signal<SelectorTone>,
        shape: Signal<SelectorShape>,
        indicator: Signal<SelectorIndicator>,
        show_indicator: Signal<bool>,
        orientation: Signal<Option<RadioGroupOrientation>>,
        required: Signal<bool>,
    }

    let mut dom = VirtualDom::new(|| {
        let appearance = use_signal(|| Some(RadioGroupAppearance::Row));
        let size = use_signal(|| Some(SelectorSize::Sm));
        let tone = use_signal(|| SelectorTone::Pink);
        let shape = use_signal(|| SelectorShape::Organic);
        let indicator = use_signal(|| SelectorIndicator::Auto);
        let show_indicator = use_signal(|| true);
        let orientation = use_signal(|| Some(RadioGroupOrientation::Vertical));
        let required = use_signal(|| false);
        provide_context(Controls {
            appearance,
            size,
            tone,
            shape,
            indicator,
            show_indicator,
            orientation,
            required,
        });
        rsx! {
            RadioGroup {
                default_value: "weekly",
                name: "cadence",
                form: "settings",
                appearance: appearance(),
                size: size(),
                tone: tone(),
                shape: shape(),
                indicator: indicator(),
                show_indicator: show_indicator(),
                orientation: orientation(),
                required: required(),
                RadioGroupItem { value: "daily", "Daily" }
                RadioGroupItem { value: "weekly", "Weekly" }
            }
        }
    });
    dom.rebuild_in_place();
    let controls = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
    let html = dioxus_ssr::render(&dom);
    assert_has(
        &html,
        &[
            r#"data-appearance="row""#,
            "--selector-size:20px",
            "--selector-accent:var(--v-pink)",
            r#"data-selector-shape="organic""#,
            r#"data-selector-indicator="dot""#,
            r#"data-orientation="vertical""#,
            r#"aria-required="false""#,
            r#"aria-checked="true""#,
        ],
    );
    let (daily, weekly) = html.split_once("Daily</button>").expect("daily radio");
    assert!(
        daily.contains(r#"aria-checked="false""#) && weekly.contains(r#"aria-checked="true""#),
        "{html}"
    );

    dom.in_runtime(|| {
        let mut appearance = controls.appearance;
        let mut size = controls.size;
        let mut tone = controls.tone;
        let mut shape = controls.shape;
        let mut indicator = controls.indicator;
        let mut show_indicator = controls.show_indicator;
        let mut orientation = controls.orientation;
        let mut required = controls.required;
        appearance.set(Some(RadioGroupAppearance::Card));
        size.set(Some(SelectorSize::Lg));
        tone.set(SelectorTone::Blue);
        shape.set(SelectorShape::Pebble);
        indicator.set(SelectorIndicator::Check);
        show_indicator.set(false);
        orientation.set(Some(RadioGroupOrientation::Horizontal));
        required.set(true);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert_has(
        &html,
        &[
            r#"data-appearance="card""#,
            "--selector-size:36px",
            "--selector-accent:var(--v-blue)",
            r#"data-selector-shape="pebble""#,
            r#"data-selector-indicator="none""#,
            r#"data-orientation="horizontal""#,
            r#"aria-required="true""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-appearance="row""#,
            "--selector-size:20px",
            r#"data-orientation="vertical""#,
        ],
    );
    let (daily, weekly) = html.split_once("Daily</button>").expect("daily radio");
    assert!(
        daily.contains(r#"aria-checked="false""#) && weekly.contains(r#"aria-checked="true""#),
        "{html}"
    );
    assert!(
        html.contains(r#"type="radio""#) && html.contains("required=true"),
        "{html}"
    );
}
