//! Live documentation guides, interactive Rust/Dioxus examples, and dynamic Rust/RSX snippets
//! for batch B (11 form and selection components).

use super::{ComponentGuide, ExtraControl};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedNumberTreatment, Badge, BadgeVariant, Button, ButtonSize, ButtonType,
        ButtonVariant, Checkbox, CheckboxAppearance, CheckboxBody, CheckboxState, ControlRadius,
        Field, FieldAppearance, FieldControl, FieldDescription, FieldError, FieldGroup, FieldLabel,
        FieldLayout, FieldLegend, FieldSet, FieldVariant, Icon, IconSize, Input, InputAddon,
        InputAffix, InputClear, InputControl, InputGroup, InputGroupAddon, InputGroupButton,
        InputGroupInput, InputGroupText, InputGroupTextarea, InputOTP, InputOTPGroup,
        InputOTPSeparator, InputOTPSlot, InputSearch, InputSearchDisk, InputSearchScope, InputSize,
        InputVariant, InputWrapper, ItemAdornmentValue, Label, LabelSize, MultiSelect,
        MultiSelectOption, MultiSelectPresentation, NativeSelect, NativeSelectOptGroup,
        NativeSelectOption, NativeSelectVariant, NumberFormatOptions, NumberFormatStyle,
        NumberInput, NumberInputPresentation, OptionWheel, OptionWheelItem,
        OptionWheelPresentation, OptionWheelSide, REGEXP_ONLY_DIGITS, REGEXP_ONLY_DIGITS_AND_CHARS,
        SelectorIndicator, SelectorShape, SelectorSize, SelectorTone, Stat, StatVariant, Stats,
        Textarea, TextareaComposer, TextareaComposerBar, TextareaCount, TextareaScrollArea, icons,
    },
};
use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DEMO_ID: AtomicUsize = AtomicUsize::new(1);

const SURFACE_OPTIONS: &[&str] = &["default", "contour", "editorial", "inset"];

const INPUT_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Surface",
        options: SURFACE_OPTIONS,
    },
    ExtraControl {
        key: "secondary",
        label: "Composition",
        options: &["clearable", "plain", "addons"],
    },
];

const SURFACE_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "appearance",
    label: "Surface",
    options: SURFACE_OPTIONS,
}];

const OTP_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "secondary",
    label: "State",
    options: &["empty", "prefilled", "disabled"],
}];

const CHECKBOX_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "tone",
        label: "Tone",
        options: &["pink", "blue", "olive", "yellow"],
    },
    ExtraControl {
        key: "appearance",
        label: "Shape",
        options: &["organic", "rounded", "circle", "pebble", "leaf", "flower"],
    },
    ExtraControl {
        key: "secondary",
        label: "Indicator",
        options: &["auto", "check", "dot", "diamond", "flower", "none"],
    },
];

const FIELD_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Surface",
        options: SURFACE_OPTIONS,
    },
    ExtraControl {
        key: "secondary",
        label: "Layout",
        options: &["stacked", "inline", "integrated"],
    },
];

const LABEL_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "secondary",
    label: "Semantics",
    options: &["required", "optional", "help", "underline"],
}];

const NATIVE_SELECT_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Surface",
        options: SURFACE_OPTIONS,
    },
    ExtraControl {
        key: "secondary",
        label: "Mode",
        options: &["dropdown", "toolbar", "listbox"],
    },
];

const NUMBER_INPUT_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Surface",
        options: SURFACE_OPTIONS,
    },
    ExtraControl {
        key: "tone",
        label: "Format",
        options: &["currency", "plain", "decimal-de"],
    },
    ExtraControl {
        key: "secondary",
        label: "Motion",
        options: &["roll", "count", "steps"],
    },
];

const MULTI_SELECT_EXTRAS: &[ExtraControl] = &[
    ExtraControl {
        key: "appearance",
        label: "Surface",
        options: SURFACE_OPTIONS,
    },
    ExtraControl {
        key: "secondary",
        label: "Adornment",
        options: &["none", "auto"],
    },
];

const OPTION_WHEEL_EXTRAS: &[ExtraControl] = &[ExtraControl {
    key: "secondary",
    label: "Side",
    options: &["left", "right"],
}];

