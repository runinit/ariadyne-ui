//! Page selection and caller-owned actions for records and tables.

use super::{
    AnimatedIcon, Button, ButtonSize, ButtonVariant, Checkbox, CheckboxState, Direction, IconSize,
    icons, resolve_direction, use_direction,
};
use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{
        BROWSER, MorphCategory, capture_active_element, focusable_descendants, use_choreography,
        use_live_behaviour, use_morph,
    },
};
use dioxus::prelude::*;
use std::collections::HashSet;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// A stable record key and its eligibility for bulk operations.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BulkSelectableItem {
    /// Application key, independent of sorting or pagination.
    pub id: String,
    /// Locked records never participate in selection or resolution.
    pub disabled: bool,
}

impl BulkSelectableItem {
    /// Creates an eligible record.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            disabled: false,
        }
    }

    /// Sets whether this record is locked.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// How a selection identifies its records.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BulkSelectionScope {
    /// Explicit keys, possibly from several pages.
    #[default]
    Items,
    /// The current filtered result, minus exclusions.
    AllMatching,
}

impl BulkSelectionScope {
    /// Value of the bar's `data-scope` attribute.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Items => "items",
            Self::AllMatching => "all-matching",
        }
    }
}

/// Call [`Self::on_filter_change`] when the query changes. Counts always exclude locked rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BulkSelection {
    /// Explicitly selected keys.
    Items(Vec<String>),
    /// Every eligible result for this query except the listed keys.
    AllMatching {
        /// Keys removed from the matching results.
        excluded: Vec<String>,
    },
}

impl Default for BulkSelection {
    fn default() -> Self {
        Self::empty()
    }
}

fn unique_ids(ids: impl IntoIterator<Item = impl Into<String>>) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.into_iter()
        .map(Into::into)
        .filter(|id: &String| !id.trim().is_empty() && seen.insert(id.clone()))
        .collect()
}

fn unique_items(items: &[BulkSelectableItem]) -> impl Iterator<Item = &BulkSelectableItem> {
    let mut seen = HashSet::new();
    items
        .iter()
        .filter(move |item| !item.id.trim().is_empty() && seen.insert(&item.id))
}

impl BulkSelection {
    /// Clears all scopes and exclusions.
    #[must_use]
    pub fn empty() -> Self {
        Self::Items(Vec::new())
    }

    /// Selects nonblank keys in first-seen order.
    #[must_use]
    pub fn items<I: IntoIterator<Item = S>, S: Into<String>>(ids: I) -> Self {
        Self::Items(unique_ids(ids))
    }

    /// Selects every eligible record matching the current query.
    #[must_use]
    pub fn all_matching() -> Self {
        Self::AllMatching {
            excluded: Vec::new(),
        }
    }

    /// Selects the matching result minus these nonblank, unique keys.
    #[must_use]
    pub fn all_matching_excluding<I: IntoIterator<Item = S>, S: Into<String>>(excluded: I) -> Self {
        Self::AllMatching {
            excluded: unique_ids(excluded),
        }
    }

    /// Whether the scope follows the current query.
    #[must_use]
    pub fn is_all_matching(&self) -> bool {
        matches!(self, Self::AllMatching { .. })
    }

