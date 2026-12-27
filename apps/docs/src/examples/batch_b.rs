//! Live documentation guides, interactive Rust/Dioxus examples, and dynamic Rust/RSX snippets
//! for batch B (11 form and selection components).

use super::{ComponentGuide, ExtraControl};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedNumberTreatment, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Checkbox,
        CheckboxAppearance, CheckboxBody, CheckboxGroup, CheckboxState, ControlRadius, Field,
        FieldAppearance, FieldControl, FieldDescription, FieldError, FieldGroup, FieldLabel,
        FieldLayout, FieldLegend, FieldSet, FieldVariant, Icon, IconSize, Input, InputAddon,
        InputAffix, InputClear, InputControl, InputGroup, InputGroupAddon, InputGroupButton,
        InputGroupInput, InputGroupText, InputGroupTextarea, InputOTP, InputOTPGroup,
        InputOTPSeparator, InputOTPSlot, InputSearch, InputSearchDisk, InputSearchScope, InputSize,
        InputVariant, InputWrapper, InputWrapperAs, ItemAdornmentValue, Label, LabelSize,
        MultiSelect, MultiSelectOption, MultiSelectPresentation, NativeSelect,
        NativeSelectOptGroup, NativeSelectOption, NativeSelectVariant, NumberFormatOptions,
        NumberFormatStyle, NumberInput, NumberInputPresentation, OptionWheel, OptionWheelItem,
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
    options: &["default", "required", "optional", "underline"],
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
        options: &["dropdown", "listbox"],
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
        options: &["auto", "none"],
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
            "Pass native input attributes such as placeholder, r#type, name, controlled value (ReadSignal<Option<String>>), and oninput to match the data you need.",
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
        variants: &["address", "search", "composer"],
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
            "Pass value (ReadSignal<Option<String>>), on_change, and optional on_complete callbacks to capture and validate the code in Dioxus state.",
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
        variants: &["writing", "composer", "scrollable"],
        sizes: &["default"],
        configurable_radius: true,
        extra_controls: SURFACE_EXTRAS,
        usage: &[
            "Pass native rows, maxlength, value (ReadSignal<Option<String>>), and oninput props for notes, descriptions, or message drafts.",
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
            "Use checked (ReadSignal<Option<CheckboxState>>) and on_checked_change for controlled state, or default_checked for local state. Set show_indicator: false to show only the selected contour.",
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
            "Use default_value for local state or value (ReadSignal<Option<Option<f64>>>) with on_value_change for controlled state. Inner None represents an empty field.",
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
            "Provide options as Vec<MultiSelectOption> and bind value (ReadSignal<Option<Vec<String>>>) plus on_value_change. Switching presentation preserves the selection.",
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
    let mut query = use_signal(|| "Draft note".to_string());
    let variant = match config.variant.as_str() {
        "cream" => InputVariant::Cream,
        _ => InputVariant::Default,
    };
    let size = match config.size.as_str() {
        "sm" => InputSize::Sm,
        _ => InputSize::Default,
    };
    let appearance = field_appearance(config.extra("appearance"));
    let radius = config.radius;
    let composition = config.extra("secondary");
    let wrap_width = if compact {
        "width:100%;min-width:0"
    } else {
        "display:grid;gap:var(--s-2);width:100%;max-width:420px;min-width:0"
    };

    rsx! {
        div { style: wrap_width,
            match composition {
                "plain" => rsx! {
                    Input {
                        variant,
                        size,
                        appearance,
                        radius,
                        placeholder: "Your workspace name",
                        aria_label: "Workspace name",
                        value: Some(query()),
                        oninput: move |e: FormEvent| query.set(e.value()),
                    }
                },
                "addons" => rsx! {
                    InputWrapper {
                        variant,
                        size,
                        appearance,
                        radius,
                        r#as: InputWrapperAs::Label,
                        InputAddon {
                            Icon { icon: icons::SEARCH, size: IconSize::Sm }
                        }
                        InputControl {
                            placeholder: "Search notes",
                            aria_label: "Search notes",
                            value: Some(query()),
                            oninput: move |e: FormEvent| query.set(e.value()),
                        }
                        InputAffix { class: "-pill", "⌘K" }
                    }
                },
                _ => rsx! {
                    InputWrapper {
                        variant,
                        size,
                        appearance,
                        radius,
                        InputControl {
                            placeholder: "Type to search",
                            aria_label: "Search draft",
                            value: Some(query()),
                            oninput: move |e: FormEvent| query.set(e.value()),
                        }
                        if !query().is_empty() {
                            InputClear {
                                on_clear: move |_| query.set(String::new()),
                            }
                        }
                    }
                },
            }
            if !compact {
                p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    if query().is_empty() {
                        "Empty value — type above to update the live signal."
                    } else {
                        "Current value: {query}"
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
    let mut out = String::from("let mut query = use_signal(|| \"Draft note\".to_string());\n\n");

    match config.extra("secondary") {
        "plain" => {
            out.push_str("rsx! {\n    Input {\n");
            push_opt_prop(&mut out, "        ", "variant", variant);
            push_opt_prop(&mut out, "        ", "size", size);
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        placeholder: \"Your workspace name\",\n        value: Some(query()),\n        oninput: move |e: FormEvent| query.set(e.value()),\n    }\n}",
            );
        }
        "addons" => {
            out.push_str("rsx! {\n    InputWrapper {\n");
            push_opt_prop(&mut out, "        ", "variant", variant);
            push_opt_prop(&mut out, "        ", "size", size);
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        r#as: InputWrapperAs::Label,\n        InputAddon { Icon { icon: icons::SEARCH, size: IconSize::Sm } }\n        InputControl {\n            placeholder: \"Search notes\",\n            value: Some(query()),\n            oninput: move |e: FormEvent| query.set(e.value()),\n        }\n        InputAffix { class: \"-pill\", \"⌘K\" }\n    }\n}",
            );
        }
        _ => {
            out.push_str("rsx! {\n    InputWrapper {\n");
            push_opt_prop(&mut out, "        ", "variant", variant);
            push_opt_prop(&mut out, "        ", "size", size);
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        InputControl {\n            placeholder: \"Type to search\",\n            value: Some(query()),\n            oninput: move |e: FormEvent| query.set(e.value()),\n        }\n        if !query().is_empty() {\n            InputClear { on_clear: move |_| query.set(String::new()) }\n        }\n    }\n}",
            );
        }
    }
    out
}

/* ---------- 2. InputGroup ---------- */

#[component]
fn InputGroupExample(config: PreviewConfig, compact: bool) -> Element {
    let mut address = use_signal(|| "personal-space".to_string());
    let mut saved = use_signal(String::new);
    let mut search = use_signal(String::new);
    let mut note = use_signal(String::new);
    let mut note_sent = use_signal(|| false);

    let appearance = field_appearance(config.extra("appearance"));
    let radius = config.radius;
    let wrap_style = if compact {
        "display:grid;gap:var(--s-2);width:100%;min-width:0"
    } else {
        "display:grid;gap:var(--s-2);width:100%;max-width:520px;min-width:0"
    };
    let address_empty = address().trim().is_empty();
    let note_empty = note().trim().is_empty();

    rsx! {
        div { style: wrap_style,
            match config.variant.as_str() {
                "search" => rsx! {
                    InputSearch {
                        InputSearchDisk {
                            Icon { icon: icons::SEARCH, size: IconSize::Sm }
                        }
                        InputWrapper {
                            appearance,
                            radius,
                            InputControl {
                                aria_label: "Search workspace",
                                placeholder: "Search workspace",
                                value: Some(search()),
                                oninput: move |e: FormEvent| search.set(e.value()),
                            }
                        }
                        if !compact {
                            InputSearchScope {
                                Badge { "All" }
                                Badge { variant: BadgeVariant::Dashed, "⌘K" }
                            }
                        }
                    }
                    if !compact {
                        p { role: "status", style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                            if search().trim().is_empty() {
                                "Filter notes, tags, or commands across the workspace."
                            } else {
                                "Filtering for \"{search}\""
                            }
                        }
                    }
                },
                "composer" => rsx! {
                    InputGroup {
                        appearance,
                        radius,
                        InputGroupTextarea {
                            aria_label: "Instruction draft",
                            rows: 3,
                            placeholder: "Describe what to watch for…",
                            value: Some(note()),
                            oninput: move |e: FormEvent| {
                                note.set(e.value());
                                note_sent.set(false);
                            },
                        }
                        InputGroupButton {
                            disabled: note_empty,
                            variant: ButtonVariant::Accent,
                            onclick: move |_| note_sent.set(true),
                            "Add"
                        }
                    }
                    if !compact {
                        p { role: "status", style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                            if note_sent() {
                                "Instruction added locally."
                            } else {
                                "{note().chars().count()} characters in draft."
                            }
                        }
                    }
                },
                _ => rsx! {
                    InputGroup {
                        appearance,
                        radius,
                        InputGroupAddon {
                            InputGroupText { "notes /" }
                        }
                        InputGroupInput {
                            aria_label: "Workspace address",
                            value: Some(address()),
                            oninput: move |e: FormEvent| address.set(e.value()),
                        }
                        InputGroupAddon {
                            InputGroupButton {
                                disabled: address_empty,
                                onclick: move |_| saved.set(address()),
                                "Save"
                            }
                        }
                    }
                    if !compact {
                        p { role: "status", style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                            if saved().is_empty() {
                                "Choose a short, memorable address."
                            } else {
                                "Saved notes / {saved}"
                            }
                        }
                    }
                },
            }
        }
    }
}

fn input_group_code(config: &PreviewConfig) -> String {
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let mut out = String::new();

    match config.variant.as_str() {
        "search" => {
            out.push_str(
                "let mut query = use_signal(String::new);\n\nrsx! {\n    InputSearch {\n        InputSearchDisk { Icon { icon: icons::SEARCH, size: IconSize::Sm } }\n        InputWrapper {\n",
            );
            push_opt_prop(&mut out, "            ", "appearance", app);
            push_opt_prop(&mut out, "            ", "radius", rad);
            out.push_str(
                "            InputControl {\n                aria_label: \"Search workspace\",\n                placeholder: \"Search workspace\",\n                value: Some(query()),\n                oninput: move |e: FormEvent| query.set(e.value()),\n            }\n        }\n        InputSearchScope {\n            Badge { \"All\" }\n            Badge { variant: BadgeVariant::Dashed, \"⌘K\" }\n        }\n    }\n}",
            );
        }
        "composer" => {
            out.push_str("let mut note = use_signal(String::new);\n\nrsx! {\n    InputGroup {\n");
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        InputGroupTextarea {\n            rows: 3,\n            placeholder: \"Describe what to watch for…\",\n            value: Some(note()),\n            oninput: move |e: FormEvent| note.set(e.value()),\n        }\n        InputGroupButton {\n            variant: ButtonVariant::Accent,\n            disabled: note().trim().is_empty(),\n            \"Add\"\n        }\n    }\n}",
            );
        }
        _ => {
            out.push_str(
                "let mut address = use_signal(|| \"personal-space\".to_string());\n\nrsx! {\n    InputGroup {\n",
            );
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        InputGroupAddon { InputGroupText { \"notes /\" } }\n        InputGroupInput {\n            aria_label: \"Workspace address\",\n            value: Some(address()),\n            oninput: move |e: FormEvent| address.set(e.value()),\n        }\n        InputGroupAddon {\n            InputGroupButton {\n                disabled: address().trim().is_empty(),\n                \"Save\"\n            }\n        }\n    }\n}",
            );
        }
    }
    out
}

/* ---------- 3. InputOTP ---------- */

#[component]
fn InputOtpExample(config: PreviewConfig, compact: bool) -> Element {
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
    let mut code = use_signal(|| seed.to_string());
    let mut completed = use_signal(|| seed.len() == max_length);

    use_effect(use_reactive(
        (&alnum, &mode),
        move |(is_alnum, next_mode)| {
            let next_seed = match (is_alnum, next_mode) {
                (true, "prefilled" | "disabled") => "A7K2",
                (false, "prefilled") => "482913",
                (false, "disabled") => "48",
                _ => "",
            };
            let target = if is_alnum { 4 } else { 6 };
            code.set(next_seed.to_string());
            completed.set(next_seed.len() == target);
        },
    ));

    rsx! {
        div { style: "display:grid;gap:var(--s-3);justify-items:center;width:100%;min-width:0;padding:4px;box-sizing:border-box;",
            InputOTP {
                max_length,
                disabled,
                pattern: if alnum { REGEXP_ONLY_DIGITS_AND_CHARS } else { REGEXP_ONLY_DIGITS },
                input_mode: if alnum { "text" } else { "numeric" },
                "aria-label": if alnum { "Alphanumeric code" } else { "Verification code" },
                value: Some(code()),
                on_change: move |next: String| {
                    completed.set(next.len() == max_length);
                    code.set(next);
                },
                on_complete: move |_| completed.set(true),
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
                        if completed() {
                            "Complete: {code}"
                        } else if code().is_empty() {
                            if alnum { "Type 4 letters or digits." } else { "Type a 6-digit code." }
                        } else {
                            "Entered: {code} ({code().len()}/{max_length})"
                        }
                    }
                    if !disabled && !code().is_empty() {
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| {
                                code.set(String::new());
                                completed.set(false);
                            },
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
    let mut out = format!(
        "let mut code = use_signal(|| \"{initial}\".to_string());\n\nrsx! {{\n    InputOTP {{\n        max_length: {max_len},\n"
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
        "        \"aria-label\": \"Verification code\",\n        value: Some(code()),\n        on_change: move |next: String| code.set(next),\n",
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
    out.push_str("    }\n}");
    out
}

/* ---------- 4. Textarea ---------- */

const TEXTAREA_SCROLL_SAMPLE: &str = "Line 01 — Quiet margin notes\nLine 02 — Keep the draft moving\nLine 03 — Short paragraphs breathe\nLine 04 — Measure before trimming\nLine 05 — Let headings carry weight\nLine 06 — Save the rough sketches\nLine 07 — Review spacing at rest\nLine 08 — Check focus visibility\nLine 09 — Preserve native editing\nLine 10 — Scrollbars track edits";

#[component]
fn TextareaExample(config: PreviewConfig, compact: bool) -> Element {
    let mut draft = use_signal(|| "A short draft ready to share.".to_string());
    let mut scroll_draft = use_signal(|| TEXTAREA_SCROLL_SAMPLE.to_string());
    let mut sent = use_signal(|| false);

    let appearance = field_appearance(config.extra("appearance"));
    let radius = config.radius;
    let wrap_style = if compact {
        "display:grid;gap:var(--s-2);width:100%;min-width:0"
    } else {
        "display:grid;gap:var(--s-2);width:100%;max-width:480px;min-width:0"
    };

    rsx! {
        div { style: wrap_style,
            match config.variant.as_str() {
                "composer" => rsx! {
                    TextareaComposer {
                        appearance,
                        radius,
                        Textarea {
                            rows: 3,
                            maxlength: 240,
                            aria_label: "Composer draft",
                            placeholder: "Write a reply…",
                            style: "min-height:80px;height:80px",
                            value: Some(draft()),
                            oninput: move |e: FormEvent| {
                                draft.set(e.value());
                                sent.set(false);
                            },
                        }
                        TextareaComposerBar {
                            style: "justify-content:space-between",
                            TextareaCount {
                                value: draft(),
                                max_length: 240,
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Accent,
                                disabled: draft().trim().is_empty(),
                                onclick: move |_| sent.set(true),
                                "Send"
                            }
                        }
                    }
                    if !compact && sent() {
                        p { role: "status", style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                            "Draft sent locally."
                        }
                    }
                },
                "scrollable" => rsx! {
                    TextareaScrollArea {
                        Textarea {
                            appearance,
                            radius,
                            aria_label: "Scrollable notes",
                            style: "min-height:112px;height:112px",
                            value: Some(scroll_draft()),
                            oninput: move |e: FormEvent| scroll_draft.set(e.value()),
                        }
                    }
                    if !compact {
                        p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                            "Scroll vertically to inspect the organic scroll thumb while keeping native editing."
                        }
                    }
                },
                _ => rsx! {
                    Textarea {
                        appearance,
                        radius,
                        rows: 3,
                        maxlength: 240,
                        aria_label: "Notes",
                        placeholder: "Write a thought…",
                        style: "min-height:84px;height:84px",
                        value: Some(draft()),
                        oninput: move |e: FormEvent| {
                            draft.set(e.value());
                            sent.set(false);
                        },
                    }
                    if !compact {
                        div { style: "display:flex;align-items:center;justify-content:space-between;gap:var(--s-3)",
                            TextareaCount {
                                value: draft(),
                                max_length: 240,
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Secondary,
                                disabled: draft().trim().is_empty(),
                                onclick: move |_| sent.set(true),
                                if sent() { "Saved" } else { "Save draft" }
                            }
                        }
                    }
                },
            }
        }
    }
}

fn textarea_code(config: &PreviewConfig) -> String {
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let mut out = String::from(
        "let mut draft = use_signal(|| \"A short draft ready to share.\".to_string());\n\n",
    );

    match config.variant.as_str() {
        "composer" => {
            out.push_str("rsx! {\n    TextareaComposer {\n");
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        Textarea {\n            rows: 3,\n            maxlength: 240,\n            value: Some(draft()),\n            oninput: move |e: FormEvent| draft.set(e.value()),\n        }\n        TextareaComposerBar {\n            style: \"justify-content:space-between\",\n            TextareaCount { value: draft(), max_length: 240 }\n            Button { size: ButtonSize::Sm, variant: ButtonVariant::Accent, \"Send\" }\n        }\n    }\n}",
            );
        }
        "scrollable" => {
            out.push_str("rsx! {\n    TextareaScrollArea {\n        Textarea {\n");
            push_opt_prop(&mut out, "            ", "appearance", app);
            push_opt_prop(&mut out, "            ", "radius", rad);
            out.push_str(
                "            style: \"min-height:112px;height:112px\",\n            value: Some(draft()),\n            oninput: move |e: FormEvent| draft.set(e.value()),\n        }\n    }\n}",
            );
        }
        _ => {
            out.push_str("rsx! {\n    Textarea {\n");
            push_opt_prop(&mut out, "        ", "appearance", app);
            push_opt_prop(&mut out, "        ", "radius", rad);
            out.push_str(
                "        rows: 3,\n        maxlength: 240,\n        placeholder: \"Write a thought…\",\n        value: Some(draft()),\n        oninput: move |e: FormEvent| draft.set(e.value()),\n    }\n    TextareaCount { value: draft(), max_length: 240 }\n}",
            );
        }
    }
    out
}

/* ---------- 5. Checkbox ---------- */

#[component]
fn CheckboxExample(config: PreviewConfig, compact: bool) -> Element {
    let mut primary = use_signal(|| CheckboxState::Checked);
    let mut secondary = use_signal(|| CheckboxState::Unchecked);

    let appearance = match config.variant.as_str() {
        "row" => Some(CheckboxAppearance::Row),
        "card" => Some(CheckboxAppearance::Card),
        "chip" => Some(CheckboxAppearance::Chip),
        _ => None,
    };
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

    let group_state = match (primary(), secondary()) {
        (CheckboxState::Checked, CheckboxState::Checked) => CheckboxState::Checked,
        (CheckboxState::Unchecked, CheckboxState::Unchecked) => CheckboxState::Unchecked,
        _ => CheckboxState::Indeterminate,
    };

    if compact {
        return rsx! {
            Checkbox {
                appearance,
                radius,
                shape,
                tone,
                size,
                indicator,
                show_indicator,
                checked: Some(primary()),
                on_checked_change: move |next| primary.set(next),
                if matches!(appearance, Some(CheckboxAppearance::Row | CheckboxAppearance::Card)) {
                    CheckboxBody {
                        b { "Weekly digest" }
                        small { "Friday summary" }
                    }
                } else {
                    "Weekly digest"
                }
            }
        };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;max-width:380px",
            CheckboxGroup {
                if appearance.is_none() {
                    Checkbox {
                        radius,
                        shape,
                        tone,
                        size,
                        indicator,
                        show_indicator,
                        checked: Some(group_state),
                        on_checked_change: move |next| {
                            let target = match next {
                                CheckboxState::Checked => CheckboxState::Checked,
                                _ => CheckboxState::Unchecked,
                            };
                            primary.set(target);
                            secondary.set(target);
                        },
                        "All notifications"
                    }
                }
                Checkbox {
                    appearance,
                    radius,
                    shape,
                    tone,
                    size,
                    indicator,
                    show_indicator,
                    checked: Some(primary()),
                    on_checked_change: move |next| primary.set(next),
                    if matches!(appearance, Some(CheckboxAppearance::Row | CheckboxAppearance::Card)) {
                        CheckboxBody {
                            b { "Weekly digest" }
                            small { "Concise summary every Friday morning." }
                        }
                    } else {
                        "Weekly digest"
                    }
                }
                Checkbox {
                    appearance,
                    radius,
                    shape,
                    tone,
                    size,
                    indicator,
                    show_indicator,
                    checked: Some(secondary()),
                    on_checked_change: move |next| secondary.set(next),
                    if matches!(appearance, Some(CheckboxAppearance::Row | CheckboxAppearance::Card)) {
                        CheckboxBody {
                            b { "Release notes" }
                            small { "Updates when new waves land." }
                        }
                    } else {
                        "Release notes"
                    }
                }
            }
            p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                "Parent state: {group_state:?}"
            }
        }
    }
}

fn checkbox_code(config: &PreviewConfig) -> String {
    let appearance = match config.variant.as_str() {
        "row" => Some("CheckboxAppearance::Row"),
        "card" => Some("CheckboxAppearance::Card"),
        "chip" => Some("CheckboxAppearance::Chip"),
        _ => None,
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

    let mut out = String::from(
        "let mut checked = use_signal(|| CheckboxState::Checked);\n\nrsx! {\n    Checkbox {\n",
    );
    push_opt_prop(&mut out, "        ", "appearance", appearance);
    push_opt_prop(&mut out, "        ", "radius", rad);
    push_opt_prop(&mut out, "        ", "shape", shape);
    push_opt_prop(&mut out, "        ", "tone", tone);
    push_opt_prop(&mut out, "        ", "size", size);
    push_opt_prop(&mut out, "        ", "indicator", indicator);
    if !show_ind {
        out.push_str("        show_indicator: false,\n");
    }
    out.push_str(
        "        checked: Some(checked()),\n        on_checked_change: move |next| checked.set(next),\n",
    );
    if matches!(
        appearance,
        Some("CheckboxAppearance::Row" | "CheckboxAppearance::Card")
    ) {
        out.push_str(
            "        CheckboxBody {\n            b { \"Weekly digest\" }\n            small { \"Concise summary every Friday morning.\" }\n        }\n",
        );
    } else {
        out.push_str("        \"Weekly digest\"\n");
    }
    out.push_str("    }\n}");
    out
}

/* ---------- 6. Field ---------- */

#[component]
fn FieldExample(config: PreviewConfig, compact: bool) -> Element {
    let mut slug = use_signal(|| {
        if config.variant == "invalid" {
            "Ariadyne Docs!".to_string()
        } else {
            "ariadyne-docs".to_string()
        }
    });
    let mut email = use_signal(|| "ada@example.com".to_string());

    let is_invalid = config.variant == "invalid";
    let variant = if is_invalid {
        FieldVariant::Invalid
    } else {
        FieldVariant::Default
    };
    let appearance = field_appearance(config.extra("appearance"));
    let layout = match config.extra("secondary") {
        "inline" => Some(FieldLayout::Inline),
        "integrated" => Some(FieldLayout::Integrated),
        _ => Some(FieldLayout::Stacked),
    };
    let radius = config.radius;

    let input_style: &'static str = if appearance.is_some() {
        "width:100%;height:32px;padding:0 var(--s-2);border:0;background:transparent;color:var(--v-text);font-size:var(--fs-control)"
    } else {
        "width:100%;height:34px;padding:0 var(--s-3);border:1px solid var(--v-edge);border-radius:var(--v-control-radius,var(--r-pill));background:var(--v-beige);color:var(--v-text);font-size:var(--fs-control)"
    };
    let wrap_style = if compact {
        "width:100%;min-width:0"
    } else {
        "display:grid;gap:var(--s-5);width:100%;max-width:460px;min-width:0"
    };

    rsx! {
        div { style: wrap_style,
            Field {
                variant,
                invalid: is_invalid,
                appearance,
                layout,
                radius,
                FieldLabel { "Project slug" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            placeholder: "ariadyne-docs",
                            style: input_style,
                            value: slug(),
                            oninput: move |e: FormEvent| slug.set(e.value()),
                            ..slot.attributes,
                        }
                    },
                }
                FieldDescription { "Lowercase letters, numbers, and hyphens only." }
                if is_invalid {
                    FieldError { "Remove spaces and punctuation." }
                }
            }
            if !compact {
                FieldSet { style: "gap:var(--s-3)",
                    FieldLegend { "Contact" }
                    FieldGroup {
                        Field {
                            appearance,
                            radius,
                            FieldLabel { "Notification email" }
                            FieldControl {
                                r#as: move |slot: Slot| rsx! {
                                    input {
                                        r#type: "email",
                                        class: "v-input",
                                        placeholder: "ada@example.com",
                                        style: input_style,
                                        value: email(),
                                        oninput: move |e: FormEvent| email.set(e.value()),
                                        ..slot.attributes,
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
    let is_invalid = config.variant == "invalid";
    let app = field_appearance_code(config.extra("appearance"));
    let rad = radius_code(config.radius);
    let layout = match config.extra("secondary") {
        "inline" => Some("FieldLayout::Inline"),
        "integrated" => Some("FieldLayout::Integrated"),
        _ => None,
    };
    let mut out = String::from(
        "let mut slug = use_signal(|| \"ariadyne-docs\".to_string());\n\nrsx! {\n    Field {\n",
    );
    if is_invalid {
        out.push_str("        variant: FieldVariant::Invalid,\n        invalid: true,\n");
    }
    push_opt_prop(&mut out, "        ", "appearance", app);
    push_opt_prop(&mut out, "        ", "layout", layout);
    push_opt_prop(&mut out, "        ", "radius", rad);
    out.push_str(
        "        FieldLabel { \"Project slug\" }\n        FieldControl {\n            r#as: move |slot: Slot| rsx! {\n                input {\n                    r#type: \"text\",\n                    class: \"v-input\",\n                    value: slug(),\n                    oninput: move |e: FormEvent| slug.set(e.value()),\n                    ..slot.attributes,\n                }\n            },\n        }\n        FieldDescription { \"Lowercase letters, numbers, and hyphens only.\" }\n",
    );
    if is_invalid {
        out.push_str("        FieldError { \"Remove spaces and punctuation.\" }\n");
    }
    out.push_str("    }\n}");
    out
}

/* ---------- 7. Label ---------- */

#[component]
fn LabelExample(config: PreviewConfig, compact: bool) -> Element {
    let input_id = use_next_id("docs-label-input");
    let help_id = format!("{input_id}-help");
    let mut name = use_signal(|| "Editorial notes".to_string());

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
        };
    }

    rsx! {
        div { style: "display:grid;gap:var(--s-2);width:100%;max-width:340px",
            Label {
                size,
                r#for: input_id.clone(),
                match semantics {
                    "required" => "Display name *",
                    "optional" => "Display name (optional)",
                    _ => "Display name",
                }
            }
            Input {
                id: input_id,
                required: semantics == "required",
                aria_describedby: help_id.clone(),
                value: Some(name()),
                oninput: move |e: FormEvent| name.set(e.value()),
            }
            if !compact {
                p { id: help_id, style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    match semantics {
                        "required" => "Native required attribute sits on the input, not the label.",
                        "optional" => "Click the label above to focus the paired input.",
                        _ => "Shown in workspace headers. Click the label to focus.",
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
    let text = match semantics {
        "required" => "Display name *",
        "optional" => "Display name (optional)",
        _ => "Display name",
    };
    let mut out = String::from("rsx! {\n    Label {\n");
    push_opt_prop(&mut out, "        ", "size", size);
    out.push_str(&format!(
        "        r#for: \"display-name\",\n        \"{text}\"\n    }}\n    Input {{\n        id: \"display-name\",\n"
    ));
    if semantics == "required" {
        out.push_str("        required: true,\n");
    }
    out.push_str("    }\n}");
    out
}

/* ---------- 8. NativeSelect ---------- */

#[component]
fn NativeSelectExample(config: PreviewConfig, compact: bool) -> Element {
    let mut selected = use_signal(|| "berry".to_string());
    let variant = match config.variant.as_str() {
        "ink" => NativeSelectVariant::Ink,
        _ => NativeSelectVariant::Default,
    };
    let appearance = field_appearance(config.extra("appearance"));
    let radius = config.radius;
    let listbox_size = if config.extra("secondary") == "listbox" {
        Some(3u32)
    } else {
        None
    };

    rsx! {
        div { style: "display:grid;gap:var(--s-2);justify-items:start;width:100%;max-width:300px",
            NativeSelect {
                variant,
                appearance,
                radius,
                size: listbox_size,
                aria_label: "Paper stock",
                value: selected(),
                onchange: move |e: FormEvent| selected.set(e.value()),
                NativeSelectOptGroup { label: "Warm",
                    NativeSelectOption { value: "cream", selected: selected() == "cream", "Cream cotton" }
                    NativeSelectOption { value: "berry", selected: selected() == "berry", "Berry tint" }
                }
                NativeSelectOptGroup { label: "Cool",
                    NativeSelectOption { value: "slate", selected: selected() == "slate", "Slate rag" }
                    NativeSelectOption { value: "mist", disabled: true, "Mist (sold out)" }
                }
            }
            if !compact {
                p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    "Selected value: {selected}"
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
    let mut out = String::from(
        "let mut selected = use_signal(|| \"berry\".to_string());\n\nrsx! {\n    NativeSelect {\n",
    );
    push_opt_prop(&mut out, "        ", "variant", variant);
    push_opt_prop(&mut out, "        ", "appearance", app);
    push_opt_prop(&mut out, "        ", "radius", rad);
    if config.extra("secondary") == "listbox" {
        out.push_str("        size: 3,\n");
    }
    out.push_str(
        "        aria_label: \"Paper stock\",\n        value: selected(),\n        onchange: move |e: FormEvent| selected.set(e.value()),\n        NativeSelectOptGroup { label: \"Warm\",\n            NativeSelectOption { value: \"cream\", \"Cream cotton\" }\n            NativeSelectOption { value: \"berry\", \"Berry tint\" }\n        }\n        NativeSelectOptGroup { label: \"Cool\",\n            NativeSelectOption { value: \"slate\", \"Slate rag\" }\n            NativeSelectOption { value: \"mist\", disabled: true, \"Mist (sold out)\" }\n        }\n    }\n}",
    );
    out
}

/* ---------- 9. NumberInput ---------- */

#[component]
fn NumberInputExample(config: PreviewConfig, compact: bool) -> Element {
    let mut amount = use_signal(|| Some(24.5f64));
    let presentation = match config.variant.as_str() {
        "quantity" => NumberInputPresentation::Quantity,
        "scrub" => NumberInputPresentation::Scrub,
        _ => NumberInputPresentation::Stepper,
    };
    let appearance = field_appearance(config.extra("appearance"));
    let radius = config.radius;
    let treatment = match config.extra("secondary") {
        "count" => AnimatedNumberTreatment::Count,
        "steps" => AnimatedNumberTreatment::Steps,
        _ => AnimatedNumberTreatment::Roll,
    };
    let (locale, format) = match config.extra("tone") {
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

    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;max-width:340px;min-width:0",
            NumberInput {
                presentation,
                appearance,
                radius,
                treatment,
                locale,
                format,
                aria_label: "Budget amount",
                value: Some(amount()),
                on_value_change: move |next| amount.set(next),
                min: 0.0,
                max: 500.0,
                step: 0.5,
            }
            if !compact {
                div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center",
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| {
                            let next = amount().unwrap_or(0.0) + 5.0;
                            amount.set(Some(next.min(500.0)));
                        },
                        "+5"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| amount.set(Some(24.5)),
                        "Reset"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| amount.set(None),
                        "Clear"
                    }
                }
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
        "        value: Some(amount()),\n        on_value_change: move |next| amount.set(next),\n        min: 0.0,\n        max: 500.0,\n        step: 0.5,\n    }\n}",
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
    let mut selected = use_signal(|| {
        vec![
            "writing".to_string(),
            "research".to_string(),
            "archive".to_string(),
        ]
    });
    let presentation = match config.variant.as_str() {
        "summary" => MultiSelectPresentation::Summary,
        "checklist" => MultiSelectPresentation::Checklist,
        _ => MultiSelectPresentation::Tokens,
    };
    let appearance = field_appearance(config.extra("appearance"));
    let radius = config.radius;
    let adornment = if config.extra("secondary") == "none" {
        ItemAdornmentValue::None
    } else {
        ItemAdornmentValue::Auto
    };
    let wrap_style = if compact {
        "width:100%;min-width:0"
    } else {
        "display:grid;gap:var(--s-2);width:100%;max-width:440px;min-width:0"
    };

    rsx! {
        div { style: wrap_style,
            MultiSelect {
                label: "Workspaces",
                name: "workspaces",
                presentation,
                appearance,
                radius,
                adornment,
                options: multi_select_options(),
                value: Some(selected()),
                on_value_change: move |next| selected.set(next),
                description: if compact { None } else { Some("Archive is locked; active choices stay synced across views.".to_string()) },
            }
            if !compact {
                p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    "{selected().len()} selected"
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
        "let mut selected = use_signal(|| vec![\"writing\".to_string(), \"research\".to_string()]);\nlet options = vec![\n    MultiSelectOption::new(\"writing\", \"Writing\"),\n    MultiSelectOption::new(\"research\", \"Research\"),\n    MultiSelectOption::new(\"design\", \"Design\"),\n    MultiSelectOption::new(\"archive\", \"Archive\").disabled(true),\n];\n\nrsx! {\n    MultiSelect {\n        label: \"Workspaces\",\n",
    );
    push_opt_prop(&mut out, "        ", "presentation", presentation);
    push_opt_prop(&mut out, "        ", "appearance", app);
    push_opt_prop(&mut out, "        ", "radius", rad);
    if config.extra("secondary") == "none" {
        out.push_str("        adornment: ItemAdornmentValue::None,\n");
    }
    out.push_str(
        "        options,\n        value: Some(selected()),\n        on_value_change: move |next| selected.set(next),\n    }\n}",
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
    let mut selected = use_signal(|| 1isize);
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
    let active_label = items
        .get(usize::try_from(selected()).unwrap_or(0))
        .map(|item| item.label.as_str())
        .unwrap_or("None");

    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;min-width:0",
            OptionWheel {
                items: items.clone(),
                presentation,
                side,
                selected_index: Some(selected()),
                on_selection_change: move |next| selected.set(next as isize),
            }
            if !compact {
                p { style: "margin:0;text-align:center;font-size:var(--fs-meta);color:var(--v-text-2)",
                    "Selected direction: {active_label}"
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