const GUIDES: &[ComponentGuide] = &[
    ComponentGuide {
        name: "input",
        description: "Collects a single-line value through a native input with optional composed affixes and clearing controls.",
        variants: &["default", "cream"],
        sizes: &["default", "sm"],
        configurable_radius: true,
        extra_controls: INPUT_EXTRAS,
        usage: &[
            "Pass a String signal directly to value and update it with oninput. Omit value for an uncontrolled input and use default_value to set its initial text.",
            "Use InputWrapper with InputAddon, InputAffix, and InputControl for composed affixes, and wire InputClear's on_clear handler to reset your signal.",
            "FieldAppearance::Contour gives a quiet boundary, Editorial an open focus line, and Inset groups the surface cleanly. Keep appearance and ControlRadius separate from the native value.",
        ],
        accessibility: &[
            "Associate a visible label with the input (or use InputWrapperAs::Label on InputWrapper) and connect instructions or errors via aria_describedby.",
            "Use native required and disabled attributes for form semantics; visual variants alone do not enforce validation.",
        ],
        related: &["field", "input-group", "textarea"],
        rust_exports: &[
            "Input",
            "InputVariant",
            "InputSize",
            "InputWrapper",
            "InputWrapperAs",
            "InputControl",
            "InputAddon",
            "InputAffix",
            "InputClear",
        ],
        artwork_shape: "pebble-soft",
    },
    ComponentGuide {
        name: "input-group",
        description: "Combines a text control with adjacent prefixes, suffixes, or actions in one input surface.",
        variants: &["address", "quantity", "search", "composer"],
        sizes: &["default"],
        configurable_radius: true,
        extra_controls: SURFACE_EXTRAS,
        usage: &[
            "Place InputGroupInput or InputGroupTextarea with InputGroupAddon and InputGroupText to display prefixes, units, or contextual labels.",
            "Use InputGroupButton for a related action and connect it to the same Dioxus Signal driving your input value.",
            "Use InputSearch, InputSearchDisk, and InputSearchScope for workspace search bars paired with Badge indicators. FieldAppearance and ControlRadius stay independent of the layout.",
        ],
        accessibility: &[
            "Give the underlying input or textarea an accessible label (aria_label or associated Label) and ensure each addon button has a clear label.",
            "Connect meaningful prefixes, units, and instructions to the control rather than relying on visual adjacency alone.",
        ],
        related: &["input", "textarea", "field"],
        rust_exports: &[
            "InputGroup",
            "InputGroupAddon",
            "InputGroupInput",
            "InputGroupTextarea",
            "InputGroupButton",
            "InputGroupText",
            "InputSearch",
            "InputSearchScope",
            "InputSearchDisk",
        ],
        artwork_shape: "ribbon-soft",
    },
    ComponentGuide {
        name: "input-otp",
        description: "Presents a single code input as a sequence of visible character slots.",
        variants: &["digits", "alphanumeric"],
        sizes: &["default"],
        configurable_radius: false,
        extra_controls: OTP_EXTRAS,
        usage: &[
            "Set max_length and render a matching sequence of InputOTPSlot indices inside InputOTPGroup, separated with InputOTPSeparator where helpful.",
            "Pass a String signal to value and update it in on_value_change. Use on_complete to validate a full code.",
            "Use REGEXP_ONLY_DIGITS for numeric passcodes or REGEXP_ONLY_DIGITS_AND_CHARS with input_mode: \"text\" for alphanumeric codes.",
        ],
        accessibility: &[
            "Label the underlying input with aria-label or an associated Label, explain the expected code format, and link any validation message with aria-describedby.",
        ],
        related: &["input", "field", "button"],
        rust_exports: &[
            "InputOTP",
            "InputOTPGroup",
            "InputOTPSlot",
            "InputOTPSeparator",
            "OtpTextAlign",
            "PushPasswordManagerStrategy",
            "OtpSlotState",
            "REGEXP_ONLY_DIGITS",
            "REGEXP_ONLY_CHARS",
            "REGEXP_ONLY_DIGITS_AND_CHARS",
        ],
        artwork_shape: "scalloped-square",
    },
    ComponentGuide {
        name: "textarea",
        description: "Collects multiline text and offers composer, scroll-area, and character-count parts for longer input.",
        variants: &["writing", "composer", "response", "scrollable"],
        sizes: &["default"],
        configurable_radius: true,
        extra_controls: SURFACE_EXTRAS,
        usage: &[
            "Set rows and maxlength on the textarea. Pass a String signal to value and update it with oninput to keep the draft in your app.",
            "Pair TextareaCount with the same signal and max_length for a live counter. Composer frames Textarea and TextareaComposerBar inside one surface.",
            "Wrap Textarea in TextareaScrollArea to attach the organic scroll thumb without replacing native editing, selection, resize, or horizontal overflow.",
        ],
        accessibility: &[
            "Associate a visible label and helper instructions with the textarea and link validation errors via aria_describedby.",
        ],
        related: &["input-group", "field", "message"],
        rust_exports: &[
            "Textarea",
            "TextareaScrollArea",
            "TextareaComposer",
            "TextareaComposerBar",
            "TextareaCount",
        ],
        artwork_shape: "cushion",
    },
    ComponentGuide {
        name: "checkbox",
        description: "Captures an independent checked, unchecked, or indeterminate choice.",
        variants: &["default", "row", "card", "chip"],
        sizes: &["default", "sm", "lg"],
        configurable_radius: true,
        extra_controls: CHECKBOX_EXTRAS,
        usage: &[
            "Choose CheckboxAppearance::Row for a bottom-ruled checklist, Card for labelled choices with descriptions via CheckboxBody, or Chip for compact toggles.",
            "Customize SelectorShape (Organic, Rounded, Circle, Pebble, Leaf, Flower), SelectorTone (Pink, Blue, Olive, Yellow), and SelectorIndicator independently.",
            "Pass a CheckboxState or its signal to checked and handle on_checked_change, or use default_checked for local state. Set show_indicator: false to show only the selected contour.",
        ],
        accessibility: &[
            "Associate each checkbox with clear label text and place related options inside CheckboxGroup with a shared description or label when context is needed.",
        ],
        related: &["field", "switch", "radio-group"],
        rust_exports: &[
            "Checkbox",
            "CheckboxGroup",
            "CheckboxBody",
            "CheckboxAppearance",
            "CheckboxState",
            "SelectorShape",
            "SelectorTone",
            "SelectorSize",
            "SelectorIndicator",
        ],
        artwork_shape: "flower-5",
    },
    ComponentGuide {
        name: "field",
        description: "Connects a form control with its label, description, and validation message.",
        variants: &["default", "invalid"],
        sizes: &["default"],
        configurable_radius: true,
        extra_controls: FIELD_EXTRAS,
        usage: &[
            "Wrap your native control in FieldControl using r#as: move |slot: Slot| rsx! { input { ..slot.attributes } } so IDs, aria-describedby, and aria-invalid propagate cleanly.",
            "Choose FieldLayout::Stacked, Inline, or Integrated independently of FieldAppearance (Contour, Editorial, Inset) and ControlRadius.",
            "Set invalid (ReadSignal<bool>) or FieldVariant::Invalid from your validation result, and group related fields using FieldSet, FieldLegend, and FieldGroup.",
        ],
        accessibility: &[
            "Field automatically generates a unique control ID when control_id is omitted and connects FieldLabel, FieldDescription, and FieldError via distinct IDs.",
            "Keep FieldDescription and FieldError together so guidance and validation feedback coexist without overwriting each other.",
        ],
        related: &["input", "label", "textarea"],
        rust_exports: &[
            "Field",
            "FieldVariant",
            "FieldLayout",
            "FieldLabel",
            "FieldControl",
            "FieldDescription",
            "FieldError",
            "FieldSet",
            "FieldLegend",
            "FieldGroup",
        ],
        artwork_shape: "squircle",
    },
    ComponentGuide {
        name: "label",
        description: "Provides a native form label plus compact stat-label primitives for named values.",
        variants: &["default", "stats"],
        sizes: &["default", "sm"],
        configurable_radius: false,
        extra_controls: LABEL_EXTRAS,
        usage: &[
            "Set r#for to the ID of a form control so clicking the label focuses and activates the paired input.",
            "Use Stats and Stat (with StatVariant::Default or StatVariant::Ul) to display concise named metrics when no form control is involved.",
            "Keep required on the native input, mark optional fields visibly in text, and connect helper notes through aria_describedby rather than decorative label variants.",
        ],
        accessibility: &[
            "Keep labels visible and concise. When using r#as to swap the host element, preserve appropriate control association semantics.",
        ],
        related: &["field", "input", "typography"],
        rust_exports: &["Label", "LabelSize", "Stats", "Stat", "StatVariant"],
        artwork_shape: "leaf",
    },
    ComponentGuide {
        name: "native-select",
        description: "Uses the browser's native select control to choose from a compact list of options.",
        variants: &["default", "ink"],
        sizes: &["default"],
        configurable_radius: true,
        extra_controls: NATIVE_SELECT_EXTRAS,
        usage: &[
            "Pass native name, value, and onchange handlers and compose NativeSelectOption and NativeSelectOptGroup children.",
            "Switch NativeSelectVariant between Default and Ink, and configure FieldAppearance (Contour, Editorial, Inset) and ControlRadius independently.",
            "Pass size: Some(3) (or higher) to render a native multi-row listbox without replacing the browser's own selection engine.",
        ],
        accessibility: &[
            "Associate the select with a visible label or aria_label and keep option text concise for platform keyboard and assistive-technology behavior.",
            "Dropdown popups and native listbox scrollbars remain browser-owned platform surfaces.",
        ],
        related: &["select", "combobox", "field"],
        rust_exports: &[
            "NativeSelect",
            "NativeSelectVariant",
            "NativeSelectOption",
            "NativeSelectOptGroup",
            "FieldAppearance",
        ],
        artwork_shape: "petal-7",
    },
    ComponentGuide {
        name: "number-input",
        description: "A number field with readable formatting, a native editing caret, and expressive stepping.",
        variants: &["stepper", "quantity", "scrub"],
        sizes: &["default"],
        configurable_radius: true,
        extra_controls: NUMBER_INPUT_EXTRAS,
        usage: &[
            "Pass an Option<f64> signal to value and update it in on_value_change. None keeps the controlled field empty. Omit value and use default_value for local state.",
            "Set min, max, step, locale, and NumberFormatOptions for display. Switch AnimatedNumberTreatment between Roll, Count, and Steps for value transitions.",
            "Use NumberInputPresentation::Stepper, Quantity, or Scrub independently of FieldAppearance and ControlRadius. In Scrub, drag the ruler horizontally to step cleanly.",
        ],
        accessibility: &[
            "Associate a Label with the input id or supply aria_label. The native input exposes spinbutton semantics and responds to ArrowUp and ArrowDown.",
            "Step buttons provide accessible labels and honor disabled, readonly, and min/max bounds. Reduced motion settles straight to the final value.",
        ],
        related: &["animated-number", "input", "slider"],
        rust_exports: &[
            "NumberInput",
            "NumberInputPresentation",
            "AnimatedNumberTreatment",
            "NumberFormatOptions",
            "NumberFormatStyle",
        ],
        artwork_shape: "hex",
    },
    ComponentGuide {
        name: "multi-select",
        description: "Searchable multiple choices with removable selections, form values, and clear validation.",
        variants: &["tokens", "summary", "checklist"],
        sizes: &["default"],
        configurable_radius: true,
        extra_controls: MULTI_SELECT_EXTRAS,
        usage: &[
            "Choose MultiSelectPresentation::Tokens for removable badges, Summary for compact chosen names, or Checklist for an always-open searchable list.",
            "Provide options as Vec<MultiSelectOption>. Pass a Vec<String> signal to value and update it in on_value_change. An empty vector clears the selection.",
            "Set adornment to ItemAdornmentValue::Auto (default) or ItemAdornmentValue::None. Values absent from options stay visible and removable so filtering never discards state.",
        ],
        accessibility: &[
            "Supply a clear visible label prop; the trigger, search box, checkboxes, and removal actions each expose distinct accessible names.",
            "Arrow keys, Home, and End move through enabled choices; Space toggles and Escape closes the popup while returning focus. Error text links to the control via aria-describedby.",
        ],
        related: &["select", "checkbox", "combobox", "field"],
        rust_exports: &[
            "MultiSelect",
            "MultiSelectOption",
            "MultiSelectPresentation",
            "ItemAdornmentValue",
        ],
        artwork_shape: "clover-soft",
    },
    ComponentGuide {
        name: "option-wheel",
        description: "A paper dial, aligned reel, or compact readout for choosing one direction with pointer, wheel, or keyboard.",
        variants: &["arc", "reel", "compact"],
        sizes: &["default"],
        configurable_radius: false,
        extra_controls: OPTION_WHEEL_EXTRAS,
        usage: &[
            "Supply stable OptionWheelItem entries with id, label, and optional description. Bind selected_index (ReadSignal<Option<isize>>) and on_selection_change for controlled state.",
            "Switch OptionWheelPresentation between Arc, Reel, and Compact independently from OptionWheelSide (Left or Right).",
            "Mouse wheel input advances within bounds and releases page scroll at either end; Previous/Next buttons and arrow keys wrap circularly.",
        ],
        accessibility: &[
            "The named listbox manages aria-activedescendant, positional metadata, and Arrow/Home/End navigation across five stable slots (or one readout in Compact).",
            "Both navigation buttons use touch-sized native button targets, and reduced motion removes decorative label arrival while keeping selection and description visible.",
        ],
        related: &["carousel", "accordion"],
        rust_exports: &[
            "OptionWheel",
            "OptionWheelItem",
            "OptionWheelPresentation",
            "OptionWheelSide",
        ],
        artwork_shape: "daisy-12",
    },
];

/// Looks up guide metadata for batch B components.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    GUIDES.iter().find(|entry| entry.name == name)
}

/// Renders the interactive live example for a batch B component.
pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    let cfg = config.clone();
    match name {
        "input" => rsx! { InputExample { config: cfg, compact } },
        "input-group" => rsx! { InputGroupExample { config: cfg, compact } },
        "input-otp" => rsx! { InputOtpExample { config: cfg, compact } },
        "textarea" => rsx! { TextareaExample { config: cfg, compact } },
        "checkbox" => rsx! { CheckboxExample { config: cfg, compact } },
        "field" => rsx! { FieldExample { config: cfg, compact } },
        "label" => rsx! { LabelExample { config: cfg, compact } },
        "native-select" => rsx! { NativeSelectExample { config: cfg, compact } },
        "number-input" => rsx! { NumberInputExample { config: cfg, compact } },
        "multi-select" => rsx! { MultiSelectExample { config: cfg, compact } },
        "option-wheel" => rsx! { OptionWheelExample { config: cfg, compact } },
        _ => rsx! {},
    }
}

/// Returns copyable Rust/RSX code reflecting the active `config`.
pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "input" => input_code(config),
        "input-group" => input_group_code(config),
        "input-otp" => input_otp_code(config),
        "textarea" => textarea_code(config),
        "checkbox" => checkbox_code(config),
        "field" => field_code(config),
        "label" => label_code(config),
        "native-select" => native_select_code(config),
        "number-input" => number_input_code(config),
        "multi-select" => multi_select_code(config),
        "option-wheel" => option_wheel_code(config),
        _ => String::new(),
    }
}

/* ---------- Config mapping helpers ---------- */

fn field_appearance(value: &str) -> Option<FieldAppearance> {
    match value {
        "contour" => Some(FieldAppearance::Contour),
        "editorial" => Some(FieldAppearance::Editorial),
        "inset" => Some(FieldAppearance::Inset),
        _ => None,
    }
}

fn form_surface(value: &str) -> FieldAppearance {
    field_appearance(value).unwrap_or(FieldAppearance::Contour)
}

fn field_appearance_code(value: &str) -> Option<&'static str> {
    match value {
        "contour" => Some("FieldAppearance::Contour"),
        "editorial" => Some("FieldAppearance::Editorial"),
        "inset" => Some("FieldAppearance::Inset"),
        _ => None,
    }
}

fn radius_code(radius: Option<ControlRadius>) -> Option<&'static str> {
    match radius {
        None => None,
        Some(ControlRadius::Square) => Some("ControlRadius::Square"),
        Some(ControlRadius::Soft) => Some("ControlRadius::Soft"),
        Some(ControlRadius::Round) => Some("ControlRadius::Round"),
        Some(ControlRadius::Pill) => Some("ControlRadius::Pill"),
    }
}

fn push_opt_prop(out: &mut String, indent: &str, name: &str, expr: Option<&str>) {
    if let Some(val) = expr {
        out.push_str(&format!("{indent}{name}: {val},\n"));
    }
}

fn use_next_id(prefix: &str) -> String {
    use_hook(|| format!("{prefix}-{}", NEXT_DEMO_ID.fetch_add(1, Ordering::Relaxed)))
}

/* ---------- 1. Input ---------- */

