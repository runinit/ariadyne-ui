//! Searchable command palette with fuzzy scoring, keyboard navigation, and group/separator hiding.
//!
//! Exports [`Command`], [`CommandDialog`], [`CommandEmpty`], [`CommandGroup`], [`CommandInput`],
//! [`CommandItem`], [`CommandItemVariant`], [`CommandList`], [`CommandSeparator`],
//! [`CommandShortcut`], and [`use_command_results_motion`].
//!
//! Pure fuzzy scoring ([`command_score`]) and entry filtering ([`filter_command_entries`]) are
//! exposed as `pub(crate)` so sibling selection components (such as `combobox`) can share the same
//! ranking logic.
//!
//! Adaptations from upstream React / `cmdk`:
//! - `CommandItem` uses `r#as: Option<AsChild>` instead of `asChild` (per D11) and exposes an
//!   explicit `text_only: bool` prop because Dioxus [`Element`] children are opaque.
//! - Pass `value` (or `adornment_id`) on `CommandItem` when deterministic SSR adornments and
//!   initial filtering are desired; when `value` is omitted, the browser mount reads `textContent`
//!   as a fallback.
//! - `Command`'s `on_select` / filtering / keyboard callbacks use `Callback` and `Controlled`.
//! - When filtering is active, matching items and groups are visually ordered via CSS `order` so
//!   Dioxus's DOM node ownership remains intact while keyboard navigation follows the ranked order.

use super::{
    Dialog, DialogContent, DialogDescription, DialogTitle, Icon, ItemAdornmentValue,
    ScrollAreaList, adorn_item, icons,
};
use crate::{Controlled, controlled::use_controlled_state};
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, FlowOptions, MorphCategory, Mount,
        animation::Transition,
        browser::{
            dom::{self, ElementExt, StyleExt},
            lane::LiveLane,
        },
        choreography::{duration, ease},
        use_behaviour, use_choreography, use_flow_group, use_morph,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{HtmlElement, MutationObserver, MutationObserverInit};

const LABEL_SR_ONLY_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0, 0, 0, 0);white-space:nowrap;border-width:0";

// Exact scoring constants from `cmdk`'s `command-score`.
const SCORE_CONTINUE_MATCH: f64 = 1.0;
const SCORE_SPACE_WORD_JUMP: f64 = 0.9;
const SCORE_NON_SPACE_WORD_JUMP: f64 = 0.8;
const SCORE_CHARACTER_JUMP: f64 = 0.17;
const SCORE_TRANSPOSITION: f64 = 0.1;
const PENALTY_SKIPPED: f64 = 0.999;
const PENALTY_CASE_MISMATCH: f64 = 0.9999;
const PENALTY_NOT_COMPLETE: f64 = 0.99;

fn is_gap(ch: char) -> bool {
    matches!(
        ch,
        '\\' | '/' | '_' | '+' | '.' | '#' | '"' | '@' | '[' | '(' | '{' | '&'
    )
}

fn is_space(ch: char) -> bool {
    ch.is_whitespace() || ch == '-'
}

fn format_input(s: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        for lower in ch.to_lowercase() {
            out.push(if is_space(lower) { ' ' } else { lower });
        }
    }
    out
}

fn index_of_char(haystack: &[char], needle: char, start: usize) -> Option<usize> {
    haystack
        .iter()
        .skip(start)
        .position(|&c| c == needle)
        .map(|offset| start + offset)
}

fn command_score_inner(
    string: &[char],
    abbreviation: &[char],
    lower_string: &[char],
    lower_abbreviation: &[char],
    string_index: usize,
    abbreviation_index: usize,
    memo: &mut HashMap<(usize, usize), f64>,
) -> f64 {
    if abbreviation_index == abbreviation.len() {
        return if string_index == string.len() {
            SCORE_CONTINUE_MATCH
        } else {
            PENALTY_NOT_COMPLETE
        };
    }

    let key = (string_index, abbreviation_index);
    if let Some(&cached) = memo.get(&key) {
        return cached;
    }

    let Some(&abbrev_char) = lower_abbreviation.get(abbreviation_index) else {
        return 0.0;
    };
    let mut index = index_of_char(lower_string, abbrev_char, string_index);
    let mut high_score = 0.0;

    while let Some(idx) = index {
        let mut score = command_score_inner(
            string,
            abbreviation,
            lower_string,
            lower_abbreviation,
            idx + 1,
            abbreviation_index + 1,
            memo,
        );

        if score > high_score {
            if idx == string_index {
                score *= SCORE_CONTINUE_MATCH;
            } else if idx > 0 && string.get(idx - 1).is_some_and(|&c| is_gap(c)) {
                score *= SCORE_NON_SPACE_WORD_JUMP;
                let word_breaks = string[string_index..idx - 1]
                    .iter()
                    .filter(|&&c| is_gap(c))
                    .count();
                if word_breaks > 0 && string_index > 0 {
                    score *= PENALTY_SKIPPED.powi(word_breaks as i32);
                }
            } else if idx > 0 && string.get(idx - 1).is_some_and(|&c| is_space(c)) {
                score *= SCORE_SPACE_WORD_JUMP;
                let space_breaks = string[string_index..idx - 1]
                    .iter()
                    .filter(|&&c| is_space(c))
                    .count();
                if space_breaks > 0 && string_index > 0 {
                    score *= PENALTY_SKIPPED.powi(space_breaks as i32);
                }
            } else {
                score *= SCORE_CHARACTER_JUMP;
                if string_index > 0 {
                    score *= PENALTY_SKIPPED.powi((idx - string_index) as i32);
                }
            }

            if string.get(idx) != abbreviation.get(abbreviation_index) {
                score *= PENALTY_CASE_MISMATCH;
            }
        }

        if idx > 0 && abbreviation_index + 1 < lower_abbreviation.len() {
            let prev_lower = lower_string.get(idx - 1).copied();
            let next_abbrev = lower_abbreviation.get(abbreviation_index + 1).copied();
            let cur_abbrev = lower_abbreviation.get(abbreviation_index).copied();
            let transposed = (score < SCORE_TRANSPOSITION && prev_lower == next_abbrev)
                || (next_abbrev == cur_abbrev && prev_lower != cur_abbrev);
            if transposed {
                let transposed_score = command_score_inner(
                    string,
                    abbreviation,
                    lower_string,
                    lower_abbreviation,
                    idx + 1,
                    abbreviation_index + 2,
                    memo,
                );
                if transposed_score * SCORE_TRANSPOSITION > score {
                    score = transposed_score * SCORE_TRANSPOSITION;
                }
            }
        }

        if score > high_score {
            high_score = score;
        }
        index = index_of_char(lower_string, abbrev_char, idx + 1);
    }

    memo.insert(key, high_score);
    high_score
}