    /// Whether selection was explicitly cleared. For effective counts use [`Self::summarize`].
    #[must_use]
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Items(ids) if ids.is_empty())
    }

    fn keys(&self) -> &[String] {
        match self {
            Self::Items(ids) | Self::AllMatching { excluded: ids } => ids,
        }
    }

    /// Checks an individual matching row. Blank and locked rows are always unchecked.
    #[must_use]
    pub fn contains(&self, id: &str, disabled: bool) -> bool {
        !disabled
            && !id.trim().is_empty()
            && (self.keys().iter().any(|key| key == id) != self.is_all_matching())
    }

    /// Builds an amortized `O(1)` lookup index for checking many rows against this selection.
    #[must_use]
    pub fn lookup(&self) -> BulkSelectionLookup<'_> {
        BulkSelectionLookup {
            keys: self
                .keys()
                .iter()
                .map(String::as_str)
                .filter(|id| !id.trim().is_empty())
                .collect(),
            all_matching: self.is_all_matching(),
        }
    }

    fn sanitized(&self) -> Self {
        match self {
            Self::Items(ids) => Self::items(ids),
            Self::AllMatching { excluded } => Self::all_matching_excluding(excluded),
        }
    }

    /// Toggles one eligible matching key. Supply the eligible total to clear the last exclusion.
    #[must_use]
    pub fn toggle_item(&self, id: &str, disabled: bool, matching_count: Option<usize>) -> Self {
        let mut next = self.sanitized();
        if disabled || id.trim().is_empty() {
            return next;
        }
        let keys = match &mut next {
            Self::Items(ids) | Self::AllMatching { excluded: ids } => ids,
        };
        if let Some(index) = keys.iter().position(|key| key == id) {
            keys.remove(index);
        } else {
            keys.push(id.into());
        }
        if next.is_all_matching() && matching_count.is_some_and(|total| next.keys().len() >= total)
        {
            return Self::empty();
        }
        next
    }

    /// Checks a partial page or unchecks a fully selected page, preserving other pages.
    #[must_use]
    pub fn toggle_visible(
        &self,
        visible_items: &[BulkSelectableItem],
        matching_count: Option<usize>,
    ) -> Self {
        let summary = self.summarize(visible_items, matching_count);
        let mut next = self.sanitized();
        if summary.visible_eligible_count == 0 {
            return next;
        }
        let visible = unique_items(visible_items)
            .filter(|item| !item.disabled)
            .map(|item| item.id.as_str());
        let (keys, append) = match &mut next {
            Self::Items(ids) => (ids, !summary.all_visible_selected),
            Self::AllMatching { excluded } => (excluded, summary.all_visible_selected),
        };
        if append {
            let existing: HashSet<_> = self.keys().iter().map(String::as_str).collect();
            keys.extend(
                visible
                    .filter(|id| !existing.contains(id))
                    .map(String::from),
            );
            if self.is_all_matching() && summary.outside_visible_count == 0 {
                return Self::empty();
            }
        } else {
            let visible: HashSet<_> = visible.collect();
            keys.retain(|key| !visible.contains(key.as_str()));
        }
        next
    }

    /// Replaces any previous scope with just this page's eligible records.
    #[must_use]
    pub fn select_visible_only(visible_items: &[BulkSelectableItem]) -> Self {
        Self::Items(
            unique_items(visible_items)
                .filter(|item| !item.disabled)
                .map(|item| item.id.clone())
                .collect(),
        )
    }

    /// Drops query-wide consent when the filter changes, optionally retaining explicit picks.
    #[must_use]
    pub fn on_filter_change(&self, retain_explicit: bool) -> Self {
        if retain_explicit && let Self::Items(ids) = self {
            Self::items(ids)
        } else {
            Self::empty()
        }
    }

    /// Summarizes a page against the total number of eligible matches, defaulting to this page.
    #[must_use]
    pub fn summarize(
        &self,
        visible_items: &[BulkSelectableItem],
        matching_count: Option<usize>,
    ) -> BulkSelectionSummary {
        let mut keys: HashSet<_> = self
            .keys()
            .iter()
            .filter(|id| !id.trim().is_empty())
            .collect();
        let (mut count, mut disabled, mut visible_keys) = (0, 0, 0);
        for item in unique_items(visible_items) {
            if item.disabled {
                disabled += 1;
                keys.remove(&item.id);
            } else {
                count += 1;
                visible_keys += usize::from(keys.contains(&item.id));
            }
        }
        let matching = matching_count.unwrap_or(count).max(count);
        let (scope, selected, visible, excluded) = match self {
            Self::Items(_) => (BulkSelectionScope::Items, keys.len(), visible_keys, 0),
            Self::AllMatching { .. } => (
                BulkSelectionScope::AllMatching,
                matching.saturating_sub(keys.len()),
                count.saturating_sub(visible_keys),
                keys.len().min(matching),
            ),
        };
        let all_visible_selected = count > 0 && visible == count;
        BulkSelectionSummary {
            scope,
            selected_count: selected,
            visible_selected_count: visible,
            visible_eligible_count: count,
            visible_disabled_count: disabled,
            matching_count: matching,
            outside_visible_count: selected.saturating_sub(visible),
            excluded_count: excluded,
            all_visible_selected,
            can_select_all_matching: !self.is_all_matching()
                && all_visible_selected
                && matching > count,
            header_checkbox_state: if visible == 0 {
                CheckboxState::Unchecked
            } else if all_visible_selected {
                CheckboxState::Checked
            } else {
                CheckboxState::Indeterminate
            },
        }
    }

    /// Resolves current eligible records in catalog order for explicit picks or query order for all matches.
    #[must_use]
    pub fn resolve_ids(
        &self,
        catalog: &[BulkSelectableItem],
        matching_items: &[BulkSelectableItem],
    ) -> Vec<String> {
        let all = self.is_all_matching();
        let keys: HashSet<_> = self.keys().iter().collect();
        unique_items(if all { matching_items } else { catalog })
            .filter(|item| !item.disabled && (keys.contains(&item.id) != all))
            .map(|item| item.id.clone())
            .collect()
    }
}

