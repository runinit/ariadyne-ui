//! Interactive studio that gathers floating shapes into six reusable compositions.
//!
//! Exports [`OrganismAssembly`] (plus [`OrganismAssemblyCompositionProps`] for configuring the
//! inner [`OrganismComposition`] without overriding `kind`, `assembled`, or `on_settled_change`).
//!
//! Reuses [`OrganismComposition`], [`Button`], [`Icon`], [`IconButton`],
//! `assembly_part::ORGANISM_CHOICES`, `use_choreography`, `use_flow_group`, and
//! `use_motion_visibility`.

use super::{
    Button, ButtonSize, ButtonVariant, Icon, IconButton, IconButtonSize, IconButtonVariant,
    OrganismAction, OrganismComposition, OrganismItem, OrganismKind, OrganismParticipant,
    OrganismState,
    assembly_part::{ORGANISM_CHOICES, OrganismKind as GeometryKind},
    icons,
};
use crate::{
    attributes::merge,
    motion::{
        BROWSER, FlowOptions, browser::timer, use_choreography, use_flow_group,
        use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const AUTO_ASSEMBLE_DELAY_MS: f64 = 550.0;
const REPLAY_ASSEMBLE_DELAY_MS: f64 = 1550.0;
const DEFAULT_PARTICLE_COUNT: usize = 144;

/// Configuration forwarded from [`OrganismAssembly`] to its inner [`OrganismComposition`].
///
/// Mirrors upstream `Omit<OrganismCompositionProps, "kind" | "assembled" | "onSettledChange">`.
#[derive(Clone, Default, PartialEq)]
pub struct OrganismAssemblyCompositionProps {
    /// Decorative particle seed count. Defaults to `144` when omitted.
    pub particle_count: Option<usize>,
    /// Optional title override.
    pub name: Option<String>,
    /// Optional description override.
    pub description: Option<String>,
    /// Fallback initials for the profile avatar.
    pub initials: Option<String>,
    /// Up to four task or dock items.
    pub items: Option<Vec<OrganismItem>>,
    /// Local focus session length, clamped to `1..=86400` seconds.
    pub duration_seconds: Option<f64>,
    /// Date label shown on [`OrganismKind::Invite`].
    pub invite_date: Option<String>,
    /// Time label shown on [`OrganismKind::Invite`].
    pub invite_time: Option<String>,
    /// Location label shown on [`OrganismKind::Invite`].
    pub invite_location: Option<String>,
    /// Up to four participants shown on [`OrganismKind::Invite`].
    pub participants: Option<Vec<OrganismParticipant>>,
    /// Controlled composition state.
    pub state: Option<ReadSignal<Option<OrganismState>>>,
    /// Initial state when uncontrolled.
    pub default_state: Option<OrganismState>,
    /// Called whenever local state changes.
    pub on_state_change: Option<EventHandler<OrganismState>>,
    /// Called for every user or timer action.
    pub on_action: Option<EventHandler<OrganismAction>>,
    /// Extra attributes forwarded onto the inner composition `section`.
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StudioChoice {
    value: OrganismKind,
    label: &'static str,
}

const fn to_public_kind(kind: GeometryKind) -> OrganismKind {
    match kind {
        GeometryKind::Profile => OrganismKind::Profile,
        GeometryKind::SidePanel => OrganismKind::SidePanel,
        GeometryKind::Dock => OrganismKind::Dock,
        GeometryKind::Chat => OrganismKind::Chat,
        GeometryKind::Focus => OrganismKind::Focus,
        GeometryKind::Invite => OrganismKind::Invite,
        GeometryKind::Dashboard => OrganismKind::Dashboard,
    }
}

/// Normalizes the chooser selection so historical `dashboard` highlights `side-panel`.
fn choice_kind_for(kind: OrganismKind) -> OrganismKind {
    if kind == OrganismKind::Dashboard {
        OrganismKind::SidePanel
    } else {
        kind
    }
}

/// Filters `ORGANISM_CHOICES` to an optional curated subset while preserving studio order.
fn filter_choices(compositions: Option<&[OrganismKind]>) -> Vec<StudioChoice> {
    let subset = compositions.filter(|list| !list.is_empty());
    ORGANISM_CHOICES
        .iter()
        .map(|choice| StudioChoice {
            value: to_public_kind(choice.value),
            label: choice.label,
        })
        .filter(|choice| subset.is_none_or(|list| list.contains(&choice.value)))
        .collect()
}

fn choice_title(choice_kind: OrganismKind) -> &'static str {
    ORGANISM_CHOICES
        .iter()
        .find(|choice| to_public_kind(choice.value) == choice_kind)
        .map_or("Panel", |choice| choice.label)
}

/// Computes the target choice index for roving keyboard navigation across the chooser.
fn next_choice_index(key: &str, current: Option<usize>, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match key {
        "ArrowRight" | "ArrowDown" => Some(current.map_or(0, |index| (index + 1) % count)),
        "ArrowLeft" | "ArrowUp" => {
            Some(current.map_or(count - 1, |index| (index + count - 1) % count))
        }
        "Home" => Some(0),
        "End" => Some(count - 1),
        _ => None,
    }
}

/// Resolves the root `data-phase` value for the studio.
fn assembly_phase(quiet: bool, assembled: bool, settled: bool) -> &'static str {
    if quiet || (assembled && settled) {
        "usable"
    } else if assembled {
        "assembling"
    } else {
        "scattered"
    }
}

/// Builds the screen-reader status announcement matching the current studio phase.
fn assembly_status_text(quiet: bool, assembled: bool, settled: bool, title: &str) -> String {
    if quiet || (assembled && settled) {
        format!("{title} ready")
    } else if assembled {
        format!("Assembling {}", title.to_lowercase())
    } else {
        "Ready to assemble".to_owned()
    }
}

#[derive(Default)]
struct PendingTimerState {
    next_token: u64,
    auto_token: Option<u64>,
    active: Option<(u64, timer::Timer)>,
}

#[derive(Clone)]
struct TimerSlot(Rc<RefCell<PendingTimerState>>);

impl TimerSlot {
    fn new() -> Self {
        Self(Rc::new(RefCell::new(PendingTimerState::default())))
    }

    fn clear(&self) {
        let mut state = self.0.borrow_mut();
        state.auto_token = None;
        state.active.take();
    }

    fn cancel_auto(&self) {
        let mut state = self.0.borrow_mut();
        if let Some(auto_token) = state.auto_token
            && state.active.as_ref().is_some_and(|(t, _)| *t == auto_token)
        {
            state.active.take();
            state.auto_token = None;
        }
    }

    fn has_pending(&self) -> bool {
        self.0.borrow().active.is_some()
    }

    fn schedule(&self, delay_ms: f64, is_auto: bool, on_fire: Callback<u64>) {
        if !BROWSER {
            return;
        }
        let token = {
            let mut state = self.0.borrow_mut();
            state.active.take();
            state.next_token = state.next_token.wrapping_add(1).max(1);
            let token = state.next_token;
            state.auto_token = is_auto.then_some(token);
            token
        };
        let handle = timer::after(delay_ms, move || on_fire.call(token));
        let mut state = self.0.borrow_mut();
        if state.next_token == token {
            state.active = Some((token, handle));
        }
    }

    /// Consumes the matching pending timer and reports `(matched, was_auto)`.
    fn finish(&self, token: u64) -> (bool, bool) {
        let mut state = self.0.borrow_mut();
        if state.active.as_ref().is_some_and(|(t, _)| *t == token) {
            let was_auto = state.auto_token == Some(token);
            state.active.take();
            if was_auto {
                state.auto_token = None;
            }
            (true, was_auto)
        } else {
            (false, false)
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn focus_choice_button(container: Option<HtmlElement>, index: usize) {
    let Some(container) = container else {
        return;
    };
    let Ok(buttons) = container.query_selector_all("button") else {
        return;
    };
    let Ok(idx) = u32::try_from(index) else {
        return;
    };
    if let Some(node) = buttons.item(idx)
        && let Ok(button) = node.dyn_into::<HtmlElement>()
    {
        let _ = button.focus();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_choice_button(_container: Option<HtmlElement>, _index: usize) {}

/// A specimen studio whose moving parts are the native components usable after arrival.
#[component]
pub fn OrganismAssembly(
    /// Controlled composition kind.
    value: ReadSignal<Option<OrganismKind>>,
    /// Initial composition kind when uncontrolled.
    #[props(default)]
    default_value: OrganismKind,
    /// Called whenever a visitor chooses a composition.
    #[props(default)]
    on_value_change: Callback<OrganismKind>,
    /// Starts assembled instead of scattered when `true`.
    #[props(default)]
    default_assembled: bool,
    /// Gather once when the measured studio first becomes visible. User choices take priority.
    #[props(default)]
    auto_assemble: bool,
    /// Optional curated subset of compositions; defaults to all six studio choices.
    compositions: Option<Vec<OrganismKind>>,
    /// Extra configuration forwarded to the inner [`OrganismComposition`].
    composition_props: Option<OrganismAssemblyCompositionProps>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (current_kind, set_kind) = use_controlled(value, default_value, on_value_change);
    let current_kind = current_kind();
    let choice_kind = choice_kind_for(current_kind);
    let choices = filter_choices(compositions.as_deref());
    let title = choice_title(choice_kind);

    let mut assembled = use_signal(|| default_assembled);
    let mut settled = use_signal(|| default_assembled);
    let mut auto_started = use_hook(|| CopyValue::new(false));
    let timer_slot = use_hook(TimerSlot::new);
    let comp_id = use_hook(|| {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        format!("organism-assembly-{id}")
    });

    let timing = use_choreography();
    let quiet = timing().quiet;
    let (vis_mount, stage) = use_motion_visibility();
    let stage_state = stage();
    let flow_mount = use_flow_group(FlowOptions {
        kind: None,
        items: Some("[data-assembly-choice]"),
        active: Some(r#"[aria-pressed="true"]"#),
    });
    let mut choices_el = use_signal(|| None::<HtmlElement>);

    let timer_for_drop = timer_slot.clone();
    use_drop(move || {
        timer_for_drop.clear();
    });

    let timer_for_fire = timer_slot.clone();
    let on_timer_fire = use_callback(move |token: u64| {
        let (matched, was_auto) = timer_for_fire.finish(token);
        if matched {
            if was_auto {
                auto_started.set(true);
            }
            assembled.set(true);
        }
    });

    // Clear any pending scatter/auto timer immediately when motion switches to quiet.
    let timer_for_quiet = timer_slot.clone();
    use_effect(use_reactive((&quiet,), move |(is_quiet,)| {
        if is_quiet && timer_for_quiet.has_pending() {
            timer_for_quiet.clear();
            assembled.set(true);
        }
    }));

    // Visibility-owned auto-assemble timer; never cancels a visitor-triggered replay timer.
    let timer_for_auto = timer_slot.clone();
    use_effect(use_reactive(
        (
            &auto_assemble,
            &stage_state.in_view,
            &stage_state.enabled,
            &quiet,
        ),
        move |(should_auto, in_view, enabled, is_quiet)| {
            timer_for_auto.cancel_auto();
            if !should_auto || *auto_started.peek() || !in_view || !enabled || is_quiet {
                return;
            }
            timer_for_auto.schedule(AUTO_ASSEMBLE_DELAY_MS, true, on_timer_fire);
        },
    ));

    let timer_for_choose = timer_slot.clone();
    let choose = use_callback(move |next: OrganismKind| {
        auto_started.set(true);
        timer_for_choose.clear();
        set_kind.call(next);
        assembled.set(true);
    });

    let timer_for_replay = timer_slot.clone();
    let replay = use_callback(move |()| {
        auto_started.set(true);
        timer_for_replay.clear();
        assembled.set(false);
        timer_for_replay.schedule(REPLAY_ASSEMBLE_DELAY_MS, false, on_timer_fire);
    });

    let timer_for_toggle = timer_slot.clone();
    let toggle_assembled = use_callback(move |()| {
        auto_started.set(true);
        timer_for_toggle.clear();
        let next = !*assembled.peek();
        assembled.set(next);
    });

    let on_settled_change = use_callback(move |next: bool| {
        if *settled.peek() != next {
            settled.set(next);
        }
    });

    let choices_mount = use_callback(move |event: MountedEvent| {
        flow_mount.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        if BROWSER {
            let element = event
                .data()
                .downcast::<web_sys::Element>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            choices_el.set(element);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&event, &mut choices_el);
        }
    });

    let choice_values: Vec<OrganismKind> = choices.iter().map(|choice| choice.value).collect();
    let on_choices_keydown = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let current = choice_values.iter().position(|item| *item == choice_kind);
        let Some(next_index) = next_choice_index(&key, current, choice_values.len()) else {
            return;
        };
        event.prevent_default();
        choose.call(choice_values[next_index]);
        focus_choice_button(choices_el.peek().clone(), next_index);
    };

    let is_assembled = assembled();
    let is_settled = settled();
    let phase = assembly_phase(quiet, is_assembled, is_settled);
    let status_text = assembly_status_text(quiet, is_assembled, is_settled, title);

    let comp = composition_props.unwrap_or_default();
    let comp_attrs = merge(vec![
        comp.attributes,
        attributes!(section {
            id: comp_id.clone(),
        }),
    ]);
    let particle_count = comp.particle_count.unwrap_or(DEFAULT_PARTICLE_COUNT);
    let initials = comp.initials.unwrap_or_else(|| "AR".to_owned());
    let duration_seconds = comp.duration_seconds.unwrap_or(1500.0);
    let invite_date = comp
        .invite_date
        .unwrap_or_else(|| "Friday, 18 September".to_owned());
    let invite_time = comp.invite_time.unwrap_or_else(|| "15:00–16:00".to_owned());
    let invite_location = comp
        .invite_location
        .unwrap_or_else(|| "The studio · online".to_owned());
    let comp_state_fallback: ReadSignal<Option<OrganismState>> =
        use_signal(|| None::<OrganismState>).into();
    let comp_state = comp.state.unwrap_or(comp_state_fallback);

    let base = attributes!(div {
        class: "v-organism-assembly",
        "data-slot": "organism-assembly",
        "data-phase": phase,
        onmounted: vis_mount,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-organism-assembly__toolbar",
                div {
                    class: "v-organism-assembly__choices v-seg -pink",
                    role: "group",
                    "aria-label": "Choose a composition",
                    onmounted: choices_mount,
                    onkeydown: on_choices_keydown,
                    for choice in choices {
                        {
                            let selected = choice_kind == choice.value;
                            let target_kind = choice.value;
                            rsx! {
                                Button {
                                    key: "{target_kind.as_str()}",
                                    "data-assembly-choice": target_kind.as_str(),
                                    variant: if selected {
                                        ButtonVariant::Accent
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    size: ButtonSize::Sm,
                                    "aria-pressed": if selected { "true" } else { "false" },
                                    "aria-controls": comp_id.clone(),
                                    onclick: move |_| choose.call(target_kind),
                                    "{choice.label}"
                                }
                            }
                        }
                    }
                }
                IconButton {
                    size: IconButtonSize::Sm,
                    variant: IconButtonVariant::Cream,
                    "aria-label": "Replay assembly",
                    disabled: quiet,
                    onclick: move |_| replay.call(()),
                    Icon { icon: icons::REFRESH_CW }
                }
            }

            OrganismComposition {
                kind: current_kind,
                assembled: is_assembled,
                particle_count,
                name: comp.name,
                description: comp.description,
                initials,
                items: comp.items,
                duration_seconds,
                invite_date,
                invite_time,
                invite_location,
                participants: comp.participants,
                state: comp_state,
                default_state: comp.default_state,
                on_state_change: comp.on_state_change,
                on_action: comp.on_action,
                on_settled_change,
                attributes: comp_attrs,
            }

            div { class: "v-organism-assembly__transport",
                Button {
                    size: ButtonSize::Sm,
                    variant: if is_assembled {
                        ButtonVariant::Ghost
                    } else {
                        ButtonVariant::Accent
                    },
                    disabled: quiet,
                    onclick: move |_| toggle_assembled.call(()),
                    Icon {
                        icon: if is_assembled {
                            icons::LAYOUT_GRID
                        } else {
                            icons::ARROW_RIGHT
                        },
                    }
                    {if is_assembled { "Scatter" } else { "Assemble" }}
                }
            }

            span { class: "sr-only", role: "status", "{status_text}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_choices_in_canonical_studio_order() {
        let all = filter_choices(None);
        assert_eq!(
            all.iter().map(|c| c.label).collect::<Vec<_>>(),
            vec!["Profile", "Panel", "Dock", "Chat", "Focus", "Invite"]
        );

        let empty = filter_choices(Some(&[]));
        assert_eq!(empty.len(), 6);

        let subset = filter_choices(Some(&[OrganismKind::Invite, OrganismKind::Chat]));
        assert_eq!(
            subset.iter().map(|c| c.value).collect::<Vec<_>>(),
            vec![OrganismKind::Chat, OrganismKind::Invite]
        );
    }

    #[test]
    fn dashboard_maps_to_side_panel_choice() {
        assert_eq!(
            choice_kind_for(OrganismKind::Dashboard),
            OrganismKind::SidePanel
        );
        assert_eq!(choice_kind_for(OrganismKind::Focus), OrganismKind::Focus);
        assert_eq!(choice_title(OrganismKind::SidePanel), "Panel");
        assert_eq!(choice_title(OrganismKind::Invite), "Invite");
    }

    #[test]
    fn keyboard_navigation_wraps_and_respects_home_end() {
        assert_eq!(next_choice_index("ArrowRight", Some(5), 6), Some(0));
        assert_eq!(next_choice_index("ArrowDown", Some(1), 6), Some(2));
        assert_eq!(next_choice_index("ArrowLeft", Some(0), 6), Some(5));
        assert_eq!(next_choice_index("ArrowUp", Some(2), 6), Some(1));
        assert_eq!(next_choice_index("Home", Some(4), 6), Some(0));
        assert_eq!(next_choice_index("End", Some(1), 6), Some(5));
        assert_eq!(next_choice_index("ArrowRight", None, 6), Some(0));
        assert_eq!(next_choice_index("ArrowLeft", None, 6), Some(5));
        assert_eq!(next_choice_index("Enter", Some(2), 6), None);
        assert_eq!(next_choice_index("ArrowRight", Some(0), 0), None);
    }

    #[test]
    fn phase_and_status_text_match_upstream_states() {
        assert_eq!(assembly_phase(false, false, false), "scattered");
        assert_eq!(assembly_phase(false, true, false), "assembling");
        assert_eq!(assembly_phase(false, true, true), "usable");
        assert_eq!(assembly_phase(true, false, false), "usable");

        assert_eq!(
            assembly_status_text(false, false, false, "Profile"),
            "Ready to assemble"
        );
        assert_eq!(
            assembly_status_text(false, true, false, "Profile"),
            "Assembling profile"
        );
        assert_eq!(
            assembly_status_text(false, true, true, "Profile"),
            "Profile ready"
        );
        assert_eq!(
            assembly_status_text(true, false, false, "Panel"),
            "Panel ready"
        );
    }
}
