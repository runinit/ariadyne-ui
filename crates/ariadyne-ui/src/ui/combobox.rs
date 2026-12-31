//! Searchable text input paired with a floating, collision-aware listbox of selectable options.
//!
//! Exports [`Combobox`], [`ComboboxContent`], [`ComboboxEmpty`], [`ComboboxGroup`],
//! [`ComboboxInput`], [`ComboboxItem`], [`ComboboxList`], and [`ComboboxOption`].
//!
//! Per D5 and D6, this module uses the shared controlled state hook and the shared overlay,
//! positioning, flow, morph, and command-filtering engines instead of wrapping
//! `dioxus_primitives::combobox` (which uses a substring filter and a different DOM structure from
//! upstream's `cmdk` + Radix `Popover` composition).
//!
//! Adaptations from upstream React:
//! - [`Combobox`] renders the built-in input, list, empty state, and options when `children` is
//!   omitted, or custom composed parts when `children` is supplied.
//! - [`ComboboxInput`] takes `on_value_change: Option<EventHandler<String>>` for query changes and
//!   reuses [`InputWrapper`] and [`InputControl`].
//! - [`ComboboxItem`] emits `data-selected`, `data-disabled`, and `data-selected-option` as
//!   presence attributes (`Some("true")` / `None`), omitting them when false so CSS and DOM
//!   queries never mistake `"false"` for active state.
//! - [`ComboboxList`] is an alias for [`ComboboxContent`], matching upstream.

use super::{
    AnimatedIcon, CommandFilter, CommandFilterEntry, CommandFilterResult, Disk, DiskSize, Icon,
    IconMotion, InputControl, InputWrapper, ItemAdornmentValue, ScrollAreaList, adorn_menu_item,
    command_score, filter_command_entries, icons, use_command_results_motion,
};
use crate::{Controlled, controlled::use_controlled_resettable};
use crate::{
    attributes::{merge, style},
    motion::{
        BROWSER, FlowAppearanceKind, FlowOptions, MorphCategory, OverlayLayerConfig, use_behaviour,
        use_flow_appearance, use_flow_group, use_morph, use_overlay_layer, use_overlay_position,
    },
    position::{Align, Padding, PositionOptions, Side, Sticky},
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::dom::{self, ElementExt, StyleExt};

const LABEL_SR_ONLY_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0, 0, 0, 0);white-space:nowrap;border-width:0";
const LIST_MAX_HEIGHT: &str =
    "min(280px, calc(var(--radix-popover-content-available-height, 60dvh) - 20px))";

/// One selectable choice passed to [`Combobox`]'s `options` prop.
#[derive(Clone, Debug, PartialEq)]
pub struct ComboboxOption {
    /// Stable, unique value stored when this option is selected.
    pub value: String,
    /// Human-readable label shown in the list and written to the input on selection.
    pub label: String,
    /// Prevents pointer hover, clicks, and keyboard navigation from selecting this option.
    pub disabled: bool,
    /// Optional adornment overriding the default single-glyph menu adornment.
    pub adornment: Option<ItemAdornmentValue>,
}

impl ComboboxOption {
    /// Creates an enabled option with the default menu adornment.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            adornment: None,
        }
    }

    /// Marks whether this option is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the option's visual adornment.
    pub fn adornment(mut self, adornment: ItemAdornmentValue) -> Self {
        self.adornment = Some(adornment);
        self
    }
}

#[derive(Clone)]
struct RegisteredItem {
    id: String,
    value: String,
    label: String,
    keywords: Vec<String>,
    group_id: Option<String>,
    disabled: ReadSignal<bool>,
    force_mount: bool,
    dom_order: usize,
    on_select: Callback<String>,
}

#[derive(Clone)]
struct RegisteredGroup {
    id: String,
    force_mount: bool,
    dom_order: usize,
}

#[derive(Clone, PartialEq, Eq)]
struct SearchState {
    selection_key: String,
    query: String,
}

#[derive(Clone, Copy)]
struct ComboboxContext {
    input_id: Memo<String>,
    list_id: Memo<String>,
    label_id: Memo<String>,
    input_name: Memo<(Option<String>, Option<String>)>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    selected: Memo<String>,
    selection_key: Memo<String>,
    set_selected: Callback<Option<String>>,
    query: Memo<String>,
    search_state: Signal<SearchState>,
    options: Memo<Vec<ComboboxOption>>,
    has_options: bool,
    active_value: Signal<String>,
    active_item_id: Memo<Option<String>>,
    items: Signal<Vec<RegisteredItem>>,
    groups: Signal<Vec<RegisteredGroup>>,
    filtered: Memo<CommandFilterResult>,
    items_ready: Signal<bool>,
    should_filter: bool,
    loop_nav: bool,
    disable_pointer_selection: bool,
    next_order: CopyValue<usize>,
    root_el: Signal<Option<HtmlElement>>,
    anchor_el: Signal<Option<HtmlElement>>,
    input_el: Signal<Option<HtmlElement>>,
    suppress_focus_open: CopyValue<bool>,
}

#[derive(Clone)]
struct GroupContext {
    id: String,
    force_mount: bool,
}

impl ComboboxContext {
    fn alloc_order(&mut self) -> usize {
        let current = *self.next_order.peek();
        self.next_order.set(current + 1);
        current
    }

    fn set_query(&mut self, next: String) {
        let key = self.selection_key.peek().clone();
        self.search_state.set(SearchState {
            selection_key: key,
            query: next,
        });
    }

    fn select(&mut self, next_value: String, next_label: String) {
        let key_label = self
            .options
            .peek()
            .iter()
            .find(|option| option.value == next_value)
            .map(|option| option.label.clone())
            .unwrap_or_else(|| next_value.clone());
        let next_key = selection_key_for(&next_value, &key_label);
        self.search_state.set(SearchState {
            selection_key: next_key,
            query: next_label,
        });
        self.set_selected.call(Some(next_value));
        self.set_open.call(false);
        self.focus_input_without_reopen();
    }