/// Scores how well `search` matches `value` (and optional `keywords`), matching `cmdk`'s
/// `command-score` algorithm. Returns `0.0` when `search` does not match, or a positive score up
/// to `1.0`.
pub(crate) fn command_score(value: &str, search: &str, keywords: &[&str]) -> f64 {
    let combined = if keywords.is_empty() {
        value.to_string()
    } else {
        format!("{value} {}", keywords.join(" "))
    };
    let string: Vec<char> = combined.chars().collect();
    let abbreviation: Vec<char> = search.chars().collect();
    let lower_string = format_input(&combined);
    let lower_abbreviation = format_input(search);
    let mut memo = HashMap::new();
    command_score_inner(
        &string,
        &abbreviation,
        &lower_string,
        &lower_abbreviation,
        0,
        0,
        &mut memo,
    )
}

/// Registered command entry passed to [`filter_command_entries`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CommandFilterEntry<'a> {
    pub id: &'a str,
    pub value: &'a str,
    pub keywords: &'a [String],
    pub group_id: Option<&'a str>,
    pub dom_order: usize,
    pub force_mount: bool,
}

/// Output of filtering and ranking command items and groups.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CommandFilterResult {
    /// Score per item ID (populated when actively filtering).
    pub scores: HashMap<String, f64>,
    /// IDs of items that remain visible.
    pub visible_items: HashSet<String>,
    /// IDs of groups that contain at least one matching item (or are `force_mount`).
    pub visible_groups: HashSet<String>,
    /// CSS `order` value per item ID when actively filtering.
    pub item_order: HashMap<String, i32>,
    /// CSS `order` value per group heading when actively filtering.
    pub group_heading_order: HashMap<String, i32>,
    /// Ordered item IDs (DOM order when unfiltered, score order when filtered).
    pub ordered_items: Vec<String>,
    /// Total count of matching items (matching `cmdk`'s `filtered.count`).
    pub count: usize,
}

/// Filters and ranks items and groups against `search`.
///
/// When `search` is empty or `should_filter` is `false`, all items are kept in DOM order.
/// When a custom `scorer` is provided it is called instead of [`command_score`].
pub(crate) fn filter_command_entries(
    items: &[CommandFilterEntry<'_>],
    groups: &[(String, bool, usize)],
    search: &str,
    should_filter: bool,
    mut scorer: impl FnMut(&str, &str, &[String]) -> f64,
) -> CommandFilterResult {
    let mut sorted_items: Vec<&CommandFilterEntry<'_>> = items.iter().collect();
    sorted_items.sort_by_key(|item| item.dom_order);

    let mut result = CommandFilterResult::default();
    let active_filter = should_filter && !search.is_empty();

    if !active_filter {
        result.count = sorted_items.len();
        for item in &sorted_items {
            result.visible_items.insert(item.id.to_string());
            result.ordered_items.push(item.id.to_string());
        }
        for (group_id, _, _) in groups {
            result.visible_groups.insert(group_id.clone());
        }
        return result;
    }

    let mut group_max_score: HashMap<String, f64> = HashMap::new();
    let mut group_dom_order: HashMap<String, usize> = HashMap::new();
    for (group_id, force_mount, dom_order) in groups {
        group_dom_order.insert(group_id.clone(), *dom_order);
        if *force_mount {
            result.visible_groups.insert(group_id.clone());
        }
    }

    for item in &sorted_items {
        let score = if item.value.is_empty() {
            0.0
        } else {
            scorer(item.value, search, item.keywords)
        };
        result.scores.insert(item.id.to_string(), score);
        if score > 0.0 {
            result.count += 1;
            result.visible_items.insert(item.id.to_string());
            if let Some(group_id) = item.group_id {
                result.visible_groups.insert(group_id.to_string());
                let entry = group_max_score.entry(group_id.to_string()).or_insert(0.0);
                if score > *entry {
                    *entry = score;
                }
            }
        } else if item.force_mount {
            result.visible_items.insert(item.id.to_string());
        }
    }

    // Rank visible groups by descending max score, tie-breaking by DOM order.
    let mut ranked_groups: Vec<(&str, f64, usize)> = groups
        .iter()
        .filter(|(id, _, _)| result.visible_groups.contains(id))
        .map(|(id, _, dom_order)| {
            let max_s = group_max_score.get(id).copied().unwrap_or(0.0);
            (id.as_str(), max_s, *dom_order)
        })
        .collect();
    ranked_groups.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.2.cmp(&b.2)));

    // Emit CSS `order` only when ranking actually diverges from DOM order, keeping computed `order: 0` otherwise.
    let group_order_changed = ranked_groups.windows(2).any(|w| w[0].2 > w[1].2);
    let mut group_rank: HashMap<String, i32> = HashMap::new();
    for (rank, (group_id, _, _)) in ranked_groups.iter().enumerate() {
        let base = (rank as i32) * 1000;
        group_rank.insert((*group_id).to_string(), base);
        if group_order_changed {
            result
                .group_heading_order
                .insert((*group_id).to_string(), base);
        }
    }

    // Rank visible items within their group (or at root level) by descending score.
    let mut ranked_items: Vec<&CommandFilterEntry<'_>> = sorted_items
        .into_iter()
        .filter(|item| result.visible_items.contains(item.id))
        .collect();
    ranked_items.sort_by(|a, b| {
        let ga = a
            .group_id
            .and_then(|g| group_rank.get(g).copied())
            .unwrap_or(i32::MAX / 2);
        let gb = b
            .group_id
            .and_then(|g| group_rank.get(g).copied())
            .unwrap_or(i32::MAX / 2);
        ga.cmp(&gb)
            .then_with(|| {
                let sa = result.scores.get(a.id).copied().unwrap_or(0.0);
                let sb = result.scores.get(b.id).copied().unwrap_or(0.0);
                sb.total_cmp(&sa)
            })
            .then_with(|| a.dom_order.cmp(&b.dom_order))
    });

    let item_order_changed = group_order_changed
        || ranked_items
            .windows(2)
            .any(|w| w[0].dom_order > w[1].dom_order);
    for (idx, item) in ranked_items.iter().enumerate() {
        if item_order_changed {
            let group_base = item
                .group_id
                .and_then(|g| group_rank.get(g).copied())
                .unwrap_or(1_000_000);
            // Heading sits at group_base, items sit after it at group_base + 1 + idx.
            result
                .item_order
                .insert(item.id.to_string(), group_base + 1 + (idx as i32));
        }
        result.ordered_items.push(item.id.to_string());
    }

    result
}

