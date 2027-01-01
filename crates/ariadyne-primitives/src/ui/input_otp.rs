//! Single-code input displayed as a sequence of visual character slots.
//!
//! Hand-ported from `input-otp` and upstream `registry/cojeev/ui/input-otp.tsx`.
//!
//! Omitted or renamed props:
//! - `render` is omitted in favour of `InputOTPGroup`, `InputOTPSlot` and `InputOTPSeparator`
//!   reading context inside `children`.
//! - `noScriptCSSFallback` and `nonce` are omitted: the fallback CSS is shipped in
//!   `input-otp.base.css`, and Dioxus never inserts a live `<style>` inside `<noscript>`. An empty
//!   `<noscript>` sibling is kept before the container to match upstream's sibling structure.
//! - `pattern` defaults to [`REGEXP_ONLY_DIGITS`]; pass `""` to accept any characters.

use crate::{
    attributes::{merge, style},
    motion::{FlowKind, FlowOptions, MorphCategory, use_flow_group, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Pattern allowing ASCII digits only (`0-9`).
pub const REGEXP_ONLY_DIGITS: &str = r"^\d+$";
/// Pattern allowing ASCII letters only (`a-z`, `A-Z`).
pub const REGEXP_ONLY_CHARS: &str = r"^[a-zA-Z]+$";
/// Pattern allowing ASCII letters and digits (`a-z`, `A-Z`, `0-9`).
pub const REGEXP_ONLY_DIGITS_AND_CHARS: &str = r"^[a-zA-Z0-9]+$";

/// Horizontal text alignment of the hidden native input overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OtpTextAlign {
    /// Align hidden text to the left edge.
    #[default]
    Left,
    /// Center hidden text across the container.
    Center,
    /// Align hidden text to the right edge.
    Right,
}

impl OtpTextAlign {
    fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// How [`InputOTP`] handles password-manager autofill icons overlapping the right edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PushPasswordManagerStrategy {
    /// Widen the input by 40px and clip the extra region when focused and space allows.
    #[default]
    IncreaseWidth,
    /// Do not widen the input for password-manager badges.
    None,
}

/// Derived state for a single character slot inside [`InputOTP`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OtpSlotState {
    /// Character currently occupying the slot, if any.
    pub ch: Option<char>,
    /// Placeholder character shown only while the whole input is empty.
    pub placeholder_char: Option<char>,
    /// Whether the slot is currently selected or focused for input.
    pub is_active: bool,
    /// Whether the slot should render a fake blinking caret.
    pub has_fake_caret: bool,
}

/// Context shared from [`InputOTP`] to [`InputOTPSlot`].
#[derive(Clone, Copy, PartialEq)]
struct OtpContext {
    value: Memo<String>,
    placeholder: ReadSignal<Option<String>>,
    is_focused: Signal<bool>,
    sel_start: Signal<Option<usize>>,
    sel_end: Signal<Option<usize>>,
}

/// Result of snapping a collapsed selection onto an OTP character slot.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SelectionSnap {
    start: Option<usize>,
    end: Option<usize>,
    direction: Option<&'static str>,
    changed: bool,
}

/// Returns whether `value` satisfies `pattern`. Empty values and empty patterns are accepted.
fn matches_pattern(value: &str, pattern: &str) -> bool {
    if value.is_empty() || pattern.is_empty() {
        return true;
    }
    match pattern {
        REGEXP_ONLY_DIGITS => value.bytes().all(|b| b.is_ascii_digit()),
        REGEXP_ONLY_CHARS => value.bytes().all(|b| b.is_ascii_alphabetic()),
        REGEXP_ONLY_DIGITS_AND_CHARS => value.bytes().all(|b| b.is_ascii_alphanumeric()),
        #[cfg(target_arch = "wasm32")]
        custom => js_sys::RegExp::new(custom, "").test(value),
        #[cfg(not(target_arch = "wasm32"))]
        _ => true,
    }
}

/// Truncates `value` to at most `max_length` Unicode scalar values.
fn truncate_value(value: &str, max_length: usize) -> String {
    value.chars().take(max_length).collect()
}

/// Replaces the character range `sel_start..sel_end` with `pasted`, capped to `max_length`.
#[cfg(any(target_arch = "wasm32", test))]
fn apply_paste(
    current: &str,
    pasted: &str,
    sel_start: usize,
    sel_end: usize,
    max_length: usize,
) -> String {
    let chars: Vec<char> = current.chars().collect();
    let len = chars.len();
    let start = sel_start.min(len);
    let end = sel_end.min(len).max(start);
    let mut out = String::with_capacity(current.len() + pasted.len());
    out.extend(&chars[..start]);
    out.push_str(pasted);
    out.extend(&chars[end..]);
    truncate_value(&out, max_length)
}