/// Pre-indexed membership lookup for a [`BulkSelection`], answering per-row checks in amortized
/// `O(1)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BulkSelectionLookup<'a> {
    keys: HashSet<&'a str>,
    all_matching: bool,
}

impl BulkSelectionLookup<'_> {
    /// Checks an individual matching row. Blank and locked rows are always unchecked.
    #[must_use]
    pub fn contains(&self, id: &str, disabled: bool) -> bool {
        !disabled && !id.trim().is_empty() && (self.keys.contains(id) != self.all_matching)
    }
}

/// Effective selection for a page, including picks outside the current view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulkSelectionSummary {
    /// How the selection was made.
    pub scope: BulkSelectionScope,
    /// Number of records the action affects.
    pub selected_count: usize,
    /// Selected records on this page.
    pub visible_selected_count: usize,
    /// Selectable records on this page.
    pub visible_eligible_count: usize,
    /// Locked records on this page.
    pub visible_disabled_count: usize,
    /// Eligible records across matching pages.
    pub matching_count: usize,
    /// Selected records outside this page or filter.
    pub outside_visible_count: usize,
    /// Omitted keys in the matching result.
    pub excluded_count: usize,
    /// Whether this nonempty eligible page is fully checked.
    pub all_visible_selected: bool,
    /// Whether promotion would extend a fully checked page.
    pub can_select_all_matching: bool,
    /// State of the visible-page checkbox.
    pub header_checkbox_state: CheckboxState,
}

// The primitive's three unit variants have total equality but only derive PartialEq.
impl Eq for BulkSelectionSummary {}

impl Default for BulkSelectionSummary {
    fn default() -> Self {
        BulkSelection::empty().summarize(&[], None)
    }
}

impl BulkSelectionSummary {
    /// Whether an action has any targets.
    #[must_use]
    pub const fn has_selection(&self) -> bool {
        self.selected_count > 0
    }

    /// Whether the scope can affect records outside this page.
    #[must_use]
    pub const fn spans_beyond_visible(&self) -> bool {
        matches!(self.scope, BulkSelectionScope::AllMatching) || self.outside_visible_count > 0
    }
}

/// Visual emphasis of an action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BulkActionTone {
    /// Ordinary action.
    #[default]
    Default,
    /// Potentially destructive action.
    Destructive,
}

/// When to require a second, explicit activation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BulkActionConfirm {
    /// Dispatch immediately.
    Never,
    /// Ask for matching scope or off-page picks.
    #[default]
    ExpandedScope,
    /// Ask even for one visible record.
    Always,
}

/// One caller-defined operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BulkAction {
    /// Stable command key.
    pub id: String,
    /// Visible action name.
    pub label: String,
    /// Visual treatment.
    pub tone: BulkActionTone,
    /// Scope confirmation policy.
    pub confirm: BulkActionConfirm,
    /// Prevents dispatch of this command.
    pub disabled: bool,
}

impl BulkAction {
    /// An enabled action that confirms expanded scope.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: BulkActionTone::Default,
            confirm: BulkActionConfirm::ExpandedScope,
            disabled: false,
        }
    }

    /// A destructive action that always asks for confirmation.
    #[must_use]
    pub fn destructive(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            tone: BulkActionTone::Destructive,
            confirm: BulkActionConfirm::Always,
            ..Self::new(id, label)
        }
    }

    /// Overrides the confirmation policy.
    #[must_use]
    pub const fn with_confirm(mut self, confirm: BulkActionConfirm) -> Self {
        self.confirm = confirm;
        self
    }

    /// Sets command availability.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether this operation requires a separate confirmation for the current scope.
    #[must_use]
    pub const fn requires_confirmation(&self, summary: &BulkSelectionSummary) -> bool {
        match self.confirm {
            BulkActionConfirm::Never => false,
            BulkActionConfirm::ExpandedScope => summary.spans_beyond_visible(),
            BulkActionConfirm::Always => true,
        }
    }
}