    fn focus_input_without_reopen(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if BROWSER && let Some(input) = self.input_el.peek().as_ref() {
            let already_focused = dom::document()
                .and_then(|d| d.active_element())
                .is_some_and(|active| active == *input.as_ref());
            if !already_focused {
                self.suppress_focus_open.set(true);
            }
            let _ = input.focus();
        }
    }

    fn enabled_ordered_items(&self) -> Vec<RegisteredItem> {
        let filtered = self.filtered.peek();
        let all_items = self.items.peek();
        let by_id: HashMap<&str, &RegisteredItem> =
            all_items.iter().map(|i| (i.id.as_str(), i)).collect();
        filtered
            .ordered_items
            .iter()
            .filter_map(|id| by_id.get(id.as_str()).copied())
            .filter(|item| !(item.disabled)())
            .cloned()
            .collect()
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    fn scroll_active_into_view(&self, item_id: &str) {
        #[cfg(target_arch = "wasm32")]
        {
            let Some(el) = dom::document().and_then(|d| d.get_element_by_id(item_id)) else {
                return;
            };
            if let Some(parent) = el.parent_element()
                && parent
                    .first_element_child()
                    .is_some_and(|first| first == el)
                && let Some(group) = el.within("[cmdk-group]")
                && let Ok(Some(heading)) = group.query_selector("[cmdk-group-heading]")
            {
                scroll_into_view_nearest(&heading);
            }
            scroll_into_view_nearest(&el);
        }
    }

    fn set_active_value(&mut self, value: String, scroll: bool) {
        if *self.active_value.peek() != value {
            self.active_value.set(value.clone());
        }
        if scroll && let Some(item) = self.items.peek().iter().find(|i| i.value == value) {
            self.scroll_active_into_view(&item.id);
        }
    }

    fn activate_index(&mut self, idx: usize) {
        let enabled = self.enabled_ordered_items();
        if let Some(item) = enabled.get(idx) {
            self.set_active_value(item.value.clone(), true);
        }
    }

    fn activate_last(&mut self) {
        let enabled = self.enabled_ordered_items();
        if let Some(last) = enabled.last() {
            self.set_active_value(last.value.clone(), true);
        }
    }

    fn move_active(&mut self, delta: isize) {
        let enabled = self.enabled_ordered_items();
        if enabled.is_empty() {
            return;
        }
        let current = self.active_value.peek().clone();
        let values: Vec<&str> = enabled.iter().map(|i| i.value.as_str()).collect();
        let next_idx = next_enabled_index(&values, &current, delta, self.loop_nav);
        if let Some(idx) = next_idx
            && let Some(item) = enabled.get(idx)
        {
            self.set_active_value(item.value.clone(), true);
        }
    }

    fn move_group(&mut self, delta: isize) {
        let enabled = self.enabled_ordered_items();
        if enabled.is_empty() {
            return;
        }
        let current = self.active_value.peek().clone();
        let current_group = enabled
            .iter()
            .find(|item| item.value == current)
            .and_then(|item| item.group_id.as_deref());
        let Some(cur_gid) = current_group else {
            self.move_active(delta);
            return;
        };
        let mut group_order: Vec<&str> = Vec::new();
        for item in &enabled {
            if let Some(gid) = item.group_id.as_deref()
                && !group_order.contains(&gid)
            {
                group_order.push(gid);
            }
        }
        let Some(cur_pos) = group_order.iter().position(|&g| g == cur_gid) else {
            self.move_active(delta);
            return;
        };
        let next_pos = cur_pos as isize + delta;
        if next_pos < 0 || next_pos >= group_order.len() as isize {
            self.move_active(delta);
            return;
        }
        let target_gid = group_order[next_pos as usize];
        if let Some(target_item) = enabled
            .iter()
            .find(|item| item.group_id.as_deref() == Some(target_gid))
        {
            self.set_active_value(target_item.value.clone(), true);
        } else {
            self.move_active(delta);
        }
    }

    fn trigger_active(&mut self) {
        let current = self.active_value.peek().clone();
        if current.is_empty() {
            return;
        }
        let selected = {
            let filtered = self.filtered.peek();
            self.items
                .peek()
                .iter()
                .find(|item| {
                    !(item.disabled)()
                        && item.value == current
                        && filtered.visible_items.contains(&item.id)
                })
                .cloned()
        };
        if let Some(item) = selected {
            let label = if item.label.is_empty() {
                item.value.clone()
            } else {
                item.label.clone()
            };
            self.select(item.value.clone(), label);
            item.on_select.call(item.value);
        }
    }
}

/// Computes the next enabled item index for arrow navigation, clamping or wrapping by `loop_nav`.
fn next_enabled_index(
    enabled_values: &[&str],
    current_value: &str,
    delta: isize,
    loop_nav: bool,
) -> Option<usize> {
    if enabled_values.is_empty() {
        return None;
    }
    let pos = enabled_values
        .iter()
        .position(|&val| val == current_value)
        .map_or(
            if delta > 0 {
                -1
            } else {
                enabled_values.len() as isize
            },
            |i| i as isize,
        );
    let raw = pos + delta;
    if loop_nav {
        if raw < 0 {
            Some(enabled_values.len() - 1)
        } else if raw >= enabled_values.len() as isize {
            Some(0)
        } else {
            Some(raw as usize)
        }
    } else if raw < 0 || raw >= enabled_values.len() as isize {
        None
    } else {
        Some(raw as usize)
    }
}

/// Encodes `(value, label)` into a collision-free cache key for query reset tracking.
fn selection_key_for(value: &str, label: &str) -> String {
    format!("{}:{}|{}:{}", value.len(), value, label.len(), label)
}

/// Resolves the initial display query for a selected value against an optional option list.
fn selected_label_for(value: &str, options: &[ComboboxOption]) -> String {
    options
        .iter()
        .find(|option| option.value == value)
        .map(|option| option.label.clone())
        .unwrap_or_else(|| value.to_string())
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

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

#[cfg(target_arch = "wasm32")]
fn scroll_into_view_nearest(el: &web_sys::Element) {
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_block(web_sys::ScrollLogicalPosition::Nearest);
    el.scroll_into_view_with_scroll_into_view_options(&options);
}

fn element_from_mounted(event: &MountedEvent) -> Option<HtmlElement> {
    event
        .data()
        .downcast::<web_sys::Element>()
        .map(|el| el.clone().unchecked_into::<HtmlElement>())
}

/// Root container and state provider for a filterable combobox control.
#[component]
pub fn Combobox(
    /// Controlled selected value.
    #[props(default, into)]
    value: Controlled<Option<String>>,
    /// Initial selected value when uncontrolled.
    #[props(into, default)]
    default_value: Option<String>,
    /// Called when the user commits a new selection.
    #[props(default)]
    on_value_change: Callback<Option<String>>,
    /// Controlled popup open state.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Initial popup open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the popup opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Disables the input and closes the popup.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Form field containing the committed value, independent of the search text.
    #[props(default, into)]
    name: Option<String>,
    /// Explicit HTML form ID for submission and reset.
    #[props(default, into)]
    form: Option<String>,
    /// Options rendered inside the default popup when `children` is omitted.
    #[props(default)]
    options: Option<Vec<ComboboxOption>>,
    /// Placeholder text forwarded to the default [`ComboboxInput`].
    #[props(into)]
    placeholder: Option<String>,
    /// Message displayed when filtering leaves no matching options.
    #[props(into, default = "No matches".to_string())]
    empty_text: String,
    /// Accessible label rendered in the hidden `<label cmdk-label>` and forwarded to the default
    /// [`ComboboxInput`].
    #[props(into)]
    label: Option<String>,
    /// Custom filter scoring function `(value, search, keywords) -> score`.
    filter: Option<CommandFilter>,
    /// Automatically filter and rank items against the query string.
    #[props(default = true)]
    should_filter: bool,
    /// Wrap arrow navigation from the last enabled item to the first and vice versa.
    #[props(default)]
    r#loop: bool,
    /// Ignore pointer hover highlighting when `true`.
    #[props(default)]
    disable_pointer_selection: bool,
    /// Enable `Ctrl+N`/`J`/`P`/`K` bindings for moving the highlighted item.
    #[props(default = true)]
    vim_bindings: bool,
    /// Optional keydown handler chained before the combobox's own navigation handling.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base_id = crate::id::use_instance_uid();
    let input_id = use_memo(move || format!("cojeev-combobox-{base_id}-input"));
    let list_id = use_memo(move || format!("cojeev-combobox-{base_id}-list"));
    let label_id = use_memo(move || format!("cojeev-combobox-{base_id}-label"));

    let uncontrolled = value.is_uncontrolled();
    let (selection, set_selected, reset) =
        use_controlled_resettable(value, default_value, on_value_change);
    let selected = use_memo(move || selection().unwrap_or_default());
    let (is_open, set_open) =
        super::menu_shared::use_menu_open(open, default_open, on_open_change, disabled);

    let has_options = options.is_some();
    let options_list = options.clone().unwrap_or_default();
    let options_sig = use_signal(|| options_list.clone());
    {
        let mut options_sig = options_sig;
        use_effect(use_reactive((&options_list,), move |(next,)| {
            if *options_sig.peek() != next {
                options_sig.set(next);
            }
        }));
    }
    let options_memo = use_memo(move || options_sig.read().clone());

    let selected_label = use_memo(move || selected_label_for(&selected(), &options_memo()));
    let selection_key = use_memo(move || selection_key_for(&selected(), &selected_label()));
    let mut search_state = use_signal(|| SearchState {
        selection_key: selection_key.peek().clone(),
        query: selected_label.peek().clone(),
    });
    let query = use_memo(move || {
        let state = search_state();
        if state.selection_key == selection_key() {
            state.query
        } else {
            selected_label()
        }
    });

    let items = use_signal(Vec::<RegisteredItem>::new);
    let groups = use_signal(Vec::<RegisteredGroup>::new);
    let items_ready = use_signal(|| false);
    let mut active_value = use_signal(String::new);
    let next_order = use_hook(|| CopyValue::new(0usize));
    let mut root_el = use_signal(|| None::<HtmlElement>);
    let reset_host = use_hook(|| ReadSignal::from(root_el));
    let reset_query = use_callback(move |()| {
        if uncontrolled {
            reset.call(());
            search_state.set(SearchState {
                selection_key: selection_key(),
                query: selected_label(),
            });
        }
    });
    crate::form::use_form_reset(reset_host, form.clone(), reset_query);
    let anchor_el = use_signal(|| None::<HtmlElement>);
    let input_el = use_signal(|| None::<HtmlElement>);
    let suppress_focus_open = use_hook(|| CopyValue::new(false));

    let filtered = use_memo(move || {
        let current_search = query.read();
        let all_items = items.read();
        let all_groups = groups.read();
        let entries: Vec<CommandFilterEntry<'_>> = all_items
            .iter()
            .map(|item| CommandFilterEntry {
                id: &item.id,
                value: &item.value,
                keywords: &item.keywords,
                group_id: item.group_id.as_deref(),
                dom_order: item.dom_order,
                force_mount: item.force_mount,
            })
            .collect();
        let group_tuples: Vec<(String, bool, usize)> = all_groups
            .iter()
            .map(|g| (g.id.clone(), g.force_mount, g.dom_order))
            .collect();
        filter_command_entries(
            &entries,
            &group_tuples,
            &current_search,
            should_filter,
            |val, q, kw| {
                if let Some(custom) = filter {
                    custom.call((val.to_string(), q.to_string(), kw.to_vec()))
                } else {
                    let kw_refs: Vec<&str> = kw.iter().map(String::as_str).collect();
                    command_score(val, q, &kw_refs)
                }
            },
        )
    });

    let active_item_id = use_memo(move || {
        if !is_open() {
            return None;
        }
        let val = active_value.read();
        if val.is_empty() {
            return None;
        }
        let filtered_now = filtered.read();
        items
            .read()
            .iter()
            .find(|item| {
                !(item.disabled)()
                    && item.value == *val
                    && filtered_now.visible_items.contains(&item.id)
            })
            .map(|item| item.id.clone())
    });

    let label_text = label;
    let input_name = if let Some(id) = attr_text(&attributes, "aria-labelledby") {
        (None, Some(id))
    } else if let Some(name) = attr_text(&attributes, "aria-label") {
        (Some(name), None)
    } else if label_text.is_some() {
        (None, Some(label_id()))
    } else {
        // A composed input may already be named by an external native label.
        (
            children.is_none().then(|| "Choose an option".to_string()),
            None,
        )
    };
    let input_name = use_memo(use_reactive(&input_name, |name| name));

    let mut ctx = use_context_provider(|| ComboboxContext {
        input_id,
        list_id,
        label_id,
        input_name,
        open: is_open,
        disabled,
        set_open,
        selected,
        selection_key,
        set_selected,
        query,
        search_state,
        options: options_memo,
        has_options,
        active_value,
        active_item_id,
        items,
        groups,
        filtered,
        items_ready,
        should_filter,
        loop_nav: r#loop,
        disable_pointer_selection,
        next_order,
        root_el,
        anchor_el,
        input_el,
        suppress_focus_open,
    });

    // Keep a valid enabled highlighted option whenever the popup opens, query changes, or items
    // register/unregister. Reset to the first enabled match when the query changes (matching cmdk).
    let mut prev_query = use_hook(|| CopyValue::new(query.peek().clone()));
    use_effect(move || {
        let open_now = is_open();
        let cur_query = query();
        let query_changed = prev_query.replace(cur_query.clone()) != cur_query;
        let filtered_now = filtered();
        let all_items = items();
        if !open_now {
            if !active_value.peek().is_empty() {
                active_value.set(String::new());
            }
            return;
        }
        let current = active_value.peek().clone();
        let current_valid = !current.is_empty()
            && all_items.iter().any(|item| {
                !(item.disabled)()
                    && item.value == current
                    && filtered_now.visible_items.contains(&item.id)
            });
        if !current_valid || query_changed {
            let by_id: HashMap<&str, &RegisteredItem> =
                all_items.iter().map(|i| (i.id.as_str(), i)).collect();
            let first_enabled = filtered_now
                .ordered_items
                .iter()
                .filter_map(|id| by_id.get(id.as_str()).copied())
                .find(|item| !(item.disabled)());
            if let Some(first) = first_enabled {
                if current != first.value {
                    active_value.set(first.value.clone());
                }
            } else if !current.is_empty() {
                active_value.set(String::new());
            }
        }
    });

    let on_root_mount = use_callback(move |event: MountedEvent| {
        root_el.set(element_from_mounted(&event));
    });

    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if *disabled.peek() {
            return;
        }
        if let Some(caller) = onkeydown {
            caller.call(event.clone());
        }
        if super::event_helpers::is_key_default_prevented(&event) || event.is_composing() {
            return;
        }
        let mods = event.modifiers();
        match event.key() {
            Key::ArrowDown => {
                event.prevent_default();
                if !*is_open.peek() {
                    set_open.call(true);
                } else if mods.meta() {
                    ctx.activate_last();
                } else if mods.alt() {
                    ctx.move_group(1);
                } else {
                    ctx.move_active(1);
                }
            }
            Key::ArrowUp => {
                event.prevent_default();
                if !*is_open.peek() {
                    set_open.call(true);
                } else if mods.meta() {
                    ctx.activate_index(0);
                } else if mods.alt() {
                    ctx.move_group(-1);
                } else {
                    ctx.move_active(-1);
                }
            }
            Key::Character(ref ch) if vim_bindings && mods.ctrl() => {
                let lower = ch.to_ascii_lowercase();
                if lower == "n" || lower == "j" {
                    event.prevent_default();
                    if !*is_open.peek() {
                        set_open.call(true);
                    } else if mods.meta() {
                        ctx.activate_last();
                    } else if mods.alt() {
                        ctx.move_group(1);
                    } else {
                        ctx.move_active(1);
                    }
                } else if lower == "p" || lower == "k" {
                    event.prevent_default();
                    if !*is_open.peek() {
                        set_open.call(true);
                    } else if mods.meta() {
                        ctx.activate_index(0);
                    } else if mods.alt() {
                        ctx.move_group(-1);
                    } else {
                        ctx.move_active(-1);
                    }
                }
            }
            Key::Home if *is_open.peek() => {
                event.prevent_default();
                ctx.activate_index(0);
            }
            Key::End if *is_open.peek() => {
                event.prevent_default();
                ctx.activate_last();
            }
            Key::Enter if *is_open.peek() => {
                event.prevent_default();
                ctx.trigger_active();
            }
            _ => {}
        }
    });