#[component]
fn InputExample(config: PreviewConfig, compact: bool) -> Element {
    let mut query = use_signal(|| "Morning ideas".to_string());
    let mut control = use_signal(|| None::<MountedEvent>);
    let variant = match config.variant.as_str() {
        "cream" => InputVariant::Cream,
        _ => InputVariant::Default,
    };
    let size = match config.size.as_str() {
        "sm" => InputSize::Sm,
        _ => InputSize::Default,
    };
    let surface = form_surface(config.extra("appearance"));
    let inner_appearance = (surface != FieldAppearance::Inset).then_some(surface);
    let radius = config.radius;
    let composition = config.extra("secondary");
    let (intro_title, intro_copy, field_label, field_desc) = match surface {
        FieldAppearance::Editorial => (
            "Room for your words",
            "Open lines keep a writing task close to the page.",
            "Working title",
            "A title can change as the idea grows.",
        ),
        FieldAppearance::Inset => (
            "Everything in its place",
            "Label and entry share one shallow, settled surface.",
            "Note title",
            "Your words stay here when the appearance changes.",
        ),
        FieldAppearance::Contour => (
            "A clear place to begin",
            "A quiet edge keeps each entry easy to find.",
            "Find a note",
            "Your words stay here when the appearance changes.",
        ),
    };
    let query_empty = query().is_empty();

    rsx! {
        div {
            class: "v-form-example",
            "data-form-example": "input",
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "{intro_title}" }
                    p { "{intro_copy}" }
                }
            }
            Field {
                appearance: Some(surface),
                radius,
                FieldLabel { "{field_label}" }
                match composition {
                    "plain" => rsx! {
                        FieldControl {
                            r#as: move |slot: Slot| rsx! {
                                Input {
                                    variant,
                                    size,
                                    appearance: inner_appearance,
                                    placeholder: "Your workspace name",
                                    value: query,
                                    oninput: move |e: FormEvent| query.set(e.value()),
                                    attributes: slot.attributes,
                                }
                            },
                        }
                    },
                    "addons" => rsx! {
                        InputWrapper {
                            variant,
                            size,
                            appearance: inner_appearance,
                            InputAddon {
                                Icon { icon: icons::SEARCH, size: IconSize::Sm }
                            }
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    InputControl {
                                        placeholder: "Search notes",
                                        value: query,
                                        oninput: move |e: FormEvent| query.set(e.value()),
                                        attributes: slot.attributes,
                                    }
                                },
                            }
                            InputAffix { class: "-pill", "⌘K" }
                        }
                    },
                    _ => rsx! {
                        InputWrapper {
                            variant,
                            size,
                            appearance: inner_appearance,
                            if surface == FieldAppearance::Contour {
                                InputAffix { "Notes /" }
                            }
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    InputControl {
                                        placeholder: "Give this idea a name…",
                                        value: query,
                                        oninput: move |e: FormEvent| query.set(e.value()),
                                        attributes: slot.attributes.into_iter().chain([
                                            dioxus::html::events::onmounted(move |event: MountedEvent| control.set(Some(event))),
                                        ]).collect::<Vec<_>>(),
                                    }
                                },
                            }
                            InputClear {
                                disabled: query_empty,
                                on_clear: move |_| async move {
                                    let input = control.peek().clone();
                                    if let Some(input) = input {
                                        let _ = input.set_focus(true).await;
                                    }
                                    query.set(String::new());
                                },
                            }
                        }
                    },
                }
                if !compact {
                    FieldDescription { "{field_desc}" }
                }
            }
            if !compact {
                Field {
                    radius,
                    FieldLabel { "Shared workspace" }
                    FieldControl {
                        r#as: move |slot: Slot| rsx! {
                            Input {
                                appearance: Some(surface),
                                disabled: true,
                                default_value: "Personal space · read only",
                                attributes: slot.attributes,
                            }
                        },
                    }
                }
            }
        }
    }
}

fn input_code(config: &PreviewConfig) -> String {
    let variant = match config.variant.as_str() {
        "cream" => Some("InputVariant::Cream"),
        _ => None,
    };
    let size = match config.size.as_str() {
        "sm" => Some("InputSize::Sm"),
        _ => None,
    };
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let mut out = String::from("let mut query = use_signal(|| \"Morning ideas\".to_string());\n\n");

    match config.extra("secondary") {
        "plain" => {
            out.push_str("rsx! {\n    Input {\n");
            push_opt_prop(&mut out, "        ", "variant", variant);
            push_opt_prop(&mut out, "        ", "size", size);
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        placeholder: \"Your workspace name\",\n        value: query,\n        oninput: move |e: FormEvent| query.set(e.value()),\n    }\n}",
            );
        }
        "addons" => {
            out.push_str("rsx! {\n    InputWrapper {\n");
            push_opt_prop(&mut out, "        ", "variant", variant);
            push_opt_prop(&mut out, "        ", "size", size);
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        r#as: InputWrapperAs::Label,\n        InputAddon { Icon { icon: icons::SEARCH, size: IconSize::Sm } }\n        InputControl {\n            placeholder: \"Search notes\",\n            value: query,\n            oninput: move |e: FormEvent| query.set(e.value()),\n        }\n        InputAffix { class: \"-pill\", \"⌘K\" }\n    }\n}",
            );
        }
        _ => {
            out.push_str("let mut control = use_signal(|| None::<MountedEvent>);\n\nrsx! {\n    InputWrapper {\n");
            push_opt_prop(&mut out, "        ", "variant", variant);
            push_opt_prop(&mut out, "        ", "size", size);
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            if form_surface(config.extra("appearance")) == FieldAppearance::Contour {
                out.push_str("        InputAffix { \"Notes /\" }\n");
            }
            out.push_str(
                r#"        InputControl {
            placeholder: "Give this idea a name…",
            value: query,
            attributes: vec![dioxus::html::events::onmounted(move |event: MountedEvent| control.set(Some(event)))],
            oninput: move |e: FormEvent| query.set(e.value()),
        }
        InputClear {
            disabled: query().is_empty(),
            on_clear: move |_| async move {
                let input = control.peek().clone();
                if let Some(input) = input {
                    let _ = input.set_focus(true).await;
                }
                query.set(String::new());
            },
        }
    }
}"#,
            );
        }
    }
    out
}

/* ---------- 2. InputGroup ---------- */

#[component]
fn InputGroupExample(config: PreviewConfig, compact: bool) -> Element {
    let mut address = use_signal(|| "personal-space".to_string());
    let mut copies = use_signal(|| "2".to_string());
    let mut search = use_signal(String::new);
    let mut note = use_signal(|| "A small thought, ready to share.".to_string());
    let mut receipt = use_signal(String::new);

    let composition: &'static str = match config.variant.as_str() {
        "quantity" => "quantity",
        "search" => "search",
        "composer" => "composer",
        _ => "address",
    };
    let surface = form_surface(config.extra("appearance"));
    let inner_appearance = (surface != FieldAppearance::Inset).then_some(surface);
    let radius = config.radius;
    let address_empty = address().trim().is_empty();
    let note_empty = note().trim().is_empty();
    let valid_copies = move || {
        copies()
            .parse::<f64>()
            .is_ok_and(|value| (1.0..=99.0).contains(&value) && value.fract() == 0.0)
    };
    let copies_disabled = !valid_copies();
    let (intro_title, intro_copy, field_label, field_hint) = match composition {
        "quantity" => (
            "The number needs its unit",
            "Set a quantity without separating the value from its meaning.",
            "Copies",
            "Choose a whole number from 1 to 99 copies.",
        ),
        "search" => (
            "Search without losing context",
            "Pair an organic icon disk with scope indicators around one field.",
            "Search workspace",
            "Filter notes, tags, or commands across the workspace.",
        ),
        "composer" => (
            "The action belongs to the thought",
            "Keep a message, its limit and its next action together.",
            "Message",
            "240 characters. This example sends nothing outside the page.",
        ),
        _ => (
            "One address, one place",
            "An uneditable prefix and a clear save action frame your entry.",
            "Workspace address",
            "Only edit the part after notes /.",
        ),
    };
    let status_text = if !receipt().is_empty() {
        receipt()
    } else if composition == "search" {
        if search().trim().is_empty() {
            "Changes are local to this example.".to_string()
        } else {
            format!("Filtering for \"{}\".", search())
        }
    } else {
        "Changes are local to this example.".to_string()
    };

    rsx! {
        form {
            class: "v-form-example",
            "data-form-example": "input-group",
            "data-composition": composition,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                match composition {
                    "quantity" => {
                        if valid_copies() {
                            receipt.set(format!("Added {} copies to this example.", copies()));
                        }
                    }
                    "search" => {
                        let q = search();
                        if !q.trim().is_empty() {
                            receipt.set(format!("Searching locally for \"{q}\"."));
                        }
                    }
                    "composer" => {
                        let msg = note();
                        if !msg.trim().is_empty() {
                            receipt.set(format!("Message kept locally: {msg}"));
                        }
                    }
                    _ => {
                        let addr = address();
                        if !addr.trim().is_empty() {
                            receipt.set(format!("Saved notes / {addr} in this example."));
                        }
                    }
                }
            },
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "{intro_title}" }
                    p { "{intro_copy}" }
                }
            }
            Field {
                appearance: Some(surface),
                radius,
                FieldLabel { "{field_label}" }
                match composition {
                    "quantity" => rsx! {
                        InputGroup {
                            appearance: inner_appearance,
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    InputGroupInput {
                                        r#type: "number",
                                        name: "copies",
                                        min: "1",
                                        max: "99",
                                        step: "1",
                                        value: copies,
                                        oninput: move |e: FormEvent| {
                                            copies.set(e.value());
                                            receipt.set(String::new());
                                        },
                                        attributes: slot.attributes,
                                    }
                                },
                            }
                            InputGroupAddon { aria_hidden: "true", "copies" }
                            InputGroupButton {
                                "data-stable-hit": "",
                                r#type: ButtonType::Submit,
                                disabled: copies_disabled,
                                aria_label: "Add copies",
                                "Add"
                                Icon { icon: icons::PLUS, size: IconSize::Sm }
                            }
                        }
                    },
                    "search" => rsx! {
                        InputSearch {
                            InputSearchDisk {
                                Icon { icon: icons::SEARCH, size: IconSize::Sm }
                            }
                            InputWrapper {
                                appearance: inner_appearance,
                                FieldControl {
                                    r#as: move |slot: Slot| rsx! {
                                        InputControl {
                                            placeholder: "Search workspace",
                                            value: search,
                                            oninput: move |e: FormEvent| {
                                                search.set(e.value());
                                                receipt.set(String::new());
                                            },
                                            attributes: slot.attributes,
                                        }
                                    },
                                }
                            }
                            if !compact {
                                InputSearchScope {
                                    Badge { "All" }
                                    Badge { variant: BadgeVariant::Dashed, "⌘K" }
                                }
                            }
                        }
                    },
                    "composer" => rsx! {
                        InputGroup {
                            appearance: inner_appearance,
                            TextareaScrollArea {
                                FieldControl {
                                    r#as: move |slot: Slot| rsx! {
                                        InputGroupTextarea {
                                            rows: 3,
                                            maxlength: 240,
                                            placeholder: "Describe what to watch for…",
                                            value: note,
                                            oninput: move |e: FormEvent| {
                                                note.set(e.value());
                                                receipt.set(String::new());
                                            },
                                            attributes: slot.attributes,
                                        }
                                    },
                                }
                            }
                            TextareaCount {
                                value: note(),
                                max_length: 240,
                            }
                            InputGroupButton {
                                "data-stable-hit": "",
                                r#type: ButtonType::Submit,
                                disabled: note_empty,
                                variant: ButtonVariant::Accent,
                                aria_label: "Send message",
                                "Send"
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    },
                    _ => rsx! {
                        InputGroup {
                            appearance: inner_appearance,
                            InputGroupAddon {
                                InputGroupText { "notes /" }
                            }
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    InputGroupInput {
                                        value: address,
                                        oninput: move |e: FormEvent| {
                                            address.set(e.value());
                                            receipt.set(String::new());
                                        },
                                        attributes: slot.attributes,
                                    }
                                },
                            }
                            InputGroupButton {
                                "data-stable-hit": "",
                                r#type: ButtonType::Submit,
                                disabled: address_empty,
                                aria_label: "Save address",
                                "Save"
                                Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                            }
                        }
                    },
                }
                if !compact {
                    FieldDescription { "{field_hint}" }
                }
            }
            if !compact {
                p { class: "v-form-example__status", role: "status", "{status_text}" }
            }
        }
    }
}

