//! Searchable multi-selection control with removable tokens, compact summary, and inline checklist
//! presentations.
//!
//! Exports [`MultiSelect`], [`MultiSelectOption`], and [`MultiSelectPresentation`]. Composes
//! [`Label`], [`Popover`], [`ScrollAreaList`], [`Input`], [`Checkbox`], [`ItemAdornment`],
//! [`Badge`], [`Button`], [`Icon`], and [`StateChevron`].

use super::{
    Badge, BadgeSize, Button, ButtonSize, ButtonVariant, Checkbox, CheckboxState, ControlRadius,
    FieldAppearance, Icon, IconSize, Input, InputSize, ItemAdornment, ItemAdornmentValue, Label,
    LabelSize, Popover, PopoverAnchor, PopoverContent, PopoverTrigger, ScrollAreaList,
    StateChevron, icons,
};
use crate::{
    attributes::{Slot, merge},
    motion::use_behaviour,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{dom, timer};
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

static NEXT_MULTI_SELECT_ID: AtomicUsize = AtomicUsize::new(1);

/// One selectable choice inside a [`MultiSelect`].
#[derive(Clone, Debug, PartialEq)]
pub struct MultiSelectOption {
    /// Stable, unique value submitted with the form.
    pub value: String,
    /// Visible label displayed for the option.
    pub label: String,
    /// A disabled option cannot be selected or removed.
    pub disabled: bool,
    /// Optional per-option adornment overriding the shared default.
    pub adornment: Option<ItemAdornmentValue>,
}

impl MultiSelectOption {
    /// Creates an enabled option with no per-option adornment override.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            adornment: None,
        }
    }

    /// Marks whether the option is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets a per-option adornment overriding the control's shared default.
    pub fn adornment(mut self, adornment: ItemAdornmentValue) -> Self {
        self.adornment = Some(adornment);
        self
    }
}

/// Visual presentation for the same [`MultiSelect`] selection state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MultiSelectPresentation {
    /// Trigger paired with individually removable token badges below.
    #[default]
    Tokens,
    /// Compact trigger showing selected names inline.
    Summary,
    /// Always-open searchable checklist panel.
    Checklist,
}