    let base = attributes!(div {
        class: "v-combo",
        "data-slot": "combobox",
        "data-part": "root",
        "data-combo": "",
        "data-disabled": disabled().then_some("true"),
        "data-state": state_str(is_open()),
        "cmdk-root": "",
        tabindex: "-1",
        onmounted: on_root_mount,
        onkeydown: on_key_down,
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            if let Some(name) = name {
                input { r#type: "hidden", name, form, value: selected(), disabled: disabled() }
            }
            label {
                "cmdk-label": "",
                r#for: (ctx.input_id)(),
                id: (ctx.label_id)(),
                style: LABEL_SR_ONLY_STYLE,
                if let Some(text) = label_text {
                    "{text}"
                }
            }
            if let Some(children) = children {
                {children}
            } else {
                ComboboxInput { placeholder }
                ComboboxContent {
                    ComboboxEmpty { "{empty_text}" }
                    for option in options_list {
                        ComboboxItem {
                            key: "{option.value}",
                            value: option.value.clone(),
                            label: option.label.clone(),
                            disabled: option.disabled,
                            adornment: option.adornment.clone(),
                            "{option.label}"
                        }
                    }
                }
            }
        }
    }
}

/// Search input anchored to the combobox popup.
#[component]
pub fn ComboboxInput(
    /// Optional leading element replacing the default search icon disk.
    leading: Option<Element>,
    /// Extra attributes forwarded to the outer [`InputWrapper`].
    #[props(default)]
    wrapper_attributes: Vec<Attribute>,
    /// Called with the updated query string whenever the user types.
    on_value_change: Option<EventHandler<String>>,
    /// Called before updating the query. Prevent the default action to veto the edit.
    oninput: Option<EventHandler<FormEvent>>,
    /// Called when the input receives focus after opening the popup.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Called on key press inside the input before default open/close handling.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let mut ctx = use_context::<ComboboxContext>();
    let is_open = (ctx.open)();
    let active_descendant = (ctx.active_item_id)();
    let has_own_label = attr_text(&attributes, "aria-label").is_some()
        || attr_text(&attributes, "aria-labelledby").is_some();
    let (aria_label, labelledby) = if has_own_label {
        (None, None)
    } else {
        (ctx.input_name)()
    };

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        ctx.anchor_el.set(element_from_mounted(&event));
    });
    let on_input_mount = use_callback(move |event: MountedEvent| {
        ctx.input_el.set(element_from_mounted(&event));
    });

    let handle_input = use_callback(move |event: FormEvent| {
        if *ctx.disabled.peek() {
            return;
        }
        if let Some(cb) = oninput {
            cb.call(event.clone());
        }
        if super::event_helpers::is_form_default_prevented(&event) {
            return;
        }
        let next = event.value();
        ctx.set_query(next.clone());
        ctx.set_open.call(true);
        if let Some(cb) = on_value_change {
            cb.call(next);
        }
    });

    let handle_focus = use_callback(move |event: FocusEvent| {
        if *ctx.disabled.peek() {
            return;
        }
        if *ctx.suppress_focus_open.peek() {
            ctx.suppress_focus_open.set(false);
        } else {
            ctx.set_open.call(true);
        }
        if let Some(cb) = onfocus {
            cb.call(event);
        }
    });

    let handle_keydown = use_callback(move |event: KeyboardEvent| {
        if *ctx.disabled.peek() {
            return;
        }
        if let Some(cb) = onkeydown {
            cb.call(event.clone());
        }
        if super::event_helpers::is_key_default_prevented(&event) {
            return;
        }
        match event.key() {
            Key::Escape if *ctx.open.peek() => {
                event.prevent_default();
                event.stop_propagation();
                ctx.set_open.call(false);
            }
            Key::ArrowDown | Key::ArrowUp => {
                ctx.set_open.call(true);
            }
            _ => {}
        }
    });

    let wrapper_base = attributes!(div {
        onmounted: on_wrapper_mount,
    });
    let input_base = attributes!(input {
        id: (ctx.input_id)(),
        r#type: "text",
        role: "combobox",
        autocomplete: "off",
        "autocorrect": "off",
        spellcheck: "false",
        aria_autocomplete: "list",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: (ctx.list_id)(),
        aria_label: aria_label,
        aria_labelledby: labelledby,
        aria_activedescendant: active_descendant,
        "data-slot": "combobox-input",
        "data-part": "trigger",
        "cmdk-input": "",
        onmounted: on_input_mount,
    });

    rsx! {
        InputWrapper {
            attributes: merge(vec![wrapper_base, wrapper_attributes]),
            if let Some(leading) = leading {
                {leading}
            } else {
                Disk { size: DiskSize::Sm,
                    Icon { icon: icons::SEARCH }
                }
            }
            InputControl {
                value: ctx.query,
                disabled: ctx.disabled,
                oninput: handle_input,
                onfocus: handle_focus,
                onkeydown: handle_keydown,
                attributes: merge(vec![input_base, attributes]),
            }
        }
    }
}

