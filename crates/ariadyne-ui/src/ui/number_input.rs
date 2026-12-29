//! A formatted numeric stepper that leaves the native input, caret and selection visible while
//! editing.
//!
//! Exports [`NumberInput`] and [`NumberInputPresentation`]. Reuses formatting, stepping and
//! parsing helpers from `number_motion`, [`AnimatedNumber`], [`FieldAppearance`],
//! [`ControlRadius`], [`Button`], and [`Icon`].

use super::{
    AnimatedNumber, AnimatedNumberTreatment, Button, ButtonType, ButtonVariant, ControlRadius,
    FieldAppearance, Icon, IconSize, icons,
    number_motion::{
        NumberFormatOptions, NumberFormatter, number_input_text, parse_number_input, step_number,
    },
};
use crate::{attributes::merge, motion::use_behaviour};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::Cell, rc::Rc};

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{dom, timer};
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlInputElement;

const SCRUB_PX_PER_STEP: f64 = 8.0;
const SCRUB_MAX_STEPS_PER_MOVE: usize = 1000;
const SCRUB_TICK_COUNT: usize = 17;

/// Layout arrangement of a [`NumberInput`], independent from surface appearance, radius and
/// number animation treatment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberInputPresentation {
    /// Pill-shaped field flanked by circular decrease and increase buttons.
    #[default]
    Stepper,
    /// Larger numbered ticket with stacked increase and decrease buttons.
    Quantity,
    /// Editable readout with a dedicated horizontal drag ruler underneath.
    Scrub,
}

impl NumberInputPresentation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Stepper => "stepper",
            Self::Quantity => "quantity",
            Self::Scrub => "scrub",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ScrubGesture {
    start_x: f64,
    value: Option<f64>,
    steps: i64,
    moved: bool,
}

#[cfg(target_arch = "wasm32")]
struct InputMountGuard {
    _reset_listener: Option<dom::Listener>,
    _pending_reset: Rc<RefCell<Option<timer::Timer>>>,
    _lost_capture: Option<dom::Listener>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for InputMountGuard {
    fn drop(&mut self) {
        self._pending_reset.borrow_mut().take();
    }
}

fn finite_opt(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite())
}

fn same_number(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()),
        _ => false,
    }
}

fn clamp_to_bounds(value: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let lower = finite_opt(min).unwrap_or(f64::NEG_INFINITY);
    let upper = finite_opt(max).unwrap_or(f64::INFINITY);
    value.min(upper).max(lower)
}

fn raw_text(value: Option<f64>, locale: &str) -> String {
    value.map_or_else(String::new, |v| number_input_text(v, locale))
}

fn aria_number(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        format!("{value}")
    }
}