fn input_group_code(config: &PreviewConfig) -> String {
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let mut out = String::new();

    match config.variant.as_str() {
        "quantity" => {
            let surface = app.unwrap_or("FieldAppearance::Contour");
            out.push_str(
                r#"let mut copies = use_signal(|| "2".to_owned());
let mut receipt = use_signal(String::new);
let valid_copies = move || {
    copies()
        .parse::<f64>()
        .is_ok_and(|value| (1.0..=99.0).contains(&value) && value.fract() == 0.0)
};
let copies_disabled = !valid_copies();

rsx! {
    form {
        onsubmit: move |event: FormEvent| {
            event.prevent_default();
            if valid_copies() {
                receipt.set(format!("Added {} copies to this example.", copies()));
            }
        },
        Field {
"#,
            );
            push_opt_prop(&mut out, "            ", "appearance", Some(surface));
            push_opt_prop(&mut out, "            ", "radius", rad);
            out.push_str("            FieldLabel { \"Copies\" }\n            InputGroup {\n");
            if config.extra("appearance") != "inset" {
                push_opt_prop(&mut out, "                ", "appearance", Some(surface));
            }
            out.push_str(
                r#"                FieldControl {
                    r#as: move |slot: ariadyne_ui::Slot| rsx! {
                        InputGroupInput {
                            r#type: "number",
                            name: "copies",
                            min: "1",
                            max: "99",
                            step: "1",
                            value: copies,
                            oninput: move |event: FormEvent| {
                                copies.set(event.value());
                                receipt.set(String::new());
                            },
                            attributes: slot.attributes,
                        }
                    },
                }
                InputGroupAddon { aria_hidden: "true", "copies" }
                InputGroupButton {
                    r#type: ButtonType::Submit,
                    disabled: copies_disabled,
                    aria_label: "Add copies",
                    "Add"
                    Icon { icon: icons::PLUS, size: IconSize::Sm }
                }
            }
            FieldDescription { "Choose a whole number from 1 to 99 copies." }
        }
        p { role: "status", "{receipt}" }
    }
}"#,
            );
        }
        "search" => {
            out.push_str(
                "let mut query = use_signal(String::new);\n\nrsx! {\n    InputSearch {\n        InputSearchDisk { Icon { icon: icons::SEARCH, size: IconSize::Sm } }\n        InputWrapper {\n",
            );
            push_opt_prop(&mut out, "            ", "appearance", app);
            push_opt_prop(&mut out, "            ", "radius", rad);
            out.push_str(
                "            InputControl {\n                aria_label: \"Search workspace\",\n                placeholder: \"Search workspace\",\n                value: query,\n                oninput: move |e: FormEvent| query.set(e.value()),\n            }\n        }\n        InputSearchScope {\n            Badge { \"All\" }\n            Badge { variant: BadgeVariant::Dashed, \"⌘K\" }\n        }\n    }\n}",
            );
        }
        "composer" => {
            out.push_str("let mut note = use_signal(|| \"A small thought, ready to share.\".to_owned());\n\nrsx! {\n    InputGroup {\n");
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        InputGroupTextarea {\n            rows: 3,\n            maxlength: 240,\n            aria_label: \"Message\",\n            placeholder: \"Describe what to watch for…\",\n            value: note,\n            oninput: move |e: FormEvent| note.set(e.value()),\n        }\n        TextareaCount { value: note(), max_length: 240 }\n        InputGroupButton {\n            variant: ButtonVariant::Accent,\n            disabled: note().trim().is_empty(),\n            \"Send\"\n        }\n    }\n}",
            );
        }
        _ => {
            out.push_str(
                "let mut address = use_signal(|| \"personal-space\".to_string());\n\nrsx! {\n    InputGroup {\n",
            );
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        InputGroupAddon { InputGroupText { \"notes /\" } }\n        InputGroupInput {\n            aria_label: \"Workspace address\",\n            value: address,\n            oninput: move |e: FormEvent| address.set(e.value()),\n        }\n        InputGroupAddon {\n            InputGroupButton {\n                disabled: address().trim().is_empty(),\n                \"Save\"\n            }\n        }\n    }\n}",
            );
        }
    }
    out
}

/* ---------- 3. InputOTP ---------- */

#[component]
fn InputOtpExample(config: PreviewConfig, compact: bool) -> Element {
    let id = use_next_id("demo-otp");
    let alnum = config.variant == "alphanumeric";
    let mode: &'static str = match config.extra("secondary") {
        "prefilled" => "prefilled",
        "disabled" => "disabled",
        _ => "empty",
    };
    let disabled = mode == "disabled";
    let seed = match (alnum, mode) {
        (true, "prefilled" | "disabled") => "A7K2",
        (false, "prefilled") => "482913",
        (false, "disabled") => "48",
        _ => "",
    };
    let max_length = if alnum { 4 } else { 6 };
    let label = if alnum {
        "Enter four letters or digits"
    } else {
        "Enter the six digit example code"
    };
    let mut code = use_signal(|| seed.to_string());

    use_effect(use_reactive(
        (&alnum, &mode),
        move |(is_alnum, next_mode)| {
            let next_seed = match (is_alnum, next_mode) {
                (true, "prefilled" | "disabled") => "A7K2",
                (false, "prefilled") => "482913",
                (false, "disabled") => "48",
                _ => "",
            };
            ariadyne_ui::hooks::set_if_changed(code, next_seed.to_string());
        },
    ));

    let count = code().len();
    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;min-width:0;padding:4px;box-sizing:border-box;",
            Label { r#for: id.clone(), "{label}" }
            InputOTP {
                id,
                max_length,
                disabled,
                pattern: if alnum { REGEXP_ONLY_DIGITS_AND_CHARS } else { REGEXP_ONLY_DIGITS },
                input_mode: if alnum { "text" } else { "numeric" },
                value: code,
                on_value_change: move |next: String| code.set(next),
                if alnum {
                    InputOTPGroup {
                        InputOTPSlot { index: 0 }
                        InputOTPSlot { index: 1 }
                        InputOTPSlot { index: 2 }
                        InputOTPSlot { index: 3 }
                    }
                } else {
                    InputOTPGroup {
                        InputOTPSlot { index: 0 }
                        InputOTPSlot { index: 1 }
                        InputOTPSlot { index: 2 }
                    }
                    InputOTPSeparator {}
                    InputOTPGroup {
                        InputOTPSlot { index: 3 }
                        InputOTPSlot { index: 4 }
                        InputOTPSlot { index: 5 }
                    }
                }
            }
            if !compact {
                div { style: "display:flex;align-items:center;gap:var(--s-3);font-size:var(--fs-meta);color:var(--v-text-2)",
                    span { role: "status",
                        if count == max_length {
                            "Complete. {count} of {max_length} entered."
                        } else if alnum {
                            "{count} of {max_length} characters entered."
                        } else {
                            "{count} of {max_length} digits entered."
                        }
                    }
                    if !disabled && count > 0 {
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| code.set(String::new()),
                            "Clear"
                        }
                    }
                }
            }
        }
    }
}

fn input_otp_code(config: &PreviewConfig) -> String {
    let alnum = config.variant == "alphanumeric";
    let mode = config.extra("secondary");
    let max_len = if alnum { 4 } else { 6 };
    let initial = match (alnum, mode) {
        (true, "prefilled" | "disabled") => "A7K2",
        (false, "prefilled") => "482913",
        (false, "disabled") => "48",
        _ => "",
    };
    let label = if alnum {
        "Enter four letters or digits"
    } else {
        "Enter the six digit example code"
    };
    let mut out = format!(
        "let mut code = use_signal(|| \"{initial}\".to_string());\n\nrsx! {{\n    Label {{ r#for: \"demo-code\", \"{label}\" }}\n    InputOTP {{\n        id: \"demo-code\",\n        max_length: {max_len},\n"
    );
    if mode == "disabled" {
        out.push_str("        disabled: true,\n");
    }
    if alnum {
        out.push_str(
            "        pattern: REGEXP_ONLY_DIGITS_AND_CHARS,\n        input_mode: \"text\",\n",
        );
    }
    out.push_str(
        "        value: code,\n        on_value_change: move |next: String| code.set(next),\n",
    );
    if alnum {
        out.push_str(
            "        InputOTPGroup {\n            InputOTPSlot { index: 0 }\n            InputOTPSlot { index: 1 }\n            InputOTPSlot { index: 2 }\n            InputOTPSlot { index: 3 }\n        }\n",
        );
    } else {
        out.push_str(
            "        InputOTPGroup {\n            InputOTPSlot { index: 0 }\n            InputOTPSlot { index: 1 }\n            InputOTPSlot { index: 2 }\n        }\n        InputOTPSeparator {}\n        InputOTPGroup {\n            InputOTPSlot { index: 3 }\n            InputOTPSlot { index: 4 }\n            InputOTPSlot { index: 5 }\n        }\n",
        );
    }
    out.push_str(&format!(
        "    }}\n    p {{ role: \"status\", \"{{code().len()}} of {max_len} entered.\" }}\n"
    ));
    if mode != "disabled" {
        out.push_str("    Button { disabled: code().is_empty(), onclick: move |_| code.set(String::new()), \"Clear\" }\n");
    }
    out.push('}');
    out
}

/* ---------- 4. Textarea ---------- */

const TEXTAREA_SCROLL_SAMPLE: &str = "Line 01 — Quiet margin notes\nLine 02 — Keep the draft moving\nLine 03 — Short paragraphs breathe\nLine 04 — Measure before trimming\nLine 05 — Let headings carry weight\nLine 06 — Save the rough sketches\nLine 07 — Review spacing at rest\nLine 08 — Check focus visibility\nLine 09 — Preserve native editing\nLine 10 — Scrollbars track edits";