/// An operation for the caller to authorize and execute against its own data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BulkActionRequest {
    /// Stable command key.
    pub action_id: String,
    /// Selection at dispatch time. Resolve against the current catalog before executing.
    pub selection: BulkSelection,
    /// Counts and scope presented to the user.
    pub summary: BulkSelectionSummary,
    /// Whether the user explicitly accepted a prompt.
    pub confirmed: bool,
}

fn summary_text(
    summary: BulkSelectionSummary,
    locked: usize,
    singular: &str,
    plural: &str,
) -> String {
    let selected = summary.selected_count;
    let noun = if selected == 1 { singular } else { plural };
    let mut text = match summary.scope {
        BulkSelectionScope::AllMatching if summary.excluded_count == 0 => {
            format!("All {selected} matching {noun} selected")
        }
        BulkSelectionScope::AllMatching => format!(
            "{selected} of {} matching {plural} selected ({} excluded)",
            summary.matching_count, summary.excluded_count
        ),
        BulkSelectionScope::Items if summary.outside_visible_count == 0 => {
            format!("{selected} {noun} selected")
        }
        BulkSelectionScope::Items => format!(
            "{selected} {noun} selected ({} outside current view)",
            summary.outside_visible_count
        ),
    };
    if locked > 0 {
        text.push_str(&format!(" · {locked} locked skipped"));
    }
    text
}

enum FocusIntent {
    Cancel,
    Action(String),
    Clear(HtmlElement),
}

fn navigate(bar: &HtmlElement, key: Key, direction: Direction) -> Option<()> {
    let active = capture_active_element()?;
    let mut buttons = focusable_descendants(bar);
    buttons.retain(|el| el.tag_name() == "BUTTON" && !el.has_attribute("disabled"));
    let current = buttons.iter().position(|el| el == &active)?;
    let count = buttons.len();
    let next = match key {
        Key::Home => 0,
        Key::End => count - 1,
        Key::ArrowLeft | Key::ArrowRight
            if (key == Key::ArrowRight) == (direction == Direction::Ltr) =>
        {
            (current + 1) % count
        }
        _ => (current + count - 1) % count,
    };
    buttons[next].focus().ok()
}