/// Floating listbox panel anchored to [`ComboboxInput`] with collision handling, top-layer
/// presentation, and flow appearance motion.
#[component]
pub fn ComboboxContent(
    /// Preferred side relative to the input anchor.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Distance in pixels from the input anchor along the main axis.
    #[props(default = 6.0)]
    side_offset: f64,
    /// Preferred alignment along the cross axis.
    #[props(default = Align::Center)]
    align: Align,
    /// Offset in pixels along the alignment axis.
    #[props(default = 0.0)]
    align_offset: f64,
    /// Flip and shift to stay within the viewport.
    #[props(default = true)]
    avoid_collisions: bool,
    /// Padding kept clear inside the viewport edges.
    #[props(default = Padding::all(12.0))]
    collision_padding: Padding,
    /// Whether collision shifting stops at the anchor edge (`Partial`) or stays visible (`Always`).
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the popup in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the popup when its anchor scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<ComboboxContext>();
    let mut mounted = use_signal(|| force_mount || *ctx.open.peek());

    use_effect(move || {
        if (force_mount || (ctx.open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    if !force_mount && !(ctx.open)() && !mounted() {
        return rsx! {};
    }

    rsx! {
        ComboboxContentInner {
            side,
            side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            force_mount,
            on_exit_complete: move |()| {
                if !force_mount && !*ctx.open.peek() {
                    mounted.set(false);
                }
            },
            attributes,
            {children}
        }
    }
}

/// Alias for [`ComboboxContent`], matching upstream's `ComboboxList` export.
pub use ComboboxContent as ComboboxList;

#[component]
fn ComboboxContentInner(
    side: Side,
    side_offset: f64,
    align: Align,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<ComboboxContext>();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);

    // Mark items ready after child item effects have had a chance to register on mount, preventing
    // a frame-0 empty-state flash.
    use_effect(move || {
        if !*ctx.items_ready.peek() {
            ctx.items_ready.set(true);
        }
    });
    use_drop(move || {
        let _ = ctx.items_ready.try_write().map(|mut r| *r = false);
    });

    let options = use_memo(move || PositionOptions {
        side,
        align,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        arrow_width: 0.0,
        arrow_height: 0.0,
        rtl: false,
    });

    use_overlay_position(
        ctx.anchor_el.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "popover",
        portal,
        hide_when_detached,
    );

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let group_mount = use_flow_group(FlowOptions {
        items: Some(".v-menu__item"),
        active: Some("[aria-selected=true]"),
        ..Default::default()
    });
    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Grow,
        (!force_mount).then_some(on_exit_complete),
    );
    let results_mount = use_command_results_motion();
    let sizer_resize = use_behaviour(move |sizer: HtmlElement| {
        if !BROWSER {
            return None;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let sizer_el = sizer.clone();
            let observer = dom::Resizes::new(move |_| {
                if let Some(list) = sizer_el
                    .parent_element()
                    .and_then(|el| el.dyn_into::<HtmlElement>().ok())
                {
                    let h = f64::from(sizer_el.offset_height());
                    list.style_to("--cmdk-list-height", &format!("{h:.1}px"));
                }
            })?;
            observer.observe(&sizer);
            Some(observer)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = sizer;
            None::<()>
        }
    });

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        wrapper_el.set(element_from_mounted(&event));
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        group_mount.call(event.clone());
        flow_mount.call(event.clone());
        content_el.set(element_from_mounted(&event));
    });

    // Non-modal layer: Escape closes this popup FIRST while keeping focus in the input, and
    // clicking inside `[data-slot="combobox"]` (the anchor/input) does not dismiss it.
    let on_escape = use_callback(move |()| {
        ctx.set_open.call(false);
        ctx.focus_input_without_reopen();
    });
    let on_outside_pointer = use_callback(move |_is_right_click: bool| {
        ctx.set_open.call(false);
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(ctx.root_el.into()),
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let content_base = attributes!(div {
        class: "v-menu",
        role: "dialog",
        tabindex: "-1",
        "data-slot": "combobox-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        onmounted: on_content_mount,
    });
    let list_base = attributes!(div {
        id: (ctx.list_id)(),
        class: "v-command-results",
        role: "listbox",
        tabindex: "-1",
        "aria-label": "Suggestions",
        aria_activedescendant: (ctx.active_item_id)(),
        "data-slot": "combobox-list",
        "data-part": "content",
        "cmdk-list": "",
        onmounted: results_mount,
    });

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div { ..merge(vec![content_base, attributes]),
                ScrollAreaList {
                    max_height: LIST_MAX_HEIGHT.to_string(),
                    div { ..list_base,
                        div {
                            "cmdk-list-sizer": "",
                            onmounted: sizer_resize,
                            {children}
                        }
                    }
                }
            }
        }
    }
}