#[component]
fn TextareaExample(config: PreviewConfig, compact: bool) -> Element {
    let mut draft = use_signal(|| "Leave a little room for the unexpected.".to_string());
    let mut scroll_draft = use_signal(|| TEXTAREA_SCROLL_SAMPLE.to_string());
    let mut saved = use_signal(|| false);

    let composition: &'static str = match config.variant.as_str() {
        "composer" => "composer",
        "response" => "response",
        "scrollable" => "scrollable",
        _ => "writing",
    };
    let surface = form_surface(config.extra("appearance"));
    let inner_appearance = (surface != FieldAppearance::Inset).then_some(surface);
    let radius = config.radius;
    let rows = if composition == "response" { 3 } else { 5 };
    let draft_count = draft().encode_utf16().count();
    let remaining = 240usize.saturating_sub(draft_count);
    let allowance_pct = ((draft_count as f64 / 240.0) * 100.0).clamp(0.0, 100.0);
    let draft_empty = draft().trim().is_empty();
    let scroll_empty = scroll_draft().trim().is_empty();
    let (intro_title, intro_copy) = match composition {
        "composer" => (
            "Write, then send it on",
            "The draft, character count and action share one frame.",
        ),
        "scrollable" => (
            "Room to keep scrolling",
            "The organic scroll thumb stays attached while editing remains native.",
        ),
        "response" => (
            "A little space. A clear thought.",
            "A visible allowance helps you finish without surprises.",
        ),
        _ => (
            "Make room for a thought",
            "A quiet writing surface; the label stays above your words.",
        ),
    };

    rsx! {
        form {
            class: "v-form-example",
            "data-form-example": "textarea",
            "data-composition": composition,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                let valid = if composition == "scrollable" {
                    !scroll_draft().trim().is_empty()
                } else {
                    !draft().trim().is_empty()
                };
                if valid {
                    saved.set(true);
                }
            },
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "{intro_title}" }
                    p { "{intro_copy}" }
                }
            }
            Field {
                appearance: Some(surface),
                radius,
                FieldLabel { "Note for later" }
                match composition {
                    "composer" => rsx! {
                        TextareaComposer {
                            appearance: Some(surface),
                            TextareaScrollArea {
                                FieldControl {
                                    r#as: move |slot: Slot| rsx! {
                                        Textarea {
                                            rows,
                                            maxlength: 240,
                                            placeholder: "Write a reply…",
                                            value: draft,
                                            oninput: move |e: FormEvent| {
                                                draft.set(e.value());
                                                saved.set(false);
                                            },
                                            attributes: slot.attributes,
                                        }
                                    },
                                }
                            }
                            TextareaComposerBar {
                                TextareaCount {
                                    value: draft(),
                                    max_length: 240,
                                }
                                Button {
                                    "data-stable-hit": "",
                                    size: ButtonSize::Sm,
                                    r#type: ButtonType::Submit,
                                    disabled: draft_empty,
                                    "Keep note"
                                    Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                                }
                            }
                        }
                    },
                    "scrollable" => rsx! {
                        TextareaScrollArea {
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    Textarea {
                                        appearance: inner_appearance,
                                        style: "min-height:112px;height:112px",
                                        value: scroll_draft,
                                        oninput: move |e: FormEvent| {
                                            scroll_draft.set(e.value());
                                            saved.set(false);
                                        },
                                        attributes: slot.attributes,
                                    }
                                },
                            }
                        }
                    },
                    _ => rsx! {
                        TextareaScrollArea {
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    Textarea {
                                        appearance: inner_appearance,
                                        rows,
                                        maxlength: 240,
                                        placeholder: "Write a thought…",
                                        value: draft,
                                        oninput: move |e: FormEvent| {
                                            draft.set(e.value());
                                            saved.set(false);
                                        },
                                        attributes: slot.attributes,
                                    }
                                },
                            }
                        }
                    },
                }
                if !compact {
                    FieldDescription {
                        if composition == "response" {
                            "{remaining} characters left. Keep the part that matters most."
                        } else if composition == "scrollable" {
                            "Scroll vertically to inspect the organic scroll thumb while keeping native editing."
                        } else {
                            "Resize from the lower corner. Only stored in this example."
                        }
                    }
                }
            }
            if !compact && composition == "response" {
                div { class: "v-form-example__allowance", "aria-hidden": "true",
                    span { style: "width:{allowance_pct:.1}%" }
                }
            }
            if !compact && composition != "composer" {
                div { class: "v-form-example__footer",
                    if composition == "scrollable" {
                        TextareaCount { value: scroll_draft() }
                    } else {
                        TextareaCount { value: draft(), max_length: 240 }
                    }
                    Button {
                        "data-stable-hit": "",
                        size: ButtonSize::Sm,
                        r#type: ButtonType::Submit,
                        disabled: if composition == "scrollable" { scroll_empty } else { draft_empty },
                        "Keep note"
                        Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                    }
                }
            }
            if !compact {
                p { class: "v-form-example__status", role: "status",
                    if saved() { "Kept in this example." }
                }
            }
        }
    }
}

fn textarea_code(config: &PreviewConfig) -> String {
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let variant = config.variant.as_str();
    let initial = if variant == "scrollable" {
        TEXTAREA_SCROLL_SAMPLE
    } else {
        "Leave a little room for the unexpected."
    };
    let mut out = format!("let mut draft = use_signal(|| {initial:?}.to_string());\n");
    if variant == "response" {
        out.push_str("let count = draft().encode_utf16().count();\nlet remaining = 240usize.saturating_sub(count);\nlet allowance = count.min(240) as f64 / 240.0 * 100.0;\n");
    }
    out.push('\n');

    match config.variant.as_str() {
        "composer" => {
            out.push_str("rsx! {\n    TextareaComposer {\n");
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        Textarea {\n            aria_label: \"Note for later\",\n            rows: 5,\n            maxlength: 240,\n            value: draft,\n            oninput: move |e: FormEvent| draft.set(e.value()),\n        }\n        TextareaComposerBar {\n            style: \"justify-content:space-between\",\n            TextareaCount { value: draft(), max_length: 240 }\n            Button { size: ButtonSize::Sm, disabled: draft().trim().is_empty(), \"Keep note\" }\n        }\n    }\n}",
            );
        }
        "scrollable" => {
            out.push_str("rsx! {\n    TextareaScrollArea {\n        Textarea {\n");
            push_opt_prop(&mut out, "            ", "appearance", app);
            push_opt_prop(&mut out, "            ", "radius", rad);
            out.push_str(
                "            aria_label: \"Note for later\",\n            style: \"min-height:112px;height:112px\",\n            value: draft,\n            oninput: move |e: FormEvent| draft.set(e.value()),\n        }\n    }\n}",
            );
        }
        _ => {
            out.push_str("rsx! {\n    Textarea {\n");
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            let rows = if variant == "response" { 3 } else { 5 };
            out.push_str(&format!("        rows: {rows},\n"));
            out.push_str(
                "        aria_label: \"Note for later\",\n        maxlength: 240,\n        placeholder: \"Write a thought…\",\n        value: draft,\n        oninput: move |e: FormEvent| draft.set(e.value()),\n    }\n",
            );
            if variant == "response" {
                out.push_str("    p { \"{remaining} characters left. Keep the part that matters most.\" }\n    div { class: \"v-form-example__allowance\", aria_hidden: \"true\",\n        span { style: \"width:{allowance:.1}%\" }\n    }\n");
            }
            out.push_str("    TextareaCount { value: draft(), max_length: 240 }\n}");
        }
    }
    out
}

/* ---------- 5. Checkbox ---------- */

const CHOICE_OPTIONS: &[(&str, &str, &str)] = &[
    (
        "notes",
        "Working notes",
        "A useful trail of decisions, questions, and next steps.",
    ),
    (
        "sketches",
        "Quick sketches",
        "Make space for rough ideas before the details settle.",
    ),
    (
        "links",
        "Reading list",
        "Keep the sources you want to return to close at hand.",
    ),
];

#[component]
fn CheckboxExample(config: PreviewConfig, compact: bool) -> Element {
    let mut selected = use_signal(|| vec!["notes"]);

    let (appearance, appearance_str) = match config.variant.as_str() {
        "card" => (CheckboxAppearance::Card, "card"),
        "chip" => (CheckboxAppearance::Chip, "chip"),
        _ => (CheckboxAppearance::Row, "row"),
    };
    let is_chip = appearance == CheckboxAppearance::Chip;
    let size = match config.size.as_str() {
        "sm" => SelectorSize::Sm,
        "lg" => SelectorSize::Lg,
        _ => SelectorSize::Default,
    };
    let tone = match config.extra("tone") {
        "blue" => SelectorTone::Blue,
        "olive" => SelectorTone::Olive,
        "yellow" => SelectorTone::Yellow,
        _ => SelectorTone::Pink,
    };
    let shape = match config.extra("appearance") {
        "rounded" => SelectorShape::Rounded,
        "circle" => SelectorShape::Circle,
        "pebble" => SelectorShape::Pebble,
        "leaf" => SelectorShape::Leaf,
        "flower" => SelectorShape::Flower,
        _ => SelectorShape::Organic,
    };
    let (indicator, show_indicator) = match config.extra("secondary") {
        "check" => (SelectorIndicator::Check, true),
        "dot" => (SelectorIndicator::Dot, true),
        "diamond" => (SelectorIndicator::Diamond, true),
        "flower" => (SelectorIndicator::Flower, true),
        "none" => (SelectorIndicator::Auto, false),
        _ => (SelectorIndicator::Auto, true),
    };
    let radius = config.radius;
    let status = {
        let current = selected.read();
        let labels: Vec<&str> = CHOICE_OPTIONS
            .iter()
            .filter(|(id, _, _)| current.contains(id))
            .map(|(_, label, _)| *label)
            .collect();
        if labels.is_empty() {
            "Nothing packed yet. Choose any tool to begin.".to_owned()
        } else {
            format!("{} packed · {}", labels.len(), labels.join(", "))
        }
    };

    rsx! {
        section {
            class: "v-choice-example",
            "data-choice-example": "checkbox",
            if !compact {
                header {
                    strong { "Pack your project notebook" }
                    p { "Choose any tools you want to bring." }
                }
            }
            div {
                class: "v-choice-options",
                "data-approach": appearance_str,
                role: "group",
                aria_label: "Project notebook tools",
                for &(id, label, description) in CHOICE_OPTIONS {
                    Checkbox {
                        key: "{id}",
                        appearance: Some(appearance),
                        radius,
                        shape,
                        tone,
                        size,
                        indicator,
                        show_indicator,
                        checked: if selected.read().contains(&id) {
                            CheckboxState::Checked
                        } else {
                            CheckboxState::Unchecked
                        },
                        on_checked_change: move |next| {
                            let mut list = selected.write();
                            if next == CheckboxState::Checked {
                                if !list.contains(&id) {
                                    list.push(id);
                                }
                            } else {
                                list.retain(|item| *item != id);
                            }
                        },
                        CheckboxBody {
                            b { "{label}" }
                            if !is_chip {
                                small { "{description}" }
                            }
                        }
                    }
                }
            }
            p { class: "v-choice-result", role: "status", "{status}" }
        }
    }
}