/// Summarizes a selection and requests caller-owned operations with explicit scope confirmation.
///
/// Keep the bar mounted when empty to let it restore focus after a controlled clear.
/// Pass the eligible matching count for pagination, and clear matching scope on filter changes.
#[component]
pub fn BulkActionBar(
    /// Accessible region name.
    #[props(default = "Bulk selection actions".to_string(), into)]
    label: String,
    /// Name used for a single record.
    #[props(default = "record".to_string(), into)]
    item_singular: String,
    /// Name used for multiple records.
    #[props(default = "records".to_string(), into)]
    item_plural: String,
    /// Caller-owned selection, including an explicitly empty one.
    #[props(default, into)]
    selection: crate::Controlled<BulkSelection>,
    /// Initial selection when uncontrolled.
    #[props(default)]
    default_selection: BulkSelection,
    /// Receives requests to clear, promote, or narrow the selection.
    #[props(default)]
    on_selection_change: Callback<BulkSelection>,
    /// Current page including locked rows.
    visible_items: ReadSignal<Vec<BulkSelectableItem>>,
    /// Eligible records across the filtered result.
    #[props(default)]
    matching_count: ReadSignal<Option<usize>>,
    /// Locked matches to report as skipped.
    #[props(default)]
    locked_count: ReadSignal<Option<usize>>,
    /// Commands in display order. The first nonblank occurrence of each key wins.
    actions: ReadSignal<Vec<BulkAction>>,
    /// Receives an operation only after any required confirmation.
    on_action: Callback<BulkActionRequest>,
    /// Override the inherited keyboard direction.
    #[props(default)]
    dir: Option<Direction>,
    /// Permanent focus target after an accepted clear.
    #[props(default, into)]
    return_focus_id: Option<String>,
    /// Prevent built-in actions and shortcuts.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Runs before built-in shortcuts. Prevent the default action to veto.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    /// Additional caller controls shown alongside the regular commands.
    children: Option<Element>,
) -> Element {
    let morph = use_morph(MorphCategory::Surfaces);
    let choreography = use_choreography();
    let (selection, set_selection) =
        crate::controlled::use_controlled_state(selection, default_selection, on_selection_change);
    let bar_id = crate::id::use_instance_id("bulk-action-bar");
    let direction = resolve_direction(dir, use_direction());
    let actions = use_memo(move || {
        let mut seen = HashSet::new();
        actions
            .read()
            .iter()
            .filter(|action| !action.id.trim().is_empty() && seen.insert(&action.id))
            .cloned()
            .collect::<Vec<_>>()
    });
    let summary = use_memo(move || {
        selection
            .read()
            .summarize(&visible_items.read(), matching_count())
    });
    let mut pending_confirm = use_signal(|| None::<(String, BulkSelection, BulkSelectionSummary)>);
    let active_confirm = use_memo(move || {
        let pending = pending_confirm.read();
        let (id, snapshot, counts) = pending.as_ref()?;
        if disabled()
            || !counts.has_selection()
            || *counts != summary()
            || *snapshot != *selection.read()
        {
            return None;
        }
        actions
            .read()
            .iter()
            .find(|action| action.id == *id && !action.disabled)
            .cloned()
    });
    let host = use_hook(|| CopyValue::new(None::<HtmlElement>));
    let mut focus = use_hook(|| CopyValue::new(None::<FocusIntent>));
    let mount = use_live_behaviour(move |bar| {
        let mut host = host;
        host.set(Some(bar.clone()));
        let selected = summary().has_selection();
        let confirming = active_confirm.read().is_some();
        let mut focus = focus;
        let intent = focus.write().take()?;
        let target = match intent {
            FocusIntent::Cancel if confirming => {
                focusable_descendants(bar).into_iter().find(|button| {
                    button.get_attribute("data-part").as_deref() == Some("cancel-confirm")
                })?
            }
            FocusIntent::Action(id) if !confirming => focusable_descendants(bar)
                .into_iter()
                .find(|button| button.get_attribute("data-action-id").as_ref() == Some(&id))?,
            FocusIntent::Clear(old) => {
                let document = bar.owner_document()?;
                let active = document.active_element();
                if selected && active.as_ref().is_some_and(|el| old.is_same_node(Some(el))) {
                    focus.set(Some(FocusIntent::Clear(old)));
                    return None;
                }
                if selected
                    || (old.is_connected() && old.closest("[hidden]").ok().flatten().is_none())
                    || active.is_some_and(|el| el.tag_name() != "BODY")
                {
                    return None;
                }
                document
                    .get_element_by_id(return_focus_id.as_deref()?)?
                    .dyn_into::<HtmlElement>()
                    .ok()?
            }
            _ => return None,
        };
        target.focus().ok()
    });
    let clear = use_callback(move |()| {
        if !*disabled.peek() {
            if BROWSER {
                focus.set(
                    capture_active_element()
                        .filter(|el| {
                            host.peek()
                                .as_ref()
                                .is_some_and(|bar| bar.contains(Some(el)))
                        })
                        .map(FocusIntent::Clear),
                );
            }
            set_selection.call(BulkSelection::empty());
        }
    });
    let cancel = use_callback(move |()| {
        if let Some(action) = active_confirm.peek().as_ref() {
            focus.set(Some(FocusIntent::Action(action.id.clone())));
            pending_confirm.set(None);
        }
    });
    let request = use_callback(move |id: String| {
        let Some(action) = actions
            .peek()
            .iter()
            .find(|a| a.id == id && !a.disabled)
            .cloned()
        else {
            return;
        };
        let counts = *summary.peek();
        if *disabled.peek() || !counts.has_selection() || pending_confirm.peek().is_some() {
            return;
        }
        let current = selection.peek().clone();
        if action.requires_confirmation(&counts) {
            focus.set(Some(FocusIntent::Cancel));
            pending_confirm.set(Some((id, current, counts)));
        } else {
            on_action.call(BulkActionRequest {
                action_id: id,
                selection: current,
                summary: counts,
                confirmed: false,
            });
        }
    });
    let confirm = use_callback(move |()| {
        if active_confirm.peek().is_none() {
            return;
        }
        let snapshot = pending_confirm.write().take();
        if let Some((action_id, selection, summary)) = snapshot {
            on_action.call(BulkActionRequest {
                action_id,
                selection,
                summary,
                confirmed: true,
            });
        }
    });
    let handle_key = use_callback(move |event: KeyboardEvent| {
        if let Some(handler) = onkeydown {
            handler.call(event.clone());
        }
        if *disabled.peek()
            || super::event_helpers::is_key_default_prevented(&event)
            || event.is_composing()
            || !summary.peek().has_selection()
        {
            return;
        }
        match event.key() {
            Key::Enter if event.is_auto_repeating() => event.prevent_default(),
            _ if !event.modifiers().is_empty() => {}
            Key::Escape => {
                event.prevent_default();
                event.stop_propagation();
                if !event.is_auto_repeating() {
                    if active_confirm.peek().is_some() {
                        cancel.call(());
                    } else {
                        clear.call(());
                    }
                }
            }
            key @ (Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End) => {
                if let Some(bar) = host.peek().as_ref()
                    && navigate(bar, key, direction).is_some()
                {
                    event.prevent_default();
                    event.stop_propagation();
                }
            }
            _ => {}
        }
    });
    let active = active_confirm();
    // Discard invalid consent permanently, even if the old selection later returns.
    use_effect(move || {
        if active_confirm().is_none() && pending_confirm.peek().is_some() {
            pending_confirm.set(None);
        }
    });
    let summary = summary();
    let is_disabled = disabled();
    let locked = locked_count()
        .unwrap_or_default()
        .max(summary.visible_disabled_count);
    let text = summary_text(summary, locked, &item_singular, &item_plural);
    let state = if !summary.has_selection() {
        "empty"
    } else if active.is_some() {
        "confirming"
    } else {
        "active"
    };
    let quiet = choreography().quiet;
    let base = attributes!(div {
        class: "v-bulk-bar", "data-slot": "bulk-action-bar",
        "data-state": state, "data-scope": summary.scope.as_str(), "data-disabled": is_disabled,
        "data-motion-quiet": quiet.then_some("true"),
        role: "region", aria_label: label, hidden: !summary.has_selection(),
        dir: dir.map(Direction::as_str),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount.call(event);
        },
        onkeydown: handle_key,
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            if summary.has_selection() {
                div { class: "v-bulk-bar__summary",
                    p { id: "{bar_id}-summary", class: "v-bulk-bar__count",
                        role: "status", aria_live: "polite", aria_atomic: "true", "{text}"
                    }
                    if active.is_none() && summary.can_select_all_matching {
                        Button {
                            "data-part": "select-all-matching", variant: ButtonVariant::Secondary,
                            size: ButtonSize::Lg, disabled: is_disabled,
                            onclick: move |_| set_selection.call(BulkSelection::all_matching()),
                            "Select all {summary.matching_count} matching"
                        }
                    }
                    if active.is_none() && summary.scope == BulkSelectionScope::AllMatching
                        && summary.visible_eligible_count > 0 && summary.outside_visible_count > 0 {
                        Button {
                            "data-part": "select-visible-only", variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg, disabled: is_disabled,
                            onclick: move |_| set_selection.call(BulkSelection::select_visible_only(&visible_items.peek())),
                            "Visible only ({summary.visible_eligible_count})"
                        }
                    }
                }
                if let Some(action) = active {
                    div { class: "v-bulk-bar__confirm", "data-part": "confirm-bar",
                        role: "group", aria_labelledby: "{bar_id}-confirm",
                        p { id: "{bar_id}-confirm", class: "v-bulk-bar__confirm-text",
                            role: "status", aria_live: "polite", "Confirm {action.label}? {text}"
                        }
                        Button {
                            "data-part": "confirm-action", aria_describedby: "{bar_id}-confirm",
                            variant: if action.tone == BulkActionTone::Destructive { ButtonVariant::Danger } else { ButtonVariant::Accent },
                            size: ButtonSize::Lg, disabled: is_disabled,
                            onclick: move |_| confirm.call(()), "Confirm {action.label}"
                        }
                        Button {
                            "data-part": "cancel-confirm", variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg, disabled: is_disabled,
                            onclick: move |_| cancel.call(()), "Cancel"
                        }
                    }
                } else {
                    div { class: "v-bulk-bar__actions", "data-part": "actions", role: "group", aria_label: "Actions",
                        for action in actions.read().iter() {
                            {
                                let id = action.id.clone();
                                rsx! {
                                    Button {
                                        key: "{action.id}", "data-part": "action", "data-action-id": action.id.clone(),
                                        variant: if action.tone == BulkActionTone::Destructive { ButtonVariant::Danger } else { ButtonVariant::Outline },
                                        size: ButtonSize::Lg, disabled: is_disabled || action.disabled,
                                        onclick: move |_| request.call(id.clone()), "{action.label}"
                                    }
                                }
                            }
                        }
                        Button {
                            "data-part": "clear", variant: ButtonVariant::Ghost, size: ButtonSize::Lg,
                            disabled: is_disabled, onclick: move |_| clear.call(()),
                            AnimatedIcon { icon: icons::X, size: IconSize::Sm, "aria-hidden": "true" }
                            "Clear selection"
                        }
                        {children}
                    }
                }
            }
        }
    }
}