/// Computes the display state for a single slot matching upstream `input-otp`.
fn compute_slot(
    value: &str,
    placeholder: Option<&str>,
    index: usize,
    is_focused: bool,
    sel_start: Option<usize>,
    sel_end: Option<usize>,
) -> OtpSlotState {
    let is_active = is_focused
        && sel_start
            .zip(sel_end)
            .is_some_and(|(s, e)| (s == e && index == s) || (index >= s && index < e));
    let ch = value.chars().nth(index);
    let placeholder_char = if value.is_empty() {
        placeholder.and_then(|p| p.chars().nth(index))
    } else {
        None
    };
    OtpSlotState {
        ch,
        placeholder_char,
        is_active,
        has_fake_caret: is_active && ch.is_none(),
    }
}

/// Computes the per-slot display state matching upstream `input-otp`.
#[cfg(test)]
fn compute_slots(
    value: &str,
    placeholder: Option<&str>,
    max_length: usize,
    is_focused: bool,
    sel_start: Option<usize>,
    sel_end: Option<usize>,
) -> Vec<OtpSlotState> {
    (0..max_length)
        .map(|index| compute_slot(value, placeholder, index, is_focused, sel_start, sel_end))
        .collect()
}

/// Initial selection range applied when the input gains focus.
fn focus_selection_range(value_len: usize, max_length: usize) -> (usize, usize) {
    (value_len.min(max_length.saturating_sub(1)), value_len)
}

/// Returns whether a value update transitioned from incomplete to complete.
fn did_complete(prev: Option<&str>, next: &str, max_length: usize) -> bool {
    max_length > 0
        && prev.is_some_and(|p| {
            p != next && p.chars().count() < max_length && next.chars().count() == max_length
        })
}