/// Selectable option row inside [`ComboboxContent`] with menu adornment and optional check mark.
#[component]
pub fn ComboboxItem(
    /// Option value used for filtering, selection, and `on_select`.
    #[props(into)]
    value: Option<String>,
    /// Display label matched as a search keyword and written to the input on selection.
    #[props(into)]
    label: Option<String>,
    /// Extra search keywords matched alongside `value` and `label`.
    #[props(default)]
    keywords: Vec<String>,
    /// Prevents hover, click, and keyboard selection of this option.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Keep the item mounted even when the current query does not match.
    #[props(default)]
    force_mount: bool,
    /// Show a trailing animated check mark when this option is the committed value.
    #[props(default)]
    show_indicator: bool,
    /// Optional adornment override (`Auto`, `None`, `Config`, or `Custom`).
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for deterministic adornment derivation.
    #[props(into)]
    adornment_id: Option<String>,
    /// Called with the item's value after it is selected.
    #[props(default)]
    on_select: Callback<String>,
    /// Optional click handler chained before selecting the item.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional pointer-move handler chained before hover highlighting.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional mouse-down handler chained before focus preservation.
    onmousedown: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<ComboboxContext>();
    let group_ctx = try_use_context::<GroupContext>();
    let group_id = group_ctx.as_ref().map(|g| g.id.clone());
    let effective_force_mount = force_mount || group_ctx.as_ref().is_some_and(|g| g.force_mount);

    let id = crate::id::use_instance_uid();
    let (auto_item_id, dom_order) =
        use_hook(|| (format!("cojeev-combobox-item-{id}"), ctx.alloc_order()));
    let item_id = attr_text(&attributes, "id").unwrap_or(auto_item_id);

    let mut dom_text = use_signal(String::new);
    let resolved_value = value
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(&*dom_text);
    let resolved_label = label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| {
            let text = dom_text();
            if text.is_empty() {
                resolved_value.clone()
            } else {
                text
            }
        });

    let mut normalized_keywords: Vec<String> = Vec::with_capacity(keywords.len() + 1);
    if let Some(lbl) = label.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        normalized_keywords.push(lbl.to_string());
    }
    for kw in &keywords {
        let trimmed = kw.trim();
        if !trimmed.is_empty() {
            normalized_keywords.push(trimmed.to_string());
        }
    }

    let reg_id = item_id.clone();
    let reg_value = resolved_value.clone();
    let reg_label = resolved_label.clone();
    let reg_keywords = normalized_keywords.clone();
    let reg_group_id = group_id.clone();
    use_effect(use_reactive(
        (
            &reg_id,
            &reg_value,
            &reg_label,
            &reg_keywords,
            &reg_group_id,
            &disabled,
            &effective_force_mount,
            &on_select,
        ),
        move |(rid, val, lbl, kw, gid, dis, fm, cb)| {
            let mut items = ctx.items.write();
            if let Some(existing) = items.iter_mut().find(|i| i.id == rid) {
                if existing.value == val
                    && existing.label == lbl
                    && existing.keywords == kw
                    && existing.group_id == gid
                    && existing.disabled == dis
                    && existing.force_mount == fm
                    && existing.dom_order == dom_order
                    && existing.on_select == cb
                {
                    return;
                }
                existing.value = val;
                existing.label = lbl;
                existing.keywords = kw;
                existing.group_id = gid;
                existing.disabled = dis;
                existing.force_mount = fm;
                existing.dom_order = dom_order;
                existing.on_select = cb;
            } else {
                items.push(RegisteredItem {
                    id: rid,
                    value: val,
                    label: lbl,
                    keywords: kw,
                    group_id: gid,
                    disabled: dis,
                    force_mount: fm,
                    dom_order,
                    on_select: cb,
                });
            }
        },
    ));

    let drop_id = item_id.clone();
    use_drop(move || {
        let _ = ctx
            .items
            .try_write()
            .map(|mut items| items.retain(|i| i.id != drop_id));
    });

    let search_active = ctx.should_filter && !ctx.query.read().is_empty() && (ctx.items_ready)();
    let filtered = ctx.filtered.read();
    let visible =
        effective_force_mount || !search_active || filtered.visible_items.contains(&item_id);

    let is_highlighted = !resolved_value.is_empty() && *ctx.active_value.read() == resolved_value;
    let is_selected_option = !resolved_value.is_empty() && *ctx.selected.read() == resolved_value;
    let item_order = search_active
        .then(|| filtered.item_order.get(&item_id).copied())
        .flatten();
    drop(filtered);

    let morph_mount = use_morph(MorphCategory::Nav);
    let read_text_on_mount = value.is_none() || label.is_none();
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        if read_text_on_mount && let Some(el) = event.data().downcast::<web_sys::Element>() {
            let text = el
                .query_selector(".v-combo__label")
                .ok()
                .flatten()
                .and_then(|node| node.text_content())
                .or_else(|| el.text_content())
                .unwrap_or_default()
                .trim()
                .to_string();
            if !text.is_empty() && *dom_text.peek() != text {
                dom_text.set(text);
            }
        }
    });

    let value_for_move = resolved_value.clone();
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if *disabled.peek() || *ctx.disabled.peek() {
            return;
        }
        if let Some(caller) = onpointermove {
            caller.call(event.clone());
        }
        if super::event_helpers::is_pointer_default_prevented(&event) {
            return;
        }
        if !ctx.disable_pointer_selection && !value_for_move.is_empty() {
            ctx.set_active_value(value_for_move.clone(), false);
        }
    });

    let on_mouse_down = use_callback(move |event: MouseEvent| {
        if *disabled.peek() || *ctx.disabled.peek() {
            return;
        }
        if let Some(caller) = onmousedown {
            caller.call(event.clone());
        }
        if super::event_helpers::is_mouse_default_prevented(&event) {
            return;
        }
        // Keep focus inside the input while selecting an option with the pointer.
        event.prevent_default();
    });

    let value_for_click = resolved_value.clone();
    let label_for_click = resolved_label.clone();
    let on_click = use_callback(move |event: MouseEvent| {
        if *disabled.peek() || *ctx.disabled.peek() {
            return;
        }
        if let Some(caller) = onclick {
            caller.call(event.clone());
        }
        if super::event_helpers::is_mouse_default_prevented(&event) {
            return;
        }
        if !value_for_click.is_empty() {
            ctx.set_active_value(value_for_click.clone(), false);
            ctx.select(value_for_click.clone(), label_for_click.clone());
            on_select.call(value_for_click.clone());
        }
    });

    let is_disabled = disabled() || (ctx.disabled)();
    if !visible {
        return rsx! {};
    }

    let identity = adornment_id
        .as_deref()
        .or(value.as_deref())
        .or(label.as_deref())
        .unwrap_or(&resolved_value);
    let trailing = (show_indicator && is_selected_option).then(|| {
        rsx! {
            span {
                class: "v-combo__selected",
                "aria-hidden": "true",
                AnimatedIcon { icon: icons::CHECK, preset: IconMotion::Validation }
            }
        }
    });
    let label_node = rsx! {
        span { class: "v-combo__label", {children} }
    };
    let content = adorn_menu_item(label_node, adornment, identity, false, trailing);

    let mut base = attributes!(div {
        class: "v-menu__item",
        id: item_id,
        role: "option",
        aria_disabled: if is_disabled { "true" } else { "false" },
        aria_selected: if is_highlighted { "true" } else { "false" },
        "data-slot": "combobox-item",
        "data-part": "item",
        // Emit presence-style data attributes as Option<&str> so false omits them (never Rust bool).
        "data-disabled": is_disabled.then_some("true"),
        "data-selected": is_highlighted.then_some("true"),
        "data-selected-option": is_selected_option.then_some("true"),
        "data-value": (!resolved_value.is_empty()).then_some(resolved_value.clone()),
        "cmdk-item": "",
        onmounted: on_mount,
        onpointermove: on_pointer_move,
        onmousedown: on_mouse_down,
        onclick: on_click,
    });
    if let Some(ord) = item_order {
        base.push(style("order", ord));
    }

    rsx! {
        div { ..merge(vec![base, attributes]), {content} }
    }
}

