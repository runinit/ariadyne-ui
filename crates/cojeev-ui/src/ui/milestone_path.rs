//! Follow caller-owned progress or a running workflow as a connected journey, a scrollable
//! horizontal sequence, or a compact checkpoint review.
//!
//! Exports [`MilestonePath`] and its supporting types ([`Milestone`], [`MilestoneAction`],
//! [`MilestoneDuration`], [`MilestonePresentation`], [`MilestoneState`],
//! [`MilestoneStatusLabels`], and [`MilestoneTravel`]). Reuses the pure mark geometry, duration
//! maths, and travel planner from `milestone_travel`.
//!
//! Upstream's React `useNow` wall-clock ticker runs only in the browser while a step has a running
//! duration and the tab is visible; server rendering shows `—` until the client samples time.

use super::{
    Badge, BadgeSize, BadgeVariant, BodySecondary, Button, ButtonSize, ButtonVariant, Empty,
    EmptyDescription, EmptyTitle, Meta, ScrollArea, ScrollAreaVariant, ScrollBar,
    ScrollOrientation, Title,
    milestone_travel::{
        BANG_PATH, CHECK_PATH, MarkShape, MarkTiming, MilestoneStateKind, MilestoneTravel,
        elapsed_of, elapsed_parts, mark_deco, mark_glyph_y, mark_looks, mark_path,
    },
};
use crate::{
    attributes::{Slot, merge},
    motion::{
        BROWSER, FlowOptions, MorphCategory, use_choreography, use_flow_group, use_morph,
        use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::RefCell,
    collections::HashSet,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT_MILESTONE_ID: AtomicUsize = AtomicUsize::new(1);

const VERTICAL_PATH: &str = "M18 0 C18 26 21 31 18 50 C15 69 18 75 18 100";
const HORIZONTAL_PATH: &str = "M0 18 C26 18 31 21 50 18 C69 15 75 18 100 18";

/// Layout presentation for [`MilestonePath`]. Omit for the original vertical composition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MilestonePresentation {
    /// Top-level steps sit in cards along a vertical spine; nested steps stay compact.
    Journey,
    /// Top-level steps run horizontally in scrollable cards; nested steps run down inside.
    Sequence,
    /// Compact rows in one card; changes land instantly.
    Review,
}

impl MilestonePresentation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Journey => "journey",
            Self::Sequence => "sequence",
            Self::Review => "review",
        }
    }
}

/// Lifecycle state of a single [`Milestone`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MilestoneState {
    /// Work finished.
    Complete,
    /// Work is in progress.
    Current,
    /// Work has not started.
    Upcoming,
    /// Work is waiting on the single action carried by the milestone.
    Needs,
}

impl MilestoneState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Current => "current",
            Self::Upcoming => "upcoming",
            Self::Needs => "needs",
        }
    }

    fn is_active(self) -> bool {
        matches!(self, Self::Current | Self::Needs)
    }

    fn kind(self) -> MilestoneStateKind {
        match self {
            Self::Complete => MilestoneStateKind::Complete,
            Self::Current => MilestoneStateKind::Current,
            Self::Upcoming => MilestoneStateKind::Upcoming,
            Self::Needs => MilestoneStateKind::Needs,
        }
    }

    fn badge_variant(self) -> BadgeVariant {
        match self {
            Self::Complete => BadgeVariant::OliveSoft,
            Self::Current => BadgeVariant::PinkSoft,
            Self::Upcoming => BadgeVariant::Cream,
            Self::Needs => BadgeVariant::Danger,
        }
    }

    fn default_label(self) -> &'static str {
        match self {
            Self::Complete => "Completed",
            Self::Current => "In progress",
            Self::Upcoming => "Upcoming",
            Self::Needs => "Needs one action",
        }
    }
}

/// The one thing the caller needs from the user before work can continue.
#[derive(Clone, PartialEq)]
pub struct MilestoneAction {
    /// Button text for the recovery action.
    pub label: String,
    /// Called when the user activates the action button.
    pub on_action: Callback<()>,
}

/// Milliseconds of active work. `started_at` is Unix epoch time in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MilestoneDuration {
    /// Active timer ticking once per second while the page is visible.
    Running {
        /// Unix epoch timestamp in milliseconds when the current active interval started.
        started_at: f64,
        /// Accumulated active milliseconds before `started_at`, if resumed from an earlier run.
        elapsed_ms: Option<f64>,
    },
    /// Fixed duration for completed or waiting steps.
    Frozen {
        /// Total active milliseconds to display.
        elapsed_ms: f64,
    },
}

impl MilestoneDuration {
    fn to_timing(self) -> MarkTiming {
        match self {
            Self::Running {
                started_at,
                elapsed_ms,
            } => MarkTiming::Running {
                started_at,
                elapsed_ms,
            },
            Self::Frozen { elapsed_ms } => MarkTiming::Frozen { elapsed_ms },
        }
    }
}

/// Overrides for the status badge text shown beside each milestone title.
#[derive(Clone, Default, PartialEq)]
pub struct MilestoneStatusLabels {
    /// Custom badge label for completed steps.
    pub complete: Option<Element>,
    /// Custom badge label for in-progress steps.
    pub current: Option<Element>,
    /// Custom badge label for upcoming steps.
    pub upcoming: Option<Element>,
    /// Custom badge label for steps needing user action.
    pub needs: Option<Element>,
}

impl MilestoneStatusLabels {
    fn get(&self, state: MilestoneState) -> Option<Element> {
        match state {
            MilestoneState::Complete => self.complete.clone(),
            MilestoneState::Current => self.current.clone(),
            MilestoneState::Upcoming => self.upcoming.clone(),
            MilestoneState::Needs => self.needs.clone(),
        }
    }
}

/// One step in a [`MilestonePath`] journey.
#[derive(Clone, PartialEq)]
pub struct Milestone {
    /// Stable identity, independent of display text and array position. Unique across the tree.
    pub id: String,
    /// Step heading content.
    pub title: Element,
    /// Explicit lifecycle state owned by the caller.
    pub state: MilestoneState,
    /// Optional supporting description copy.
    pub description: Option<Element>,
    /// Optional metadata line beneath the description and action.
    pub meta: Option<Element>,
    /// Disables the optional selection button; does not change progress.
    pub disabled: bool,
    /// Supporting detail behind a native `<details>` disclosure.
    pub details: Option<Element>,
    /// Required when `state` is [`MilestoneState::Needs`]; ignored otherwise.
    pub action: Option<MilestoneAction>,
    /// Active duration record matching `state`.
    pub duration: Option<MilestoneDuration>,
    /// Child steps, always visible. At most one current or needs item per list.
    pub steps: Vec<Milestone>,
}

impl Milestone {
    /// Creates a completed milestone with optional frozen duration.
    pub fn complete(id: impl Into<String>, title: Element) -> Self {
        Self::new(id, title, MilestoneState::Complete)
    }

    /// Creates an in-progress milestone with optional running duration.
    pub fn current(id: impl Into<String>, title: Element) -> Self {
        Self::new(id, title, MilestoneState::Current)
    }

    /// Creates an upcoming milestone with no duration or action.
    pub fn upcoming(id: impl Into<String>, title: Element) -> Self {
        Self::new(id, title, MilestoneState::Upcoming)
    }

    /// Creates a milestone waiting on a single required user action.
    pub fn needs(id: impl Into<String>, title: Element, action: MilestoneAction) -> Self {
        let mut item = Self::new(id, title, MilestoneState::Needs);
        item.action = Some(action);
        item
    }

    fn new(id: impl Into<String>, title: Element, state: MilestoneState) -> Self {
        Self {
            id: id.into(),
            title,
            state,
            description: None,
            meta: None,
            disabled: false,
            details: None,
            action: None,
            duration: None,
            steps: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

#[derive(Clone, PartialEq)]
struct Shared {
    travel: MilestoneTravel,
    allowed: bool,
    breathe: bool,
    now: Option<f64>,
    labels: Option<MilestoneStatusLabels>,
    on_select: Option<Callback<String>>,
}

thread_local! {
    static REPORTED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

fn report_once(id: &str, problem: &str) {
    let key = format!("{id}\u{0}{problem}");
    let is_new = REPORTED.with(|set| set.borrow_mut().insert(key));
    if !is_new {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!(
        "MilestonePath: \"{id}\" {problem}"
    )));
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, problem);
}

fn usable(item: &Milestone) -> bool {
    if item.state == MilestoneState::Needs {
        let has_action = item
            .action
            .as_ref()
            .is_some_and(|action| !action.label.is_empty());
        if !has_action {
            report_once(
                &item.id,
                "has state \"needs\" without an action; the row is not shown.",
            );
            return false;
        }
    }
    true
}

fn position(items: &[Milestone]) -> usize {
    let active = items.iter().position(|item| item.state.is_active());
    let upcoming = items
        .iter()
        .position(|item| item.state == MilestoneState::Upcoming);
    // One terminal provider slot represents a finished journey without a fake current item.
    match active {
        Some(idx) => idx + 1,
        None => match upcoming {
            Some(idx) => idx + 1,
            None => items.len() + 1,
        },
    }
}

fn has_running(items: &[Milestone]) -> bool {
    items.iter().any(|item| {
        (item.state == MilestoneState::Current
            && matches!(item.duration, Some(MilestoneDuration::Running { .. })))
            || has_running(&item.steps)
    })
}

fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.name == name)
}

fn div_slot(slot: Slot) -> Element {
    rsx! {
        div { ..slot.attributes, {slot.children} }
    }
}

/// Rest paint of one marker. The travel layer settles on this exact outline before handing back.
#[component]
fn Mark(state: MilestoneState, travel: MilestoneTravel, breathe: bool) -> Element {
    if state == MilestoneState::Upcoming {
        return rsx! {
            svg {
                view_box: "-18 -18 36 36",
                class: "v-milestone-path__mark",
                circle { r: "5.5", class: "v-milestone-path__ring" }
            }
        };
    }

    let look = mark_looks(travel);
    let shape = match state {
        MilestoneState::Complete => look.done,
        MilestoneState::Needs => MarkShape::Needs,
        MilestoneState::Current | MilestoneState::Upcoming => look.work,
    };
    let fill = match state {
        MilestoneState::Complete => "olive",
        MilestoneState::Needs => "danger",
        MilestoneState::Current | MilestoneState::Upcoming => "pink",
    };
    let gy = mark_glyph_y(shape);
    let deco = (state != MilestoneState::Needs)
        .then(|| mark_deco(travel, super::milestone_travel::mark_points(shape), gy))
        .flatten();
    let check_transform = (gy != 0.0).then(|| format!("translate(0 {gy:.2})"));
    let core_cy = (gy != 0.0).then(|| {
        if gy.fract() == 0.0 {
            format!("{gy:.0}")
        } else {
            format!("{gy}")
        }
    });

    rsx! {
        svg {
            view_box: "-18 -18 36 36",
            class: "v-milestone-path__mark",
            if state != MilestoneState::Complete {
                circle {
                    r: "22.5",
                    class: "v-milestone-path__halo",
                    "data-tone": (state == MilestoneState::Needs).then_some("danger"),
                }
            }
            g { class: "v-milestone-path__turn",
                path {
                    d: mark_path(shape),
                    class: "v-milestone-path__shape",
                    "data-fill": fill,
                    "data-breathe": breathe.then_some("true"),
                }
                if let Some(deco) = deco {
                    path {
                        d: deco.d,
                        class: "v-milestone-path__deco",
                        "data-deco": deco.kind,
                        "data-fill": fill,
                    }
                }
            }
            if state == MilestoneState::Current {
                circle {
                    cy: core_cy,
                    r: "3.2",
                    class: "v-milestone-path__core",
                }
            }
            if state == MilestoneState::Complete && travel != MilestoneTravel::Seed {
                path {
                    d: CHECK_PATH,
                    transform: check_transform,
                    class: "v-milestone-path__check",
                }
            }
            if state == MilestoneState::Needs {
                g { class: "v-milestone-path__bang",
                    path { d: BANG_PATH }
                    circle { cy: "5.6", r: "1.6" }
                }
            }
        }
    }
}