fn checkbox_code(config: &PreviewConfig) -> String {
    let (appearance, approach) = match config.variant.as_str() {
        "card" => ("CheckboxAppearance::Card", "card"),
        "chip" => ("CheckboxAppearance::Chip", "chip"),
        _ => ("CheckboxAppearance::Row", "row"),
    };
    let size = match config.size.as_str() {
        "sm" => Some("SelectorSize::Sm"),
        "lg" => Some("SelectorSize::Lg"),
        _ => None,
    };
    let tone = match config.extra("tone") {
        "blue" => Some("SelectorTone::Blue"),
        "olive" => Some("SelectorTone::Olive"),
        "yellow" => Some("SelectorTone::Yellow"),
        _ => None,
    };
    let shape = match config.extra("appearance") {
        "rounded" => Some("SelectorShape::Rounded"),
        "circle" => Some("SelectorShape::Circle"),
        "pebble" => Some("SelectorShape::Pebble"),
        "leaf" => Some("SelectorShape::Leaf"),
        "flower" => Some("SelectorShape::Flower"),
        _ => None,
    };
    let (indicator, show_ind) = match config.extra("secondary") {
        "check" => (Some("SelectorIndicator::Check"), true),
        "dot" => (Some("SelectorIndicator::Dot"), true),
        "diamond" => (Some("SelectorIndicator::Diamond"), true),
        "flower" => (Some("SelectorIndicator::Flower"), true),
        "none" => (None, false),
        _ => (None, true),
    };
    let rad = radius_code(config.radius);

    let mut out = format!(
        "let mut selected = use_signal(|| vec![\"notes\"]);\n\
let choices = [\n\
    (\"notes\", \"Working notes\", \"A useful trail of decisions, questions, and next steps.\"),\n\
    (\"sketches\", \"Quick sketches\", \"Make space for rough ideas before the details settle.\"),\n\
    (\"links\", \"Reading list\", \"Keep the sources you want to return to close at hand.\"),\n\
];\n\n\
rsx! {{\n\
    section {{ class: \"v-choice-example\", \"data-choice-example\": \"checkbox\",\n\
        header {{\n\
            strong {{ \"Pack your project notebook\" }}\n\
            p {{ \"Choose any tools you want to bring.\" }}\n\
        }}\n\
        div {{\n\
            class: \"v-choice-options\",\n\
            \"data-approach\": \"{approach}\",\n\
            role: \"group\",\n\
            aria_label: \"Project notebook tools\",\n\
            for (id, label, description) in choices {{\n\
                Checkbox {{\n\
                    key: \"{{id}}\",\n\
                    appearance: Some({appearance}),\n"
    );
    push_opt_prop(&mut out, "                    ", "radius", rad);
    push_opt_prop(&mut out, "                    ", "shape", shape);
    push_opt_prop(&mut out, "                    ", "tone", tone);
    push_opt_prop(&mut out, "                    ", "size", size);
    push_opt_prop(&mut out, "                    ", "indicator", indicator);
    if !show_ind {
        out.push_str("                    show_indicator: false,\n");
    }
    out.push_str(
        "                    checked: if selected.read().contains(&id) {\n\
                        CheckboxState::Checked\n\
                    } else {\n\
                        CheckboxState::Unchecked\n\
                    },\n\
                    on_checked_change: move |next| {\n\
                        let mut list = selected.write();\n\
                        if next == CheckboxState::Checked {\n\
                            if !list.contains(&id) {\n\
                                list.push(id);\n\
                            }\n\
                        } else {\n\
                            list.retain(|item| *item != id);\n\
                        }\n\
                    },\n\
                    CheckboxBody {\n\
                        b { \"{label}\" }\n",
    );
    if approach != "chip" {
        out.push_str("                        small { \"{description}\" }\n");
    }
    out.push_str(
        "                    }\n\
                }\n\
            }\n\
        }\n\
        p { class: \"v-choice-result\", role: \"status\",\n\
            if selected.read().is_empty() {\n\
                \"Nothing packed yet. Choose any tool to begin.\"\n\
            } else {\n\
                \"{selected.read().len()} packed\"\n\
            }\n\
        }\n\
    }\n\
}",
    );
    out
}

/* ---------- 6. Field ---------- */

#[component]
fn FieldExample(config: PreviewConfig, compact: bool) -> Element {
    let variant_invalid = config.variant == "invalid";
    let mut name = use_signal(|| {
        if variant_invalid {
            "ab".to_string()
        } else {
            "Personal space".to_string()
        }
    });
    let mut checked = use_signal(|| variant_invalid);
    let mut email = use_signal(|| "ada@example.com".to_string());

    use_effect(use_reactive((&variant_invalid,), move |(invalid_mode,)| {
        ariadyne_ui::hooks::set_if_changed(
            name,
            if invalid_mode {
                "ab".to_string()
            } else {
                "Personal space".to_string()
            },
        );
        ariadyne_ui::hooks::set_if_changed(checked, invalid_mode);
    }));

    let layout = match config.extra("secondary") {
        "inline" => FieldLayout::Inline,
        "integrated" => FieldLayout::Integrated,
        _ => FieldLayout::Stacked,
    };
    let surface = field_appearance(config.extra("appearance")).unwrap_or({
        if layout == FieldLayout::Integrated {
            FieldAppearance::Inset
        } else {
            FieldAppearance::Contour
        }
    });
    let inner_appearance = (surface != FieldAppearance::Inset).then_some(surface);
    let radius = config.radius;
    let is_invalid = checked() && name().trim().chars().count() < 3;
    let field_variant = if is_invalid {
        FieldVariant::Invalid
    } else {
        FieldVariant::Default
    };

    rsx! {
        form {
            class: "v-form-example",
            "data-form-example": "field",
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                checked.set(true);
            },
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "Give the field a voice" }
                    p { "Input is the entry. Field connects its label, instructions and feedback." }
                    p { "Try a two-letter name to see validation without losing your draft." }
                }
            }
            Field {
                variant: field_variant,
                invalid: is_invalid,
                appearance: Some(surface),
                layout: Some(layout),
                radius,
                FieldLabel { "Workspace name" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        Input {
                            appearance: inner_appearance,
                            name: "workspace",
                            minlength: 3,
                            required: true,
                            value: name,
                            oninput: move |e: FormEvent| {
                                name.set(e.value());
                                checked.set(false);
                            },
                            attributes: slot.attributes,
                        }
                    },
                }
                FieldDescription { "Choose a name with at least three characters." }
                if is_invalid {
                    FieldError { "Use at least three characters, then try again." }
                }
            }
            if !compact {
                div { class: "v-form-example__footer",
                    Button {
                        r#type: ButtonType::Submit,
                        size: ButtonSize::Sm,
                        "Check name"
                    }
                    p { class: "v-form-example__status", role: "status",
                        if checked() && !is_invalid { "This name is ready." }
                    }
                }
                FieldSet { style: "gap:var(--s-3)",
                    FieldLegend { "Contact" }
                    FieldGroup {
                        Field {
                            appearance: Some(surface),
                            radius,
                            FieldLabel { "Notification email" }
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    Input {
                                        r#type: "email",
                                        appearance: inner_appearance,
                                        placeholder: "ada@example.com",
                                        value: email,
                                        oninput: move |e: FormEvent| email.set(e.value()),
                                        attributes: slot.attributes,
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

fn field_code(config: &PreviewConfig) -> String {
    let invalid = config.variant == "invalid";
    let initial = if invalid { "ab" } else { "Personal space" };
    let layout = match config.extra("secondary") {
        "inline" => "FieldLayout::Inline",
        "integrated" => "FieldLayout::Integrated",
        _ => "FieldLayout::Stacked",
    };
    let app = field_appearance_code(config.extra("appearance")).unwrap_or(
        if config.extra("secondary") == "integrated" {
            "FieldAppearance::Inset"
        } else {
            "FieldAppearance::Contour"
        },
    );
    let mut out = format!(
        r#"let mut name = use_signal(|| "{initial}".to_owned());
let mut checked = use_signal(|| {invalid});
let invalid = checked() && name().trim().chars().count() < 3;
rsx! {{
    form {{
        novalidate: true,
        onsubmit: move |event: FormEvent| {{
            event.prevent_default();
            checked.set(true);
        }},
        Field {{
            appearance: {app},
            layout: {layout},
            invalid,
            variant: if invalid {{ FieldVariant::Invalid }} else {{ FieldVariant::Default }},
"#
    );
    push_opt_prop(
        &mut out,
        "            ",
        "radius",
        radius_code(config.radius),
    );
    out.push_str(
        r#"            FieldLabel { "Workspace name" }
            FieldControl {
                r#as: move |slot: ariadyne_ui::Slot| rsx! {
                    Input {
                        name: "workspace",
                        value: name,
                        minlength: 3,
                        required: true,
                        oninput: move |e: FormEvent| {
                            name.set(e.value());
                            checked.set(false);
                        },
                        attributes: slot.attributes,
                    }
                },
            }
            FieldDescription { "Choose a name with at least three characters." }
            if invalid {
                FieldError { "Use at least three characters, then try again." }
            }
        }
        Button { r#type: ButtonType::Submit, "Check name" }
        p { role: "status", if checked() && !invalid { "This name is ready." } }
    }
}"#,
    );
    out
}

/* ---------- 7. Label ---------- */

#[component]
fn LabelExample(config: PreviewConfig, compact: bool) -> Element {
    let input_id = use_next_id("docs-label-input");
    let help_id = format!("{input_id}-help");
    let mut name = use_signal(|| "Personal space".to_string());

    let size = match config.size.as_str() {
        "sm" => LabelSize::Sm,
        _ => LabelSize::Default,
    };
    let semantics = config.extra("secondary");
    let is_stats = config.variant == "stats";
    let stat_variant = if semantics == "underline" {
        StatVariant::Ul
    } else {
        StatVariant::Default
    };

    if is_stats {
        return rsx! {
            div { class: "v-form-example", "data-form-example": "label",
                if !compact {
                    div { class: "v-form-example__intro",
                        strong { "Named values without a field" }
                        p { "Use Stats and Stat for concise metric pairs when no control is involved." }
                    }
                }
                Stats {
                    Stat { variant: stat_variant,
                        span { "Latency" }
                        b { "12" span { class: "u", "ms" } }
                    }
                    Stat { variant: stat_variant,
                        span { "Requests" }
                        b { "4,210" }
                    }
                    if !compact {
                        Stat { variant: stat_variant, class: "-dashed", style: "--wm:var(--v-pink)",
                            span { "Target" }
                            b { "99.9%" }
                        }
                    }
                }
            }
        };
    }

    let badge_text = match semantics {
        "required" | "default" | "" => "Required",
        "optional" => "Optional",
        "underline" => "Rule below",
        _ => "Help below",
    };

    rsx! {
        div { class: "v-form-example", "data-form-example": "label",
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "A name is part of the interface" }
                    p { "Click the label to focus its entry. Requirements and help stay visible." }
                }
            }
            div { class: "v-form-example__label-row",
                Label {
                    size,
                    r#for: input_id.clone(),
                    "Workspace name"
                }
                span { "{badge_text}" }
            }
            Input {
                id: input_id,
                appearance: Some(FieldAppearance::Contour),
                name: "workspace",
                required: matches!(semantics, "required" | "default" | ""),
                aria_describedby: (!compact).then_some(help_id.clone()),
                value: name,
                oninput: move |e: FormEvent| name.set(e.value()),
            }
            if !compact {
                p { id: help_id, class: "v-form-example__hint",
                    match semantics {
                        "required" | "default" | "" => "A name is needed to create a workspace.",
                        "optional" => "Leave this blank to use your account name.",
                        _ => "Choose a short, recognisable name. You can change it later.",
                    }
                }
            }
        }
    }
}

fn label_code(config: &PreviewConfig) -> String {
    let semantics = config.extra("secondary");
    if config.variant == "stats" {
        let stat_var = if semantics == "underline" {
            Some("StatVariant::Ul")
        } else {
            None
        };
        let mut out = String::from("rsx! {\n    Stats {\n        Stat {\n");
        push_opt_prop(&mut out, "            ", "variant", stat_var);
        out.push_str(
            "            span { \"Latency\" }\n            b { \"12\" span { class: \"u\", \"ms\" } }\n        }\n        Stat {\n",
        );
        push_opt_prop(&mut out, "            ", "variant", stat_var);
        out.push_str(
            "            span { \"Requests\" }\n            b { \"4,210\" }\n        }\n    }\n}",
        );
        return out;
    }

    let size = match config.size.as_str() {
        "sm" => Some("LabelSize::Sm"),
        _ => None,
    };
    let (badge, hint) = match semantics {
        "optional" => ("Optional", "Leave this blank to use your account name."),
        "underline" => (
            "Rule below",
            "Choose a short, recognisable name. You can change it later.",
        ),
        "help" => (
            "Help below",
            "Choose a short, recognisable name. You can change it later.",
        ),
        _ => ("Required", "A name is needed to create a workspace."),
    };
    let required = badge == "Required";
    let mut out =
        String::from("rsx! {\n    div { class: \"v-form-example__label-row\",\n        Label {\n");
    push_opt_prop(&mut out, "            ", "size", size);
    out.push_str(&format!(
        r#"            r#for: "workspace-name",
            "Workspace name"
        }}
        span {{ "{badge}" }}
    }}
    Input {{
        id: "workspace-name",
        default_value: "Personal space",
        aria_describedby: "workspace-help",
        required: {required},
    }}
    p {{ id: "workspace-help", "{hint}" }}
}}"#
    ));
    out
}