/// Message rendered inside [`ComboboxContent`] when no options match the current query.
#[component]
pub fn ComboboxEmpty(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<ComboboxContext>();
    let count = ctx.filtered.read().count;
    let ready = (ctx.items_ready)();
    let known_empty = ctx.has_options && ctx.options.read().is_empty();
    let show = count == 0 && (ready || known_empty);

    if !show {
        return rsx! {};
    }

    let base = attributes!(div {
        role: "presentation",
        "data-slot": "combobox-empty",
        "data-part": "empty",
        "cmdk-empty": "",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Labeled section of related [`ComboboxItem`] options hidden automatically when no member
/// matches the current query.
#[component]
pub fn ComboboxGroup(
    /// Optional heading rendered above the group's options.
    #[props(into)]
    heading: Option<String>,
    /// Explicit group value; defaults to `heading` when omitted.
    #[props(into)]
    value: Option<String>,
    /// Keep the group visible even when no items match the current query.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<ComboboxContext>();
    let id = crate::id::use_instance_uid();
    let (group_id, heading_id, dom_order) = use_hook(|| {
        (
            format!("cojeev-combobox-group-{id}"),
            format!("cojeev-combobox-group-{id}-heading"),
            ctx.alloc_order(),
        )
    });

    let group_id_for_ctx = group_id.clone();
    use_context_provider(|| GroupContext {
        id: group_id_for_ctx,
        force_mount,
    });

    let reg_id = group_id.clone();
    use_effect(use_reactive((&force_mount,), move |(force_mount,)| {
        let mut groups = ctx.groups.write();
        if let Some(existing) = groups.iter_mut().find(|g| g.id == reg_id) {
            existing.force_mount = force_mount;
            existing.dom_order = dom_order;
        } else {
            groups.push(RegisteredGroup {
                id: reg_id.clone(),
                force_mount,
                dom_order,
            });
        }
    }));

    let drop_id = group_id.clone();
    use_drop(move || {
        let _ = ctx
            .groups
            .try_write()
            .map(|mut groups| groups.retain(|g| g.id != drop_id));
    });

    let search_active = ctx.should_filter && !ctx.query.read().is_empty() && (ctx.items_ready)();
    let filtered = ctx.filtered.read();
    let visible = force_mount || !search_active || filtered.visible_groups.contains(&group_id);
    let heading_order = search_active
        .then(|| filtered.group_heading_order.get(&group_id).copied())
        .flatten();
    drop(filtered);
    let data_value = value
        .as_deref()
        .or(heading.as_deref())
        .map(|s| s.trim().to_string());
    let labelledby = heading.is_some().then_some(heading_id.clone());

    let mut heading_attrs = attributes!(div {
        id: heading_id,
        aria_hidden: "true",
        "cmdk-group-heading": "",
    });
    if let Some(ord) = heading_order {
        heading_attrs.push(style("order", ord));
    }

    let base = attributes!(div {
        role: "presentation",
        "data-slot": "combobox-group",
        "data-part": "group",
        "cmdk-group": "",
        "data-value": data_value,
        hidden: !visible,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            if let Some(text) = heading {
                div { ..heading_attrs, "{text}" }
            }
            div {
                role: "group",
                aria_labelledby: labelledby,
                "cmdk-group-items": "",
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_combobox_hides_controlled_popup_and_excludes_empty_form_field() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Combobox {
                    value: Controlled::Value(None::<String>),
                    default_value: "work",
                    name: "project", form: "settings",
                    open: true, disabled: true,
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let hidden = html
            .split("<input")
            .find(|part| part.contains(r#"name="project""#))
            .unwrap();
        let field = hidden.split('>').next().unwrap();
        for attribute in [
            r#"type="hidden""#,
            r#"form="settings""#,
            r#"value="""#,
            "disabled",
        ] {
            assert!(field.contains(attribute), "{html}");
        }
        assert!(html.contains(r#"aria-expanded="false""#), "{html}");
        assert!(!html.contains("work"), "{html}");
    }

    #[test]
    fn selection_key_avoids_delimiter_collisions() {
        assert_ne!(selection_key_for("a|b", "c"), selection_key_for("a", "b|c"));
        assert_eq!(
            selection_key_for("notes", "Personal notes"),
            "5:notes|14:Personal notes"
        );
    }

    #[test]
    fn selected_label_falls_back_to_value() {
        let opts = vec![
            ComboboxOption::new("notes", "Personal notes"),
            ComboboxOption::new("ideas", "Project ideas"),
        ];
        assert_eq!(selected_label_for("notes", &opts), "Personal notes");
        assert_eq!(selected_label_for("custom", &opts), "custom");
    }

    #[test]
    fn next_enabled_index_clamps_or_wraps() {
        let items = ["a", "b", "c"];
        assert_eq!(next_enabled_index(&items, "", 1, false), Some(0));
        assert_eq!(next_enabled_index(&items, "", -1, false), Some(2));
        assert_eq!(next_enabled_index(&items, "a", -1, false), None);
        assert_eq!(next_enabled_index(&items, "c", 1, false), None);
        assert_eq!(next_enabled_index(&items, "a", -1, true), Some(2));
        assert_eq!(next_enabled_index(&items, "c", 1, true), Some(0));
        assert_eq!(next_enabled_index(&[], "", 1, true), None);
    }

    #[test]
    fn combobox_option_builder_sets_fields() {
        let opt = ComboboxOption::new("archive", "Archive")
            .disabled(true)
            .adornment(ItemAdornmentValue::None);
        assert_eq!(opt.value, "archive");
        assert_eq!(opt.label, "Archive");
        assert!(opt.disabled);
        assert_eq!(opt.adornment, Some(ItemAdornmentValue::None));
    }
}