/// Snaps a collapsed caret on a filled character into the `[i, i + 1]` selection range.
#[cfg(any(target_arch = "wasm32", test))]
fn snap_selection(
    value_len: usize,
    max_length: usize,
    sel_start: Option<usize>,
    sel_end: Option<usize>,
    sel_dir: Option<&str>,
    prev_start: Option<usize>,
    prev_end: Option<usize>,
) -> SelectionSnap {
    let mut new_start: Option<usize> = None;
    let mut new_end: Option<usize> = None;
    let mut new_dir: Option<&'static str> = None;

    if value_len != 0
        && let (Some(s), Some(e)) = (sel_start, sel_end)
    {
        let is_single = s == e;
        let is_at_open_end = s == value_len && value_len < max_length;
        if is_single && !is_at_open_end {
            if s == 0 {
                new_start = Some(0);
                new_end = Some(1);
                new_dir = Some("forward");
            } else if s == max_length && max_length > 0 {
                new_start = Some(s - 1);
                new_end = Some(s);
                new_dir = Some("backward");
            } else if max_length > 1 && value_len > 1 {
                let mut offset: isize = 0;
                if let (Some(ps), Some(pe)) = (prev_start, prev_end) {
                    let dir = if s < pe { "backward" } else { "forward" };
                    new_dir = Some(dir);
                    let was_single = ps == pe && ps < max_length;
                    if dir == "backward" && !was_single {
                        offset = -1;
                    }
                }
                let start = (s as isize + offset).max(0) as usize;
                new_start = Some(start);
                new_end = Some(start + 1);
            }
        }
    }

    let changed = match (new_start, new_end) {
        (Some(s), Some(e)) => s != e,
        _ => false,
    };
    let direction = new_dir.or(match sel_dir {
        Some("forward") => Some("forward"),
        Some("backward") => Some("backward"),
        Some("none") => Some("none"),
        _ => None,
    });
    SelectionSnap {
        start: new_start.or(sel_start),
        end: new_end.or(sel_end),
        direction,
        changed,
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use crate::motion::browser::{dom, timer};
    use std::{
        cell::{Cell, RefCell},
        rc::{Rc, Weak},
    };
    use wasm_bindgen::JsCast;
    use web_sys::{Element, Event, HtmlElement, HtmlInputElement};

    const PWM_BADGE_SPACE_WIDTH: f64 = 40.0;
    const PWM_BADGE_MARGIN_RIGHT: f64 = 18.0;
    const PWM_BADGE_SELECTORS: &str = r#"[data-lastpass-icon-root],com-1password-button,[data-dashlanecreated],[style$="2147483647 !important;"]"#;

    /// Returns horizontal space between `container`'s right edge and its nearest clipped ancestor.
    fn right_space(container: &HtmlElement) -> f64 {
        let right = container.get_bounding_client_rect().right();
        let mut cursor: Option<Element> = Some(container.clone().unchecked_into());
        while let Some(el) = cursor {
            let overflow_x = dom::window()
                .and_then(|w| w.get_computed_style(&el).ok().flatten())
                .and_then(|s| s.get_property_value("overflow-x").ok())
                .unwrap_or_default();
            if overflow_x != "visible" {
                let rect = el.get_bounding_client_rect();
                return rect.left() + f64::from(el.client_left()) + f64::from(el.client_width())
                    - right;
            }
            cursor = el.parent_element();
        }
        dom::document()
            .and_then(|d| d.document_element())
            .map_or(0.0, |root| f64::from(root.client_width()) - right)
    }

    pub(crate) fn is_ios() -> bool {
        dom::window()
            .and_then(|w| js_sys::Reflect::get(&w, &"CSS".into()).ok())
            .and_then(|css| {
                let supports = js_sys::Reflect::get(&css, &"supports".into()).ok()?;
                let func = supports.dyn_into::<js_sys::Function>().ok()?;
                func.call2(&css, &"-webkit-touch-callout".into(), &"none".into())
                    .ok()
                    .and_then(|v| v.as_bool())
            })
            .unwrap_or(false)
    }

    pub(crate) fn read_selection(
        input: &HtmlInputElement,
    ) -> (Option<usize>, Option<usize>, Option<String>) {
        let start = input.selection_start().ok().flatten().map(|n| n as usize);
        let end = input.selection_end().ok().flatten().map(|n| n as usize);
        let dir = input.selection_direction().ok().flatten();
        (start, end, dir)
    }

    pub(crate) fn set_selection(
        input: &HtmlInputElement,
        start: usize,
        end: usize,
        dir: Option<&str>,
    ) {
        let (s, e) = (start as u32, end as u32);
        let _ = match dir {
            Some(d) => input.set_selection_range_with_direction(s, e, d),
            None => input.set_selection_range(s, e),
        };
    }

    pub(crate) fn dispatch_selectionchange() {
        if let (Some(doc), Ok(ev)) = (dom::document(), Event::new("selectionchange")) {
            let _ = doc.dispatch_event(&ev);
        }
    }

    pub(crate) fn read_paste_text(event: &Event) -> Option<String> {
        let clip = event.dyn_ref::<web_sys::ClipboardEvent>()?;
        clip.clipboard_data()?.get_data("text/plain").ok()
    }

    /// Owns `selectionchange`, `ResizeObserver`, and PWM badge detection timers.
    pub(crate) struct OtpDriver {
        _listener: Option<dom::Listener>,
        _resizes: Option<dom::Resizes>,
        _pwm_timers: RefCell<Vec<timer::Timer>>,
        _space_timer: Rc<RefCell<Option<timer::Timer>>>,
        _sync_timers: RefCell<Vec<timer::Timer>>,
        container: HtmlElement,
        input: HtmlInputElement,
        prev_sel: Rc<RefCell<(Option<usize>, Option<usize>)>>,
        pwm_done: Rc<Cell<bool>>,
        on_selection: Callback<(Option<usize>, Option<usize>)>,
        on_focus: Callback<bool>,
        on_pwm_badge: Callback<bool>,
        on_pwm_space: Callback<bool>,
    }

    impl OtpDriver {
        pub(crate) fn mount(
            container: HtmlElement,
            input: HtmlInputElement,
            strategy: PushPasswordManagerStrategy,
            on_selection: Callback<(Option<usize>, Option<usize>)>,
            on_focus: Callback<bool>,
            on_pwm_badge: Callback<bool>,
            on_pwm_space: Callback<bool>,
        ) -> Self {
            let prev_sel = {
                let (s, e, _) = read_selection(&input);
                Rc::new(RefCell::new((s, e)))
            };
            let pwm_done = Rc::new(Cell::new(false));
            let space_timer: Rc<RefCell<Option<timer::Timer>>> = Rc::new(RefCell::new(None));

            let sync_selection = {
                let input = input.clone();
                let prev_sel = prev_sel.clone();
                move || {
                    let Some(doc) = dom::document() else { return };
                    let active = doc.active_element();
                    let is_active = active
                        .as_ref()
                        .is_some_and(|el| el.is_same_node(Some(input.as_ref())));
                    if !is_active {
                        on_selection.call((None, None));
                        return;
                    }
                    let (s, e, dir) = read_selection(&input);
                    let max_len = input.max_length().max(0) as usize;
                    let val_len = input.value().chars().count();
                    let (ps, pe) = *prev_sel.borrow();
                    let snap = snap_selection(val_len, max_len, s, e, dir.as_deref(), ps, pe);
                    if snap.changed
                        && let (Some(ns), Some(ne)) = (snap.start, snap.end)
                    {
                        set_selection(&input, ns, ne, snap.direction);
                    }
                    *prev_sel.borrow_mut() = (snap.start, snap.end);
                    on_selection.call((snap.start, snap.end));
                }
            };

            let listener = dom::document().map(|doc| {
                let run = sync_selection.clone();
                dom::capture(&doc, "selectionchange", move |_: Event| run())
            });
            sync_selection();

            if let Some(doc) = dom::document()
                && doc
                    .active_element()
                    .is_some_and(|el| el.is_same_node(Some(input.as_ref())))
            {
                on_focus.call(true);
            }

            let update_height = {
                let container = container.clone();
                let input = input.clone();
                move || {
                    let _ = container
                        .style()
                        .set_property("--root-height", &format!("{}px", input.client_height()));
                }
            };
            update_height();
            let resizes = dom::Resizes::new(move |_| update_height());
            if let Some(r) = &resizes {
                r.observe(&input);
            }

            if strategy != PushPasswordManagerStrategy::None {
                let check_space = {
                    let container = container.clone();
                    move || {
                        on_pwm_space.call(right_space(&container) >= PWM_BADGE_SPACE_WIDTH);
                    }
                };
                check_space();
                schedule_space_poll(space_timer.clone(), Rc::new(check_space));
            }

            Self {
                _listener: listener,
                _resizes: resizes,
                _pwm_timers: RefCell::new(Vec::new()),
                _space_timer: space_timer,
                _sync_timers: RefCell::new(Vec::new()),
                container,
                input,
                prev_sel,
                pwm_done,
                on_selection,
                on_focus,
                on_pwm_badge,
                on_pwm_space,
            }
        }

        pub(crate) fn schedule_sync(&self) {
            let mut timers = self._sync_timers.borrow_mut();
            timers.clear();
            for delay in [0.0, 10.0, 50.0] {
                let input = self.input.clone();
                let prev_sel = self.prev_sel.clone();
                let on_selection = self.on_selection;
                timers.push(timer::after(delay, move || {
                    let (s, e, _) = read_selection(&input);
                    if s.is_some() && e.is_some() {
                        *prev_sel.borrow_mut() = (s, e);
                        on_selection.call((s, e));
                    }
                }));
            }
        }

        pub(crate) fn check_pwm(&self, strategy: PushPasswordManagerStrategy, is_focused: bool) {
            let mut timers = self._pwm_timers.borrow_mut();
            timers.clear();
            let active = dom::document()
                .and_then(|d| d.active_element())
                .is_some_and(|el| el.is_same_node(Some(self.input.as_ref())));
            if strategy == PushPasswordManagerStrategy::None || !(is_focused || active) {
                return;
            }
            let probe = {
                let container = self.container.clone();
                let pwm_done = self.pwm_done.clone();
                let on_pwm_badge = self.on_pwm_badge;
                let on_pwm_space = self.on_pwm_space;
                Rc::new(move || {
                    if pwm_done.get() {
                        return;
                    }
                    let Some(doc) = dom::document() else { return };
                    let rect = container.get_bounding_client_rect();
                    let x =
                        rect.left() + f64::from(container.offset_width()) - PWM_BADGE_MARGIN_RIGHT;
                    let y = rect.top() + f64::from(container.offset_height()) / 2.0;
                    let has_selector = doc
                        .query_selector_all(PWM_BADGE_SELECTORS)
                        .is_ok_and(|list| list.length() > 0);
                    let covered = doc
                        .element_from_point(x as f32, y as f32)
                        .is_none_or(|el| !el.is_same_node(Some(container.as_ref())));
                    if has_selector || covered {
                        on_pwm_space.call(right_space(&container) >= PWM_BADGE_SPACE_WIDTH);
                        on_pwm_badge.call(true);
                        pwm_done.set(true);
                    }
                })
            };
            for delay in [0.0, 2000.0, 5000.0] {
                let probe = probe.clone();
                timers.push(timer::after(delay, move || probe()));
            }
            let pwm_done = self.pwm_done.clone();
            timers.push(timer::after(6000.0, move || pwm_done.set(true)));
        }

        pub(crate) fn on_focus_dom(&self, max_length: usize) {
            let val_len = self.input.value().chars().count();
            let (s, e) = focus_selection_range(val_len, max_length);
            set_selection(&self.input, s, e, None);
            *self.prev_sel.borrow_mut() = (Some(s), Some(e));
            self.on_selection.call((Some(s), Some(e)));
            self.on_focus.call(true);
        }

        pub(crate) fn input_element(&self) -> &HtmlInputElement {
            &self.input
        }

        pub(crate) fn set_prev_selection(&self, s: Option<usize>, e: Option<usize>) {
            *self.prev_sel.borrow_mut() = (s, e);
        }
    }

    fn schedule_space_poll(slot: Rc<RefCell<Option<timer::Timer>>>, check: Rc<dyn Fn()>) {
        let weak: Weak<RefCell<Option<timer::Timer>>> = Rc::downgrade(&slot);
        let timer = timer::after(1000.0, move || {
            check();
            if let Some(slot) = weak.upgrade() {
                schedule_space_poll(slot, check);
            }
        });
        *slot.borrow_mut() = Some(timer);
    }
}

/// Captures a fixed-length code through one hidden input layered over visual slots.
#[component]
pub fn InputOTP(
    /// Controlled code string.
    #[props(default, into)]
    value: crate::Controlled<String>,
    /// Initial code string when uncontrolled.
    #[props(default, into)]
    default_value: String,
    /// Called whenever the accepted code value changes.
    #[props(default)]
    on_value_change: Callback<String>,
    /// Called when the code length transitions to `max_length`.
    on_complete: Option<Callback<String>>,
    /// Total number of character slots.
    max_length: usize,
    /// Disables interaction and switches container cursor to default.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// ID of an external form to associate with.
    #[props(default, into)]
    form: Option<String>,
    /// Alignment of the invisible input text.
    #[props(default)]
    text_align: OtpTextAlign,
    /// Validation regex source applied to non-empty values (`""` disables validation).
    #[props(into, default = REGEXP_ONLY_DIGITS.to_string())]
    pattern: String,
    /// Native `inputmode` hint for virtual keyboards.
    #[props(into, default = "numeric".to_string())]
    input_mode: String,
    /// Placeholder characters distributed across slots while empty, and exposed as `aria-placeholder`.
    placeholder: ReadSignal<Option<String>>,
    /// Extra class names appended to the outer container.
    #[props(into)]
    container_class: Option<String>,
    /// Whether to widen the hidden input when password-manager badges may overlap it.
    #[props(default)]
    push_password_manager_strategy: PushPasswordManagerStrategy,
    /// Optional transform applied to clipboard text before validation and insertion.
    paste_transformer: Option<Callback<String, String>>,
    /// Enables native spellchecking when `true`.
    #[props(default)]
    spell_check: bool,
    /// Native `autocomplete` hint (defaults to `"one-time-code"`).
    #[props(into, default = "one-time-code".to_string())]
    autocomplete: String,
    /// Additional attributes forwarded to the underlying `<input>`.
    #[props(extends = GlobalAttributes, extends = input)]
    attributes: Vec<Attribute>,
    /// Usually one or more [`InputOTPGroup`] and [`InputOTPSeparator`] elements.
    children: Element,
) -> Element {
    let (controlled, set_controlled, reset) =
        crate::controlled::use_controlled_resettable(value, default_value, on_value_change);
    let mut is_focused = use_signal(|| false);
    let mut sel_start = use_signal(|| None::<usize>);
    let mut sel_end = use_signal(|| None::<usize>);
    let mut prev_value = use_hook(|| CopyValue::new(None::<String>));
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut has_pwm_badge = use_signal(|| false);
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut has_pwm_space = use_signal(|| false);

    #[cfg(target_arch = "wasm32")]
    let mut container_el = use_signal(|| None::<web_sys::HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut driver = use_hook(|| CopyValue::new(None::<std::rc::Rc<browser::OtpDriver>>));

    let mut host = use_signal(|| None);
    let mount_input = crate::motion::use_behaviour(move |el| host.set(Some(el)));
    crate::form::use_form_reset(host.into(), form.clone(), reset);
    let current = controlled();
    let placeholder_value = placeholder();
    use_context_provider(|| OtpContext {
        value: controlled,
        placeholder,
        is_focused,
        sel_start,
        sel_end,
    });

    // Fire `on_complete` only when length transitions from `< max_length` to `max_length`.
    use_effect(move || {
        let next = controlled();
        let prev = prev_value.peek().clone();
        if did_complete(prev.as_deref(), &next, max_length)
            && let Some(on_complete) = on_complete
        {
            on_complete.call(next.clone());
        }
        if prev.as_deref() != Some(next.as_str()) {
            prev_value.set(Some(next));
        }
    });

    #[cfg(target_arch = "wasm32")]
    {
        let on_selection = use_callback(move |(s, e): (Option<usize>, Option<usize>)| {
            if *sel_start.peek() != s {
                sel_start.set(s);
            }
            if *sel_end.peek() != e {
                sel_end.set(e);
            }
        });
        let on_focus_cb = use_callback(move |focused: bool| {
            if *is_focused.peek() != focused {
                is_focused.set(focused);
            }
        });
        let on_pwm_badge = use_callback(move |badge: bool| {
            if *has_pwm_badge.peek() != badge {
                has_pwm_badge.set(badge);
            }
        });
        let on_pwm_space = use_callback(move |space: bool| {
            if *has_pwm_space.peek() != space {
                has_pwm_space.set(space);
            }
        });

        use_effect(move || {
            use wasm_bindgen::JsCast;
            let (Some(container), Some(input)) = (
                container_el(),
                host().and_then(|el| el.dyn_into::<web_sys::HtmlInputElement>().ok()),
            ) else {
                driver.set(None);
                return;
            };
            let current_val = controlled.peek().clone();
            let dom_val = input.value();
            if dom_val != current_val {
                set_controlled.call(dom_val);
            }
            let _ = input.set_attribute("value", &current_val);
            let mounted = std::rc::Rc::new(browser::OtpDriver::mount(
                container,
                input,
                push_password_manager_strategy,
                on_selection,
                on_focus_cb,
                on_pwm_badge,
                on_pwm_space,
            ));
            driver.set(Some(mounted));
        });

        use_effect(move || {
            let val = controlled();
            let focused = is_focused();
            if let Some(d) = driver.peek().clone() {
                let _ = d.input_element().set_attribute("value", &val);
                d.schedule_sync();
                d.check_pwm(push_password_manager_strategy, focused);
            }
        });
    }

    let will_push_pwm = push_password_manager_strategy
        == PushPasswordManagerStrategy::IncreaseWidth
        && has_pwm_badge()
        && has_pwm_space();

    let container_classes = match &container_class {
        Some(extra) if !extra.is_empty() => format!("v-otp {extra}"),
        _ => "v-otp".to_string(),
    };
    let cursor = if disabled() { "default" } else { "text" };
    let container_style = format!(
        "position:relative;cursor:{cursor};user-select:none;-webkit-user-select:none;pointer-events:none;"
    );

    let mut input_base = attributes!(input {
        autocomplete: autocomplete.clone(),
        "data-slot": "input-otp",
        "data-part": "root",
        "data-otp": "",
        "data-input-otp": "true",
        "data-input-otp-placeholder-shown": current.is_empty().then_some("true"),
        "data-input-otp-mss": sel_start().map(|v| v.to_string()),
        "data-input-otp-mse": sel_end().map(|v| v.to_string()),
        inputmode: input_mode.clone(),
        pattern: (!pattern.is_empty()).then_some(pattern.clone()),
        "aria-placeholder": placeholder_value,
        maxlength: max_length.to_string(),
        value: current.clone(),
        spellcheck: if spell_check { "true" } else { "false" },
        disabled: disabled(),
        form: form,
        style: "position:absolute;inset:0;height:100%;display:flex;opacity:1;color:transparent;pointer-events:all;background:transparent;caret-color:transparent;border:0 solid transparent;outline:0 solid transparent;box-shadow:none;line-height:1;letter-spacing:-.5em;font-size:var(--root-height, 16px);font-family:monospace;font-variant-numeric:tabular-nums;",
        onmounted: mount_input,
        oninput: {
            let pattern = pattern.clone();
            move |event: FormEvent| {
                if *disabled.peek() || super::event_helpers::is_form_default_prevented(&event) { return; }
                let raw = event.value();
                let next = truncate_value(&raw, max_length);
                let prev = controlled.peek().clone();
                if !matches_pattern(&next, &pattern) {
                    event.prevent_default();
                    #[cfg(target_arch = "wasm32")]
                    if let Some(d) = driver.peek().clone() {
                        let input = d.input_element();
                        input.set_value(&prev);
                        if let (Some(s), Some(e)) = (*sel_start.peek(), *sel_end.peek()) {
                            browser::set_selection(input, s, e, None);
                        }
                    }
                    return;
                }
                #[cfg(target_arch = "wasm32")]
                if raw != next
                    && let Some(d) = driver.peek().clone()
                {
                    d.input_element().set_value(&next);
                }
                #[cfg(target_arch = "wasm32")]
                let shortened = next.chars().count() < prev.chars().count();
                #[cfg(not(target_arch = "wasm32"))]
                let _ = prev;
                set_controlled.call(next);
                #[cfg(target_arch = "wasm32")]
                if shortened {
                    browser::dispatch_selectionchange();
                }
            }
        },
        onfocus: move |_| {
            #[cfg(target_arch = "wasm32")]
            if let Some(d) = driver.peek().clone() {
                d.on_focus_dom(max_length);
                return;
            }
            let len = controlled.peek().chars().count();
            let (s, e) = focus_selection_range(len, max_length);
            sel_start.set(Some(s));
            sel_end.set(Some(e));
            is_focused.set(true);
        },
        onblur: move |_| {
            is_focused.set(false);
        },
        onpaste: {
            let pattern = pattern.clone();
            move |_event: ClipboardEvent| {
                if *disabled.peek() { return; }
                #[cfg(target_arch = "wasm32")]
                {
                    if paste_transformer.is_none() && !browser::is_ios() {
                        return;
                    }
                    let data = _event.data();
                    let Some(web_ev) = data.downcast::<web_sys::Event>() else {
                        return;
                    };
                    let Some(text) = browser::read_paste_text(web_ev) else {
                        return;
                    };
                    let Some(d) = driver.peek().clone() else {
                        return;
                    };
                    let transformed = match paste_transformer {
                        Some(cb) => cb.call(text),
                        None => text,
                    };
                    _event.prevent_default();
                    let input = d.input_element();
                    let (s, e, _) = browser::read_selection(input);
                    let cur = controlled.peek().clone();
                    let next = apply_paste(
                        &cur,
                        &transformed,
                        s.unwrap_or(0),
                        e.unwrap_or(0),
                        max_length,
                    );
                    if !matches_pattern(&next, &pattern) {
                        return;
                    }
                    input.set_value(&next);
                    let (ns, ne) = focus_selection_range(next.chars().count(), max_length);
                    set_controlled.call(next);
                    browser::set_selection(input, ns, ne, None);
                    d.set_prev_selection(Some(ns), Some(ne));
                    sel_start.set(Some(ns));
                    sel_end.set(Some(ne));
                }
                #[cfg(not(target_arch = "wasm32"))]
                let _ = (&pattern, &paste_transformer);
            }
        },
    });
    input_base.push(style(
        "width",
        if will_push_pwm {
            "calc(100% + 40px)"
        } else {
            "100%"
        },
    ));
    if will_push_pwm {
        input_base.push(style("clip-path", "inset(0 40px 0 0)"));
    }
    input_base.push(style("text-align", text_align.as_str()));

    rsx! {
        // Keep the sibling slot React occupies for `<noscript>` without injecting a live `<style>`.
        noscript {}
        div {
            "data-input-otp-container": "true",
            translate: "no",
            class: "{container_classes}",
            style: "{container_style}",
            onmounted: move |_event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                {
                    use wasm_bindgen::JsCast;
                    container_el.set(
                        _event
                            .data()
                            .downcast::<web_sys::Element>()
                            .and_then(|el| el.clone().dyn_into::<web_sys::HtmlElement>().ok()),
                    );
                }
            },
            {children}
            div { style: "position:absolute;inset:0;pointer-events:none;",
                input { ..merge(vec![input_base, attributes]) }
            }
        }
    }
}

/// Visual grouping container for a run of [`InputOTPSlot`] elements with travelling fill motion.
#[component]
pub fn InputOTPGroup(
    /// Additional attributes forwarded to the group `<div>`.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
    /// Usually a contiguous sequence of [`InputOTPSlot`] elements.
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Inputs);
    let flow = use_flow_group(FlowOptions {
        kind: Some(FlowKind::Fill),
        items: Some(r#"[data-slot="input-otp-slot"]"#),
        active: Some(r#"[data-state="active"]"#),
    });
    let base = attributes!(div {
        class: "v-otp",
        "data-slot": "input-otp-group",
        "data-flow-fields": "auto",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            flow.call(event);
        },
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Single visual character box reading its state from the nearest [`InputOTP`].
#[component]
pub fn InputOTPSlot(
    /// Zero-based position inside the code value.
    index: usize,
    /// Additional attributes forwarded to the slot `<div>`.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_context::<OtpContext>();
    let val = ctx.value.read();
    let ph = ctx.placeholder.read();
    let slot = compute_slot(
        &val,
        ph.as_deref(),
        index,
        *ctx.is_focused.read(),
        *ctx.sel_start.read(),
        *ctx.sel_end.read(),
    );
    let base = attributes!(div {
        "data-slot": "input-otp-slot",
        "data-part": "item",
        "data-active": slot.is_active.then_some("true"),
        "data-state": if slot.is_active { "active" } else { "inactive" },
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            if let Some(ch) = slot.ch {
                "{ch}"
            }
            if slot.has_fake_caret {
                span { "aria-hidden": "true" }
            }
        }
    }
}

/// Visual separator placed between [`InputOTPGroup`] runs.
#[component]
pub fn InputOTPSeparator(
    /// Additional attributes forwarded to the separator `<div>`.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
    /// Optional custom glyph; defaults to U+2212 (`−`).
    children: Option<Element>,
) -> Element {
    let base = attributes!(div {
        "data-slot": "input-otp-separator",
        role: "separator",
    });
    let content = children.unwrap_or_else(|| rsx! { "\u{2212}" });
    rsx! {
        div { ..merge(vec![base, attributes]), {content} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_matching_accepts_expected_characters() {
        assert!(matches_pattern("", REGEXP_ONLY_DIGITS));
        assert!(matches_pattern("0123456789", REGEXP_ONLY_DIGITS));
        assert!(!matches_pattern("12a", REGEXP_ONLY_DIGITS));

        assert!(matches_pattern("abcXYZ", REGEXP_ONLY_CHARS));
        assert!(!matches_pattern("abc1", REGEXP_ONLY_CHARS));

        assert!(matches_pattern("a1Z9", REGEXP_ONLY_DIGITS_AND_CHARS));
        assert!(!matches_pattern("a1-9", REGEXP_ONLY_DIGITS_AND_CHARS));

        assert!(matches_pattern("anything!@#", ""));
    }

    #[test]
    fn truncate_and_paste_operate_on_chars() {
        assert_eq!(truncate_value("12345678", 6), "123456");
        assert_eq!(truncate_value("éàüö", 2), "éà");
        assert_eq!(apply_paste("1256", "34", 2, 2, 6), "123456");
        assert_eq!(apply_paste("123456", "99", 1, 3, 6), "199456");
        assert_eq!(apply_paste("1234", "56789", 4, 4, 6), "123456");
    }

    #[test]
    fn compute_slots_tracks_active_caret_and_placeholder() {
        let empty = compute_slots("", Some("0000"), 4, true, Some(0), Some(0));
        assert_eq!(empty.len(), 4);
        assert!(empty[0].is_active && empty[0].has_fake_caret);
        assert_eq!(empty[0].placeholder_char, Some('0'));
        assert!(!empty[1].is_active && !empty[1].has_fake_caret);

        let partial = compute_slots("12", Some("0000"), 4, true, Some(2), Some(2));
        assert_eq!(partial[0].ch, Some('1'));
        assert_eq!(partial[0].placeholder_char, None);
        assert!(partial[2].is_active && partial[2].has_fake_caret);

        let filled = compute_slots("1234", None, 4, true, Some(3), Some(4));
        assert!(filled[3].is_active);
        assert!(!filled[3].has_fake_caret);
        assert_eq!(filled[3].ch, Some('4'));

        let blurred = compute_slots("12", None, 4, false, Some(2), Some(2));
        assert!(blurred.iter().all(|s| !s.is_active && !s.has_fake_caret));
    }

    #[test]
    fn snap_selection_mirrors_upstream_range_rules() {
        // Collapsed at open end while incomplete stays collapsed.
        let open = snap_selection(2, 6, Some(2), Some(2), None, Some(1), Some(1));
        assert!(!open.changed);
        assert_eq!((open.start, open.end), (Some(2), Some(2)));

        // Collapsed at start of filled value snaps forward [0, 1].
        let start = snap_selection(3, 6, Some(0), Some(0), None, Some(1), Some(2));
        assert!(start.changed);
        assert_eq!(
            (start.start, start.end, start.direction),
            (Some(0), Some(1), Some("forward"))
        );

        // Collapsed at max_length snaps backward [max-1, max].
        let end = snap_selection(6, 6, Some(6), Some(6), None, Some(5), Some(6));
        assert!(end.changed);
        assert_eq!(
            (end.start, end.end, end.direction),
            (Some(5), Some(6), Some("backward"))
        );

        // Moving backward from a range snaps to the previous slot.
        let back = snap_selection(4, 6, Some(2), Some(2), None, Some(2), Some(3));
        assert!(back.changed);
        assert_eq!(
            (back.start, back.end, back.direction),
            (Some(1), Some(2), Some("backward"))
        );

        // Moving forward from a range snaps to the current slot.
        let fwd = snap_selection(4, 6, Some(2), Some(2), None, Some(1), Some(2));
        assert!(fwd.changed);
        assert_eq!(
            (fwd.start, fwd.end, fwd.direction),
            (Some(2), Some(3), Some("forward"))
        );
    }

    #[test]
    fn focus_and_completion_helpers() {
        assert_eq!(focus_selection_range(0, 6), (0, 0));
        assert_eq!(focus_selection_range(3, 6), (3, 3));
        assert_eq!(focus_selection_range(6, 6), (5, 6));
        assert_eq!(focus_selection_range(0, 0), (0, 0));

        assert!(did_complete(Some("12345"), "123456", 6));
        assert!(!did_complete(Some("123456"), "123456", 6));
        assert!(!did_complete(None, "123456", 6));
        assert!(!did_complete(Some("1234"), "12345", 6));
    }
}