/* ---------- 8. NativeSelect ---------- */

const REVIEW_RHYTHMS: &[(&str, &str, bool)] = &[
    ("daily", "Daily", false),
    ("weekly", "Weekly", false),
    ("monthly", "Monthly", true),
    ("off", "Off", false),
];

fn rhythm_label(value: &str) -> &'static str {
    REVIEW_RHYTHMS
        .iter()
        .find(|(key, _, _)| *key == value)
        .map_or("Daily", |(_, label, _)| *label)
}

#[component]
fn NativeSelectExample(config: PreviewConfig, compact: bool) -> Element {
    let id = use_next_id("docs-native-select");
    let help_id = format!("{id}-help");
    let mut selected = use_signal(|| "daily".to_string());
    let mut receipt = use_signal(String::new);
    let variant = match config.variant.as_str() {
        "ink" => NativeSelectVariant::Ink,
        _ => NativeSelectVariant::Default,
    };
    let explicit_appearance = field_appearance(config.extra("appearance"));
    let appearance = if variant == NativeSelectVariant::Ink && explicit_appearance.is_none() {
        None
    } else {
        Some(explicit_appearance.unwrap_or(FieldAppearance::Contour))
    };
    let radius = config.radius;
    let toolbar = config.extra("secondary") == "toolbar";
    let listbox_size = if config.extra("secondary") == "listbox" {
        Some(4u32)
    } else {
        None
    };
    let (intro_title, intro_copy) = if listbox_size.is_some() {
        (
            "All choices, already in view",
            "A native listbox keeps the alternatives visible without opening a menu.",
        )
    } else if toolbar {
        (
            "One setting. One clear action.",
            "A compact native choice and its Apply action share one row.",
        )
    } else {
        (
            "Native, with a familiar home",
            "Your browser opens the menu. Your form keeps its native behavior.",
        )
    };
    let current_label = rhythm_label(&selected());

    rsx! {
        div { class: "v-form-example", "data-form-example": "native-select",
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "{intro_title}" }
                    p { "{intro_copy}" }
                }
            }
            div {
                class: toolbar.then_some("v-form-example__selection-action"),
                div { style: "display:grid;gap:8px;min-width:0",
                    Label { r#for: id.clone(), "Review rhythm" }
                    NativeSelect {
                        id,
                        name: "rhythm",
                        variant,
                        appearance,
                        radius,
                        size: listbox_size,
                        aria_describedby: (!compact).then_some(help_id.clone()),
                        value: selected(),
                        onchange: move |e: FormEvent| {
                            selected.set(e.value());
                            receipt.set(String::new());
                        },
                        NativeSelectOptGroup { label: "Reflection schedule",
                            for &(key, label, disabled) in REVIEW_RHYTHMS {
                                NativeSelectOption {
                                    key: "{key}",
                                    value: key,
                                    selected: selected() == key,
                                    disabled,
                                    "{label}"
                                }
                            }
                        }
                    }
                }
                if toolbar {
                    Button {
                        "data-stable-hit": "",
                        radius,
                        aria_label: "Apply rhythm",
                        onclick: move |_| {
                            let label = rhythm_label(&selected());
                            receipt.set(format!("Applied locally: {label}."));
                        },
                        "Apply"
                        Icon { icon: icons::CHECK, size: IconSize::Sm }
                    }
                }
            }
            if !compact {
                p { id: help_id, class: "v-form-example__hint",
                    "Native menus and listbox scrollbars follow the browser and operating system."
                }
                p { role: "status", class: "v-form-example__status",
                    if receipt().is_empty() {
                        "Selected: {current_label}."
                    } else {
                        "{receipt}"
                    }
                }
            }
        }
    }
}