/// Decides which separators stay visible given a sequence of `(is_separator, is_visible)` slots
/// so leading, trailing, and consecutive separators are hidden automatically.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn visible_separators(slots: &[(bool, bool)]) -> Vec<bool> {
    let mut out = vec![false; slots.len()];
    let mut saw_item = false;
    let mut last_sep_idx: Option<usize> = None;

    for (idx, &(is_sep, is_visible)) in slots.iter().enumerate() {
        if is_sep {
            if is_visible && saw_item && last_sep_idx.is_none() {
                last_sep_idx = Some(idx);
            }
        } else if is_visible {
            if let Some(sep_idx) = last_sep_idx.take() {
                out[sep_idx] = true;
            }
            saw_item = true;
        }
    }

    out
}

/// Custom filter callback matching `cmdk`'s `filter(value, search, keywords) => score`.
pub type CommandFilter = Callback<(String, String, Vec<String>), f64>;

/// Visual tone for [`CommandItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CommandItemVariant {
    /// Standard command row.
    #[default]
    Default,
    /// Destructive action highlighted with danger ink and border.
    Danger,
}

#[derive(Clone)]
struct RegisteredItem {
    id: String,
    value: String,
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

#[derive(Clone, Copy)]
struct CommandContext {
    input_id: Memo<String>,
    list_id: Memo<String>,
    label_id: Memo<String>,
    search: Signal<String>,
    selected_value: Memo<String>,
    set_selected_value: Callback<String>,
    should_filter: bool,
    loop_nav: bool,
    disable_pointer_selection: bool,
    items: Signal<Vec<RegisteredItem>>,
    groups: Signal<Vec<RegisteredGroup>>,
    filtered: Memo<CommandFilterResult>,
    selected_item_id: Memo<Option<String>>,
    items_ready: Signal<bool>,
    next_order: CopyValue<usize>,
    input_el: Signal<Option<HtmlElement>>,
    list_el: Signal<Option<HtmlElement>>,
}

impl CommandContext {
    fn alloc_order(&mut self) -> usize {
        let current = *self.next_order.peek();
        self.next_order.set(current + 1);
        current
    }

    fn enabled_ordered_items(&self) -> Vec<RegisteredItem> {
        let filtered = self.filtered.peek();
        let all = self.items.peek();
        let by_id: HashMap<&str, &RegisteredItem> =
            all.iter().map(|i| (i.id.as_str(), i)).collect();
        filtered
            .ordered_items
            .iter()
            .filter_map(|id| by_id.get(id.as_str()).copied())
            .filter(|item| !(item.disabled)())
            .cloned()
            .collect()
    }

    fn focus_input_or_list(&self) {
        if !BROWSER {
            return;
        }
        let active_is_command = dom::document()
            .and_then(|d| d.active_element())
            .is_some_and(|el| el.has_attribute("cmdk-input") || el.has_attribute("cmdk-root"));
        if !active_is_command {
            return;
        }
        if let Some(input) = self.input_el.peek().as_ref() {
            let _ = input.focus();
        } else if let Some(list) = self.list_el.peek().as_ref() {
            let _ = list.focus();
        }
    }