impl MultiSelectPresentation {
    /// Value written to `data-presentation`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tokens => "tokens",
            Self::Summary => "summary",
            Self::Checklist => "checklist",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PopoverState {
    open: bool,
    disabled: bool,
    presentation: MultiSelectPresentation,
}

#[cfg(target_arch = "wasm32")]
struct ResetGuard {
    _listener: Option<dom::Listener>,
    _timer: Rc<RefCell<Option<timer::Timer>>>,
    resetting: Rc<Cell<bool>>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for ResetGuard {
    fn drop(&mut self) {
        self._timer.borrow_mut().take();
        self.resetting.set(false);
    }
}

#[cfg(target_arch = "wasm32")]
struct PendingFocus {
    raf_id: i32,
    window: web_sys::Window,
    _closure: Closure<dyn FnMut(f64)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for PendingFocus {
    fn drop(&mut self) {
        let _ = self.window.cancel_animation_frame(self.raf_id);
    }
}

fn unique_values(values: &[String]) -> Vec<String> {
    let mut seen = HashSet::with_capacity(values.len());
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        if seen.insert(value.as_str()) {
            out.push(value.clone());
        }
    }
    out
}

/// Deduplicates options by `value`, preserving first insertion order while letting later entries
/// replace earlier ones (matching JS `new Map(options.map(o => [o.value, o])).values()`).
fn index_options(options: &[MultiSelectOption]) -> Vec<MultiSelectOption> {
    let mut positions: HashMap<&str, usize> = HashMap::with_capacity(options.len());
    let mut out: Vec<MultiSelectOption> = Vec::with_capacity(options.len());
    for option in options {
        if let Some(&idx) = positions.get(option.value.as_str()) {
            out[idx] = option.clone();
        } else {
            positions.insert(option.value.as_str(), out.len());
            out.push(option.clone());
        }
    }
    out
}

fn filter_options(indexed: &[MultiSelectOption], query: &str) -> Vec<(usize, MultiSelectOption)> {
    let term = query.trim().to_lowercase();
    indexed
        .iter()
        .enumerate()
        .filter(|(_, option)| term.is_empty() || option.label.to_lowercase().contains(&term))
        .map(|(index, option)| (index, option.clone()))
        .collect()
}

fn summary_names(selected: &[String], indexed: &[MultiSelectOption]) -> String {
    let mut labels = selected.iter().take(2).map(|item| {
        indexed
            .iter()
            .find(|option| option.value == *item)
            .map_or(item.as_str(), |option| option.label.as_str())
    });
    let first = labels.next().unwrap_or_default();
    match labels.next() {
        Some(second) => format!("{first}, {second}"),
        None => first.to_string(),
    }
}

fn unavailable_values(selected: &[String], indexed: &[MultiSelectOption]) -> Vec<String> {
    let known: HashSet<&str> = indexed.iter().map(|option| option.value.as_str()).collect();
    selected
        .iter()
        .filter(|item| !known.contains(item.as_str()))
        .cloned()
        .collect()
}

fn build_descriptions(control_id: &str, has_description: bool, has_error: bool) -> String {
    let mut ids = Vec::with_capacity(3);
    if has_description {
        ids.push(format!("{control_id}-description"));
    }
    if has_error {
        ids.push(format!("{control_id}-error"));
    }
    ids.push(format!("{control_id}-status"));
    ids.join(" ")
}

#[cfg(any(target_arch = "wasm32", test))]
fn wrap_index(index: isize, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let len_i = isize::try_from(len).ok()?;
    usize::try_from(index.rem_euclid(len_i)).ok()
}

#[cfg(target_arch = "wasm32")]
fn enabled_choices(container: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = container.query_selector_all(r#"[role="checkbox"]:not(:disabled)"#) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(list.length() as usize);
    for i in 0..list.length() {
        if let Some(node) = list.item(i)
            && let Ok(el) = node.dyn_into::<HtmlElement>()
        {
            out.push(el);
        }
    }
    out
}

#[cfg(target_arch = "wasm32")]
fn focus_choice_in(container: Option<&HtmlElement>, index: isize) {
    let Some(container) = container else {
        return;
    };
    let choices = enabled_choices(container);
    if let Some(target_idx) = wrap_index(index, choices.len())
        && let Some(target) = choices.get(target_idx)
    {
        let _ = target.focus();
    }
}

#[cfg(target_arch = "wasm32")]
fn schedule_remove_focus(
    mut pending: CopyValue<Option<PendingFocus>>,
    root: Option<HtmlElement>,
    trigger: Option<HtmlElement>,
    index: usize,
) {
    // Drop any previous frame before scheduling a new one.
    pending.set(None);
    let Some(window) = dom::window() else {
        return;
    };
    let closure = Closure::new(move |_ts: f64| {
        if let Some(root_el) = &root
            && let Ok(list) =
                root_el.query_selector_all(r#"[data-slot="multi-select-remove"]:not(:disabled)"#)
            && list.length() > 0
        {
            let target_idx = index.min(list.length() as usize - 1) as u32;
            if let Some(node) = list.item(target_idx)
                && let Ok(btn) = node.dyn_into::<HtmlElement>()
            {
                let _ = btn.focus();
                return;
            }
        }
        if let Some(btn) = &trigger {
            let _ = btn.focus();
        } else if let Some(root_el) = &root
            && let Ok(Some(node)) = root_el.query_selector(r#"input[type="search"]"#)
            && let Ok(input) = node.dyn_into::<HtmlElement>()
        {
            let _ = input.focus();
        }
    });
    if let Ok(raf_id) = window.request_animation_frame(closure.as_ref().unchecked_ref()) {
        pending.set(Some(PendingFocus {
            raf_id,
            window,
            _closure: closure,
        }));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_choice_in(_container: Option<&HtmlElement>, _index: isize) {}

/// Searchable multiple-choice control supporting token removal, compact summary, and inline
/// checklist presentations.
#[component]
pub fn MultiSelect(
    /// Tokens are individually removable; summary is compact; checklist stays open.
    #[props(default)]
    presentation: ReadSignal<MultiSelectPresentation>,
    /// Surface treatment shared with sibling form controls.
    appearance: Option<FieldAppearance>,
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Visible accessible label for the trigger and its choices.
    #[props(into)]
    label: String,
    /// Choices displayed in the list. Duplicate values keep the first position with the latest item.
    options: ReadSignal<Vec<MultiSelectOption>>,
    /// Shared default adornment. Per-option adornments take precedence.
    #[props(default)]
    adornment: ItemAdornmentValue,
    /// Controlled selected values. Values absent from `options` remain removable.
    #[props(default)]
    value: ReadSignal<Option<Vec<String>>>,
    /// Initial selection when `value` is omitted.
    #[props(default)]
    default_value: Vec<String>,
    /// Called with the updated list of selected values.
    #[props(default)]
    on_value_change: Callback<Vec<String>>,
    /// Submits one hidden form entry per selected value.
    #[props(into)]
    name: Option<String>,
    /// Explicit HTML id for the trigger or inline search input.
    #[props(into)]
    id: Option<String>,
    /// Disables the control and closes an open popover.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Supporting description linked via `aria-describedby`.
    #[props(into)]
    description: Option<String>,
    /// Validation error message setting `data-invalid`, `aria-invalid`, and announcing via alert.
    #[props(into)]
    error: Option<String>,
    /// Trigger text shown when no options are selected.
    #[props(into, default = "Choose options".to_string())]
    placeholder: String,
    /// Placeholder text inside the search field.
    #[props(into, default = "Search options…".to_string())]
    search_placeholder: String,
    /// Empty-state message shown when `options` is empty.
    #[props(into, default = "No options available.".to_string())]
    empty_message: String,
    /// Empty-state message shown when filtering yields no matches.
    #[props(into, default = "No matching options.".to_string())]
    no_results_message: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let generated_id = use_hook(|| {
        let n = NEXT_MULTI_SELECT_ID.fetch_add(1, Ordering::Relaxed);
        format!("multi-select-{n}")
    });
    let control_id = id.unwrap_or(generated_id);
    let initial_defaults = use_hook(|| unique_values(&default_value));
    let mut internal_value = use_signal(|| initial_defaults.clone());
    let mut popover = use_signal(|| PopoverState {
        open: false,
        disabled: *disabled.peek(),
        presentation: *presentation.peek(),
    });
    let mut query = use_signal(String::new);
    let mut root_el = use_signal(|| None::<HtmlElement>);
    let mut trigger_el = use_signal(|| None::<HtmlElement>);
    let mut choices_el = use_signal(|| None::<HtmlElement>);
    let resetting = use_hook(|| Rc::new(Cell::new(false)));
    #[cfg(target_arch = "wasm32")]
    let pending_focus = use_hook(|| CopyValue::new(None::<PendingFocus>));

    let current_presentation = presentation();
    let is_disabled = disabled();
    let has_error = error.is_some();
    let descriptions = build_descriptions(&control_id, description.is_some(), has_error);

    let pop_state = popover();
    let stale_popover =
        pop_state.disabled != is_disabled || pop_state.presentation != current_presentation;
    let is_open = pop_state.open
        && !is_disabled
        && !stale_popover
        && current_presentation != MultiSelectPresentation::Checklist;

    // Disabling a field or switching presentation closes it; re-enabling must not reopen a stale popup.
    use_effect(move || {
        let d = disabled();
        let p = presentation();
        let prev = *popover.peek();
        if prev.disabled != d || prev.presentation != p {
            popover.set(PopoverState {
                open: false,
                disabled: d,
                presentation: p,
            });
            if !query.peek().is_empty() {
                query.set(String::new());
            }
        }
    });

    let reset_defaults = initial_defaults.clone();
    let on_reset = use_callback(move |()| {
        if value.peek().is_none() {
            internal_value.set(reset_defaults.clone());
        }
    });

    let mount_root = {
        let resetting = Rc::clone(&resetting);
        use_behaviour(move |el: HtmlElement| {
            root_el.set(Some(el.clone()));
            #[cfg(target_arch = "wasm32")]
            {
                let timer_slot: Rc<RefCell<Option<timer::Timer>>> = Rc::new(RefCell::new(None));
                let listener = el.closest("form").ok().flatten().map(|form| {
                    let resetting = Rc::clone(&resetting);
                    let timer_slot = Rc::clone(&timer_slot);
                    dom::capture(&form, "reset", move |event: web_sys::Event| {
                        resetting.set(true);
                        timer_slot.borrow_mut().take();
                        let event_clone = event.clone();
                        let resetting_done = Rc::clone(&resetting);
                        // Defer beyond the entire reset dispatch so a bubbling handler can prevent it.
                        *timer_slot.borrow_mut() = Some(timer::after(0.0, move || {
                            if !event_clone.default_prevented() {
                                on_reset.call(());
                            }
                            resetting_done.set(false);
                        }));
                    })
                });
                ResetGuard {
                    _listener: listener,
                    _timer: timer_slot,
                    resetting: Rc::clone(&resetting),
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (el, &resetting, on_reset);
            }
        })
    };

    let selected_memo = use_memo(move || {
        let current = value();
        match current {
            Some(values) => unique_values(&values),
            None => unique_values(&internal_value()),
        }
    });
    let indexed_memo = use_memo(move || index_options(&options.read()));
    let filtered_memo = use_memo(move || filter_options(&indexed_memo.read(), &query.read()));
    let unavailable_memo =
        use_memo(move || unavailable_values(&selected_memo.read(), &indexed_memo.read()));
    let summary_line_memo =
        use_memo(move || summary_names(&selected_memo.read(), &indexed_memo.read()));
    let query_opt = use_memo(move || Some(query()));

    let selected = selected_memo();
    let indexed = indexed_memo();
    let filtered = filtered_memo();
    let unavailable = unavailable_memo();
    let summary_line = summary_line_memo();

    let change = {
        let resetting = Rc::clone(&resetting);
        use_callback(move |next: Vec<String>| {
            if *disabled.peek() || resetting.get() {
                return;
            }
            if value.peek().is_none() {
                internal_value.set(next.clone());
            }
            on_value_change.call(next);
        })
    };

    let toggle = use_callback(
        move |(opt_value, opt_disabled, checked): (String, bool, bool)| {
            if *disabled.peek() || opt_disabled {
                return;
            }
            let current = selected_memo.peek();
            let already = current.iter().any(|item| item == &opt_value);
            if checked == already {
                return;
            }
            let next = if already {
                current
                    .iter()
                    .filter(|item| *item != &opt_value)
                    .cloned()
                    .collect()
            } else {
                let mut next = current.clone();
                next.push(opt_value);
                next
            };
            drop(current);
            change.call(next);
        },
    );

    let remove_item = use_callback(move |item: String| {
        let current = selected_memo.peek();
        let index = current.iter().position(|entry| entry == &item).unwrap_or(0);
        let next: Vec<String> = current
            .iter()
            .filter(|entry| *entry != &item)
            .cloned()
            .collect();
        drop(current);
        change.call(next);
        #[cfg(target_arch = "wasm32")]
        schedule_remove_focus(
            pending_focus,
            root_el.peek().clone(),
            trigger_el.peek().clone(),
            index,
        );
        #[cfg(not(target_arch = "wasm32"))]
        let _ = index;
    });

    let change_open = use_callback(move |next: bool| {
        let d = *disabled.peek();
        let p = *presentation.peek();
        popover.set(PopoverState {
            open: next && !d,
            disabled: d,
            presentation: p,
        });
        if !next {
            query.set(String::new());
        }
    });

    let mount_trigger = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .cloned()
            .and_then(|e| {
                #[cfg(target_arch = "wasm32")]
                {
                    e.dyn_into::<HtmlElement>().ok()
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let _ = e;
                    None::<HtmlElement>
                }
            });
        trigger_el.set(el);
    });

    let mount_choices = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .cloned()
            .and_then(|e| {
                #[cfg(target_arch = "wasm32")]
                {
                    e.dyn_into::<HtmlElement>().ok()
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let _ = e;
                    None::<HtmlElement>
                }
            });
        choices_el.set(el);
    });

    let search_id = if current_presentation == MultiSelectPresentation::Checklist {
        control_id.clone()
    } else {
        format!("{control_id}-search")
    };
    let search_label = format!("Search {label}");
    let choices_label = format!("{label} choices");
    let label_id = format!("{control_id}-label");
    let description_id = format!("{control_id}-description");
    let error_id = format!("{control_id}-error");
    let status_id = format!("{control_id}-status");
    let hint_text = if current_presentation == MultiSelectPresentation::Checklist {
        format!(
            "{} selected · Search or use the arrow keys to find an option.",
            selected.len()
        )
    } else {
        "Choose any number. Escape closes the list.".to_string()
    };

    let choices_content = rsx! {
        Input {
            id: search_id,
            appearance,
            radius,
            r#type: "search",
            size: InputSize::Sm,
            disabled: is_disabled,
            value: query_opt,
            oninput: move |event: FormEvent| query.set(event.value()),
            placeholder: search_placeholder,
            aria_label: search_label,
            aria_describedby: descriptions.clone(),
            aria_invalid: has_error.then_some("true"),
            autocomplete: "off",
            onkeydown: move |event: KeyboardEvent| match event.key() {
                Key::ArrowDown => {
                    event.prevent_default();
                    focus_choice_in(choices_el.peek().as_ref(), 0);
                }
                Key::ArrowUp => {
                    event.prevent_default();
                    focus_choice_in(choices_el.peek().as_ref(), -1);
                }
                Key::Enter => event.prevent_default(),
                _ => {}
            },
        }
        ScrollAreaList { max_height: "min(280px,40dvh)".to_string(),
            div {
                "data-slot": "multi-select-options",
                class: "v-multi-select__options",
                role: "group",
                aria_label: choices_label,
                onmounted: mount_choices,
                onkeydown: move |event: KeyboardEvent| {
                    let key = event.key();
                    if !matches!(key, Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End) {
                        return;
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        let Some(container) = choices_el.peek().clone() else {
                            return;
                        };
                        let choices = enabled_choices(&container);
                        let Some(target) = event
                            .data()
                            .downcast::<web_sys::KeyboardEvent>()
                            .and_then(|e| e.target())
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            .or_else(|| dom::document().and_then(|d| d.active_element()))
                        else {
                            return;
                        };
                        let Some(current) = choices
                            .iter()
                            .position(|el| el.is_same_node(Some(target.as_ref())))
                        else {
                            return;
                        };
                        event.prevent_default();
                        let next_index = match key {
                            Key::Home => 0,
                            Key::End => -1,
                            Key::ArrowDown => current as isize + 1,
                            _ => current as isize - 1,
                        };
                        focus_choice_in(Some(&container), next_index);
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = event;
                    }
                },
                for (option_index, option) in filtered.iter() {
                    {
                        let option_id = format!("{control_id}-option-{option_index}");
                        let opt_value = option.value.clone();
                        let opt_label = option.label.clone();
                        let opt_disabled = option.disabled;
                        let is_selected = selected.iter().any(|item| item == &opt_value);
                        let item_adornment = option
                            .adornment
                            .clone()
                            .unwrap_or_else(|| adornment.clone());
                        let check_state = if is_selected {
                            CheckboxState::Checked
                        } else {
                            CheckboxState::Unchecked
                        };
                        let opt_value_toggle = opt_value.clone();
                        rsx! {
                            div {
                                key: "{opt_value}",
                                class: "v-multi-select__option",
                                "data-disabled": opt_disabled.then_some("true"),
                                "data-selected": is_selected.then_some("true"),
                                Checkbox {
                                    id: option_id.clone(),
                                    checked: Some(check_state),
                                    disabled: is_disabled || opt_disabled,
                                    on_checked_change: move |next: CheckboxState| {
                                        toggle.call((
                                            opt_value_toggle.clone(),
                                            opt_disabled,
                                            next == CheckboxState::Checked,
                                        ));
                                    },
                                }
                                label { r#for: option_id,
                                    ItemAdornment {
                                        identity: opt_value,
                                        value: item_adornment,
                                    }
                                    span { "{opt_label}" }
                                }
                            }
                        }
                    }
                }
                if filtered.is_empty() {
                    p { class: "v-multi-select__empty", role: "status",
                        if indexed.is_empty() {
                            "{empty_message}"
                        } else {
                            "{no_results_message}"
                        }
                    }
                }
            }
        }
        if current_presentation != MultiSelectPresentation::Tokens && !unavailable.is_empty() {
            div {
                class: "v-multi-select__unavailable",
                role: "group",
                aria_label: "Unavailable selections",
                p { class: "v-multi-select__hint",
                    "No longer in this list. Kept until you remove them."
                }
                for item in unavailable.iter() {
                    {
                        let item_key = item.clone();
                        let item_remove = item.clone();
                        let remove_label = format!("Remove {item}");
                        rsx! {
                            Button {
                                key: "{item_key}",
                                variant: ButtonVariant::Outline,
                                disabled: is_disabled,
                                "data-stable-hit": "true",
                                "data-slot": "multi-select-remove",
                                aria_label: remove_label,
                                onclick: move |_| remove_item.call(item_remove.clone()),
                                "{item}"
                                Icon { icon: icons::X, size: IconSize::Sm, "aria-hidden": "true" }
                            }
                        }
                    }
                }
            }
        }
        p { class: "v-multi-select__hint", "{hint_text}" }
    };

    let mut root_base = attributes!(div {
        class: "v-multi-select",
        "data-slot": "multi-select",
        "data-presentation": current_presentation.as_str(),
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-disabled": is_disabled.then_some("true"),
        "data-invalid": has_error.then_some("true"),
        onmounted: mount_root,
    });
    root_base.extend(radius.map(ControlRadius::style));

    rsx! {
        div { ..merge(vec![root_base, attributes]),
            Label { id: label_id.clone(), r#for: control_id.clone(), size: LabelSize::Sm,
                "{label}"
            }
            if current_presentation == MultiSelectPresentation::Checklist {
                div { class: "v-multi-select__checklist", {choices_content} }
            } else {
                Popover { open: Some(is_open), on_open_change: change_open,
                    PopoverAnchor {
                        PopoverTrigger {
                            r#as: {
                                let trigger_id = control_id.clone();
                                let trigger_label_id = label_id.clone();
                                let trigger_value_id = format!("{control_id}-value");
                                let trigger_desc = descriptions.clone();
                                move |slot: Slot| {
                                    let trigger_attrs = merge(vec![
                                        attributes!(button {
                                            id: trigger_id.clone(),
                                            class: "v-multi-select__trigger",
                                            "data-stable-hit": "true",
                                            "data-appearance": appearance.map(FieldAppearance::name),
                                            aria_labelledby: format!("{trigger_label_id} {trigger_value_id}"),
                                            aria_describedby: trigger_desc.clone(),
                                            aria_invalid: has_error.then_some("true"),
                                            onmounted: mount_trigger,
                                        }),
                                        slot.attributes,
                                    ]);
                                    rsx! {
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            disabled: is_disabled,
                                            attributes: trigger_attrs,
                                            {slot.children}
                                        }
                                    }
                                }
                            },
                            span { class: "v-multi-select__value", id: format!("{control_id}-value"),
                                if selected.is_empty() {
                                    "{placeholder}"
                                } else if current_presentation == MultiSelectPresentation::Summary {
                                    // Keep the count as a separate text node to match upstream's
                                    // kerning boundary in Chromium.
                                    span {
                                        "{summary_line}"
                                        if selected.len() > 2 {
                                            " +{selected.len() - 2}"
                                        }
                                    }
                                    small {
                                        "{selected.len()}"
                                        " selected · Edit selection"
                                    }
                                } else {
                                    "{selected.len()} selected"
                                }
                            }
                            StateChevron { open: Some(is_open) }
                        }
                    }
                    PopoverContent {
                        class: "v-multi-select__popover",
                        "aria-labelledby": label_id.clone(),
                        {choices_content}
                    }
                }
            }
            if current_presentation == MultiSelectPresentation::Tokens && !selected.is_empty() {
                ul {
                    class: "v-multi-select__tokens",
                    aria_label: format!("Selected {label}"),
                    for item in selected.iter() {
                        {
                            let opt = indexed.iter().find(|option| option.value == *item);
                            let text = opt.map_or(item.as_str(), |option| option.label.as_str()).to_string();
                            let remove_disabled = is_disabled || opt.is_some_and(|option| option.disabled);
                            let remove_label = format!("Remove {text}");
                            let item_key = item.clone();
                            let item_remove = item.clone();
                            rsx! {
                                li { key: "{item_key}",
                                    Badge { size: BadgeSize::Sm, class: "v-multi-select__token",
                                        span { class: "v-multi-select__token-label", "{text}" }
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            class: "v-multi-select__remove",
                                            "data-stable-hit": "true",
                                            "data-slot": "multi-select-remove",
                                            aria_label: remove_label,
                                            disabled: remove_disabled,
                                            onclick: move |_| remove_item.call(item_remove.clone()),
                                            Icon { icon: icons::X, "aria-hidden": "true" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(description) = description {
                p { id: description_id, class: "v-multi-select__description", "{description}" }
            }
            if let Some(error) = error {
                p { id: error_id, class: "v-multi-select__error", role: "alert", "{error}" }
            }
            span { id: status_id, class: "v-sr", role: "status", "{selected.len()} selected." }
            if let Some(name) = name {
                for item in selected.iter() {
                    input {
                        key: "{item}",
                        r#type: "hidden",
                        name: name.clone(),
                        value: item.clone(),
                        disabled: is_disabled,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_values_preserves_first_occurrence_order() {
        let input = vec!["a", "b", "a", "c", "b"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        assert_eq!(unique_values(&input), vec!["a", "b", "c"]);
    }

    #[test]
    fn index_options_keeps_first_position_with_latest_definition() {
        let options = vec![
            MultiSelectOption::new("a", "First A"),
            MultiSelectOption::new("b", "B"),
            MultiSelectOption::new("a", "Latest A").disabled(true),
        ];
        let indexed = index_options(&options);
        assert_eq!(indexed.len(), 2);
        assert_eq!(indexed[0].value, "a");
        assert_eq!(indexed[0].label, "Latest A");
        assert!(indexed[0].disabled);
        assert_eq!(indexed[1].value, "b");
    }

    #[test]
    fn filter_options_trims_matches_case_insensitively_and_preserves_index() {
        let indexed = vec![
            MultiSelectOption::new("writing", "Writing"),
            MultiSelectOption::new("research", "Research"),
            MultiSelectOption::new("design", "Design"),
        ];
        let filtered = filter_options(&indexed, "  RES  ");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].0, 1);
        assert_eq!(filtered[0].1.value, "research");
        assert_eq!(filter_options(&indexed, "missing").len(), 0);
        assert_eq!(filter_options(&indexed, "   ").len(), 3);
    }

    #[test]
    fn summary_names_joins_first_two_labels() {
        let indexed = vec![
            MultiSelectOption::new("a", "Alpha"),
            MultiSelectOption::new("b", "Beta"),
            MultiSelectOption::new("c", "Gamma"),
        ];
        assert_eq!(summary_names(&["a".into()], &indexed), "Alpha");
        assert_eq!(
            summary_names(&["a".into(), "b".into()], &indexed),
            "Alpha, Beta"
        );
        assert_eq!(
            summary_names(
                &["a".into(), "b".into(), "c".into(), "retired".into()],
                &indexed
            ),
            "Alpha, Beta"
        );
    }

    #[test]
    fn unavailable_values_returns_only_missing_selections() {
        let indexed = vec![MultiSelectOption::new("a", "Alpha")];
        let selected = vec!["a".into(), "retired".into(), "old".into()];
        assert_eq!(
            unavailable_values(&selected, &indexed),
            vec!["retired", "old"]
        );
    }

    #[test]
    fn descriptions_always_include_live_status() {
        assert_eq!(build_descriptions("ms", false, false), "ms-status");
        assert_eq!(
            build_descriptions("ms", true, false),
            "ms-description ms-status"
        );
        assert_eq!(
            build_descriptions("ms", true, true),
            "ms-description ms-error ms-status"
        );
    }

    #[test]
    fn wrap_index_handles_negative_and_empty() {
        assert_eq!(wrap_index(0, 0), None);
        assert_eq!(wrap_index(-1, 3), Some(2));
        assert_eq!(wrap_index(3, 3), Some(0));
        assert_eq!(wrap_index(1, 3), Some(1));
    }
}