#[component]
fn Duration(item: Milestone) -> Element {
    let shared = use_context::<Signal<Shared>>();
    let Some(timing) = item.duration else {
        return rsx! {};
    };
    let now = shared().now;
    let ms = elapsed_of(timing.to_timing(), item.state.kind(), now);
    match ms {
        Ok(None) => {
            report_once(
                &item.id,
                "has timing that does not fit its state; no duration is shown.",
            );
            rsx! {}
        }
        Err(()) => rsx! {
            span { class: "v-milestone-path__duration",
                span { class: "sr-only", "Elapsed time " }
                "—"
            }
        },
        Ok(Some(ms)) => {
            let parts = elapsed_parts(ms);
            rsx! {
                span { class: "v-milestone-path__duration",
                    span { class: "sr-only", "Elapsed time " }
                    for (i, part) in parts.into_iter().enumerate() {
                        if i > 0 { ":" }
                        b { "{part}" }
                    }
                }
            }
        }
    }
}

#[component]
fn Step(item: Milestone, index: usize, last: bool, axis: Axis, breathe: bool) -> Element {
    let value = use_context::<ReadSignal<usize>>()();
    let shared = use_context::<Signal<Shared>>()();
    let row_id = use_hook(|| format!("mp-{}", NEXT_MILESTONE_ID.fetch_add(1, Ordering::Relaxed)));
    let morph = use_morph(MorphCategory::Buttons);

    let step = index + 1;
    let mut item_class = String::from("v-step");
    if step < value {
        item_class.push_str(" -done");
    }
    if step == value {
        item_class.push_str(" -on");
    }
    item_class.push_str(" v-milestone-path__item");

    let title_id = format!("{row_id}-title");
    let details_id = format!("{row_id}-details");
    let labelled_by = format!("{details_id} {title_id}");
    let status_label = shared
        .labels
        .as_ref()
        .and_then(|labels| labels.get(item.state))
        .unwrap_or_else(|| rsx! { {item.state.default_label()} });
    let line_path = match axis {
        Axis::X => HORIZONTAL_PATH,
        Axis::Y => VERTICAL_PATH,
    };
    let line_view_box = match axis {
        Axis::X => "0 0 100 36",
        Axis::Y => "0 0 36 100",
    };

    rsx! {
        li {
            "data-slot": "milestone-path-item",
            "data-part": "item",
            "data-milestone-id": item.id.clone(),
            "data-state": item.state.as_str(),
            aria_current: item.state.is_active().then_some("step"),
            class: item_class,
            if !last {
                svg {
                    "aria-hidden": "true",
                    class: "v-milestone-path__connection",
                    view_box: line_view_box,
                    preserve_aspect_ratio: "none",
                    fill: "none",
                    path {
                        d: line_path,
                        class: "v-milestone-path__track",
                        "vector-effect": "non-scaling-stroke",
                    }
                    if item.state == MilestoneState::Complete {
                        path {
                            d: line_path,
                            class: "v-milestone-path__progress",
                            "vector-effect": "non-scaling-stroke",
                        }
                    }
                }
            }
            span {
                "aria-hidden": "true",
                "data-morph": if item.state == MilestoneState::Current { "fill" } else { "none" },
                "data-slot": "milestone-path-indicator",
                "data-part": "indicator",
                class: "v-milestone-path__marker",
                onmounted: morph,
                Mark { state: item.state, travel: shared.travel, breathe }
            }
            div { class: "v-milestone-path__content",
                div { class: "v-milestone-path__heading",
                    span {
                        id: title_id,
                        "data-slot": "milestone-path-title",
                        "data-part": "label",
                        class: "v-step__t v-milestone-path__title",
                        if let Some(on_select) = shared.on_select {
                            {
                                let select_id = item.id.clone();
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        disabled: item.disabled,
                                        "data-morph": "none",
                                        "data-flow": "off",
                                        "data-stable-hit": "",
                                        class: "v-milestone-path__select",
                                        onclick: move |_| on_select.call(select_id.clone()),
                                        {item.title.clone()}
                                    }
                                }
                            }
                        } else {
                            {item.title.clone()}
                        }
                    }
                    Badge {
                        size: BadgeSize::Sm,
                        variant: item.state.badge_variant(),
                        class: "v-milestone-path__status",
                        {status_label}
                    }
                }
                Duration { item: item.clone() }
                if let Some(description) = item.description.clone() {
                    BodySecondary {
                        r#as: div_slot,
                        class: "v-milestone-path__description",
                        {description}
                    }
                }
                if item.state == MilestoneState::Needs
                    && let Some(action) = item.action.clone()
                {
                    Button {
                        variant: ButtonVariant::Accent,
                        size: ButtonSize::Sm,
                        "data-flow": "off",
                        class: "v-milestone-path__action",
                        onclick: move |_| action.on_action.call(()),
                        "{action.label}"
                    }
                }
                if let Some(meta) = item.meta.clone() {
                    Meta { class: "v-milestone-path__meta", {meta} }
                }
                if let Some(details) = item.details.clone() {
                    details { class: "v-milestone-path__details",
                        summary {
                            id: details_id,
                            aria_labelledby: labelled_by,
                            "Details"
                        }
                        div { class: "v-milestone-path__detail", {details} }
                    }
                }
                if !item.steps.is_empty() {
                    Steps { items: item.steps.clone(), axis: Axis::Y, nested: true }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
struct TravelSync {
    ids: Vec<String>,
    states: Vec<MilestoneStateKind>,
    travel: MilestoneTravel,
    axis: Axis,
    allowed: bool,
    lead: bool,
}

#[component]
fn Steps(items: Vec<Milestone>, axis: Axis, #[props(default)] nested: bool) -> Element {
    let shared = use_context::<Signal<Shared>>()();
    let rows: Vec<Milestone> = items.into_iter().filter(usable).collect();
    let goo_id = use_hook(|| {
        format!(
            "mp-goo-{}",
            NEXT_MILESTONE_ID.fetch_add(1, Ordering::Relaxed)
        )
    });

    let sync_data = TravelSync {
        ids: rows.iter().map(|item| item.id.clone()).collect(),
        states: rows.iter().map(|item| item.state.kind()).collect(),
        travel: shared.travel,
        axis,
        allowed: shared.allowed,
        lead: !nested,
    };

    #[cfg(target_arch = "wasm32")]
    let (on_host_mount, on_layer_mount) = travel_scene::use_travel_scene(goo_id, sync_data);
    #[cfg(not(target_arch = "wasm32"))]
    let (on_host_mount, on_layer_mount) = {
        let _ = (goo_id, sync_data);
        (
            use_callback(|_: MountedEvent| {}),
            use_callback(|_: MountedEvent| {}),
        )
    };

    let list_pos = position(&rows);
    let mut pos_signal = use_signal(|| list_pos);
    if *pos_signal.peek() != list_pos {
        pos_signal.set(list_pos);
    }

    let flow = use_flow_group(FlowOptions::default());
    let inner = rsx! {
        div {
            class: "v-milestone-path__travel",
            "data-root": (!nested).then_some(""),
            onmounted: on_host_mount,
            ol {
                "data-slot": "milestone-path-list",
                "data-part": "root",
                "data-orientation": "vertical",
                class: "v-milestone-path__list",
                role: "list",
                "data-no-glide": "",
                "data-flow": "off",
                onmounted: flow,
                for (index, item) in rows.iter().enumerate() {
                    {
                        let breathe = shared.breathe
                            && item.state == MilestoneState::Current
                            && !item.steps.iter().any(|child| child.state.is_active());
                        rsx! {
                            Step {
                                key: "{item.id}",
                                item: item.clone(),
                                index,
                                last: index + 1 == rows.len(),
                                axis,
                                breathe,
                            }
                        }
                    }
                }
            }
            svg {
                "aria-hidden": "true",
                "focusable": "false",
                class: "v-milestone-path__organism",
                onmounted: on_layer_mount,
            }
        }
    };

    if nested {
        rsx! {
            NestedStepsProvider { value: pos_signal, {inner} }
        }
    } else {
        inner
    }
}

#[component]
fn NestedStepsProvider(value: ReadSignal<usize>, children: Element) -> Element {
    use_context_provider(|| value);
    rsx! {
        div { class: "v-milestone-path__steps", {children} }
    }
}

#[component]
fn MilestoneParts(value: ReadSignal<usize>, quiet: bool, children: Element) -> Element {
    use_context_provider(|| value);
    rsx! {
        div {
            "data-slot": "milestone-path-provider",
            "data-motion": quiet.then_some("off"),
            {children}
        }
    }
}

/// Follows caller-owned progress or a running workflow as a connected journey, a scrollable
/// sequence, or a compact checkpoint review.
#[component]
pub fn MilestonePath(
    /// Ordered journey. Supply at most one current or needs milestone per list.
    items: ReadSignal<Vec<Milestone>>,
    /// Optional heading displayed in the header and referenced by `aria-labelledby`.
    title: Option<Element>,
    /// Optional supporting description displayed beneath the title.
    description: Option<Element>,
    /// Custom empty state shown when `items` is empty.
    empty: Option<Element>,
    /// Overrides for the default status badge labels.
    status_labels: Option<MilestoneStatusLabels>,
    /// Makes milestone titles native ghost buttons. Progress remains owned by the caller.
    on_milestone_select: Option<Callback<String>>,
    /// Layout mode. Omit for the original vertical composition.
    #[props(default)]
    presentation: ReadSignal<Option<MilestonePresentation>>,
    /// Decorative character used when the working mark travels between steps.
    #[props(default)]
    travel: ReadSignal<MilestoneTravel>,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
) -> Element {
    let title_id = use_hook(|| {
        format!(
            "mp-title-{}",
            NEXT_MILESTONE_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let choreo = use_choreography();
    let (watch_vis, stage) = use_motion_visibility();
    let local_quiet = use_signal(|| false);
    let _ancestors = use_hook(|| CopyValue::new(None::<AncestorQuietGuard>));

    let current_items = items();
    let running = has_running(&current_items);
    let now = use_now(running);

    let global_quiet = choreo().quiet;
    let quiet = global_quiet || local_quiet();
    let live = !quiet && stage().enabled;
    let current_presentation = presentation();
    let current_travel = travel();
    let allowed =
        live && stage().in_view && current_presentation != Some(MilestonePresentation::Review);
    let breathe = live && stage().in_view;

    let mut shared = use_signal(|| Shared {
        travel: current_travel,
        allowed,
        breathe,
        now,
        labels: status_labels.clone(),
        on_select: on_milestone_select,
    });
    let next_shared = Shared {
        travel: current_travel,
        allowed,
        breathe,
        now,
        labels: status_labels,
        on_select: on_milestone_select,
    };
    if *shared.peek() != next_shared {
        shared.set(next_shared);
    }
    use_context_provider(|| shared);

    let top_pos = position(&current_items);
    let mut pos_signal = use_signal(|| top_pos);
    if *pos_signal.peek() != top_pos {
        pos_signal.set(top_pos);
    }

    let has_title = title.is_some();
    let has_desc = description.is_some();
    let caller_label = has_attr(&attributes, "aria-label");
    let caller_labelled_by = has_attr(&attributes, "aria-labelledby");
    let completed_count = current_items
        .iter()
        .filter(|item| item.state == MilestoneState::Complete)
        .count();
    let total_count = current_items.len();
    let axis = if current_presentation == Some(MilestonePresentation::Sequence) {
        Axis::X
    } else {
        Axis::Y
    };

    let mut ancestors_guard = _ancestors;
    let on_section_mount = use_callback(move |event: MountedEvent| {
        watch_vis.call(event.clone());
        ancestors_guard.set(None);
        if BROWSER {
            ancestors_guard.set(AncestorQuietGuard::mount(event, local_quiet));
        }
    });

    let base = attributes!(section {
        class: "v-milestone-path",
        "data-slot": "milestone-path",
        "data-presentation": current_presentation.map(MilestonePresentation::as_str),
        "data-travel": current_travel.as_str(),
        "data-motion-quiet": global_quiet.then_some("true"),
        aria_label: (!caller_label && !has_title && !caller_labelled_by).then_some("Milestones"),
        aria_labelledby: (!caller_labelled_by && has_title).then_some(title_id.clone()),
        onmounted: on_section_mount,
    });

    let viewport_attrs = attributes!(div {
        style: "height: auto"
    });

    rsx! {
        section { ..merge(vec![base, attributes]),
            if has_title || has_desc {
                header { class: "v-milestone-path__header",
                    if let Some(title) = title {
                        Title { id: title_id, {title} }
                    }
                    if let Some(description) = description {
                        BodySecondary { r#as: div_slot, {description} }
                    }
                }
            }
            if current_items.is_empty() {
                if let Some(empty) = empty {
                    {empty}
                } else {
                    Empty {
                        EmptyTitle { "No milestones yet" }
                        EmptyDescription { "Add the steps that matter to this journey." }
                    }
                }
            } else {
                MilestoneParts { value: pos_signal, quiet: global_quiet,
                    if current_presentation == Some(MilestonePresentation::Sequence) {
                        ScrollArea {
                            variant: ScrollAreaVariant::Plain,
                            class: "v-milestone-path__scroll",
                            "aria-label": "Milestone sequence",
                            viewport_attributes: viewport_attrs,
                            viewport_wrapper: move |viewport: Element| rsx! {
                                {viewport}
                                ScrollBar { orientation: ScrollOrientation::Horizontal }
                            },
                            Steps { items: current_items, axis }
                        }
                        Meta { class: "v-milestone-path__scroll-note",
                            "Scroll to explore ·"
                            " "
                            "{completed_count}"
                            " of"
                            " "
                            "{total_count}"
                            " completed"
                        }
                    } else {
                        Steps { items: current_items, axis }
                    }
                }
            }
        }
    }
}

impl MilestoneTravel {
    fn as_str(self) -> &'static str {
        match self {
            Self::Seed => "seed",
            Self::Droplet => "droplet",
            Self::Division => "division",
        }
    }
}

struct AncestorQuietGuard {
    #[cfg(target_arch = "wasm32")]
    _observer: Option<crate::motion::browser::dom::Mutations>,
}

impl AncestorQuietGuard {
    #[cfg(target_arch = "wasm32")]
    fn mount(event: MountedEvent, mut local_quiet: Signal<bool>) -> Option<Self> {
        use crate::motion::browser::dom::Mutations;
        let el = event.data().downcast::<web_sys::Element>()?.clone();
        let mut check = {
            let el = el.clone();
            move || {
                let quiet = el
                    .closest(r#"[data-flow="off"],[data-no-glide]"#)
                    .ok()
                    .flatten()
                    .is_some();
                let _ = local_quiet.try_write().map(|mut s| {
                    if *s != quiet {
                        *s = quiet;
                    }
                });
            }
        };
        check();
        let observer = Mutations::new(move |_| check());
        if let Some(obs) = observer.as_ref() {
            let mut cur = Some(el);
            while let Some(node) = cur {
                obs.attributes(&node, &["data-flow", "data-no-glide"]);
                cur = node.parent_element();
            }
        }
        Some(Self {
            _observer: observer,
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn mount(_event: MountedEvent, _local_quiet: Signal<bool>) -> Option<Self> {
        None
    }
}

/// One wall-clock sample per second, only while a duration runs and the page is visible.
fn use_now(running: bool) -> Option<f64> {
    #[cfg(target_arch = "wasm32")]
    {
        use crate::motion::browser::{
            dom::{self, Listener},
            timer::{self, Timer},
        };
        use std::{cell::RefCell, rc::Rc};

        type SampleFn = Rc<dyn Fn()>;
        type SampleSlot = Rc<RefCell<Option<SampleFn>>>;

        struct NowGuard {
            timer: Rc<RefCell<Option<Timer>>>,
            sample_fn: SampleSlot,
            _vis: Option<Listener>,
        }

        impl Drop for NowGuard {
            fn drop(&mut self) {
                self.timer.borrow_mut().take();
                self.sample_fn.borrow_mut().take();
            }
        }

        let now = use_signal(|| None::<f64>);
        let mut guard = use_hook(|| CopyValue::new(None::<NowGuard>));
        use_effect(use_reactive(&running, move |running| {
            guard.set(None);
            if !running || !BROWSER {
                return;
            }
            let slot: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
            let sample_fn: SampleSlot = Rc::new(RefCell::new(None));
            let tick: Rc<dyn Fn()> = {
                let slot_weak = Rc::downgrade(&slot);
                let sample_weak = Rc::downgrade(&sample_fn);
                Rc::new(move || {
                    let Some(slot) = slot_weak.upgrade() else {
                        return;
                    };
                    slot.borrow_mut().take();
                    if dom::hidden() {
                        return;
                    }
                    let mut now = now;
                    let _ = now.try_write().map(|mut s| *s = Some(js_sys::Date::now()));
                    if let Some(sample_fn) = sample_weak.upgrade()
                        && let Some(cb) = sample_fn.borrow().clone()
                    {
                        *slot.borrow_mut() = Some(timer::after(1000.0, move || cb()));
                    }
                })
            };
            *sample_fn.borrow_mut() = Some(Rc::clone(&tick));
            let first = Rc::clone(&tick);
            *slot.borrow_mut() = Some(timer::after(0.0, move || first()));
            let vis = dom::document()
                .map(|doc| dom::listen(&doc, "visibilitychange", move |_: web_sys::Event| tick()));
            guard.set(Some(NowGuard {
                timer: slot,
                sample_fn,
                _vis: vis,
            }));
        }));
        now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = running;
        None
    }
}

#[cfg(target_arch = "wasm32")]
mod travel_scene {
    use super::{
        super::milestone_travel::{
            BANG_PATH, CHECK_PATH, MarkShape, MilestoneStateKind, MilestoneTravel, TravelPlan,
            mark_deco, mark_glyph_y, mark_looks, mark_points, plan_travel,
        },
        Axis, TravelSync,
    };
    use crate::motion::{
        browser::{
            dom::{self, Resizes},
            frame::{self, Ticker},
            timer::{self, Timer},
        },
        geometry::{Spring, path as outline, push_fixed},
    };
    use dioxus::prelude::*;
    use std::{
        cell::RefCell,
        collections::{HashMap, HashSet},
        f64::consts::PI,
        rc::{Rc, Weak},
    };
    use wasm_bindgen::JsCast;
    use web_sys::{Element, HtmlElement, SvgElement};

    const NS: &str = "http://www.w3.org/2000/svg";
    const R: f64 = 17.0;
    const EXPRESSIVE: (f64, f64) = (260.0, 0.682);
    const OWNED: &str = "data-travel-owned";
    const SAMPLES: usize = 64;

    type Pts = [(f64, f64); SAMPLES];

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Fill {
        Pink,
        Olive,
        Danger,
    }

    impl Fill {
        fn as_str(self) -> &'static str {
            match self {
                Self::Pink => "pink",
                Self::Olive => "olive",
                Self::Danger => "danger",
            }
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Glyph {
        None,
        Core,
        Check,
        Bang,
    }

    impl Glyph {
        fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Core => "core",
                Self::Check => "check",
                Self::Bang => "bang",
            }
        }
    }

    fn clamp(v: f64, a: f64, b: f64) -> f64 {
        v.clamp(a, b)
    }

    fn f2(n: f64) -> String {
        let mut s = String::new();
        push_fixed(&mut s, n, 2);
        s
    }

    fn f3(n: f64) -> String {
        let mut s = String::new();
        push_fixed(&mut s, n, 3);
        s
    }

    fn make_spring(k: f64, z: f64, x: f64) -> Spring {
        Spring {
            x,
            v: 0.0,
            to: x,
            k,
            z,
        }
    }

    fn tune(s: &mut Spring, k: f64, z: f64) -> &mut Spring {
        s.k = k;
        s.z = z;
        s
    }

    fn set_spring(s: &mut Spring, x: f64) {
        s.x = x;
        s.to = x;
        s.v = 0.0;
    }

    fn at_rest(s: &Spring) -> bool {
        s.x == s.to && s.v == 0.0
    }

    fn lerp_pts(a: &Pts, b: &Pts, m: f64) -> Pts {
        std::array::from_fn(|i| {
            (
                a[i].0 + (b[i].0 - a[i].0) * m,
                a[i].1 + (b[i].1 - a[i].1) * m,
            )
        })
    }

    fn shape_glyph_y(pts: &Pts) -> f64 {
        for shape in [
            MarkShape::Pebble,
            MarkShape::Done,
            MarkShape::Star,
            MarkShape::Needs,
            MarkShape::Drop,
            MarkShape::Hang,
            MarkShape::Split,
        ] {
            if mark_points(shape) == pts {
                return mark_glyph_y(shape);
            }
        }
        0.0
    }

    fn svg_el(tag: &str, parent: &Element, attrs: &[(&str, &str)]) -> Option<SvgElement> {
        let el = dom::document()?.create_element_ns(Some(NS), tag).ok()?;
        for &(k, v) in attrs {
            let _ = el.set_attribute(k, v);
        }
        let _ = parent.append_child(&el);
        el.dyn_into().ok()
    }

    #[derive(Default)]
    struct AttrCache(HashMap<&'static str, Option<String>>);

    impl AttrCache {
        fn set(&mut self, el: &Element, k: &'static str, v: Option<&str>) {
            if let Some(prev) = self.0.get(k)
                && prev.as_deref() == v
            {
                return;
            }
            match v {
                Some(val) => {
                    let _ = el.set_attribute(k, val);
                }
                None => {
                    let _ = el.remove_attribute(k);
                }
            }
            self.0.insert(k, v.map(str::to_string));
        }

        fn clear_key(&mut self, k: &'static str) {
            self.0.remove(k);
        }
    }

    struct Blob {
        g: SvgElement,
        shape: SvgElement,
        gl: SvgElement,
        core: SvgElement,
        check: SvgElement,
        dg: SvgElement,
        deco: SvgElement,
        c_g: AttrCache,
        c_shape: AttrCache,
        c_gl: AttrCache,
        c_core: AttrCache,
        c_check: AttrCache,
        c_dg: AttrCache,
        c_deco: AttrCache,
        show: bool,
        at: usize,
        seg: isize,
        l0: f64,
        l1: f64,
        st: f64,
        p: Spring,
        oy: Spring,
        s: Spring,
        q: Spring,
        rot: Spring,
        m: Spring,
        co: Spring,
        a: Pts,
        b: Pts,
        ga: f64,
        gb: f64,
        fill: Fill,
        glyph: Glyph,
        later: Option<(Fill, Glyph)>,
    }

    impl Blob {
        fn new(layer: &Element, g_deco: &Element, g_glyphs: &Element) -> Option<Self> {
            let g = svg_el("g", layer, &[])?;
            let shape = svg_el("path", &g, &[("class", "v-milestone-path__shape")])?;
            let dg = svg_el("g", g_deco, &[])?;
            let deco = svg_el("path", &dg, &[("class", "v-milestone-path__deco")])?;
            let gl = svg_el("g", g_glyphs, &[("class", "v-milestone-path__glyph")])?;
            let core = svg_el(
                "circle",
                &gl,
                &[("class", "v-milestone-path__core"), ("r", "3.2")],
            )?;
            let check = svg_el(
                "path",
                &gl,
                &[
                    ("class", "v-milestone-path__check"),
                    ("d", CHECK_PATH),
                    ("pathLength", "1"),
                ],
            )?;
            let bang = svg_el("g", &gl, &[("class", "v-milestone-path__bang")])?;
            svg_el("path", &bang, &[("d", BANG_PATH)])?;
            svg_el("circle", &bang, &[("cy", "5.6"), ("r", "1.6")])?;
            let pebble = *mark_points(MarkShape::Pebble);
            Some(Self {
                g,
                shape,
                gl,
                core,
                check,
                dg,
                deco,
                c_g: AttrCache::default(),
                c_shape: AttrCache::default(),
                c_gl: AttrCache::default(),
                c_core: AttrCache::default(),
                c_check: AttrCache::default(),
                c_dg: AttrCache::default(),
                c_deco: AttrCache::default(),
                show: false,
                at: 0,
                seg: -1,
                l0: 0.0,
                l1: 1.0,
                st: 0.0,
                p: make_spring(EXPRESSIVE.0, EXPRESSIVE.1, 0.0),
                oy: make_spring(300.0, 0.5, 0.0),
                s: make_spring(260.0, 0.6, 1.0),
                q: make_spring(300.0, 0.35, 0.0),
                rot: make_spring(300.0, 0.4, 0.0),
                m: make_spring(240.0, 0.6, 1.0),
                co: make_spring(220.0, 0.6, 0.0),
                a: pebble,
                b: pebble,
                ga: 0.0,
                gb: 0.0,
                fill: Fill::Pink,
                glyph: Glyph::Core,
                later: None,
            })
        }

        fn reset(&mut self) {
            self.seg = -1;
            self.st = 0.0;
            self.later = None;
            tune(&mut self.p, EXPRESSIVE.0, EXPRESSIVE.1);
            set_spring(&mut self.p, 0.0);
            tune(&mut self.oy, 300.0, 0.5);
            set_spring(&mut self.oy, 0.0);
            tune(&mut self.s, 260.0, 0.6);
            set_spring(&mut self.s, 1.0);
            tune(&mut self.q, 300.0, 0.35);
            set_spring(&mut self.q, 0.0);
            tune(&mut self.m, 240.0, 0.6);
            set_spring(&mut self.m, 1.0);
            tune(&mut self.rot, 300.0, 0.4);
            set_spring(&mut self.co, 0.0);
        }

        fn current_pts(&self) -> Pts {
            lerp_pts(&self.a, &self.b, clamp(self.m.x, -0.25, 1.25))
        }

        fn gy(&self) -> f64 {
            self.ga + (self.gb - self.ga) * clamp(self.m.x, -0.25, 1.25)
        }

        fn shape_as(&mut self, pts: &Pts) {
            self.a = *pts;
            self.b = *pts;
            let gy = shape_glyph_y(pts);
            self.ga = gy;
            self.gb = gy;
            set_spring(&mut self.m, 1.0);
        }

        fn morph_to(&mut self, shape: &Pts, k: f64, z: f64) {
            self.ga = self.gy();
            self.gb = shape_glyph_y(shape);
            self.a = self.current_pts();
            self.b = *shape;
            set_spring(&mut self.m, 0.0);
            tune(&mut self.m, k, z).to = 1.0;
        }

        fn len_of(&self) -> f64 {
            self.l0 + (self.l1 - self.l0) * self.p.x
        }

        fn springs_at_rest(&self) -> bool {
            at_rest(&self.p)
                && at_rest(&self.oy)
                && at_rest(&self.s)
                && at_rest(&self.q)
                && at_rest(&self.rot)
                && at_rest(&self.m)
                && at_rest(&self.co)
        }

        fn step_springs(&mut self, dt: f64) {
            for s in [
                &mut self.p,
                &mut self.oy,
                &mut self.s,
                &mut self.q,
                &mut self.rot,
                &mut self.m,
                &mut self.co,
            ] {
                if !at_rest(s) {
                    s.step(dt);
                }
            }
            // Turns are in degrees: the shared 0.0008 snap would hold an invisible creep.
            if (self.rot.to - self.rot.x).abs() < 0.1 && self.rot.v.abs() < 1.0 {
                let to = self.rot.to;
                set_spring(&mut self.rot, to);
            }
        }
    }

    struct Seg {
        track: SvgElement,
        ink: SvgElement,
        c_track: AttrCache,
        c_ink: AttrCache,
        pts: Vec<(f64, f64)>,
        cum: Vec<f64>,
        len: f64,
    }

    struct Ring {
        el: SvgElement,
        cache: AttrCache,
        show: bool,
    }

    struct Episode {
        to: usize,
        landed: bool,
        passed: HashSet<usize>,
    }

    struct Halo {
        el: SvgElement,
        cache: AttrCache,
        s: Spring,
        danger: bool,
        x: f64,
        y: f64,
    }

    struct Neck {
        els: Vec<(SvgElement, AttrCache)>,
        n: f64,
        seg: usize,
        d: f64,
    }

    #[derive(Clone, Copy)]
    enum HookKind {
        DropletTravel { from: usize, snapped: bool },
        SeedTravel { last_len: f64 },
        DivisionPinch { from: usize },
        DivisionTravel { from: usize },
    }

    type WaitWhen = Box<dyn Fn(&SceneState) -> bool>;
    type WaitDone = Box<dyn FnOnce(&mut SceneState)>;

    struct Wait {
        id: u64,
        generation: u64,
        _timer: Option<Timer>,
        when: Option<WaitWhen>,
        on_done: Option<WaitDone>,
    }

    struct SceneState {
        self_weak: Weak<RefCell<SceneState>>,
        host: HtmlElement,
        svg: SvgElement,
        goo_id: String,
        filter: SvgElement,
        g_spine: SvgElement,
        g_rings: SvgElement,
        g_blobs: SvgElement,
        g_marks: SvgElement,
        g_deco: SvgElement,
        g_glyphs: SvgElement,
        halo: Halo,
        neck: Neck,
        sep: Spring,
        body: Blob,
        marks: Vec<Blob>,
        segs: Vec<Seg>,
        rings: Vec<Ring>,
        ink: Vec<f64>,
        centers: Vec<(f64, f64)>,
        ids: Vec<String>,
        states: Vec<MilestoneStateKind>,
        travel: MilestoneTravel,
        axis: Axis,
        owned: HashMap<usize, Element>,
        owned_segs: HashMap<usize, Element>,
        waits: Vec<Wait>,
        next_wait_id: u64,
        hook: Option<HookKind>,
        busy: bool,
        generation: u64,
        painting: bool,
        at: isize,
        mood: bool,
        ep: Option<Episode>,
        ticker: Option<Ticker>,
        prev_elapsed: Option<f64>,
        destroyed: bool,
    }

    impl SceneState {
        fn new(host: HtmlElement, svg: SvgElement, goo_id: String) -> Option<Rc<RefCell<Self>>> {
            let defs = svg_el("defs", &svg, &[])?;
            let filter = svg_el(
                "filter",
                &defs,
                &[
                    ("id", &goo_id),
                    ("filterUnits", "userSpaceOnUse"),
                    ("color-interpolation-filters", "sRGB"),
                ],
            )?;
            svg_el(
                "feGaussianBlur",
                &filter,
                &[("in", "SourceGraphic"), ("stdDeviation", "3.2")],
            )?;
            svg_el(
                "feColorMatrix",
                &filter,
                &[("values", "1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 20 -8.5")],
            )?;
            let g_spine = svg_el("g", &svg, &[])?;
            let g_rings = svg_el("g", &svg, &[])?;
            let halo_el = svg_el(
                "circle",
                &svg,
                &[("r", "22.5"), ("class", "v-milestone-path__halo")],
            )?;
            let g_blobs = svg_el("g", &svg, &[])?;
            let g_neck = svg_el("g", &g_blobs, &[])?;
            let g_body = svg_el("g", &g_blobs, &[])?;
            let g_marks = svg_el("g", &g_blobs, &[])?;
            let g_deco = svg_el("g", &svg, &[])?;
            let g_glyphs = svg_el("g", &svg, &[])?;
            let mut neck_els = Vec::with_capacity(9);
            for _ in 0..9 {
                let c = svg_el("circle", &g_neck, &[("class", "v-milestone-path__shape")])?;
                neck_els.push((c, AttrCache::default()));
            }
            let body = Blob::new(&g_body, &g_deco, &g_glyphs)?;
            let _ = body.g.set_attribute("data-traveler", "");

            let state = Rc::new(RefCell::new(Self {
                self_weak: Weak::new(),
                host,
                svg,
                goo_id,
                filter,
                g_spine,
                g_rings,
                g_blobs,
                g_marks,
                g_deco,
                g_glyphs,
                halo: Halo {
                    el: halo_el,
                    cache: AttrCache::default(),
                    s: make_spring(220.0, 0.5, 1.0),
                    danger: false,
                    x: 0.0,
                    y: 0.0,
                },
                neck: Neck {
                    els: neck_els,
                    n: 0.0,
                    seg: 0,
                    d: 0.0,
                },
                sep: make_spring(90.0, 0.8, 0.0),
                body,
                marks: Vec::new(),
                segs: Vec::new(),
                rings: Vec::new(),
                ink: Vec::new(),
                centers: Vec::new(),
                ids: Vec::new(),
                states: Vec::new(),
                travel: MilestoneTravel::Seed,
                axis: Axis::Y,
                owned: HashMap::new(),
                owned_segs: HashMap::new(),
                waits: Vec::new(),
                next_wait_id: 1,
                hook: None,
                busy: false,
                generation: 0,
                painting: false,
                at: -1,
                mood: false,
                ep: None,
                ticker: None,
                prev_elapsed: None,
                destroyed: false,
            }));
            state.borrow_mut().self_weak = Rc::downgrade(&state);
            Some(state)
        }

        fn done_shape(&self) -> &'static Pts {
            mark_points(mark_looks(self.travel).done)
        }

        fn work_shape(&self) -> &'static Pts {
            mark_points(mark_looks(self.travel).work)
        }

        fn done_glyph(&self) -> Glyph {
            if self.travel == MilestoneTravel::Seed {
                Glyph::None
            } else {
                Glyph::Check
            }
        }

        fn along(&self) -> (f64, f64) {
            if self.axis == Axis::Y {
                (0.0, 1.0)
            } else {
                (1.0, 0.0)
            }
        }

        fn rows(&self) -> Vec<Element> {
            let Ok(list) = self.host.query_selector_all(":scope > ol > li") else {
                return Vec::new();
            };
            (0..list.length())
                .filter_map(|i| list.item(i)?.dyn_into().ok())
                .collect()
        }

        fn part(&self, i: usize, name: &str) -> Option<Element> {
            let rows = self.rows();
            let li = rows.get(i)?;
            li.query_selector(&format!(":scope > .v-milestone-path__{name}"))
                .ok()
                .flatten()
        }

        fn turn_of(&self, i: usize) -> f64 {
            self.part(i, "marker")
                .and_then(|m| m.dyn_into::<HtmlElement>().ok())
                .and_then(|m| m.style().get_property_value("--mp-turn").ok())
                .and_then(|s| s.trim_end_matches("deg").trim().parse::<f64>().ok())
                .unwrap_or(0.0)
        }

        fn set_turn_el(el: &Element, deg: f64) {
            let Ok(html) = el.clone().dyn_into::<HtmlElement>() else {
                return;
            };
            let d = ((deg % 360.0) + 360.0) % 360.0;
            let style = html.style();
            if !(0.05..=359.95).contains(&d) {
                let _ = style.remove_property("--mp-turn");
            } else {
                let _ = style.set_property("--mp-turn", &format!("{}deg", f2(d)));
            }
        }

        fn set_turn(&self, i: usize, deg: f64) {
            if let Some(m) = self.part(i, "marker") {
                Self::set_turn_el(&m, deg);
            }
        }

        fn build(&mut self, n: usize) {
            self.g_spine.set_inner_html("");
            self.g_rings.set_inner_html("");
            self.g_marks.set_inner_html("");
            for mk in self.marks.drain(..) {
                mk.gl.remove();
                mk.dg.remove();
            }
            let seg_count = n.saturating_sub(1);
            self.segs = (0..seg_count)
                .filter_map(|_| {
                    Some(Seg {
                        track: svg_el(
                            "path",
                            &self.g_spine,
                            &[("class", "v-milestone-path__track")],
                        )?,
                        ink: svg_el(
                            "path",
                            &self.g_spine,
                            &[("class", "v-milestone-path__progress")],
                        )?,
                        c_track: AttrCache::default(),
                        c_ink: AttrCache::default(),
                        pts: Vec::new(),
                        cum: Vec::new(),
                        len: 1.0,
                    })
                })
                .collect();
            self.rings = (0..n)
                .filter_map(|_| {
                    Some(Ring {
                        el: svg_el(
                            "circle",
                            &self.g_rings,
                            &[("r", "5.5"), ("class", "v-milestone-path__ring")],
                        )?,
                        cache: AttrCache::default(),
                        show: false,
                    })
                })
                .collect();
            self.ink = vec![0.0; self.segs.len()];
            self.marks = (0..n)
                .filter_map(|_| Blob::new(&self.g_marks, &self.g_deco, &self.g_glyphs))
                .collect();
        }

        fn sample_seg(axis: Axis, sg: &mut Seg, p0: (f64, f64), p1: (f64, f64)) {
            let (nx, ny) = if axis == Axis::Y {
                (1.0, 0.0)
            } else {
                (0.0, 1.0)
            };
            let pt = |t: f64, off: f64| {
                (
                    p0.0 + (p1.0 - p0.0) * t + nx * off,
                    p0.1 + (p1.1 - p0.1) * t + ny * off,
                )
            };
            let c = [
                pt(0.0, 0.0),
                pt(0.26, 0.0),
                pt(0.31, 3.0),
                pt(0.5, 0.0),
                pt(0.69, -3.0),
                pt(0.75, 0.0),
                pt(1.0, 0.0),
            ];
            sg.pts.clear();
            sg.cum.clear();
            sg.len = 0.0;
            for k in [0usize, 3usize] {
                let start_i = if k == 0 { 0 } else { 1 };
                for i in start_i..=24 {
                    let t = i as f64 / 24.0;
                    let u = 1.0 - t;
                    let x = u * u * u * c[k].0
                        + 3.0 * u * u * t * c[k + 1].0
                        + 3.0 * u * t * t * c[k + 2].0
                        + t * t * t * c[k + 3].0;
                    let y = u * u * u * c[k].1
                        + 3.0 * u * u * t * c[k + 1].1
                        + 3.0 * u * t * t * c[k + 2].1
                        + t * t * t * c[k + 3].1;
                    if let Some(&(lx, ly)) = sg.pts.last() {
                        sg.len += (x - lx).hypot(y - ly);
                    }
                    sg.pts.push((x, y));
                    sg.cum.push(sg.len);
                }
            }
            let d = format!(
                "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}",
                f2(c[0].0),
                f2(c[0].1),
                f2(c[1].0),
                f2(c[1].1),
                f2(c[2].0),
                f2(c[2].1),
                f2(c[3].0),
                f2(c[3].1),
                f2(c[4].0),
                f2(c[4].1),
                f2(c[5].0),
                f2(c[5].1),
                f2(c[6].0),
                f2(c[6].1),
            );
            let _ = sg.track.set_attribute("d", &d);
            let _ = sg.ink.set_attribute("d", &d);
            let _ = sg.ink.set_attribute(
                "stroke-dasharray",
                &format!("{} {}", f2(sg.len), f2(sg.len + 4.0)),
            );
            sg.c_ink.clear_key("stroke-dashoffset");
        }

        fn measure(&mut self) {
            let box_rect = self.host.get_bounding_client_rect();
            let items = self.rows();
            if items.len() != self.marks.len() {
                self.build(items.len());
            }
            self.centers = items
                .iter()
                .map(|li| {
                    let target = li
                        .query_selector(":scope > .v-milestone-path__marker")
                        .ok()
                        .flatten()
                        .unwrap_or_else(|| li.clone());
                    let r = target.get_bounding_client_rect();
                    (
                        r.left() - box_rect.left() + r.width() / 2.0,
                        r.top() - box_rect.top() + r.height() / 2.0,
                    )
                })
                .collect();
            for i in 0..self.segs.len() {
                if let (Some(&p0), Some(&p1)) = (self.centers.get(i), self.centers.get(i + 1)) {
                    Self::sample_seg(self.axis, &mut self.segs[i], p0, p1);
                }
            }
            for (i, ring) in self.rings.iter_mut().enumerate() {
                if let Some(&(cx, cy)) = self.centers.get(i) {
                    let _ = ring.el.set_attribute("cx", &f2(cx));
                    let _ = ring.el.set_attribute("cy", &f2(cy));
                }
            }
            let _ = self.filter.set_attribute("x", "-60");
            let _ = self.filter.set_attribute("y", "-60");
            let _ = self.filter.set_attribute(
                "width",
                &format!("{}", (box_rect.width() + 120.0).ceil() as i64),
            );
            let _ = self.filter.set_attribute(
                "height",
                &format!("{}", (box_rect.height() + 120.0).ceil() as i64),
            );
        }

        fn measure_if_painting(&mut self) {
            if !self.painting || self.destroyed {
                return;
            }
            self.measure();
            self.draw();
        }

        fn point_at(&self, seg: usize, mut len: f64) -> (f64, f64) {
            let (ax, ay) = self.along();
            let mut i = seg;
            while i + 1 < self.segs.len() && len > self.segs[i].len {
                len -= self.segs[i].len;
                i += 1;
            }
            let Some(sg) = self.segs.get(i) else {
                let (cx, cy) = self.centers.get(seg).copied().unwrap_or((0.0, 0.0));
                return (cx + ax * len, cy + ay * len);
            };
            if len <= 0.0 {
                let (cx, cy) = self.centers.get(i).copied().unwrap_or((0.0, 0.0));
                return (cx + ax * len, cy + ay * len);
            }
            if len >= sg.len {
                let (cx, cy) = self.centers.get(i + 1).copied().unwrap_or((0.0, 0.0));
                return (cx + ax * (len - sg.len), cy + ay * (len - sg.len));
            }
            let mut k = 1;
            while k < sg.cum.len() && sg.cum[k] < len {
                k += 1;
            }
            if k >= sg.cum.len() {
                return sg.pts.last().copied().unwrap_or((0.0, 0.0));
            }
            let denom = sg.cum[k] - sg.cum[k - 1];
            let t = if denom != 0.0 {
                (len - sg.cum[k - 1]) / denom
            } else {
                0.0
            };
            let a = sg.pts[k - 1];
            let b = sg.pts[k];
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        }

        fn span_to(&self, from: usize, to: usize) -> f64 {
            self.segs
                .get(from..to)
                .map(|slice| slice.iter().map(|s| s.len).sum())
                .unwrap_or(0.0)
        }

        fn blob_pos(&self, b: &Blob) -> (f64, f64) {
            let (ax, ay) = self.along();
            let (x, y) = if b.seg < 0 {
                self.centers.get(b.at).copied().unwrap_or((0.0, 0.0))
            } else {
                self.point_at(b.seg as usize, b.len_of())
            };
            (x + ax * b.oy.x, y + ay * b.oy.x)
        }

        fn draw_blob(
            b: &mut Blob,
            pos: (f64, f64),
            axis: Axis,
            travel: MilestoneTravel,
            is_body: bool,
            ep_landed: bool,
        ) {
            let disp = if b.show { None } else { Some("none") };
            b.c_g.set(&b.g, "display", disp);
            b.c_gl.set(&b.gl, "display", disp);
            b.c_dg.set(&b.dg, "display", disp);
            if !b.show {
                return;
            }
            let (x, y) = pos;
            let s = b.s.x.max(0.0);
            let wide = (s * (1.0 + b.q.x)) / (1.0 + b.st * 0.75);
            let tall = s * (1.0 - b.q.x) * (1.0 + b.st);
            let (sx, sy) = if axis == Axis::Y {
                (wide, tall)
            } else {
                (tall, wide)
            };
            let pose = format!(
                "translate({} {}) scale({} {}) rotate({})",
                f2(x),
                f2(y),
                f3(sx),
                f3(sy),
                f2(b.rot.x)
            );
            let pts = b.current_pts();
            let gy = b.gy();
            let d = outline(&pts, true);
            b.c_g.set(&b.g, "transform", Some(&pose));
            b.c_shape.set(&b.shape, "d", Some(&d));
            b.c_shape.set(&b.shape, "data-fill", Some(b.fill.as_str()));

            let deco = if b.fill == Fill::Danger {
                None
            } else {
                mark_deco(travel, &pts, gy)
            };
            b.c_dg.set(&b.dg, "transform", Some(&pose));
            b.c_deco
                .set(&b.deco, "d", deco.as_ref().map(|d| d.d.as_str()));
            b.c_deco
                .set(&b.deco, "data-deco", deco.as_ref().map(|d| d.kind));
            b.c_deco.set(&b.deco, "data-fill", Some(b.fill.as_str()));
            let deco_on = deco.is_some()
                && (b.glyph == Glyph::Core || b.glyph == Glyph::Check)
                && (!is_body || b.seg < 0 || ep_landed);
            b.c_deco.set(&b.deco, "data-on", deco_on.then_some(""));

            let gl_pose = format!("translate({} {}) scale({})", f2(x), f2(y), f3(s));
            b.c_gl.set(&b.gl, "transform", Some(&gl_pose));
            let a = (b.rot.x * PI) / 180.0;
            let cx = f2(a.sin() * (b.co.x - gy));
            let cy = f2(-a.cos() * (b.co.x - gy));
            b.c_core.set(&b.core, "cx", Some(&cx));
            b.c_core.set(&b.core, "cy", Some(&cy));
            let check_t = (gy != 0.0).then(|| format!("translate(0 {})", f2(gy)));
            b.c_check.set(&b.check, "transform", check_t.as_deref());
            b.c_gl.set(&b.gl, "data-glyph", Some(b.glyph.as_str()));
        }

        fn draw(&mut self) {
            for (i, sg) in self.segs.iter_mut().enumerate() {
                let mine = self.owned_segs.contains_key(&i);
                let ink_val = self.ink.get(i).copied().unwrap_or(0.0);
                sg.c_track
                    .set(&sg.track, "display", if mine { None } else { Some("none") });
                sg.c_ink.set(
                    &sg.ink,
                    "display",
                    if mine && ink_val > 0.001 {
                        None
                    } else {
                        Some("none")
                    },
                );
                let dash = f2(sg.len * (1.0 - ink_val));
                sg.c_ink.set(&sg.ink, "stroke-dashoffset", Some(&dash));
            }
            for ring in &mut self.rings {
                ring.cache.set(
                    &ring.el,
                    "display",
                    if ring.show { None } else { Some("none") },
                );
            }
            let neck_n = self.neck.n;
            let neck_seg = self.neck.seg;
            let neck_d = self.neck.d;
            let neck_len = self.neck.els.len();
            let body_fill = self.body.fill.as_str();
            let neck_pts: Vec<(f64, f64, f64)> = if neck_n <= 0.0 {
                Vec::new()
            } else {
                (0..neck_len)
                    .map(|k| {
                        let t = (k + 1) as f64 / (neck_len + 1) as f64;
                        let (x, y) = self.point_at(neck_seg, neck_d * t);
                        let r = R * 0.5 * neck_n.powf(0.75) * (0.5 + 0.5 * (2.0 * t - 1.0).powi(2));
                        (x, y, r)
                    })
                    .collect()
            };
            for (k, (c, cache)) in self.neck.els.iter_mut().enumerate() {
                if let Some(&(x, y, r)) = neck_pts.get(k) {
                    let xs = f2(x);
                    let ys = f2(y);
                    let rs = f2(r);
                    cache.set(c, "display", None);
                    cache.set(c, "cx", Some(&xs));
                    cache.set(c, "cy", Some(&ys));
                    cache.set(c, "r", Some(&rs));
                    cache.set(c, "data-fill", Some(body_fill));
                } else {
                    cache.set(c, "display", Some("none"));
                }
            }
            if self.body.show {
                let (hx, hy) = self.blob_pos(&self.body);
                self.halo.x = hx;
                self.halo.y = hy;
            }
            let hs = self.halo.s.x;
            let h_pose = format!(
                "translate({} {}) scale({})",
                f2(self.halo.x),
                f2(self.halo.y),
                f3(hs.max(0.0))
            );
            let h_op = if self.painting {
                f3(clamp((hs - 0.6) / 0.4, 0.0, 1.0))
            } else {
                "0".to_string()
            };
            self.halo
                .cache
                .set(&self.halo.el, "transform", Some(&h_pose));
            self.halo.cache.set(&self.halo.el, "opacity", Some(&h_op));
            self.halo.cache.set(
                &self.halo.el,
                "data-tone",
                self.halo.danger.then_some("danger"),
            );

            let ep_landed = self.ep.as_ref().is_some_and(|e| e.landed);
            let body_pos = self.blob_pos(&self.body);
            Self::draw_blob(
                &mut self.body,
                body_pos,
                self.axis,
                self.travel,
                true,
                ep_landed,
            );
            let mark_positions: Vec<(f64, f64)> =
                self.marks.iter().map(|m| self.blob_pos(m)).collect();
            for (mk, pos) in self.marks.iter_mut().zip(mark_positions) {
                Self::draw_blob(mk, pos, self.axis, self.travel, false, ep_landed);
            }
        }

        fn own(&mut self, from: usize, to: usize) {
            for i in from..=to {
                if let Some(marker) = self.part(i, "marker") {
                    let _ = marker.set_attribute(OWNED, "");
                    self.owned.insert(i, marker);
                }
                if i < to
                    && let Some(conn) = self.part(i, "connection")
                {
                    let _ = conn.set_attribute(OWNED, "");
                    self.owned_segs.insert(i, conn);
                }
            }
        }

        fn release(&mut self, keep: bool) {
            let owned_entries: Vec<(usize, Element)> = self.owned.drain().collect();
            for (i, marker) in owned_entries {
                let rot = if keep {
                    if self.body.show && self.body.seg < 0 && self.body.at == i {
                        self.body.rot.x
                    } else if self.marks.get(i).is_some_and(|m| m.show) {
                        self.marks[i].rot.x
                    } else {
                        0.0
                    }
                } else {
                    0.0
                };
                Self::set_turn_el(&marker, rot);
                let _ = marker.remove_attribute(OWNED);
            }
            for (_, conn) in self.owned_segs.drain() {
                let _ = conn.remove_attribute(OWNED);
            }
            self.painting = false;
            self.hook = None;
            self.waits.clear();
            self.busy = false;
            self.neck.n = 0.0;
            self.ep = None;
            let _ = self.g_blobs.remove_attribute("filter");
            self.body.show = false;
            for mk in &mut self.marks {
                mk.show = false;
            }
            for r in &mut self.rings {
                r.show = false;
            }
            self.draw();
        }

        fn begin(&mut self, from: usize, to: usize) -> u64 {
            if !self.painting {
                self.painting = true;
                self.ink = vec![0.0; self.segs.len()];
                self.neck.n = 0.0;
                set_spring(&mut self.sep, 0.0);
                let at_idx = self.at.max(0) as usize;
                let init_rot = self.turn_of(at_idx);
                let shape = if self.mood {
                    mark_points(MarkShape::Needs)
                } else {
                    self.work_shape()
                };
                self.body.reset();
                set_spring(&mut self.body.rot, init_rot);
                self.body.show = true;
                self.body.at = at_idx;
                self.body.shape_as(shape);
                self.body.fill = if self.mood { Fill::Danger } else { Fill::Pink };
                self.body.glyph = if self.mood { Glyph::Bang } else { Glyph::Core };
                tune(&mut self.halo.s, 220.0, 0.5);
                set_spring(&mut self.halo.s, 1.0);
                self.halo.danger = self.mood;
            }
            for i in from..=to {
                if !self.owned.contains_key(&i)
                    && i as isize != self.at
                    && let Some(r) = self.rings.get_mut(i)
                {
                    r.show = true;
                }
            }
            self.own(from, to);
            self.busy = true;
            self.generation += 1;
            self.generation
        }

        fn hand_off(&mut self, from: usize) {
            let pts = self.body.current_pts();
            let gy = self.body.gy();
            let at = self.body.at;
            let oy = self.body.oy;
            let s = self.body.s;
            let q = self.body.q;
            let rot = self.body.rot;
            let fill = self.body.fill;
            let glyph = self.body.glyph;
            let st = self.body.st;
            if let Some(mk) = self.marks.get_mut(from) {
                mk.show = true;
                mk.seg = -1;
                mk.at = at;
                mk.oy = oy;
                mk.s = s;
                mk.q = q;
                mk.rot = rot;
                mk.a = pts;
                mk.b = pts;
                mk.ga = gy;
                mk.gb = gy;
                set_spring(&mut mk.m, 1.0);
                mk.fill = fill;
                mk.glyph = glyph;
                mk.st = st;
                mk.later = None;
            }
        }

        fn harden(&mut self, idx: usize) {
            let done = self.done_shape();
            if let Some(mk) = self.marks.get_mut(idx) {
                mk.morph_to(done, 240.0, 0.6);
                mk.fill = Fill::Olive;
                tune(&mut mk.s, 260.0, 0.45).to = 1.0;
                mk.glyph = Glyph::Check;
            }
        }

        fn halo_out(&mut self) {
            tune(&mut self.halo.s, 420.0, 1.0).to = 0.6;
        }

        fn halo_bloom(&mut self) {
            self.halo.danger = self.body.fill == Fill::Danger;
            set_spring(&mut self.halo.s, 0.6);
            tune(&mut self.halo.s, 200.0, 0.5).to = 1.0;
        }

        fn start_track(&mut self, seg: usize, l0: f64) {
            let to = self.ep.as_ref().map_or(seg, |e| e.to);
            let l1 = self.span_to(seg, to);
            self.body.seg = seg as isize;
            self.body.l0 = l0;
            self.body.l1 = l1;
            tune(&mut self.body.p, EXPRESSIVE.0, EXPRESSIVE.1);
            set_spring(&mut self.body.p, 0.0);
        }

        fn leave_mark(&mut self, i: usize) {
            let done = self.done_shape();
            let glyph = self.done_glyph();
            if let Some(mk) = self.marks.get_mut(i) {
                mk.reset();
                mk.show = true;
                mk.at = i;
                mk.shape_as(done);
                mk.fill = Fill::Olive;
                mk.glyph = glyph;
                set_spring(&mut mk.rot, 0.0);
                set_spring(&mut mk.s, 0.55);
                tune(&mut mk.s, 260.0, 0.45).to = 1.0;
                mk.q.v -= 1.2;
            }
        }

        fn apply_travel_hook(&mut self) -> (f64, bool) {
            let Some(to) = self.ep.as_ref().map(|e| e.to) else {
                return (0.0, false);
            };
            let len = self.body.len_of();
            let span = self.body.l1 - self.body.l0;
            let b_seg = self.body.seg.max(0) as usize;
            let mut start = 0.0;
            let mut leave_indices = Vec::new();
            for i in b_seg..to {
                let seg_len = self.segs.get(i).map_or(1.0, |s| s.len);
                if let Some(ink_slot) = self.ink.get_mut(i) {
                    *ink_slot = clamp((len - start) / seg_len, 0.0, 1.0);
                }
                start += seg_len;
                if len > start - 9.0 {
                    if let Some(r) = self.rings.get_mut(i + 1) {
                        r.show = false;
                    }
                    if i + 1 < to
                        && let Some(ep) = self.ep.as_mut()
                        && ep.passed.insert(i + 1)
                    {
                        leave_indices.push(i + 1);
                    }
                }
            }
            for idx in leave_indices {
                self.leave_mark(idx);
            }
            let landed_now = if let Some(ep) = self.ep.as_mut() {
                if !ep.landed {
                    self.body.st = ((self.body.p.v.abs() * span) / 1900.0).min(0.3);
                } else {
                    self.body.st *= 0.8;
                }
                if !ep.landed && self.body.p.x >= 1.0 {
                    ep.landed = true;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if landed_now {
                self.body.q.v += (self.body.p.v.abs() * span * 0.0055).min(4.2);
                self.halo_bloom();
                let _ = self.g_blobs.remove_attribute("filter");
            }
            (len, self.ep.as_ref().is_some_and(|e| e.landed))
        }

        fn run_hook(&mut self) {
            let Some(kind) = self.hook else { return };
            match kind {
                HookKind::DropletTravel { from, mut snapped } => {
                    let (len, _) = self.apply_travel_hook();
                    let seg_len = self.segs.get(from).map_or(1.0, |s| s.len);
                    self.neck.d = len;
                    self.neck.n = clamp(1.0 - len / (seg_len * 0.6), 0.0, 1.0);
                    if !snapped && self.neck.n < 0.14 && len > 12.0 {
                        snapped = true;
                        self.harden(from);
                        if let Some(mk) = self.marks.get_mut(from) {
                            mk.q.v -= 2.4;
                        }
                        self.body.q.v -= 1.2;
                    }
                    self.hook = Some(HookKind::DropletTravel { from, snapped });
                }
                HookKind::SeedTravel { last_len } => {
                    let (len, landed) = self.apply_travel_hook();
                    let delta = (len - last_len) / (R * self.body.s.x.max(0.35)) * 57.2958;
                    let next_rot = self.body.rot.x + delta;
                    set_spring(&mut self.body.rot, next_rot);
                    if landed && self.body.co.to != 0.0 {
                        tune(&mut self.body.co, 220.0, 0.6).to = 0.0;
                    }
                    self.hook = Some(HookKind::SeedTravel { last_len: len });
                }
                HookKind::DivisionPinch { from } => {
                    let e = clamp(self.sep.x / 36.0, 0.0, 1.0);
                    self.body.l0 = self.sep.x * 0.82;
                    if let Some(mk) = self.marks.get_mut(from) {
                        set_spring(&mut mk.oy, -self.sep.x * 0.18);
                        let st = 0.22 * (PI * e).sin();
                        mk.st = st;
                        self.body.st = st;
                    }
                    let seg_len = self.segs.get(from).map_or(1.0, |s| s.len);
                    if let Some(ink_slot) = self.ink.get_mut(from) {
                        *ink_slot = clamp(self.body.l0 / seg_len, 0.0, 1.0);
                    }
                    if self.sep.x > 30.5 {
                        if let Some(mk) = self.marks.get_mut(from) {
                            mk.q.x = -mk.st * 0.85;
                            mk.st = 0.0;
                        }
                        self.harden(from);
                        let body_fill = self.body.fill;
                        if let Some(mk) = self.marks.get_mut(from) {
                            mk.later = Some((Fill::Olive, Glyph::Check));
                            mk.fill = body_fill;
                            mk.glyph = Glyph::None;
                            tune(&mut mk.oy, 220.0, 0.6).to = 0.0;
                        }
                        self.body.q.x = -self.body.st * 0.85;
                        let span = (self.body.l1 - self.body.l0).max(1e-6);
                        self.body.p.v = (self.sep.v * 0.82) / span;
                        self.body.p.to = 1.0;
                        tune(&mut self.body.s, 140.0, 0.8).to = 1.0;
                        self.hook = Some(HookKind::DivisionTravel { from });
                    }
                }
                HookKind::DivisionTravel { from } => {
                    self.apply_travel_hook();
                    let has_later = self.marks.get(from).is_some_and(|m| m.later.is_some());
                    if has_later {
                        let p0 = self.blob_pos(&self.marks[from]);
                        let p1 = self.blob_pos(&self.body);
                        let thresh = R * (self.marks[from].s.x + self.body.s.x) + 8.0;
                        if (p1.0 - p0.0).hypot(p1.1 - p0.1) > thresh
                            && let Some(mk) = self.marks.get_mut(from)
                            && let Some((fill, glyph)) = mk.later.take()
                        {
                            mk.fill = fill;
                            mk.glyph = glyph;
                        }
                    }
                }
            }
        }

        fn park(&mut self) {
            if self.body.seg < 0 {
                return;
            }
            let Some(to) = self.ep.as_ref().map(|e| e.to) else {
                return;
            };
            self.body.oy.x += self.body.len_of() - self.body.l1;
            self.body.oy.v += self.body.p.v * (self.body.l1 - self.body.l0);
            self.body.seg = -1;
            self.body.at = to;
            self.body.st = 0.0;
            set_spring(&mut self.body.p, 0.0);
            self.hook = None;
            self.neck.n = 0.0;
            set_spring(&mut self.sep, 0.0);
            let _ = self.g_blobs.remove_attribute("filter");
        }

        fn settled(&mut self, g: u64) {
            if g != self.generation {
                return;
            }
            self.busy = false;
            self.reconcile();
            self.wake();
        }

        fn any_spring_moving(&self) -> bool {
            if !at_rest(&self.halo.s) || !at_rest(&self.sep) || !self.body.springs_at_rest() {
                return true;
            }
            self.marks.iter().any(|m| !m.springs_at_rest())
        }

        fn wait(
            &mut self,
            g: u64,
            ms: f64,
            when: Option<WaitWhen>,
            on_done: impl FnOnce(&mut SceneState) + 'static,
        ) {
            let id = self.next_wait_id;
            self.next_wait_id += 1;
            let weak = self.self_weak.clone();
            let timer = timer::after(ms, move || {
                let Some(rc) = weak.upgrade() else { return };
                let mut wake_needed = false;
                if let Ok(mut s) = rc.try_borrow_mut() {
                    if s.destroyed {
                        return;
                    }
                    if let Some(pos) = s.waits.iter().position(|w| w.id == id) {
                        let mut w = s.waits.remove(pos);
                        if w.generation == s.generation
                            && let Some(cb) = w.on_done.take()
                        {
                            cb(&mut s);
                        }
                        wake_needed = true;
                    }
                }
                if wake_needed && let Ok(mut s) = rc.try_borrow_mut() {
                    s.wake();
                }
            });
            self.waits.push(Wait {
                id,
                generation: g,
                _timer: Some(timer),
                when,
                on_done: Some(Box::new(on_done)),
            });
            self.wake();
        }

        fn finish_in_place(&mut self, from: usize, g: u64) {
            self.body.show = false;
            self.halo_out();
            if self.travel == MilestoneTravel::Seed {
                let star = mark_points(MarkShape::Star);
                if let Some(mk) = self.marks.get_mut(from) {
                    mk.morph_to(star, 220.0, 0.55);
                    mk.fill = Fill::Olive;
                    mk.glyph = Glyph::None;
                    let target = ((mk.rot.x + 45.0) / 90.0).ceil() * 90.0;
                    tune(&mut mk.rot, 170.0, 0.5).to = target;
                }
            } else {
                self.harden(from);
                if let Some(mk) = self.marks.get_mut(from) {
                    mk.s.x = mk.s.x.min(0.9);
                }
            }
            self.at = -1;
            self.wait(
                g,
                3000.0,
                Some(Box::new(move |s| {
                    s.marks
                        .get(from)
                        .is_none_or(|mk| at_rest(&mk.m) && at_rest(&mk.s) && at_rest(&mk.rot))
                })),
                move |s| s.settled(g),
            );
        }

        fn start_travel(&mut self, from: usize, g: u64) {
            // 1. Anticipation: gather and squash, about 120 ms.
            tune(&mut self.body.q, 900.0, 1.0).to = 0.13;
            tune(&mut self.body.oy, 900.0, 1.0).to = -3.0;
            tune(&mut self.body.s, 900.0, 1.0).to = 0.95;
            let travel = self.travel;
            self.wait(g, 120.0, None, move |s| {
                if g != s.generation {
                    return;
                }
                tune(&mut s.body.q, 300.0, 0.35).to = 0.0;
                tune(&mut s.body.oy, 260.0, 0.55).to = 0.0;
                tune(&mut s.body.s, 300.0, 0.5).to = 1.0;
                s.hand_off(from);
                match travel {
                    MilestoneTravel::Droplet => s.droplet_after_anticipate(from, g),
                    MilestoneTravel::Seed => s.seed_after_anticipate(from, g),
                    MilestoneTravel::Division => s.division_after_anticipate(from, g),
                }
            });
        }

        fn droplet_after_anticipate(&mut self, from: usize, g: u64) {
            if let Some(mk) = self.marks.get_mut(from) {
                mk.glyph = Glyph::None;
            }
            if self.ep.is_none() {
                return self.finish_in_place(from, g);
            }
            let _ = self
                .g_blobs
                .set_attribute("filter", &format!("url(#{})", self.goo_id));
            if let Some(mk) = self.marks.get_mut(from) {
                tune(&mut mk.s, 300.0, 0.9).to = 0.56;
            }
            self.halo_out();
            self.start_track(from, 0.0);
            self.body.p.to = 1.0;
            self.neck.seg = from;
            self.hook = Some(HookKind::DropletTravel {
                from,
                snapped: false,
            });
            self.wait(
                g,
                3000.0,
                Some(Box::new(|s| {
                    s.ep.as_ref().is_some_and(|e| e.landed)
                        && at_rest(&s.body.p)
                        && at_rest(&s.body.q)
                })),
                move |s| {
                    if g != s.generation {
                        return;
                    }
                    s.park();
                    s.settled(g);
                },
            );
        }

        fn seed_after_anticipate(&mut self, from: usize, g: u64) {
            self.body.show = false;
            if self.ep.is_none() {
                return self.finish_in_place(from, g);
            }
            self.halo_out();
            let star = mark_points(MarkShape::Star);
            if let Some(mk) = self.marks.get_mut(from) {
                mk.morph_to(star, 220.0, 0.55);
                mk.fill = Fill::Olive;
                mk.glyph = Glyph::None;
                let target = ((mk.rot.x + 45.0) / 90.0).ceil() * 90.0;
                tune(&mut mk.rot, 170.0, 0.5).to = target;
                tune(&mut mk.s, 300.0, 0.5);
                mk.s.v += 1.4;
            }
            self.wait(g, 150.0, None, move |s| {
                if g != s.generation {
                    return;
                }
                s.body.show = true;
                s.body.shape_as(mark_points(MarkShape::Pebble));
                s.body.fill = Fill::Pink;
                s.body.glyph = Glyph::Core;
                set_spring(&mut s.body.rot, 0.0);
                set_spring(&mut s.body.q, 0.0);
                set_spring(&mut s.body.oy, 0.0);
                set_spring(&mut s.body.s, 0.0);
                tune(&mut s.body.s, 320.0, 0.7).to = 0.46;
                s.start_track(from, 8.0);
                s.wait(g, 170.0, None, move |s| {
                    if g != s.generation {
                        return;
                    }
                    s.body.p.to = 1.0;
                    tune(&mut s.body.s, 110.0, 0.85).to = 1.0;
                    tune(&mut s.body.co, 200.0, 0.8).to = 5.5;
                    let last_len = s.body.len_of();
                    s.hook = Some(HookKind::SeedTravel { last_len });
                    s.wait(
                        g,
                        3000.0,
                        Some(Box::new(|s| {
                            s.ep.as_ref().is_some_and(|e| e.landed)
                                && at_rest(&s.body.p)
                                && at_rest(&s.body.s)
                                && at_rest(&s.body.q)
                                && at_rest(&s.body.co)
                        })),
                        move |s| {
                            if g != s.generation {
                                return;
                            }
                            s.park();
                            s.settled(g);
                        },
                    );
                });
            });
        }

        fn division_after_anticipate(&mut self, from: usize, g: u64) {
            if self.ep.is_none() {
                if let Some(mk) = self.marks.get_mut(from) {
                    mk.glyph = Glyph::None;
                }
                return self.finish_in_place(from, g);
            }
            let _ = self
                .g_blobs
                .set_attribute("filter", &format!("url(#{})", self.goo_id));
            self.halo_out();
            if let Some(mk) = self.marks.get_mut(from) {
                tune(&mut mk.s, 260.0, 0.9).to = 0.8;
            }
            tune(&mut self.body.s, 260.0, 0.9).to = 0.8;
            set_spring(&mut self.sep, 0.0);
            self.sep.to = 36.0;
            self.start_track(from, 0.0);
            self.hook = Some(HookKind::DivisionPinch { from });
            self.wait(
                g,
                3000.0,
                Some(Box::new(|s| {
                    s.ep.as_ref().is_some_and(|e| e.landed)
                        && at_rest(&s.body.p)
                        && at_rest(&s.body.q)
                        && at_rest(&s.body.s)
                })),
                move |s| {
                    if g != s.generation {
                        return;
                    }
                    if let Some(mk) = s.marks.get_mut(from)
                        && let Some((fill, glyph)) = mk.later.take()
                    {
                        mk.fill = fill;
                        mk.glyph = glyph;
                    }
                    s.park();
                    s.settled(g);
                },
            );
        }

        fn run(&mut self, from: usize, to: Option<usize>) {
            self.park();
            let hi = to.map_or(from, |t| from.max(t));
            let g = self.begin(from, hi);
            self.ep = to.map(|t| Episode {
                to: t,
                landed: false,
                passed: HashSet::new(),
            });
            if let Some(t) = to {
                self.at = t as isize;
            }
            if self.body.fill == Fill::Danger {
                let work = self.work_shape();
                self.body.morph_to(work, 240.0, 0.55);
                self.body.fill = Fill::Pink;
                self.body.glyph = Glyph::Core;
                self.halo.danger = false;
            }
            self.mood = false;
            self.start_travel(from, g);
        }

        fn replay(&mut self) {
            let to = self.at;
            if to < 1 {
                return;
            }
            let to_idx = to as usize;
            if self.states.get(to_idx) != Some(&MilestoneStateKind::Current)
                || self.states.get(to_idx - 1) != Some(&MilestoneStateKind::Complete)
            {
                return;
            }
            let from = to_idx - 1;
            self.at = from as isize;
            self.mood = false;
            let g = self.begin(from, to_idx);
            self.ep = Some(Episode {
                to: to_idx,
                landed: false,
                passed: HashSet::new(),
            });
            self.at = to_idx as isize;
            let done = self.done_shape();
            let done_glyph = self.done_glyph();
            self.body.shape_as(done);
            self.body.fill = Fill::Olive;
            self.body.glyph = done_glyph;
            set_spring(&mut self.halo.s, 0.6);
            self.wait(g, 60.0, None, move |s| {
                if g != s.generation {
                    return;
                }
                let work = s.work_shape();
                s.body.morph_to(work, 240.0, 0.6);
                s.body.fill = Fill::Pink;
                s.body.glyph = Glyph::Core;
                s.halo_bloom();
                s.wait(
                    g,
                    700.0,
                    Some(Box::new(|s| at_rest(&s.body.m) && at_rest(&s.halo.s))),
                    move |s| {
                        if g != s.generation {
                            return;
                        }
                        s.start_travel(from, g);
                    },
                );
            });
        }

        fn recoil(&mut self) {
            self.park();
            let at = self.at.max(0) as usize;
            let g = self.begin(at, at);
            self.mood = true;
            tune(&mut self.body.oy, 380.0, 0.42).v -= 240.0;
            tune(&mut self.body.s, 260.0, 0.5).v -= 2.2;
            tune(&mut self.body.q, 300.0, 0.35).v -= 1.6;
            tune(&mut self.body.rot, 420.0, 0.3).v += 380.0;
            self.body.rot.to = (self.body.rot.x / 120.0).round() * 120.0;
            self.body
                .morph_to(mark_points(MarkShape::Needs), 260.0, 0.5);
            self.body.fill = Fill::Danger;
            self.body.glyph = Glyph::Bang;
            self.halo.danger = true;
            tune(&mut self.halo.s, 300.0, 0.4).v -= 2.5;
            self.wait(
                g,
                3000.0,
                Some(Box::new(|s| {
                    at_rest(&s.body.oy)
                        && at_rest(&s.body.s)
                        && at_rest(&s.body.q)
                        && at_rest(&s.body.rot)
                        && at_rest(&s.body.m)
                })),
                move |s| s.settled(g),
            );
        }

        fn retry(&mut self) {
            self.park();
            let at = self.at.max(0) as usize;
            let g = self.begin(at, at);
            self.mood = false;
            let work = self.work_shape();
            self.body.morph_to(work, 240.0, 0.55);
            if self.travel != MilestoneTravel::Seed {
                let target = (self.body.rot.x / 360.0).round() * 360.0;
                tune(&mut self.body.rot, 220.0, 0.6).to = target;
            }
            self.body.fill = Fill::Pink;
            self.body.glyph = Glyph::Core;
            self.body.q.v += 2.4;
            self.body.s.v += 1.2;
            self.halo_bloom();
            self.wait(
                g,
                3000.0,
                Some(Box::new(|s| {
                    at_rest(&s.body.oy)
                        && at_rest(&s.body.s)
                        && at_rest(&s.body.q)
                        && at_rest(&s.body.rot)
                        && at_rest(&s.body.m)
                })),
                move |s| s.settled(g),
            );
        }

        fn anchor(&mut self) {
            self.generation += 1;
            if self.painting {
                self.release(false);
            }
            self.at = self
                .states
                .iter()
                .position(|s| matches!(s, MilestoneStateKind::Current | MilestoneStateKind::Needs))
                .map_or(-1, |i| i as isize);
            self.mood = self.at >= 0
                && self.states.get(self.at as usize) == Some(&MilestoneStateKind::Needs);
        }

        fn act(&mut self, plan: TravelPlan) {
            if plan == TravelPlan::Anchor {
                return self.anchor();
            }
            if plan == TravelPlan::None {
                return;
            }
            let in_flight = self.ep.as_ref().is_some_and(|e| !e.landed) && self.busy;
            if let TravelPlan::Handoff { from, to } = plan
                && in_flight
            {
                if let Some(ep) = self.ep.as_mut() {
                    ep.to = to;
                    for i in (from + 1)..=to {
                        if !ep.passed.contains(&i)
                            && let Some(r) = self.rings.get_mut(i)
                        {
                            r.show = true;
                        }
                    }
                }
                self.at = to as isize;
                self.own(from, to);
                if self.body.seg >= 0 {
                    let len = self.body.len_of();
                    let v = self.body.p.v * (self.body.l1 - self.body.l0);
                    let new_l1 = self.span_to(self.body.seg as usize, to);
                    self.body.l0 = len;
                    self.body.l1 = new_l1;
                    self.body.p.x = 0.0;
                    self.body.p.v = v / (new_l1 - len).max(1.0);
                }
                return;
            }
            if in_flight {
                return;
            }
            match plan {
                TravelPlan::Handoff { from, to } => self.run(from, Some(to)),
                TravelPlan::Finish { at } => self.run(at, None),
                TravelPlan::Recoil { .. } => self.recoil(),
                TravelPlan::Retry { .. } => self.retry(),
                TravelPlan::None | TravelPlan::Anchor => {}
            }
        }

        fn reconcile(&mut self) {
            if self.at < 0 {
                return;
            }
            let id_refs: Vec<&str> = self.ids.iter().map(String::as_str).collect();
            let plan = plan_travel(&id_refs, &id_refs, &self.states, self.at, self.mood);
            self.act(plan);
        }

        fn sync(&mut self, next: &TravelSync) {
            if self.destroyed {
                return;
            }
            let variant = next.travel != self.travel;
            let same = next.axis == self.axis && next.ids == self.ids;
            let fresh = variant || !same;
            let instant = fresh || !next.allowed || dom::hidden();
            let preview = variant
                && same
                && !self.ids.is_empty()
                && next.lead
                && next.allowed
                && !dom::hidden();
            let before: HashMap<String, MilestoneStateKind> = self
                .ids
                .iter()
                .cloned()
                .zip(self.states.iter().copied())
                .collect();
            let prev_ids = self.ids.clone();
            if instant && self.painting {
                self.generation += 1;
                self.release(false);
            }
            self.ids = next.ids.clone();
            self.states = next.states.clone();
            self.travel = next.travel;
            self.axis = next.axis;
            self.measure();

            let changed: Vec<bool> = self
                .ids
                .iter()
                .enumerate()
                .map(|(i, id)| variant || before.get(id).copied() != Some(self.states[i]))
                .collect();
            let plan = if instant {
                TravelPlan::Anchor
            } else if changed.iter().any(|&c| c) {
                let prev_refs: Vec<&str> = prev_ids.iter().map(String::as_str).collect();
                let id_refs: Vec<&str> = self.ids.iter().map(String::as_str).collect();
                plan_travel(&prev_refs, &id_refs, &self.states, self.at, self.mood)
            } else {
                TravelPlan::None
            };
            let (lo, hi): (isize, isize) = match plan {
                TravelPlan::Handoff { from, to } => (from as isize, to as isize),
                TravelPlan::Finish { at }
                | TravelPlan::Recoil { at }
                | TravelPlan::Retry { at } => (at as isize, at as isize),
                TravelPlan::None | TravelPlan::Anchor => (-1, -1),
            };
            for (i, &c) in changed.iter().enumerate() {
                if c && !self.owned.contains_key(&i) && ((i as isize) < lo || (i as isize) > hi) {
                    self.set_turn(i, 0.0);
                }
            }
            self.act(plan);
            if preview {
                self.replay();
            }
            self.draw();
            self.wake();
        }

        fn frame(&mut self, elapsed_ms: f64) -> bool {
            if self.destroyed || !self.painting {
                self.prev_elapsed = None;
                return false;
            }
            let dt = match self.prev_elapsed {
                None => 0.0,
                Some(prev) => ((elapsed_ms - prev).max(0.0)) / 1000.0,
            };
            self.prev_elapsed = Some(elapsed_ms);

            if !at_rest(&self.halo.s) {
                self.halo.s.step(dt);
            }
            if !at_rest(&self.sep) {
                self.sep.step(dt);
            }
            self.body.step_springs(dt);
            for mk in &mut self.marks {
                mk.step_springs(dt);
            }
            self.run_hook();
            self.draw();

            let mut due_callbacks = Vec::new();
            let mut keep = Vec::with_capacity(self.waits.len());
            let waits = std::mem::take(&mut self.waits);
            for mut w in waits {
                let is_due = w.generation != self.generation
                    || w.when.as_ref().is_some_and(|cond| cond(self));
                if is_due {
                    if w.generation == self.generation
                        && let Some(cb) = w.on_done.take()
                    {
                        due_callbacks.push(cb);
                    }
                    // Dropping w cancels its Timer automatically.
                } else {
                    keep.push(w);
                }
            }
            self.waits = keep;
            for cb in due_callbacks {
                cb(self);
            }

            let active = !self.waits.is_empty() || self.hook.is_some() || self.any_spring_moving();
            if !active && !self.busy && self.painting {
                self.release(true);
            }
            if !active {
                self.prev_elapsed = None;
            }
            active
        }

        fn wake(&mut self) {
            if self.destroyed || !self.painting || self.ticker.is_some() || dom::hidden() {
                return;
            }
            self.prev_elapsed = Some(0.0);
            let weak = self.self_weak.clone();
            self.ticker = Some(frame::repeat(move |elapsed| {
                let Some(rc) = weak.upgrade() else { return };
                let mut stop = false;
                if let Ok(mut s) = rc.try_borrow_mut() {
                    stop = !s.frame(elapsed);
                }
                if stop && let Ok(mut s) = rc.try_borrow_mut() {
                    s.ticker = None;
                }
            }));
        }

        fn destroy(&mut self) {
            self.destroyed = true;
            self.generation += 1;
            self.ticker = None;
            if self.painting {
                self.release(false);
            }
            self.waits.clear();
            self.svg.set_inner_html("");
        }
    }

    struct SceneGuard {
        state: Rc<RefCell<SceneState>>,
        _resize: Option<Resizes>,
    }

    impl Drop for SceneGuard {
        fn drop(&mut self) {
            if let Ok(mut s) = self.state.try_borrow_mut() {
                s.destroy();
            }
        }
    }

    pub(super) fn use_travel_scene(
        goo_id: String,
        sync_data: TravelSync,
    ) -> (Callback<MountedEvent>, Callback<MountedEvent>) {
        let mut host = use_signal(|| None::<HtmlElement>);
        let mut layer = use_signal(|| None::<SvgElement>);
        let mut guard = use_hook(|| CopyValue::new(None::<SceneGuard>));
        let mut latest = use_hook(|| CopyValue::new(sync_data.clone()));
        latest.set(sync_data.clone());

        use_effect(move || {
            let (Some(h), Some(l)) = (host(), layer()) else {
                guard.set(None);
                return;
            };
            guard.set(None);
            let Some(state) = SceneState::new(h.clone(), l, goo_id.clone()) else {
                return;
            };
            let weak = Rc::downgrade(&state);
            let resize = Resizes::new(move |_| {
                if let Some(rc) = weak.upgrade()
                    && let Ok(mut s) = rc.try_borrow_mut()
                {
                    s.measure_if_painting();
                }
            });
            if let Some(r) = resize.as_ref() {
                r.observe(&h);
            }
            state.borrow_mut().sync(&latest.peek());
            guard.set(Some(SceneGuard {
                state,
                _resize: resize,
            }));
        });

        use_effect(use_reactive(&sync_data, move |next| {
            if let Some(g) = guard.peek().as_ref()
                && let Ok(mut s) = g.state.try_borrow_mut()
            {
                s.sync(&next);
            }
        }));

        let on_host_mount = use_callback(move |event: MountedEvent| {
            let el = event
                .data()
                .downcast::<Element>()
                .map(|e| e.clone().unchecked_into::<HtmlElement>());
            host.set(el);
        });
        let on_layer_mount = use_callback(move |event: MountedEvent| {
            let el = event
                .data()
                .downcast::<Element>()
                .and_then(|e| e.clone().dyn_into::<SvgElement>().ok());
            layer.set(el);
        });
        (on_host_mount, on_layer_mount)
    }
}