    fn scroll_selected_into_view(&self, item_id: &str) {
        if !BROWSER {
            return;
        }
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

    fn select_item_value(&mut self, value: String, scroll: bool) {
        let current = self.selected_value.peek().clone();
        if current == value {
            return;
        }
        self.focus_input_or_list();
        self.set_selected_value.call(value.clone());
        if scroll && let Some(item) = self.items.peek().iter().find(|i| i.value == value) {
            self.scroll_selected_into_view(&item.id);
        }
    }

    fn select_index(&mut self, idx: usize) {
        let enabled = self.enabled_ordered_items();
        if let Some(item) = enabled.get(idx) {
            self.select_item_value(item.value.clone(), true);
        }
    }

    fn select_last(&mut self) {
        let enabled = self.enabled_ordered_items();
        if let Some(last) = enabled.last() {
            self.select_item_value(last.value.clone(), true);
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let enabled = self.enabled_ordered_items();
        if enabled.is_empty() {
            return;
        }
        let current = self.selected_value.peek().clone();
        let pos = enabled
            .iter()
            .position(|item| item.value == current)
            .map_or(
                if delta > 0 {
                    -1
                } else {
                    enabled.len() as isize
                },
                |i| i as isize,
            );
        let raw = pos + delta;
        let target_idx = if self.loop_nav {
            if raw < 0 {
                enabled.len() - 1
            } else if raw >= enabled.len() as isize {
                0
            } else {
                raw as usize
            }
        } else if raw < 0 || raw >= enabled.len() as isize {
            return;
        } else {
            raw as usize
        };
        if let Some(item) = enabled.get(target_idx) {
            self.select_item_value(item.value.clone(), true);
        }
    }

    fn move_group(&mut self, delta: isize) {
        let enabled = self.enabled_ordered_items();
        if enabled.is_empty() {
            return;
        }
        let current = self.selected_value.peek().clone();
        let current_group = enabled
            .iter()
            .find(|item| item.value == current)
            .and_then(|item| item.group_id.as_deref());

        let Some(cur_gid) = current_group else {
            self.move_selection(delta);
            return;
        };

        // Collect unique group order from enabled items.
        let mut group_order: Vec<&str> = Vec::new();
        for item in &enabled {
            if let Some(gid) = item.group_id.as_deref()
                && !group_order.contains(&gid)
            {
                group_order.push(gid);
            }
        }
        let Some(cur_pos) = group_order.iter().position(|&g| g == cur_gid) else {
            self.move_selection(delta);
            return;
        };
        let next_pos = cur_pos as isize + delta;
        if next_pos < 0 || next_pos >= group_order.len() as isize {
            self.move_selection(delta);
            return;
        }
        let target_gid = group_order[next_pos as usize];
        if let Some(target_item) = enabled
            .iter()
            .find(|item| item.group_id.as_deref() == Some(target_gid))
        {
            self.select_item_value(target_item.value.clone(), true);
        } else {
            self.move_selection(delta);
        }
    }

    fn trigger_selected(&mut self) {
        let current = self.selected_value.peek().clone();
        if current.is_empty() {
            return;
        }
        let filtered = self.filtered.peek();
        let found = self
            .items
            .peek()
            .iter()
            .find(|item| {
                !(item.disabled)()
                    && item.value == current
                    && filtered.visible_items.contains(&item.id)
            })
            .map(|item| (item.on_select, item.value.clone()));
        if let Some((cb, val)) = found {
            cb.call(val);
        }
    }
}

fn scroll_into_view_nearest(el: &web_sys::Element) {
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"block".into(), &"nearest".into());
    if let Ok(func) = js_sys::Reflect::get(el, &"scrollIntoView".into())
        && let Ok(func) = func.dyn_into::<js_sys::Function>()
    {
        let _ = func.call1(el, &opts);
    }
}

#[derive(Clone)]
struct GroupContext {
    id: String,
    force_mount: bool,
}

fn attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name == name {
            match &attr.value {
                AttributeValue::Text(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

/// Owned observer guard for [`use_command_results_motion`].
struct ResultsMotionGuard {
    node: HtmlElement,
    lane: Rc<LiveLane>,
    observer: MutationObserver,
    _closure: Closure<dyn FnMut(js_sys::Array)>,
}

impl Drop for ResultsMotionGuard {
    fn drop(&mut self) {
        self.observer.disconnect();
        self.lane.stop();
        self.node.style_to("--command-results-opacity", "");
    }
}

fn results_signature(node: &web_sys::Element) -> String {
    let mut out = String::new();
    if let Ok(items) = node.query_selector_all("[cmdk-item]") {
        for i in 0..items.length() {
            if let Some(el) = items
                .item(i)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
            {
                if !out.is_empty() {
                    out.push('|');
                }
                out.push_str(&el.id());
            }
        }
    }
    out.push(':');
    let has_empty = node.query_selector("[cmdk-empty]").ok().flatten().is_some();
    out.push_str(if has_empty { "true" } else { "false" });
    out
}

/// Coordinates a brief opacity pulse on the persistent results container when filtered items or
/// empty-state membership change.
pub fn use_command_results_motion() -> Mount {
    let timing = use_choreography();
    let quiet_cell = use_hook(|| Rc::new(Cell::new(timing.peek().quiet)));
    let active_lane = use_hook(|| Rc::new(RefCell::new(None::<Rc<LiveLane>>)));

    {
        let quiet_cell = Rc::clone(&quiet_cell);
        let active_lane = Rc::clone(&active_lane);
        use_effect(move || {
            let quiet = timing().quiet;
            quiet_cell.set(quiet);
            if quiet && let Some(lane) = active_lane.borrow().as_ref() {
                lane.jump(1.0);
            }
        });
    }

    let quiet_for_mount = Rc::clone(&quiet_cell);
    let lane_for_mount = Rc::clone(&active_lane);
    use_behaviour(move |node: HtmlElement| {
        if !BROWSER {
            return None;
        }
        let paint_node = node.clone();
        let lane = Rc::new(LiveLane::new(1.0, move |value| {
            paint_node.style_to("--command-results-opacity", &value.to_string());
        }));
        *lane_for_mount.borrow_mut() = Some(Rc::clone(&lane));

        let prev = Rc::new(RefCell::new(results_signature(&node)));
        let revision = Rc::new(Cell::new(0u32));
        let quiet = Rc::clone(&quiet_for_mount);
        let lane_cb = Rc::clone(&lane);
        let node_cb = node.clone();

        let closure = Closure::<dyn FnMut(js_sys::Array)>::new(move |_records: js_sys::Array| {
            let next = results_signature(&node_cb);
            if *prev.borrow() == next {
                return;
            }
            *prev.borrow_mut() = next;
            let rev = revision.get() + 1;
            revision.set(rev);
            node_cb.attr("data-results-revision", &rev.to_string());
            if quiet.get() {
                lane_cb.jump(1.0);
            } else {
                lane_cb.jump(0.86);
                lane_cb.to(1.0, Transition::tween(duration::QUICK, ease::ENTER), || {});
            }
        });

        let observer = MutationObserver::new(closure.as_ref().unchecked_ref()).ok()?;
        let init = MutationObserverInit::new();
        init.set_child_list(true);
        init.set_subtree(true);
        let _ = observer.observe_with_options(&node, &init);

        Some(ResultsMotionGuard {
            node,
            lane,
            observer,
            _closure: closure,
        })
    })
}

/// Root container for a searchable command list with keyboard navigation and filtering.
#[component]
pub fn Command(
    /// Accessible label rendered inside the hidden `<label cmdk-label>`. Falls back to
    /// `aria-label` in `attributes`.
    #[props(default, into)]
    label: Option<String>,
    /// Controlled selected item value.
    #[props(default, into)]
    value: Controlled<Option<String>>,
    /// Initial selected item value when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Called when the highlighted/selected item value changes.
    #[props(default)]
    on_value_change: Callback<Option<String>>,
    /// Custom filter scoring function `(value, search, keywords) -> score`.
    filter: Option<CommandFilter>,
    /// Automatically filter and rank items against the search query.
    #[props(default = true)]
    should_filter: bool,
    /// Wrap arrow navigation from last item to first and vice versa.
    #[props(default)]
    r#loop: bool,
    /// Ignore pointer hover selection when `true`.
    #[props(default)]
    disable_pointer_selection: bool,
    /// Enable `Ctrl+N`/`J`/`P`/`K` bindings for moving selection.
    #[props(default = true)]
    vim_bindings: bool,
    /// Optional keydown handler chained before the command's own key navigation.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base_id = crate::id::use_instance_uid();
    let input_id = use_memo(move || format!("cojeev-command-{base_id}-input"));
    let list_id = use_memo(move || format!("cojeev-command-{base_id}-list"));
    let label_id = use_memo(move || format!("cojeev-command-{base_id}-label"));

    let search = use_signal(String::new);
    let controlled = value.is_controlled();
    let (selection, change) = use_controlled_state(value, default_value, on_value_change);
    let selected_value = use_memo(move || selection().unwrap_or_default());
    let set_selected_value = use_callback(move |next: String| {
        change.call((!next.is_empty()).then_some(next));
    });
    let items = use_signal(Vec::<RegisteredItem>::new);
    let groups = use_signal(Vec::<RegisteredGroup>::new);
    let mut items_ready = use_signal(|| false);
    let next_order = use_hook(|| CopyValue::new(0usize));
    let input_el = use_signal(|| None::<HtmlElement>);
    let list_el = use_signal(|| None::<HtmlElement>);

    let filtered = use_memo(move || {
        let current_search = search.read();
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

    let selected_item_id = use_memo(move || {
        let val = selected_value.read();
        if val.is_empty() {
            return None;
        }
        let filtered_now = filtered.read();
        items
            .read()
            .iter()
            .find(|item| item.value == *val && filtered_now.visible_items.contains(&item.id))
            .map(|item| item.id.clone())
    });

    let mut ctx = use_context_provider(|| CommandContext {
        input_id,
        list_id,
        label_id,
        search,
        selected_value,
        set_selected_value,
        should_filter,
        loop_nav: r#loop,
        disable_pointer_selection,
        items,
        groups,
        filtered,
        selected_item_id,
        items_ready,
        next_order,
        input_el,
        list_el,
    });

    // Mark items ready on the client and keep a valid non-disabled selection whenever search or
    // registered items change (matching `cmdk`'s `W()`).
    use_effect(use_reactive(&controlled, move |controlled| {
        let _ = search();
        let filtered_now = filtered();
        let all_items = items();
        if !*items_ready.peek() {
            items_ready.set(true);
        }
        let current = selected_value.peek().clone();
        let current_valid = !current.is_empty()
            && all_items.iter().any(|item| {
                !(item.disabled)()
                    && item.value == current
                    && filtered_now.visible_items.contains(&item.id)
            });
        if !current_valid && !controlled {
            let by_id: HashMap<&str, &RegisteredItem> =
                all_items.iter().map(|i| (i.id.as_str(), i)).collect();
            let first_enabled = filtered_now
                .ordered_items
                .iter()
                .filter_map(|id| by_id.get(id.as_str()).copied())
                .find(|item| !(item.disabled)());
            if let Some(first) = first_enabled {
                if current != first.value {
                    set_selected_value.call(first.value.clone());
                }
            } else if !current.is_empty() {
                set_selected_value.call(String::new());
            }
        }
    }));

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let label_text = label.or_else(|| attr_text(&attributes, "aria-label"));

    let on_key_down = use_callback(move |event: KeyboardEvent| {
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
                if mods.meta() {
                    ctx.select_last();
                } else if mods.alt() {
                    ctx.move_group(1);
                } else {
                    ctx.move_selection(1);
                }
            }
            Key::ArrowUp => {
                event.prevent_default();
                if mods.meta() {
                    ctx.select_index(0);
                } else if mods.alt() {
                    ctx.move_group(-1);
                } else {
                    ctx.move_selection(-1);
                }
            }
            Key::Character(ref ch) if vim_bindings && mods.ctrl() => {
                let lower = ch.to_ascii_lowercase();
                if lower == "n" || lower == "j" {
                    event.prevent_default();
                    if mods.meta() {
                        ctx.select_last();
                    } else if mods.alt() {
                        ctx.move_group(1);
                    } else {
                        ctx.move_selection(1);
                    }
                } else if lower == "p" || lower == "k" {
                    event.prevent_default();
                    if mods.meta() {
                        ctx.select_index(0);
                    } else if mods.alt() {
                        ctx.move_group(-1);
                    } else {
                        ctx.move_selection(-1);
                    }
                }
            }
            Key::Home => {
                event.prevent_default();
                ctx.select_index(0);
            }
            Key::End => {
                event.prevent_default();
                ctx.select_last();
            }
            Key::Enter => {
                event.prevent_default();
                ctx.trigger_selected();
            }
            _ => {}
        }
    });

    let base = attributes!(div {
        class: "v-cmd",
        "data-slot": "command",
        "data-part": "root",
        "data-command": "",
        "cmdk-root": "",
        tabindex: "-1",
        onmounted: morph_mount,
        onkeydown: on_key_down,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            label {
                "cmdk-label": "",
                r#for: (ctx.input_id)(),
                id: (ctx.label_id)(),
                style: LABEL_SR_ONLY_STYLE,
                if let Some(text) = label_text {
                    "{text}"
                }
            }
            {children}
        }
    }
}

/// Modal dialog wrapper presenting a [`Command`] palette with screen-reader title and description.
#[component]
pub fn CommandDialog(
    /// Controlled open state.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called when the dialog opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Traps keyboard focus and marks `aria-modal="true"` when `true`.
    #[props(default = true)]
    modal: bool,
    /// Accessible screen-reader title for the palette dialog.
    #[props(default = "Command palette".to_string())]
    title: String,
    /// Accessible screen-reader description for the palette dialog.
    #[props(default = "Search for a command to run.".to_string())]
    description: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        Dialog {
            open,
            default_open,
            on_open_change,
            modal,
            DialogContent {
                attributes: attributes!(div { class: "p-0" }),
                DialogTitle {
                    attributes: attributes!(h2 { class: "sr-only" }),
                    "{title}"
                }
                DialogDescription {
                    attributes: attributes!(p { class: "sr-only" }),
                    "{description}"
                }
                Command {
                    attributes,
                    {children}
                }
            }
        }
    }
}

/// Search field for filtering commands, with optional leading and trailing slots.
#[component]
pub fn CommandInput(
    /// Controlled search query.
    #[props(default, into)]
    value: Controlled<String>,
    /// Called whenever the search query changes.
    #[props(default)]
    on_value_change: Callback<String>,
    /// Leading slot rendered before the input; defaults to [`icons::SEARCH`].
    leading: Option<Element>,
    /// Trailing slot rendered after the input.
    trailing: Option<Element>,
    /// Optional input handler chained before the command's search update.
    oninput: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let mut ctx = use_context::<CommandContext>();
    let wrapper_mount = use_morph(MorphCategory::Inputs);

    let (query, change) = use_controlled_state(value, ctx.search.peek().clone(), on_value_change);
    use_effect(move || {
        let next = query();
        if *ctx.search.peek() != next {
            ctx.search.set(next);
        }
    });
    let input_value = query();
    let active_descendant = (ctx.selected_item_id)();

    let value_attr = input_value.clone();
    use_effect(use_reactive((&value_attr,), move |(val,)| {
        if let Some(el) = (ctx.input_el)()
            && BROWSER
        {
            let _ = el.set_attribute("value", &val);
        }
    }));

    let on_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.input_el.set(el);
    });

    let on_input = use_callback(move |event: FormEvent| {
        if let Some(caller) = oninput {
            caller.call(event.clone());
        }
        if !super::event_helpers::is_form_default_prevented(&event) {
            change.call(event.value());
        }
    });

    let base = attributes!(input {
        r#type: "text",
        id: (ctx.input_id)(),
        role: "combobox",
        aria_autocomplete: "list",
        aria_expanded: "true",
        aria_controls: (ctx.list_id)(),
        aria_labelledby: (ctx.label_id)(),
        aria_activedescendant: active_descendant,
        "aria-label": "Search commands",
        autocomplete: "off",
        autocorrect: "off",
        spellcheck: "false",
        "data-slot": "command-input",
        "data-part": "trigger",
        "cmdk-input": "",
        value: input_value,
        onmounted: on_mount,
        oninput: on_input,
    });

    rsx! {
        div {
            "data-slot": "command-input-wrapper",
            class: "v-cmd__input",
            onmounted: wrapper_mount,
            if let Some(node) = leading {
                {node}
            } else {
                Icon { icon: icons::SEARCH }
            }
            input { ..merge(vec![base, attributes]) }
            if let Some(node) = trailing {
                {node}
            }
        }
    }
}

/// Scrollable listbox containing command groups, items, separators, and empty state.
#[component]
pub fn CommandList(
    /// Accessible label for the command listbox.
    #[props(default = "Suggestions".to_string(), into)]
    label: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<CommandContext>();
    let group_mount = use_flow_group(FlowOptions {
        items: Some(".v-menu__item"),
        active: Some("[aria-selected=true]"),
        ..Default::default()
    });
    let results_mount = use_command_results_motion();
    let sizer_resize = use_behaviour(move |sizer: HtmlElement| {
        if !BROWSER {
            return None;
        }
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
    });

    let on_mount = use_callback(move |event: MountedEvent| {
        group_mount.call(event.clone());
        results_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.list_el.set(el);
    });

    let active_descendant = (ctx.selected_item_id)();
    let base = attributes!(div {
        class: "v-cmd__list v-command-results",
        id: (ctx.list_id)(),
        role: "listbox",
        tabindex: "-1",
        aria_activedescendant: active_descendant,
        "aria-label": label,
        "data-slot": "command-list",
        "data-part": "content",
        "cmdk-list": "",
        onmounted: on_mount,
    });

    rsx! {
        ScrollAreaList {
            div { ..merge(vec![base, attributes]),
                div {
                    "cmdk-list-sizer": "",
                    onmounted: sizer_resize,
                    {children}
                }
            }
        }
    }
}

/// Message rendered inside [`CommandList`] when no items match the current search query.
#[component]
pub fn CommandEmpty(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<CommandContext>();
    let count = ctx.filtered.read().count;
    let ready = (ctx.items_ready)();
    let has_search = !ctx.search.read().is_empty();
    let show = count == 0 && (ready || has_search);

    if !show {
        return rsx! {};
    }

    let base = attributes!(div {
        class: "v-cmd__empty",
        role: "presentation",
        "data-slot": "command-empty",
        "data-part": "empty",
        "cmdk-empty": "",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Labeled section of related [`CommandItem`] rows. Hidden automatically when filtering leaves no
/// matching items inside the group.
#[component]
pub fn CommandGroup(
    /// Optional heading rendered above the group's items.
    heading: Option<String>,
    /// Explicit group value; defaults to `heading` when omitted.
    value: Option<String>,
    /// Keep the group visible even when no items match the current search.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<CommandContext>();
    let id = crate::id::use_instance_uid();
    let (group_id, heading_id, dom_order) = use_hook(|| {
        (
            format!("cojeev-command-group-{id}"),
            format!("cojeev-command-group-{id}-heading"),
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

    let search_active = ctx.should_filter && !ctx.search.read().is_empty();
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
        "data-slot": "command-group",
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

/// Selectable command row with automatic visual adornment and hover/keyboard highlight state.
#[component]
pub fn CommandItem(
    /// Explicit command value used for filtering, selection, and `on_select`.
    /// When omitted, the mounted element's trimmed `textContent` is used as a fallback.
    value: Option<String>,
    /// Extra search terms matched alongside `value`.
    #[props(default)]
    keywords: Vec<String>,
    /// Prevents pointer hover, clicking, and keyboard navigation from selecting this item.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Keep the item mounted even when the current search does not match.
    #[props(default)]
    force_mount: bool,
    /// Called with the item's value when clicked or activated via `Enter`.
    #[props(default)]
    on_select: Callback<String>,
    /// Visual tone (`default` or `danger`).
    #[props(default)]
    variant: CommandItemVariant,
    /// Optional adornment override (`Auto`, `None`, `Config`, or `Custom`).
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for deterministic adornment derivation.
    adornment_id: Option<String>,
    /// Marks the item as containing plain text only so layout drops the icon column when unadorned.
    #[props(default)]
    text_only: bool,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Optional click handler chained before item selection.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional pointer-move handler chained before hover selection.
    onpointermove: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<CommandContext>();
    let group_ctx = try_use_context::<GroupContext>();
    let group_id = group_ctx.as_ref().map(|g| g.id.clone());
    let effective_force_mount = force_mount || group_ctx.as_ref().is_some_and(|g| g.force_mount);

    let id = crate::id::use_instance_uid();
    let (auto_item_id, dom_order) =
        use_hook(|| (format!("cojeev-command-item-{id}"), ctx.alloc_order()));
    let item_id = attr_text(&attributes, "id").unwrap_or(auto_item_id);

    let mut dom_text = use_signal(String::new);
    let resolved_value = value
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(&*dom_text);
    let normalized_keywords: Vec<String> = keywords.iter().map(|s| s.trim().to_string()).collect();

    let reg_id = item_id.clone();
    let reg_value = resolved_value.clone();
    let reg_keywords = normalized_keywords.clone();
    let reg_group_id = group_id.clone();
    use_effect(use_reactive(
        (
            &reg_id,
            &reg_value,
            &reg_keywords,
            &reg_group_id,
            &disabled,
            &effective_force_mount,
            &on_select,
        ),
        move |(rid, val, kw, gid, dis, fm, cb)| {
            let mut items = ctx.items.write();
            if let Some(existing) = items.iter_mut().find(|i| i.id == rid) {
                if existing.value == val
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

    let search_active = ctx.should_filter && !ctx.search.read().is_empty();
    let filtered = ctx.filtered.read();
    let visible =
        effective_force_mount || !search_active || filtered.visible_items.contains(&item_id);

    let selected = !resolved_value.is_empty() && *ctx.selected_value.read() == resolved_value;
    let item_order = search_active
        .then(|| filtered.item_order.get(&item_id).copied())
        .flatten();
    drop(filtered);

    let morph_mount = use_morph(MorphCategory::Nav);
    let read_text_on_mount = value.is_none();
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        if read_text_on_mount && let Some(el) = event.data().downcast::<web_sys::Element>() {
            let text = el.text_content().unwrap_or_default().trim().to_string();
            if !text.is_empty() && *dom_text.peek() != text {
                dom_text.set(text);
            }
        }
    });

    let value_for_move = resolved_value.clone();
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if *disabled.peek() {
            return;
        }
        if let Some(caller) = onpointermove {
            caller.call(event.clone());
        }
        if super::event_helpers::is_pointer_default_prevented(&event) {
            return;
        }
        if !ctx.disable_pointer_selection && !value_for_move.is_empty() {
            ctx.select_item_value(value_for_move.clone(), false);
        }
    });

    let value_for_click = resolved_value.clone();
    let on_click = use_callback(move |event: MouseEvent| {
        if *disabled.peek() {
            return;
        }
        if let Some(caller) = onclick {
            caller.call(event.clone());
        }
        if super::event_helpers::is_mouse_default_prevented(&event) {
            return;
        }
        if !value_for_click.is_empty() {
            ctx.select_item_value(value_for_click.clone(), false);
        }
        on_select.call(value_for_click.clone());
    });

    let is_disabled = disabled();
    if !visible {
        return rsx! {};
    }

    let class = match variant {
        CommandItemVariant::Default => "v-menu__item",
        CommandItemVariant::Danger => "v-menu__item -danger",
    };
    let identity = adornment_id
        .as_deref()
        .or(value.as_deref())
        .unwrap_or(&resolved_value);
    let content = adorn_item(children, adornment, identity, r#as.is_some(), None);

    let mut base = attributes!(div {
        class,
        id: item_id,
        role: "option",
        aria_disabled: if is_disabled { "true" } else { "false" },
        aria_selected: if selected { "true" } else { "false" },
        "data-slot": "command-item",
        "data-part": "item",
        "data-text-only": text_only.then_some(""),
        // Emit presence-style data attributes as Option<&str> so false omits them (never Rust bool).
        "data-disabled": is_disabled.then_some("true"),
        "data-selected": selected.then_some("true"),
        "data-value": (!resolved_value.is_empty()).then_some(resolved_value.clone()),
        "cmdk-item": "",
        onmounted: on_mount,
        onpointermove: on_pointer_move,
        onclick: on_click,
    });
    if let Some(ord) = item_order {
        base.push(style("order", ord));
    }
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { div { ..merged, {content} } },
    }
}

/// Horizontal divider between groups in [`CommandList`]. Hidden while filtering unless
/// `always_render` is `true`.
#[component]
pub fn CommandSeparator(
    /// Keep the separator rendered while a search query is active.
    #[props(default)]
    always_render: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_context::<CommandContext>();
    let searching = !(ctx.search)().is_empty();
    if !always_render && searching {
        return rsx! {};
    }

    let base = attributes!(div {
        class: "v-menu__sep",
        role: "separator",
        "data-slot": "command-separator",
        "data-part": "separator",
        "cmdk-separator": "",
    });
    rsx! {
        div { ..merge(vec![base, attributes]) }
    }
}

/// Trailing keyboard shortcut hint inside a [`CommandItem`]. Shortcut text alone does not bind a
/// global hotkey.
#[component]
pub fn CommandShortcut(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-kbd ml-auto",
        "data-slot": "command-shortcut",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(actual: f64, expected: f64, label: &str) {
        assert!(
            (actual - expected).abs() < 1e-12,
            "{label}: expected {expected}, got {actual}"
        );
    }

    #[test]
    fn command_score_matches_cmdk_vectors() {
        let cases: &[(&str, &str, &[&str], f64)] = &[
            ("New note", "new", &[], 0.989901),
            ("New note", "note", &[], 0.9),
            ("New note", "nn", &[], 0.8909109000000001),
            ("New note", "ne", &[], 0.989901),
            ("New note", "xyz", &[], 0.0),
            ("New note", "NEW", &[], 0.9898020099),
            ("New note", "new note", &[], 0.9999),
            ("Reading list", "list", &[], 0.9),
            ("Archive", "old", &["old", "hidden"], 0.891),
            ("project/command.rs", "cmd", &[], 0.022797382041267692),
            ("hello_world", "w", &[], 0.792),
            ("alpha-beta", "beta", &[], 0.9),
            ("Save document", "sv", &[], 0.16811488683),
            ("Save document", "save", &[], 0.989901),
            ("Save document", "", &[], 0.99),
            ("Open settings", "set", &["preferences", "config"], 0.891),
            ("Open settings", "pref", &["preferences", "config"], 0.891),
            ("New note", "nwo", &[], 0.028522400279108562),
        ];

        for &(value, search, keywords, expected) in cases {
            let actual = command_score(value, search, keywords);
            approx_eq(
                actual,
                expected,
                &format!("{value:?} / {search:?} / {keywords:?}"),
            );
        }
    }

    #[test]
    fn filter_entries_hides_empty_groups_and_ranks_matches() {
        let kw_archive = vec!["old".to_string(), "hidden".to_string()];
        let items = vec![
            CommandFilterEntry {
                id: "i1",
                value: "New note",
                keywords: &[],
                group_id: Some("g1"),
                dom_order: 0,
                force_mount: false,
            },
            CommandFilterEntry {
                id: "i2",
                value: "Reading list",
                keywords: &[],
                group_id: Some("g1"),
                dom_order: 1,
                force_mount: false,
            },
            CommandFilterEntry {
                id: "i3",
                value: "Archive",
                keywords: &kw_archive,
                group_id: Some("g2"),
                dom_order: 2,
                force_mount: false,
            },
        ];
        let groups = vec![("g1".to_string(), false, 0), ("g2".to_string(), false, 1)];

        // Keyword match keeps only g2 visible.
        let filtered = filter_command_entries(&items, &groups, "old", true, |v, s, kw| {
            let refs: Vec<&str> = kw.iter().map(String::as_str).collect();
            command_score(v, s, &refs)
        });
        assert_eq!(filtered.count, 1);
        assert!(filtered.visible_items.contains("i3"));
        assert!(!filtered.visible_items.contains("i1"));
        assert!(filtered.visible_groups.contains("g2"));
        assert!(!filtered.visible_groups.contains("g1"));

        // Zero matches yields empty count and no visible groups.
        let empty = filter_command_entries(&items, &groups, "zzzz", true, |v, s, kw| {
            let refs: Vec<&str> = kw.iter().map(String::as_str).collect();
            command_score(v, s, &refs)
        });
        assert_eq!(empty.count, 0);
        assert!(empty.visible_items.is_empty());
        assert!(empty.visible_groups.is_empty());

        // should_filter = false keeps everything in DOM order.
        let unfiltered = filter_command_entries(&items, &groups, "zzzz", false, |v, s, kw| {
            let refs: Vec<&str> = kw.iter().map(String::as_str).collect();
            command_score(v, s, &refs)
        });
        assert_eq!(unfiltered.count, 3);
        assert_eq!(unfiltered.ordered_items, vec!["i1", "i2", "i3"]);
        assert!(unfiltered.visible_groups.contains("g1"));
        assert!(unfiltered.visible_groups.contains("g2"));
    }

    #[test]
    fn filter_entries_supports_custom_scorer() {
        let items = vec![
            CommandFilterEntry {
                id: "a",
                value: "alpha",
                keywords: &[],
                group_id: None,
                dom_order: 0,
                force_mount: false,
            },
            CommandFilterEntry {
                id: "b",
                value: "beta",
                keywords: &[],
                group_id: None,
                dom_order: 1,
                force_mount: false,
            },
        ];
        let result = filter_command_entries(&items, &[], "custom", true, |v, _, _| {
            if v == "beta" { 1.0 } else { 0.0 }
        });
        assert_eq!(result.count, 1);
        assert_eq!(result.ordered_items, vec!["b"]);
    }

    #[test]
    fn visible_separators_hides_leading_trailing_and_adjacent() {
        // (is_separator, is_visible)
        assert_eq!(
            visible_separators(&[
                (true, true),   // leading
                (false, true),  // item
                (true, true),   // between two items -> keep
                (true, true),   // adjacent -> hide
                (false, false), // hidden item
                (false, true),  // visible item
                (true, true),   // trailing
            ]),
            vec![false, false, true, false, false, false, false]
        );
    }
}