/// A tri-state header checkbox for the eligible rows of one page.
#[component]
pub fn BulkSelectAllCheckbox(
    /// Current page counts and tri-state value.
    summary: ReadSignal<BulkSelectionSummary>,
    /// Ask the caller to toggle the visible page.
    on_toggle: Callback<()>,
    /// Accessible name, optionally visible.
    #[props(default = "Select all visible".to_string(), into)]
    label: String,
    /// Show the label next to the indicator.
    #[props(default)]
    show_label: bool,
    /// Prevent selection changes.
    #[props(default)]
    disabled: ReadSignal<bool>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
) -> Element {
    let summary = summary();
    let base = attributes!(button {
        class: "v-bulk-select-all", "data-bulk-select-all": "true",
        "data-icon-only": (!show_label).then_some("true"), aria_label: (!show_label).then_some(label.clone()),
    });
    rsx! {
        Checkbox {
            checked: summary.header_checkbox_state,
            disabled: disabled() || summary.visible_eligible_count == 0,
            attributes: merge(vec![base, attributes]),
            on_checked_change: move |_| on_toggle.call(()),
            if show_label { "{label}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Vec<BulkSelectableItem> {
        vec![
            BulkSelectableItem::new("b"),
            BulkSelectableItem::new("lock").with_disabled(true),
            BulkSelectableItem::new("a"),
            BulkSelectableItem::new("b").with_disabled(true),
            BulkSelectableItem::new("lock"),
            BulkSelectableItem::new("  "),
        ]
    }

    #[test]
    fn keys_keep_first_order_and_ignore_blanks_even_on_noop_toggles() {
        let raw = BulkSelection::Items(["z", " ", "b", "z"].map(String::from).into());
        let clean = BulkSelection::items(["z", "b"]);
        assert_eq!(raw.toggle_item("a", true, None), clean);
        assert_eq!(raw.toggle_item("\t", false, None), clean);
        assert_eq!(raw.toggle_visible(&page()[1..2], None), clean);
        assert_eq!(
            raw.toggle_item("b", false, None),
            BulkSelection::items(["z"])
        );
        assert_eq!(
            raw.toggle_item("a", false, None),
            BulkSelection::items(["z", "b", "a"])
        );
        assert_eq!(raw.on_filter_change(true), clean);
        assert!(raw.on_filter_change(false).is_empty());
        assert!(!raw.contains(" ", false));
        assert!(!raw.contains("b", true));
    }

    #[test]
    fn explicit_page_toggles_preserve_hidden_keys_and_their_order() {
        let selected = BulkSelection::items(["a", "x", "a", ""]);
        let full = selected.toggle_visible(&page(), Some(5));
        assert_eq!(full, BulkSelection::items(["a", "x", "b"]));
        assert_eq!(
            full.toggle_visible(&page(), Some(5)),
            BulkSelection::items(["x"])
        );
        assert_eq!(
            BulkSelection::select_visible_only(&page()),
            BulkSelection::items(["b", "a"])
        );
        let summary = full.summarize(&page(), Some(5));
        assert!(summary.can_select_all_matching && summary.all_visible_selected);
        assert_eq!(summary.outside_visible_count, 1);
        assert_eq!(summary.visible_disabled_count, 1);
        assert_eq!(summary.header_checkbox_state, CheckboxState::Checked);
    }

    #[test]
    fn matching_selection_tracks_exclusions_until_the_last_eligible_row() {
        let all = BulkSelection::all_matching();
        assert!(!all.contains("lock", true));
        assert!(!all.contains("", false));
        assert!(all.on_filter_change(true).is_empty());
        assert!(all.on_filter_change(false).is_empty());
        assert!(all.toggle_item("b", false, Some(0)).is_empty());
        let less = all.toggle_item("a", false, Some(2));
        assert!(!less.contains("a", false));
        assert_eq!(less.toggle_item("a", false, Some(2)), all);
        assert!(less.toggle_item("b", false, Some(2)).is_empty());
        assert_eq!(less.toggle_visible(&page(), Some(2)), all);
        assert!(all.toggle_visible(&page(), None).is_empty());
        let excluded = BulkSelection::all_matching_excluding(["x", "", "x"]);
        let off = excluded.toggle_visible(&page(), Some(4));
        assert_eq!(off, BulkSelection::all_matching_excluding(["x", "b", "a"]));
        assert_eq!(off.toggle_visible(&page(), Some(4)), excluded);
        assert!(excluded.toggle_visible(&page(), Some(3)).is_empty());
    }

    #[test]
    fn counts_sanitize_raw_keys_and_clamp_totals() {
        let raw = ["b", "lock", "b", " ", "x"].map(String::from).to_vec();
        let summary = BulkSelection::Items(raw.clone()).summarize(&page(), Some(1));
        assert_eq!(summary.selected_count, 2);
        assert_eq!(summary.visible_selected_count, 1);
        assert_eq!(summary.visible_eligible_count, 2);
        assert_eq!(summary.matching_count, 2);
        assert_eq!(summary.outside_visible_count, 1);
        assert_eq!(summary.header_checkbox_state, CheckboxState::Indeterminate);
        assert!(!summary.can_select_all_matching);
        let broad = BulkSelection::AllMatching { excluded: raw };
        let summary = broad.summarize(&page(), Some(5));
        assert_eq!(summary.selected_count, 3);
        assert_eq!(summary.visible_selected_count, 1);
        assert_eq!(summary.excluded_count, 2);
        assert_eq!(summary.outside_visible_count, 2);
        assert!(!summary.can_select_all_matching);
        let empty = broad.summarize(&[], Some(1));
        assert_eq!(empty.excluded_count, 1);
        assert!(!empty.has_selection());
        assert_eq!(empty.header_checkbox_state, CheckboxState::Unchecked);
        assert!(!empty.all_visible_selected);
    }

    #[test]
    fn resolution_uses_the_authoritative_collection_and_first_record() {
        let catalog = page();
        let matches = [
            BulkSelectableItem::new("c"),
            BulkSelectableItem::new("a"),
            BulkSelectableItem::new("d").with_disabled(true),
            BulkSelectableItem::new("d"),
        ];
        assert_eq!(
            BulkSelection::items(["a", "lock", "c", "b"]).resolve_ids(&catalog, &matches),
            ["b", "a"]
        );
        assert_eq!(
            BulkSelection::all_matching_excluding(["a"]).resolve_ids(&catalog, &matches),
            ["c"]
        );
    }

    #[test]
    fn confirmation_tracks_scope_even_when_all_matches_fit_on_one_page() {
        let local = BulkSelection::items(["a"]).summarize(&page(), None);
        let hidden = BulkSelection::items(["z"]).summarize(&page(), None);
        let all = BulkSelection::all_matching().summarize(&page(), None);
        let action = BulkAction::new("tag", "Tag");
        assert!(!action.requires_confirmation(&local));
        assert!(action.requires_confirmation(&hidden));
        assert!(action.requires_confirmation(&all));
        assert!(BulkAction::destructive("delete", "Delete").requires_confirmation(&local));
        assert!(
            !action
                .with_confirm(BulkActionConfirm::Never)
                .requires_confirmation(&all)
        );
    }

    #[test]
    fn lookup_matches_contains_for_items_all_matching_blanks_and_disabled_rows() {
        let items = BulkSelection::Items(["a", " ", "b", "a"].map(String::from).into());
        let all = BulkSelection::all_matching();
        let excluded = BulkSelection::AllMatching {
            excluded: ["b", " ", "b"].map(String::from).into(),
        };
        let empty = BulkSelection::empty();

        for selection in [&items, &all, &excluded, &empty] {
            let lookup = selection.lookup();
            for id in ["a", "b", "c", "", "   ", "\t"] {
                for disabled in [false, true] {
                    assert_eq!(
                        lookup.contains(id, disabled),
                        selection.contains(id, disabled),
                        "mismatch for selection={selection:?} id={id:?} disabled={disabled}"
                    );
                }
            }
        }

        let items_lookup = items.lookup();
        assert!(items_lookup.contains("a", false));
        assert!(!items_lookup.contains("a", true));
        assert!(!items_lookup.contains("c", false));
        assert!(!items_lookup.contains(" ", false));

        let excluded_lookup = excluded.lookup();
        assert!(excluded_lookup.contains("a", false));
        assert!(!excluded_lookup.contains("a", true));
        assert!(!excluded_lookup.contains("b", false));
        assert!(!excluded_lookup.contains("", false));
        assert!(!excluded_lookup.contains("   ", false));
    }
}
