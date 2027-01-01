//! Server-rendered markup contract for `Input`, `InputWrapper`, `InputControl`, `InputAddon`,
//! `InputAffix`, and `InputClear`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn input_renders_variants_sizes_appearances_radius_and_states() {
    let html = render(|| {
        rsx! {
            Input { id: "plain", placeholder: "Your name" }
            Input {
                id: "cream",
                variant: InputVariant::Cream,
                size: InputSize::Sm,
                native_size: 24,
            }
            Input {
                id: "editorial",
                appearance: FieldAppearance::Editorial,
                radius: ControlRadius::Square,
                name: "draft",
                default_value: "Keep this draft",
            }
            Input {
                id: "inset",
                appearance: FieldAppearance::Inset,
                radius: ControlRadius::Round,
                value: "Controlled",
            }
            Input {
                id: "invalid",
                aria_invalid: "true",
                default_value: "bad@",
            }
            Input {
                id: "disabled",
                disabled: true,
                aria_invalid: "true",
                default_value: "Locked",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<input"#,
            r#"class="v-input""#,
            r#"data-slot="input""#,
            r#"data-part="root""#,
            r#"data-state="rest""#,
            r#"placeholder="Your name""#,
            r#"class="v-input -cream -sm""#,
            r#"size="24""#,
            r#"data-appearance="editorial""#,
            "--v-control-radius:0px",
            r#"name="draft""#,
            r#"value="Keep this draft""#,
            r#"data-appearance="inset""#,
            "--v-control-radius:20px",
            r#"value="Controlled""#,
            r#"id="invalid""#,
            r#"aria-invalid="true""#,
            r#"data-state="error""#,
            r#"id="disabled""#,
            r#"data-state="disabled""#,
            "disabled",
        ],
    );
    assert_lacks(&html, &[r#" appearance=""#, r#" radius=""#]);
}

#[test]
fn input_wrapper_and_composed_parts_render_contract_and_overrides() {
    let html = render(|| {
        rsx! {
            InputWrapper {
                id: "wrap-label",
                r#as: InputWrapperAs::Label,
                r#for: "search-box",
                appearance: FieldAppearance::Editorial,
                radius: ControlRadius::Soft,
                class: "custom-wrap",
                InputAddon { class: "custom-addon",
                    Icon { icon: icons::SEARCH }
                }
                InputControl {
                    id: "search-box",
                    name: "q",
                    default_value: "hello",
                    placeholder: "Search",
                }
                InputAffix { class: "-pill -pink", "Live" }
            }
            InputWrapper {
                id: "wrap-div",
                InputControl { id: "query", value: "Draft" }
                InputClear { id: "clear-btn", class: "custom-clear" }
            }
            InputWrapper {
                id: "wrap-custom-clear",
                InputControl { id: "other" }
                InputClear { aria_label: "Reset query", "Reset" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<label"#,
            r#"id="wrap-label""#,
            r#"for="search-box""#,
            r#"class="v-input custom-wrap""#,
            r#"data-slot="input""#,
            r#"data-stable-hit="""#,
            r#"data-appearance="editorial""#,
            r#"data-motion="off""#,
            "--v-control-radius:8px",
            r#"data-slot="input-addon""#,
            r#"data-part="addon""#,
            r#"class="v-disk custom-addon""#,
            r#"data-icon-name="search""#,
            r#"data-slot="input-control""#,
            r#"data-part="input""#,
            r#"name="q""#,
            r#"value="hello""#,
            r#"placeholder="Search""#,
            r#"data-slot="input-affix""#,
            r#"class="v-affix -pill -pink""#,
            "Live",
            r#"<div"#,
            r#"id="wrap-div""#,
            r#"value="Draft""#,
            r#"data-slot="input-clear""#,
            r#"data-part="clear""#,
            r#"class="v-btn -ghost v-clear custom-clear""#,
            r#"type="button""#,
            r#"aria-label="Clear input""#,
            r#"data-icon-name="x""#,
            r#"aria-label="Reset query""#,
            "Reset",
        ],
    );
    assert_lacks(&html, &[r#" appearance=""#, r#" radius=""#]);
}

#[test]
fn input_merges_caller_style_and_class_without_losing_radius() {
    let html = render(|| {
        rsx! {
            Input {
                id: "styled",
                class: "extra",
                radius: ControlRadius::Pill,
                style: "max-width:240px",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-input extra""#,
            "--v-control-radius:999px",
            "max-width:240px",
        ],
    );
}

#[test]
fn input_keeps_native_attributes_and_only_scoped_fields_need_a_stable_parent() {
    let plain = render(|| {
        rsx! {
            Input {}
            InputWrapper { InputControl {} }
            InputWrapper { radius: ControlRadius::Square, InputControl {} }
        }
    });
    assert_has(&plain, &["--v-control-radius:0px"]);
    assert_lacks(
        &plain,
        &[
            "input-surface",
            "data-surface-cut",
            "data-surface-role",
            r#"data-slot="surface-face""#,
        ],
    );

    let neutral = render(|| rsx! { ThemeScope { Input {} } });
    let wrapper = neutral.split('>').nth(1).unwrap();
    assert_has(
        wrapper,
        &[r#"class="v-field-surface""#, r#"data-slot="input-surface""#],
    );
    assert_lacks(wrapper, &["style="]);
    assert_lacks(
        &neutral,
        &["data-surface-cut", "data-surface-role", "surface-face"],
    );

    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Input { id: "price", "data-testid": "draft", class: "custom",
                    default_value: "123.", aria_invalid: "true", disabled: true }
                InputWrapper { r#as: InputWrapperAs::Label, InputControl {} }
            }
        }
    });
    let (wrapper, rest) = html.split_once("<input").unwrap();
    let (native, rest) = rest.split_once('>').unwrap();
    assert_has(
        wrapper,
        &[
            r#"data-slot="input-surface""#,
            r#"data-surface-role="field""#,
            r#"data-surface-cut="true""#,
            r#"data-morph="none""#,
            "--v-cut-se:12px",
        ],
    );
    assert_has(
        native,
        &[
            r#"id="price""#,
            r#"data-testid="draft""#,
            r#"class="v-input custom""#,
            r#"value="123.""#,
            r#"aria-invalid="true""#,
            r#"data-state="disabled""#,
            "disabled",
        ],
    );
    assert_lacks(native, &["data-surface-", "--v-cut-"]);
    assert_has(
        rest,
        &["<label", "--v-cut-se:12px", r#"data-slot="input-control""#],
    );
    assert_eq!(rest.matches(r#"data-slot="surface-face""#).count(), 2);

    let local = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Input { surface: SurfaceStyle::soft() }
                InputWrapper { surface: SurfaceStyle::round(), InputControl {} }
            }
        }
    });
    assert_has(
        &local,
        &["--v-control-radius:8px", "--v-control-radius:20px"],
    );
    assert_lacks(&local, &["data-surface-cut", "surface-face"]);
}

#[test]
fn input_controlled_empty_form_attrs_invalid_false_and_dual_ids() {
    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(16.0)),
                Input {
                    id: "field-a",
                    name: "email",
                    form: "profile",
                    required: true,
                    value: "",
                    default_value: "ignored",
                    aria_invalid: "false",
                }
                Input {
                    id: "field-b",
                    name: "email",
                    default_value: "draft",
                }
            }
        }
    });
    let inputs: Vec<&str> = html
        .split('<')
        .filter(|tag| tag.starts_with("input "))
        .collect();
    assert_eq!(inputs.len(), 2, "{html}");
    assert_has(
        inputs[0],
        &[
            r#"id="field-a""#,
            r#"name="email""#,
            r#"form="profile""#,
            "required",
            r#"value="""#,
            r#"aria-invalid="false""#,
            r#"data-state="rest""#,
        ],
    );
    assert_lacks(inputs[0], &["ignored", r#"data-state="error""#]);
    assert_has(
        inputs[1],
        &[r#"id="field-b""#, r#"name="email""#, r#"value="draft""#],
    );
}