fn native_select_code(config: &PreviewConfig) -> String {
    let variant = match config.variant.as_str() {
        "ink" => Some("NativeSelectVariant::Ink"),
        _ => None,
    };
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let toolbar = config.extra("secondary") == "toolbar";
    let options = REVIEW_RHYTHMS
        .iter()
        .map(|&(value, label, disabled)| format!("    ({value:?}, {label:?}, {disabled}),"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut out = format!(
        r#"let rhythms = [
{options}
];
let mut selected = use_signal(|| "daily".to_owned());
let mut applied = use_signal(|| false);
let label = rhythms.iter().find(|(value, _, _)| *value == selected().as_str())
    .map_or("Daily", |(_, label, _)| *label);

rsx! {{
    Label {{ r#for: "review-rhythm", "Review rhythm" }}
    NativeSelect {{
        id: "review-rhythm",
"#
    );
    push_opt_prop(&mut out, "        ", "variant", variant);
    push_opt_prop(&mut out, "        ", "appearance", app);
    push_opt_prop(&mut out, "        ", "radius", rad);
    if config.extra("secondary") == "listbox" {
        out.push_str("        size: 4,\n");
    }
    out.push_str(
        r#"        value: selected(),
        onchange: move |e: FormEvent| {
            selected.set(e.value());
            applied.set(false);
        },
        NativeSelectOptGroup { label: "Reflection schedule",
            for (value, label, disabled) in rhythms {
                NativeSelectOption { value, selected: selected() == value, disabled, "{label}" }
            }
        }
    }
"#,
    );
    if toolbar {
        out.push_str("    Button { onclick: move |_| applied.set(true), \"Apply\" }\n");
    }
    out.push_str(
        r#"    p { role: "status",
        if applied() { "Applied locally: {label}." } else { "Selected: {label}." }
    }
}"#,
    );
    out
}

/* ---------- 9. NumberInput ---------- */

fn format_contribution_status(value: Option<f64>, tone: &str) -> String {
    match value {
        None => "No contribution entered.".to_string(),
        Some(v) => match tone {
            "plain" => {
                if v.fract() == 0.0 {
                    format!("Contribution set to {v:.0}.")
                } else {
                    format!("Contribution set to {v:.2}.")
                }
            }
            "decimal-de" => {
                let text = format!("{v:.2}").replace('.', ",");
                format!("Contribution set to {text}.")
            }
            _ => format!("Contribution set to ${v:.2}."),
        },
    }
}

#[component]
fn NumberInputExample(config: PreviewConfig, compact: bool) -> Element {
    let id = use_next_id("docs-number-input");
    let help_id = format!("{id}-help");
    let mut amount = use_signal(|| Some(24.5f64));
    let presentation = match config.variant.as_str() {
        "quantity" => NumberInputPresentation::Quantity,
        "scrub" => NumberInputPresentation::Scrub,
        _ => NumberInputPresentation::Stepper,
    };
    let surface = form_surface(config.extra("appearance"));
    let radius = config.radius;
    let treatment = match config.extra("secondary") {
        "count" => AnimatedNumberTreatment::Count,
        "steps" => AnimatedNumberTreatment::Steps,
        _ => AnimatedNumberTreatment::Roll,
    };
    let tone = config.extra("tone");
    let (locale, format) = match tone {
        "plain" => ("en-US", None),
        "decimal-de" => (
            "de-DE",
            Some(NumberFormatOptions {
                minimum_fraction_digits: Some(2),
                ..Default::default()
            }),
        ),
        _ => (
            "en-US",
            Some(NumberFormatOptions {
                style: Some(NumberFormatStyle::Currency),
                currency: Some("USD".into()),
                ..Default::default()
            }),
        ),
    };
    let help_text = match presentation {
        NumberInputPresentation::Scrub => {
            "Drag the measuring strip left or right; each notch adds fifty cents. Click the value to type, or use the arrow keys."
        }
        NumberInputPresentation::Quantity => {
            "A larger readout with stacked controls. Type an exact amount or add fifty cents at a time."
        }
        NumberInputPresentation::Stepper => {
            "Type an amount, or adjust it by fifty cents with the buttons and arrow keys."
        }
    };
    let status_text = format_contribution_status(amount(), tone);

    rsx! {
        div { class: "v-adjustment-example",
            if !compact {
                div { class: "v-adjustment-example__heading",
                    span { class: "v-adjustment-example__stamp", "aria-hidden": "true", "№" }
                    div {
                        label { r#for: id.clone(), "Weekly contribution" }
                        p { "A little more, a little less." }
                    }
                }
            }
            NumberInput {
                id,
                name: "contribution",
                presentation,
                appearance: Some(surface),
                radius,
                treatment,
                locale,
                format,
                aria_label: compact.then_some("Weekly contribution"),
                aria_describedby: (!compact).then_some(help_id.clone()),
                value: amount,
                on_value_change: move |next| amount.set(next),
                min: 0.0,
                max: 500.0,
                step: 0.5,
            }
            if !compact {
                p { class: "v-adjustment-example__help", id: help_id, "{help_text}" }
                div { class: "v-adjustment-example__footer",
                    Button {
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| amount.set(Some(24.5)),
                        "Reset amount"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| amount.set(None),
                        "Clear amount"
                    }
                }
                p { class: "v-adjustment-example__status", role: "status", "{status_text}" }
            }
        }
    }
}

fn number_input_code(config: &PreviewConfig) -> String {
    let presentation = match config.variant.as_str() {
        "quantity" => Some("NumberInputPresentation::Quantity"),
        "scrub" => Some("NumberInputPresentation::Scrub"),
        _ => None,
    };
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let treatment = match config.extra("secondary") {
        "count" => Some("AnimatedNumberTreatment::Count"),
        "steps" => Some("AnimatedNumberTreatment::Steps"),
        _ => None,
    };
    let mut out = String::from("let mut amount = use_signal(|| Some(24.5));\n");
    match config.extra("tone") {
        "decimal-de" => {
            out.push_str(
                "let format = NumberFormatOptions {\n    minimum_fraction_digits: Some(2),\n    ..Default::default()\n};\n",
            );
        }
        "plain" => {}
        _ => {
            out.push_str(
                "let format = NumberFormatOptions {\n    style: Some(NumberFormatStyle::Currency),\n    currency: Some(\"USD\".into()),\n    ..Default::default()\n};\n",
            );
        }
    }
    out.push_str("\nrsx! {\n    NumberInput {\n");
    push_opt_prop(&mut out, "        ", "presentation", presentation);
    push_opt_prop(&mut out, "        ", "appearance", app);
    push_opt_prop(&mut out, "        ", "radius", rad);
    push_opt_prop(&mut out, "        ", "treatment", treatment);
    match config.extra("tone") {
        "decimal-de" => out.push_str("        locale: \"de-DE\",\n        format,\n"),
        "plain" => {}
        _ => out.push_str("        format,\n"),
    }
    out.push_str(
        "        value: amount,\n        on_value_change: move |next| amount.set(next),\n        min: 0.0,\n        max: 500.0,\n        step: 0.5,\n    }\n}",
    );
    out
}

/* ---------- 10. MultiSelect ---------- */

fn multi_select_options() -> Vec<MultiSelectOption> {
    vec![
        MultiSelectOption::new("writing", "Writing"),
        MultiSelectOption::new("research", "Research"),
        MultiSelectOption::new("design", "Design"),
        MultiSelectOption::new("archive", "Archive").disabled(true),
        MultiSelectOption::new("planning", "Planning"),
        MultiSelectOption::new("review", "Review"),
    ]
}

#[component]
fn MultiSelectExample(config: PreviewConfig, compact: bool) -> Element {
    let mut selected = use_signal(|| vec!["writing".to_string()]);
    let mut receipt = use_signal(String::new);
    let presentation = match config.variant.as_str() {
        "summary" => MultiSelectPresentation::Summary,
        "checklist" => MultiSelectPresentation::Checklist,
        _ => MultiSelectPresentation::Tokens,
    };
    let surface = form_surface(config.extra("appearance"));
    let radius = config.radius;
    let adornment = if config.extra("secondary") == "auto" {
        ItemAdornmentValue::Auto
    } else {
        ItemAdornmentValue::None
    };
    let (intro_title, intro_copy) = match presentation {
        MultiSelectPresentation::Summary => (
            "A selection without the sprawl",
            "Chosen names stay compact; open the summary to edit the full collection.",
        ),
        MultiSelectPresentation::Checklist => (
            "See the list. Shape your selection.",
            "Search and compare in place. No popup between you and the choices.",
        ),
        MultiSelectPresentation::Tokens => (
            "Collect the places that matter",
            "Add workspaces, then remove one directly from its token.",
        ),
    };

    rsx! {
        div { class: "v-form-example", "data-form-example": "multi-select",
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "{intro_title}" }
                    p { "{intro_copy}" }
                }
            }
            MultiSelect {
                label: "Workspaces",
                name: "workspaces",
                presentation,
                appearance: Some(surface),
                radius,
                adornment,
                options: multi_select_options(),
                value: selected,
                on_value_change: move |next| {
                    selected.set(next);
                    receipt.set(String::new());
                },
                description: if compact { None } else { Some("Choose any number. Archived workspaces cannot be added.".to_string()) },
                no_results_message: "No matching workspaces.",
            }
            if !compact {
                div { class: "v-form-example__footer",
                    Button {
                        "data-stable-hit": "",
                        variant: ButtonVariant::Secondary,
                        radius,
                        onclick: move |_| {
                            let opts = multi_select_options();
                            let values = selected();
                            if values.is_empty() {
                                receipt.set("Saved locally: no workspaces selected.".to_string());
                            } else {
                                let names = values
                                    .iter()
                                    .map(|value| {
                                        opts.iter()
                                            .find(|item| item.value == *value)
                                            .map(|item| item.label.as_str())
                                            .unwrap_or(value.as_str())
                                    })
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                receipt.set(format!("Saved locally: {names}."));
                            }
                        },
                        "Save selection"
                        Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                    }
                }
                p { role: "status", class: "v-form-example__status",
                    if receipt().is_empty() {
                        "{selected().len()} selected — changes stay in this example until you save."
                    } else {
                        "{receipt}"
                    }
                }
            }
        }
    }
}

fn multi_select_code(config: &PreviewConfig) -> String {
    let presentation = match config.variant.as_str() {
        "summary" => Some("MultiSelectPresentation::Summary"),
        "checklist" => Some("MultiSelectPresentation::Checklist"),
        _ => None,
    };
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let mut out = String::from(
        r#"let mut selected = use_signal(|| vec!["writing".to_owned()]);
let mut saved = use_signal(String::new);
let options = vec![
    MultiSelectOption::new("writing", "Writing"),
    MultiSelectOption::new("research", "Research"),
    MultiSelectOption::new("design", "Design"),
    MultiSelectOption::new("archive", "Archive").disabled(true),
    MultiSelectOption::new("planning", "Planning"),
    MultiSelectOption::new("review", "Review"),
];

rsx! {
    MultiSelect {
        label: "Workspaces",
        description: "Choose any number. Archived workspaces cannot be added.",
"#,
    );
    push_opt_prop(&mut out, "        ", "presentation", presentation);
    push_opt_prop(&mut out, "        ", "appearance", app);
    push_opt_prop(&mut out, "        ", "radius", rad);
    if config.extra("secondary") != "auto" {
        out.push_str("        adornment: ItemAdornmentValue::None,\n");
    }
    out.push_str(
        r#"        options,
        value: selected,
        on_value_change: move |next| {
            selected.set(next);
            saved.set(String::new());
        },
    }
    Button {
        onclick: move |_| saved.set(format!("Saved locally: {} selected.", selected().len())),
        "Save selection"
    }
    p { role: "status", "{saved}" }
}"#,
    );
    out
}

/* ---------- 11. OptionWheel ---------- */

fn wheel_items() -> Vec<OptionWheelItem> {
    vec![
        OptionWheelItem {
            id: "begin".to_string(),
            label: "Begin".to_string(),
            description: Some(
                "Every useful thing begins with a little room to explore.".to_string(),
            ),
        },
        OptionWheelItem {
            id: "gather".to_string(),
            label: "Gather".to_string(),
            description: Some(
                "Bring the pieces together and find the next useful step.".to_string(),
            ),
        },
        OptionWheelItem {
            id: "remember".to_string(),
            label: "Remember".to_string(),
            description: Some("Keep the things that matter close enough to return to.".to_string()),
        },
        OptionWheelItem {
            id: "grow".to_string(),
            label: "Grow".to_string(),
            description: Some("Let a small idea become a dependable daily practice.".to_string()),
        },
        OptionWheelItem {
            id: "connect".to_string(),
            label: "Connect".to_string(),
            description: Some("Give related thoughts a place to meet.".to_string()),
        },
        OptionWheelItem {
            id: "return".to_string(),
            label: "Return".to_string(),
            description: Some("Pick up the thread exactly where you left it.".to_string()),
        },
    ]
}

#[component]
fn OptionWheelExample(config: PreviewConfig, compact: bool) -> Element {
    let mut selected = use_signal(|| 0isize);
    let items = use_hook(wheel_items);
    let presentation = match config.variant.as_str() {
        "reel" => OptionWheelPresentation::Reel,
        "compact" => OptionWheelPresentation::Compact,
        _ => OptionWheelPresentation::Arc,
    };
    let side = if config.extra("secondary") == "right" {
        OptionWheelSide::Right
    } else {
        OptionWheelSide::Left
    };

    rsx! {
        div { class: "v-wheel-example",
            OptionWheel {
                items: items.clone(),
                presentation,
                side,
                selected_index: Some(selected()),
                on_selection_change: move |next| selected.set(next as isize),
            }
            if !compact {
                p {
                    "Scroll to explore · Arrow keys to choose · The page scrolls again at either end."
                }
            }
        }
    }
}

fn option_wheel_code(config: &PreviewConfig) -> String {
    let presentation = match config.variant.as_str() {
        "reel" => Some("OptionWheelPresentation::Reel"),
        "compact" => Some("OptionWheelPresentation::Compact"),
        _ => None,
    };
    let side = if config.extra("secondary") == "right" {
        Some("OptionWheelSide::Right")
    } else {
        None
    };
    let mut out = String::from(
        "let mut selected = use_signal(|| 1isize);\nlet items = vec![\n    OptionWheelItem {\n        id: \"begin\".to_string(),\n        label: \"Begin\".to_string(),\n        description: Some(\"Start with room to explore.\".to_string()),\n    },\n    OptionWheelItem {\n        id: \"gather\".to_string(),\n        label: \"Gather\".to_string(),\n        description: Some(\"Bring the pieces together.\".to_string()),\n    },\n];\n\nrsx! {\n    OptionWheel {\n        items,\n",
    );
    push_opt_prop(&mut out, "        ", "presentation", presentation);
    push_opt_prop(&mut out, "        ", "side", side);
    out.push_str(
        "        selected_index: Some(selected()),\n        on_selection_change: move |next| selected.set(next as isize),\n    }\n}",
    );
    out
}