fn bool_attr(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn attr_is_true(attributes: &[Attribute], name: &str) -> bool {
    attributes
        .iter()
        .rev()
        .find(|attr| attr.name == name)
        .is_some_and(|attr| match &attr.value {
            AttributeValue::Bool(value) => *value,
            AttributeValue::Text(text) => text == "true" || (name == "disabled" && text.is_empty()),
            _ => false,
        })
}

fn attr_text(attributes: &[Attribute], name: &str) -> Option<String> {
    attributes
        .iter()
        .rev()
        .find(|attr| attr.name == name)
        .and_then(|attr| match &attr.value {
            AttributeValue::Text(text) => Some(text.clone()),
            _ => None,
        })
}

fn split_outer_inner(attributes: Vec<Attribute>) -> (Vec<Attribute>, Vec<Attribute>) {
    let mut outer = Vec::new();
    let mut inner = Vec::new();
    for attr in attributes {
        if attr.name == "class" || attr.name == "style" || attr.namespace == Some("style") {
            outer.push(attr);
        } else {
            inner.push(attr);
        }
    }
    (outer, inner)
}

fn compute_scrub_steps(client_x: f64, start_x: f64) -> i64 {
    ((client_x - start_x) / SCRUB_PX_PER_STEP).trunc() as i64
}

fn apply_scrub_delta(
    current: Option<f64>,
    delta: i64,
    step: f64,
    min: Option<f64>,
    max: Option<f64>,
) -> Option<f64> {
    let direction: i8 = if delta > 0 { 1 } else { -1 };
    let iterations = delta.unsigned_abs().min(SCRUB_MAX_STEPS_PER_MOVE as u64);
    let mut next = current;
    for _ in 0..iterations {
        let stepped = step_number(next, direction, step, min, max);
        if same_number(Some(stepped), next) {
            break;
        }
        next = Some(stepped);
    }
    next
}

#[cfg(target_arch = "wasm32")]
fn sync_input_dom(el: &Option<HtmlInputElement>, draft: &str, locale: &str) {
    if let Some(input) = el {
        if input.value() != draft {
            input.set_value(draft);
        }
        let parsed = parse_number_input(draft, locale);
        input.set_custom_validity(if parsed.is_none() {
            "Enter a number."
        } else {
            ""
        });
    }
}

#[cfg(target_arch = "wasm32")]
fn is_input_composing(event: &web_sys::Event) -> bool {
    js_sys::Reflect::get(event, &wasm_bindgen::JsValue::from_str("isComposing"))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
fn focus_input_el(el: &Option<HtmlInputElement>) {
    if let Some(input) = el {
        let _ = input.focus();
    }
}

#[cfg(target_arch = "wasm32")]
fn web_event_prevented(event: &web_sys::Event) -> bool {
    event.default_prevented()
}

/// A formatted numeric input with native editing, spinbutton keyboard stepping, and optional
/// horizontal scrub strip.
///
/// Caller `class` and `style` attributes apply to the outer `.v-number-input` container; all
/// remaining attributes (`id`, `name`, `aria-label`, `aria-describedby`, `aria-invalid`, etc.)
/// forward to the native `<input role="spinbutton">`.
#[component]
pub fn NumberInput(
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Surface treatment (`contour`, `editorial`, or `inset`).
    appearance: Option<FieldAppearance>,
    /// Controlled numeric value. Omit for uncontrolled state; pass `Some(None)` for an empty
    /// controlled field.
    #[props(default)]
    value: ReadSignal<Option<Option<f64>>>,
    /// Initial value when uncontrolled (`None` leaves the field empty).
    #[props(default)]
    default_value: Option<f64>,
    /// Called when user interaction or commit changes the finite numeric value (or clears it to
    /// `None`).
    on_value_change: Option<EventHandler<Option<f64>>>,
    /// Lower bound for stepping, clamping on commit, and `aria-valuemin`.
    min: Option<f64>,
    /// Upper bound for stepping, clamping on commit, and `aria-valuemax`.
    max: Option<f64>,
    /// Step size for buttons, arrow keys and scrubbing (defaults to `1.0`).
    #[props(default = 1.0)]
    step: f64,
    /// BCP 47 locale tag used for formatting and parsing (defaults to `"en-US"`).
    #[props(into, default = "en-US".to_string())]
    locale: String,
    /// Optional formatting rules matching `Intl.NumberFormatOptions`.
    #[props(default)]
    format: Option<NumberFormatOptions>,
    /// Animation mode for the formatted readout layer (defaults to `Roll`).
    #[props(default = AnimatedNumberTreatment::Roll)]
    treatment: AnimatedNumberTreatment,
    /// Optional animation duration in milliseconds forwarded to [`AnimatedNumber`].
    duration: Option<f64>,
    /// Accessible label for the decrease step button.
    #[props(into, default = "Decrease value".to_string())]
    decrement_label: String,
    /// Accessible label for the increase step button.
    #[props(into, default = "Increase value".to_string())]
    increment_label: String,
    /// Arrangement of the field, buttons and optional scrub strip.
    #[props(default)]
    presentation: NumberInputPresentation,
    /// Accessible label for the horizontal scrub strip when `presentation` is `Scrub`.
    #[props(into, default = "Drag to adjust value".to_string())]
    scrub_label: String,
    /// Disables the input, step buttons and scrub grip.
    #[props(default)]
    disabled: bool,
    /// Prevents edits while keeping the field readable and focusable.
    #[props(default)]
    readonly: bool,
    /// Placeholder shown when empty (defaults to `"—"`).
    #[props(into, default = "—".to_string())]
    placeholder: String,
    /// Called on every input edit before parsing/committing.
    oninput: Option<EventHandler<FormEvent>>,
    /// Called on the native `change` event.
    onchange: Option<EventHandler<FormEvent>>,
    /// Called when the native input gains focus.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Called when the native input loses focus.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Called on key press inside the native input.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Called when IME composition ends inside the native input.
    oncompositionend: Option<EventHandler<CompositionEvent>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let controlled_prop = value();
    let controlled = controlled_prop.is_some();
    let initial_finite = finite_opt(default_value);
    let mut internal = use_signal(|| initial_finite);
    let current = match controlled_prop {
        Some(v) => v,
        None => internal(),
    };
    let finite = finite_opt(current);

    let initial_draft = raw_text(finite, &locale);
    let mut draft = use_signal(move || initial_draft);
    let mut focused = use_signal(|| false);
    let mut invalid = use_signal(|| false);
    let mut scrubbing = use_signal(|| false);

    let mut previous = use_hook(|| CopyValue::new((finite, locale.clone())));
    let gesture = use_hook(|| Rc::new(Cell::new(None::<ScrubGesture>)));
    let suppress_click = use_hook(|| Rc::new(Cell::new(false)));

    #[cfg(target_arch = "wasm32")]
    let input_ref = use_signal(|| None::<HtmlInputElement>);
    #[cfg(target_arch = "wasm32")]
    let scrub_ref = use_signal(|| None::<web_sys::Element>);

    // Sync draft when controlled value or locale changes externally.
    {
        let (prev_val, prev_locale) = previous.read().clone();
        if !same_number(prev_val, finite) || prev_locale != locale {
            let current_draft = draft.peek().clone();
            let parsed_matches = matches!(
                parse_number_input(&current_draft, &locale),
                Some(parsed) if same_number(parsed, finite)
            );
            let locale_changed = prev_locale != locale;
            if !*focused.peek() || !parsed_matches || locale_changed {
                let next_draft = raw_text(finite, &locale);
                draft.set(next_draft);
                invalid.set(false);
            }
            previous.set((finite, locale.clone()));
        }
    }

    let draft_text = draft();
    let locale_for_effect = locale.clone();
    #[cfg(target_arch = "wasm32")]
    use_effect(use_reactive(
        (&draft_text, &locale_for_effect),
        move |(draft_text, locale)| {
            sync_input_dom(&input_ref(), &draft_text, &locale);
        },
    ));
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (&draft_text, &locale_for_effect);

    let (outer_attrs, inner_attrs) = split_outer_inner(attributes);
    let is_disabled = disabled || attr_is_true(&inner_attrs, "disabled");
    let is_readonly = readonly || attr_is_true(&inner_attrs, "readonly");
    let caller_invalid = attr_text(&inner_attrs, "aria-invalid");
    let caller_invalid_true = caller_invalid.as_deref() == Some("true");
    let aria_describedby = attr_text(&inner_attrs, "aria-describedby");
    let is_invalid = invalid() || caller_invalid_true;

    let options = format.clone().unwrap_or_default();
    let formatter = NumberFormatter::new(&locale, &options);
    let display_value = finite.filter(|_| !invalid());
    let fallback = if invalid() {
        draft_text.clone()
    } else {
        placeholder.clone()
    };
    let display_text = display_value.map_or_else(|| fallback.clone(), |v| formatter.format(v));
    let number_length = display_text.chars().count().max(1);

    let locale_for_step = locale.clone();
    let locale_for_commit = locale.clone();
    let locale_for_input = locale.clone();
    let locale_for_comp = locale.clone();
    let locale_for_blur = locale.clone();
    let locale_for_key = locale.clone();
    let locale_for_reset = locale.clone();
    let locale_for_scrub_down = locale.clone();
    let locale_for_scrub_move = locale.clone();

    let commit = use_callback(move |next: Option<f64>| {
        if !controlled {
            internal.set(next);
        }
        if !same_number(next, finite)
            && let Some(handler) = on_value_change
        {
            handler.call(next);
        }
    });

    let step_value = use_callback(move |direction: i8| {
        if is_disabled || is_readonly {
            return;
        }
        let Some(parsed) = parse_number_input(&draft.peek(), &locale_for_step) else {
            invalid.set(true);
            return;
        };
        let base = if *focused.peek() {
            parsed.or(finite)
        } else {
            finite
        };
        let next = step_number(base, direction, step, min, max);
        commit.call(Some(next));
        let next_draft = raw_text(
            if controlled { finite } else { Some(next) },
            &locale_for_commit,
        );
        draft.set(next_draft.clone());
        invalid.set(false);
        #[cfg(target_arch = "wasm32")]
        sync_input_dom(&input_ref.peek(), &next_draft, &locale_for_commit);
    });

    let mount_input = {
        #[cfg(target_arch = "wasm32")]
        let mut input_ref = input_ref;
        let locale_for_reset = locale_for_reset.clone();
        use_behaviour(move |el| {
            #[cfg(target_arch = "wasm32")]
            {
                let input = el.dyn_into::<HtmlInputElement>().ok();
                input_ref.set(input.clone());
                let pending_reset: Rc<RefCell<Option<timer::Timer>>> = Rc::new(RefCell::new(None));
                let reset_listener = if !controlled {
                    input.as_ref().and_then(|node| {
                        let form = node.form()?;
                        let pending_reset = Rc::clone(&pending_reset);
                        let locale = locale_for_reset.clone();
                        let input_ref = input_ref;
                        let mut internal = internal;
                        let mut draft = draft;
                        let mut invalid = invalid;
                        Some(dom::listen(&form, "reset", move |event: web_sys::Event| {
                            let pending_inner = Rc::downgrade(&pending_reset);
                            let locale = locale.clone();
                            let timer = timer::after(0.0, move || {
                                if let Some(slot) = pending_inner.upgrade() {
                                    *slot.borrow_mut() = None;
                                } else {
                                    return;
                                }
                                if event.default_prevented() {
                                    return;
                                }
                                let next = finite_opt(default_value);
                                let next_draft = raw_text(next, &locale);
                                let _ = internal.try_write().map(|mut v| *v = next);
                                let _ = draft.try_write().map(|mut v| *v = next_draft.clone());
                                let _ = invalid.try_write().map(|mut v| *v = false);
                                if let Ok(el) = input_ref.try_read() {
                                    sync_input_dom(&el, &next_draft, &locale);
                                }
                            });
                            *pending_reset.borrow_mut() = Some(timer);
                        }))
                    })
                } else {
                    None
                };
                if let Some(node) = &input {
                    sync_input_dom(&Some(node.clone()), &draft.peek(), &locale_for_reset);
                }
                InputMountGuard {
                    _reset_listener: reset_listener,
                    _pending_reset: pending_reset,
                    _lost_capture: None,
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (el, crate::motion::BROWSER, &locale_for_reset);
            }
        })
    };

    let gesture_down = Rc::clone(&gesture);
    let suppress_down = Rc::clone(&suppress_click);
    let gesture_move = Rc::clone(&gesture);
    let gesture_up = Rc::clone(&gesture);
    let suppress_up = Rc::clone(&suppress_click);
    let gesture_cancel = Rc::clone(&gesture);
    let suppress_cancel = Rc::clone(&suppress_click);
    let gesture_lost = Rc::clone(&gesture);
    let gesture_key = Rc::clone(&gesture);
    let suppress_key_click = Rc::clone(&suppress_click);

    let mount_scrub = {
        #[cfg(target_arch = "wasm32")]
        let mut scrub_ref = scrub_ref;
        use_behaviour(move |el| {
            #[cfg(target_arch = "wasm32")]
            {
                scrub_ref.set(Some(el.clone().into()));
                let gesture_lost = Rc::clone(&gesture_lost);
                let mut scrubbing = scrubbing;
                let listener = dom::listen(&el, "lostpointercapture", move |_: web_sys::Event| {
                    gesture_lost.set(None);
                    scrubbing.set(false);
                });
                InputMountGuard {
                    _reset_listener: None,
                    _pending_reset: Rc::new(RefCell::new(None)),
                    _lost_capture: Some(listener),
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (el, &gesture_lost);
            }
        })
    };

    let mut outer_base = attributes!(span {
        class: "v-number-input",
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-presentation": presentation.as_str(),
        "data-scrubbing": scrubbing().then_some("true"),
        "data-slot": "number-input",
        "data-focused": bool_attr(focused()),
        "data-disabled": bool_attr(is_disabled),
        "data-readonly": bool_attr(is_readonly),
        "data-invalid": bool_attr(is_invalid),
    });
    outer_base.extend(radius.map(ControlRadius::style));

    let decrease_disabled = is_disabled
        || is_readonly
        || finite.is_some_and(|v| finite_opt(min).is_some_and(|m| v <= m));
    let increase_disabled = is_disabled
        || is_readonly
        || finite.is_some_and(|v| finite_opt(max).is_some_and(|m| v >= m));

    let aria_invalid_value = if invalid() {
        Some("true".to_string())
    } else {
        caller_invalid.filter(|v| !v.is_empty() && v != "false")
    };

    let mut input_base = attributes!(input {
        class: "v-number-input__control",
        r#type: "text",
        inputmode: "decimal",
        role: "spinbutton",
        placeholder: placeholder.clone(),
        disabled: is_disabled,
        readonly: is_readonly,
        aria_valuenow: finite.map(aria_number),
        aria_valuemin: finite_opt(min).map(aria_number),
        aria_valuemax: finite_opt(max).map(aria_number),
        aria_invalid: aria_invalid_value,
        onmounted: mount_input,
        oninput: move |event: FormEvent| {
            if let Some(handler) = oninput {
                handler.call(event.clone());
            }
            #[cfg(target_arch = "wasm32")]
            let web_prevented = event
                .data()
                .downcast::<web_sys::Event>()
                .is_some_and(web_event_prevented);
            #[cfg(not(target_arch = "wasm32"))]
            let web_prevented = false;
            if !event.default_action_enabled() || web_prevented {
                return;
            }
            let text = event.value();
            draft.set(text.clone());
            let parsed = parse_number_input(&text, &locale_for_input);
            invalid.set(false);
            #[cfg(target_arch = "wasm32")]
            let composing = event
                .data()
                .downcast::<web_sys::Event>()
                .is_some_and(is_input_composing);
            #[cfg(not(target_arch = "wasm32"))]
            let composing = false;
            if let Some(next) = parsed
                && !composing
            {
                commit.call(next);
            }
        },
        oncompositionend: move |event: CompositionEvent| {
            if let Some(handler) = oncompositionend {
                handler.call(event.clone());
            }
            #[cfg(target_arch = "wasm32")]
            let web_prevented = event
                .data()
                .downcast::<web_sys::CompositionEvent>()
                .is_some_and(|e| e.default_prevented());
            #[cfg(not(target_arch = "wasm32"))]
            let web_prevented = false;
            if !event.default_action_enabled() || web_prevented {
                return;
            }
            #[cfg(target_arch = "wasm32")]
            let text = input_ref
                .peek()
                .as_ref()
                .map_or_else(|| draft.peek().clone(), HtmlInputElement::value);
            #[cfg(not(target_arch = "wasm32"))]
            let text = draft.peek().clone();
            draft.set(text.clone());
            if let Some(next) = parse_number_input(&text, &locale_for_comp) {
                commit.call(next);
            }
        },
        onfocus: move |event: FocusEvent| {
            focused.set(true);
            if let Some(handler) = onfocus {
                handler.call(event);
            }
        },
        onblur: move |event: FocusEvent| {
            focused.set(false);
            #[cfg(target_arch = "wasm32")]
            let text = input_ref
                .peek()
                .as_ref()
                .map_or_else(|| draft.peek().clone(), HtmlInputElement::value);
            #[cfg(not(target_arch = "wasm32"))]
            let text = draft.peek().clone();
            let parsed = parse_number_input(&text, &locale_for_blur);
            let next_draft = if let Some(value) = parsed {
                let next = value.map(|n| clamp_to_bounds(n, min, max));
                commit.call(next);
                raw_text(if controlled { finite } else { next }, &locale_for_blur)
            } else {
                text
            };
            invalid.set(parsed.is_none());
            draft.set(next_draft.clone());
            #[cfg(target_arch = "wasm32")]
            sync_input_dom(&input_ref.peek(), &next_draft, &locale_for_blur);
            if let Some(handler) = onblur {
                handler.call(event);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            let mods = event.modifiers();
            #[cfg(target_arch = "wasm32")]
            let web_prevented = event
                .data()
                .downcast::<web_sys::KeyboardEvent>()
                .is_some_and(|e| e.default_prevented());
            #[cfg(not(target_arch = "wasm32"))]
            let web_prevented = false;
            if !event.default_action_enabled()
                || web_prevented
                || is_disabled
                || is_readonly
                || event.is_composing()
                || mods.alt()
                || mods.ctrl()
                || mods.meta()
            {
                return;
            }
            match event.key() {
                Key::ArrowUp => {
                    event.prevent_default();
                    step_value.call(1);
                }
                Key::ArrowDown => {
                    event.prevent_default();
                    step_value.call(-1);
                }
                Key::Enter => {
                    let parsed = parse_number_input(&draft.peek(), &locale_for_key);
                    match parsed {
                        None => invalid.set(true),
                        Some(maybe_num) => {
                            let next = maybe_num.map(|n| clamp_to_bounds(n, min, max));
                            commit.call(next);
                            let next_draft =
                                raw_text(if controlled { finite } else { next }, &locale_for_key);
                            draft.set(next_draft.clone());
                            #[cfg(target_arch = "wasm32")]
                            sync_input_dom(&input_ref.peek(), &next_draft, &locale_for_key);
                        }
                    }
                }
                Key::Escape => {
                    let next_draft = raw_text(finite, &locale_for_key);
                    draft.set(next_draft.clone());
                    invalid.set(false);
                    #[cfg(target_arch = "wasm32")]
                    sync_input_dom(&input_ref.peek(), &next_draft, &locale_for_key);
                }
                _ => {}
            }
        },
    });
    if let Some(onchange) = onchange {
        input_base.extend(attributes!(input { onchange }));
    }
    #[cfg(target_arch = "wasm32")]
    input_base.extend(attributes!(input {
        initial_value: draft_text.clone(),
        value: draft_text.clone(),
    }));
    #[cfg(not(target_arch = "wasm32"))]
    input_base.push(Attribute::new("value", draft_text.clone(), None, false));

    let mut inner_filtered = inner_attrs;
    // Our aria-invalid merges invalid state with caller override above.
    inner_filtered.retain(|attr| attr.name != "aria-invalid");

    let scrub_button = (presentation == NumberInputPresentation::Scrub).then(|| {
        let scrub_attrs = attributes!(button {
            class: "v-number-input__scrub",
            "data-stable-hit": "",
            aria_label: scrub_label.clone(),
            aria_describedby: aria_describedby.clone(),
            onmounted: mount_scrub,
            onpointerdown: move |event: PointerEvent| {
                if is_disabled
                    || is_readonly
                    || parse_number_input(&draft.peek(), &locale_for_scrub_down).is_none()
                    || event.data().trigger_button() != Some(dioxus::html::input_data::MouseButton::Primary)
                    || !event.data().is_primary()
                {
                    return;
                }
                #[cfg(target_arch = "wasm32")]
                let client_x = if let Some(pe) = event.data().downcast::<web_sys::PointerEvent>() {
                    if let Some(target) = scrub_ref.peek().as_ref() {
                        let _ = target.set_pointer_capture(pe.pointer_id());
                    }
                    dom::position(pe).0
                } else {
                    event.data().client_coordinates().x
                };
                #[cfg(not(target_arch = "wasm32"))]
                let client_x = event.data().client_coordinates().x;
                suppress_down.set(false);
                gesture_down.set(Some(ScrubGesture {
                    start_x: client_x,
                    value: finite,
                    steps: 0,
                    moved: false,
                }));
                scrubbing.set(true);
            },
            onpointermove: move |event: PointerEvent| {
                let Some(mut drag) = gesture_move.get() else {
                    return;
                };
                if is_disabled || is_readonly {
                    return;
                }
                #[cfg(target_arch = "wasm32")]
                let client_x = event
                    .data()
                    .downcast::<web_sys::PointerEvent>()
                    .map_or_else(|| event.data().client_coordinates().x, |pe| dom::position(pe).0);
                #[cfg(not(target_arch = "wasm32"))]
                let client_x = event.data().client_coordinates().x;
                let steps = compute_scrub_steps(client_x, drag.start_x);
                let delta = steps - drag.steps;
                if delta == 0 {
                    return;
                }
                drag.moved = true;
                let next = apply_scrub_delta(drag.value, delta, step, min, max);
                drag.steps = steps;
                drag.value = next;
                gesture_move.set(Some(drag));
                commit.call(next);
                let next_draft =
                    raw_text(if controlled { finite } else { next }, &locale_for_scrub_move);
                draft.set(next_draft.clone());
                invalid.set(false);
                #[cfg(target_arch = "wasm32")]
                sync_input_dom(&input_ref.peek(), &next_draft, &locale_for_scrub_move);
            },
            onpointerup: move |event: PointerEvent| {
                suppress_up.set(gesture_up.get().is_some_and(|d| d.moved));
                gesture_up.set(None);
                scrubbing.set(false);
                #[cfg(target_arch = "wasm32")]
                if let Some(pe) = event.data().downcast::<web_sys::PointerEvent>()
                    && let Some(target) = scrub_ref.peek().as_ref()
                    && target.has_pointer_capture(pe.pointer_id())
                {
                    let _ = target.release_pointer_capture(pe.pointer_id());
                }
                #[cfg(not(target_arch = "wasm32"))]
                let _ = event;
            },
            onpointercancel: move |_| {
                gesture_cancel.set(None);
                suppress_cancel.set(true);
                scrubbing.set(false);
            },
            onkeydown: move |event: KeyboardEvent| {
                match event.key() {
                    Key::ArrowLeft => {
                        event.prevent_default();
                        step_value.call(-1);
                    }
                    Key::ArrowRight => {
                        event.prevent_default();
                        step_value.call(1);
                    }
                    Key::Escape => {
                        gesture_key.set(None);
                        scrubbing.set(false);
                        #[cfg(target_arch = "wasm32")]
                        focus_input_el(&input_ref.peek());
                    }
                    _ => {}
                }
            },
        });
        rsx! {
            Button {
                variant: ButtonVariant::Ghost,
                disabled: is_disabled || is_readonly,
                onclick: move |_| {
                    if suppress_key_click.get() {
                        suppress_key_click.set(false);
                    } else {
                        #[cfg(target_arch = "wasm32")]
                        focus_input_el(&input_ref.peek());
                    }
                },
                attributes: scrub_attrs,
                span { class: "v-number-input__ruler", aria_hidden: "true",
                    for index in 0..SCRUB_TICK_COUNT {
                        i { key: "{index}" }
                    }
                }
                span { class: "v-number-input__grip", aria_hidden: "true",
                    Icon { icon: icons::ARROW_LEFT, size: IconSize::Sm }
                    span { "Drag to adjust" }
                    Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                }
            }
        }
    });

    rsx! {
        span { ..merge(vec![outer_base, outer_attrs]),
            Button {
                variant: ButtonVariant::Ghost,
                r#type: ButtonType::Button,
                disabled: decrease_disabled,
                class: "v-number-input__step v-number-input__decrease",
                aria_label: decrement_label,
                "data-stable-hit": "",
                onclick: move |_| step_value.call(-1),
                Icon { icon: icons::MINUS, size: IconSize::Sm }
            }
            span { class: "v-number-input__field",
                input { ..merge(vec![input_base, inner_filtered]) }
                span {
                    class: "v-number-input__display",
                    aria_hidden: "true",
                    title: display_text,
                    style: "--number-length:{number_length}",
                    AnimatedNumber {
                        value: display_value.unwrap_or(f64::NAN),
                        fallback,
                        locale,
                        format,
                        treatment,
                        duration: duration.unwrap_or(500.0),
                    }
                }
            }
            Button {
                variant: ButtonVariant::Secondary,
                r#type: ButtonType::Button,
                disabled: increase_disabled,
                class: "v-number-input__step v-number-input__increase",
                aria_label: increment_label,
                "data-stable-hit": "",
                onclick: move |_| step_value.call(1),
                Icon { icon: icons::PLUS, size: IconSize::Sm }
            }
            {scrub_button}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrub_steps_truncate_toward_zero_every_eight_pixels() {
        assert_eq!(compute_scrub_steps(0.0, 0.0), 0);
        assert_eq!(compute_scrub_steps(7.9, 0.0), 0);
        assert_eq!(compute_scrub_steps(8.0, 0.0), 1);
        assert_eq!(compute_scrub_steps(24.0, 0.0), 3);
        assert_eq!(compute_scrub_steps(-7.9, 0.0), 0);
        assert_eq!(compute_scrub_steps(-8.0, 0.0), -1);
    }

    #[test]
    fn apply_scrub_delta_bounds_steps_and_stops_at_limits() {
        assert_eq!(
            apply_scrub_delta(Some(1.0), 3, 0.5, Some(0.0), Some(2.0)),
            Some(2.0)
        );
        assert_eq!(
            apply_scrub_delta(Some(1.0), -5, 0.5, Some(0.0), Some(2.0)),
            Some(0.0)
        );
        assert_eq!(
            apply_scrub_delta(Some(0.0), 5000, 1.0, Some(0.0), Some(10000.0)),
            Some(1000.0)
        );
    }
}
