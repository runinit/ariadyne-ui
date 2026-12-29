//! A paper dial, aligned reel or compact readout for choosing one direction with pointer, wheel
//! or keyboard.
//!
//! Wheel gestures own only this bounded rotary region via a non-passive listener and release
//! native page scrolling before the first option and after the last option.

use super::{
    Button, ButtonType, ButtonVariant, Icon, IconSize, icons, reference_gallery::gallery_index,
};
use crate::{
    attributes::merge,
    motion::{
        BROWSER, MorphCategory, browser::dom, use_behaviour, use_morph, use_motion_visibility,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use web_sys::{FocusOptions, HtmlElement, WheelEvent};

static NEXT_WHEEL_ID: AtomicUsize = AtomicUsize::new(1);

const ARC_SLOTS: &[isize] = &[-2, -1, 0, 1, 2];
const COMPACT_SLOTS: &[isize] = &[0];

/// One selectable entry shown by an [`OptionWheel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionWheelItem {
    /// Stable identifier for this option.
    pub id: String,
    /// Primary text shown in the wheel slot.
    pub label: String,
    /// Supporting text shown in the footer status region when selected.
    pub description: Option<String>,
}

/// Side of the stage occupied by the dial and marker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OptionWheelSide {
    /// Dial on the left, labels extend to the right.
    #[default]
    Left,
    /// Dial on the right, labels extend to the left.
    Right,
}

impl OptionWheelSide {
    fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Layout arrangement for the same [`OptionWheel`] selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OptionWheelPresentation {
    /// Five projected slots around a rotary dial.
    #[default]
    Arc,
    /// Five vertically aligned slots on a ruled reel.
    Reel,
    /// Single active readout flanked by navigation controls.
    Compact,
}

impl OptionWheelPresentation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Arc => "arc",
            Self::Reel => "reel",
            Self::Compact => "compact",
        }
    }
}

#[derive(Clone, Copy, Default)]
struct WheelGesture {
    amount: f64,
    last: f64,
    direction: f64,
    event_time: f64,
}

fn attr_text(attributes: &[Attribute], name: &str) -> Option<String> {
    attributes.iter().rev().find_map(|attr| {
        if attr.name != name {
            return None;
        }
        match &attr.value {
            AttributeValue::Text(t) => Some(t.clone()),
            _ => None,
        }
    })
}

#[component]
fn WheelSlot(
    id: String,
    distance: isize,
    side: OptionWheelSide,
    selected: bool,
    posinset: usize,
    setsize: usize,
    item_id: String,
    label: String,
    on_select: EventHandler<MouseEvent>,
) -> Element {
    let morph = use_morph(MorphCategory::Buttons);
    let bend = distance.abs() * distance.abs() * 5;
    let tilt = (if side == OptionWheelSide::Left { -1 } else { 1 }) * distance * 3;
    let style_value =
        format!("--wheel-distance:{distance};--wheel-bend:{bend}px;--wheel-tilt:{tilt}deg");
    rsx! {
        div {
            id,
            role: "option",
            aria_selected: if selected { "true" } else { "false" },
            aria_posinset: "{posinset}",
            aria_setsize: "{setsize}",
            "data-distance": "{distance}",
            "data-stable-hit": "",
            "data-r": "18",
            "data-morph": if selected { "fill" } else { "none" },
            class: "v-option-wheel__option",
            style: style_value,
            onmounted: morph,
            onclick: move |event| on_select.call(event),
            span {
                key: "{item_id}",
                class: "v-option-wheel__label",
                "{label}"
            }
        }
    }
}

/// Rotary dial, aligned reel or compact readout for choosing one option from a list.
#[component]
pub fn OptionWheel(
    /// Options rendered inside the wheel.
    items: ReadSignal<Vec<OptionWheelItem>>,
    /// Initial selected index when uncontrolled.
    #[props(default)]
    default_index: isize,
    /// Controlled selected index. Wrapped into range when valid, or `-1` when empty.
    #[props(default)]
    selected_index: ReadSignal<Option<isize>>,
    /// Called when the user selects a different option.
    #[props(default)]
    on_selection_change: Option<Callback<usize>>,
    /// Side holding the dial and indicator marker.
    #[props(default)]
    side: OptionWheelSide,
    /// Visual arrangement of the wheel.
    #[props(default)]
    presentation: OptionWheelPresentation,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| {
        format!(
            "cojeev-wheel-{}",
            NEXT_WHEEL_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let (watch_vis, stage_vis) = use_motion_visibility();
    let mut local = use_signal(move || default_index);
    let mut stage_el = use_signal(|| None::<HtmlElement>);

    let list = items.read();
    let count = list.len();
    let controlled = selected_index();
    let selected = gallery_index(controlled.unwrap_or_else(&*local) as f64, count);

    let live_state = use_hook(|| Rc::new(Cell::new((selected, count))));
    live_state.set((selected, count));

    let select = use_callback(move |index: isize| {
        let len = items.peek().len();
        let current = gallery_index(
            selected_index.peek().unwrap_or_else(|| *local.peek()) as f64,
            len,
        );
        let next = gallery_index(index as f64, len);
        if next < 0 || next == current {
            return;
        }
        if selected_index.peek().is_none() {
            local.set(next);
        }
        if let Some(callback) = on_selection_change {
            callback.call(next as usize);
        }
    });

    let watch_stage = use_behaviour(move |node| {
        stage_el.set(Some(node.clone()));
        if !BROWSER {
            return None;
        }
        let gesture = Cell::new(WheelGesture::default());
        let state = live_state.clone();
        let node_for_wheel = node.clone();
        let listener = dom::listen_active(&node, "wheel", move |event: WheelEvent| {
            let (current_selected, len) = state.get();
            let dy = event.delta_y();
            let dx = event.delta_x();
            if event.default_prevented()
                || event.ctrl_key()
                || dx.abs() >= dy.abs()
                || dy == 0.0
                || len < 2
            {
                return;
            }
            let direction = if dy > 0.0 { 1isize } else { -1isize };
            let target = current_selected + direction;
            if target < 0 || target >= len as isize {
                return;
            }
            event.prevent_default();
            let now = dom::now();
            let mut g = gesture.get();
            if g.direction != direction as f64 || now - g.event_time > 180.0 {
                g.amount = 0.0;
                g.last = 0.0;
            }
            g.direction = direction as f64;
            g.event_time = now;
            if now - g.last < 100.0 {
                gesture.set(g);
                return;
            }
            let mode_scale = match event.delta_mode() {
                1 => 16.0,
                2 => f64::from(node_for_wheel.client_height()),
                _ => 1.0,
            };
            g.amount += dy.abs() * mode_scale;
            if g.amount >= 40.0 {
                g.amount = 0.0;
                g.last = now;
                gesture.set(g);
                select.call(target);
            } else {
                gesture.set(g);
            }
        });
        Some(listener)
    });

    let listbox_label =
        attr_text(&attributes, "aria-label").unwrap_or_else(|| "Choose an option".to_string());
    let motion_active = stage_vis().enabled && stage_vis().in_view;

    let base = attributes!(div {
        class: "v-option-wheel",
        "data-slot": "option-wheel",
        "data-motion": if motion_active { "on" } else { "off" },
        "data-side": side.as_str(),
        "data-presentation": presentation.as_str(),
        "data-selected-index": "{selected}",
        onmounted: watch_vis,
    });

    let count_label = if count > 0 {
        format!("{:02} ", selected + 1)
    } else {
        "00 ".to_string()
    };
    let total_label = format!("/ {:02}", count);
    let activedescendant = (selected >= 0).then(|| format!("{id}-{selected}"));
    let slots = if presentation == OptionWheelPresentation::Compact {
        COMPACT_SLOTS
    } else {
        ARC_SLOTS
    };
    let visible_slots: Vec<(isize, usize, OptionWheelItem)> = slots
        .iter()
        .filter_map(|&d| {
            let index = usize::try_from(selected + d).ok()?;
            let item = list.get(index)?;
            Some((d, index, item.clone()))
        })
        .collect();
    let status_text = usize::try_from(selected)
        .ok()
        .and_then(|i| list.get(i))
        .map(|item| item.description.as_deref().unwrap_or(&item.label))
        .unwrap_or("No selection");
    let nav_disabled = count < 2;

    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-option-wheel__heading", aria_hidden: "true",
                span { "Find your direction" }
                span {
                    "{count_label}"
                    i { "{total_label}" }
                }
            }
            div {
                role: "listbox",
                aria_label: "{listbox_label}",
                aria_activedescendant: activedescendant,
                tabindex: if count > 0 { "0" } else { "-1" },
                class: "v-option-wheel__stage",
                onmounted: watch_stage,
                onkeydown: move |event: KeyboardEvent| {
                    let len = items.peek().len();
                    let current = gallery_index(
                        selected_index.peek().unwrap_or_else(|| *local.peek()) as f64,
                        len,
                    );
                    let next = match event.key() {
                        Key::ArrowDown | Key::ArrowRight => current + 1,
                        Key::ArrowUp | Key::ArrowLeft => current - 1,
                        Key::Home => 0,
                        Key::End => len.saturating_sub(1) as isize,
                        _ => return,
                    };
                    event.prevent_default();
                    select.call(next);
                },
                div { aria_hidden: "true", class: "v-option-wheel__dial",
                    span {}
                    i {}
                    i {}
                    i {}
                }
                span { aria_hidden: "true", class: "v-option-wheel__marker",
                    Icon {
                        icon: if side == OptionWheelSide::Right {
                            icons::ARROW_LEFT
                        } else {
                            icons::ARROW_RIGHT
                        },
                        size: IconSize::Sm,
                    }
                }
                for (d , index , item) in visible_slots {
                    WheelSlot {
                        key: "{d}",
                        id: format!("{id}-{index}"),
                        distance: d,
                        side,
                        selected: index as isize == selected,
                        posinset: index + 1,
                        setsize: count,
                        item_id: item.id,
                        label: item.label,
                        on_select: move |_| {
                            select.call(index as isize);
                            if BROWSER
                                && let Some(el) = stage_el.peek().as_ref()
                            {
                                let options = FocusOptions::new();
                                options.set_prevent_scroll(true);
                                let _ = el.focus_with_options(&options);
                            }
                        },
                    }
                }
                if count == 0 {
                    p { "No options available." }
                }
            }
            div { class: "v-option-wheel__footer",
                Button {
                    variant: ButtonVariant::Outline,
                    r#type: ButtonType::Button,
                    disabled: nav_disabled,
                    class: "v-option-wheel__control",
                    "data-stable-hit": "",
                    aria_label: "Previous option",
                    onclick: move |_| {
                        let len = items.peek().len();
                        let current = gallery_index(
                            selected_index.peek().unwrap_or_else(|| *local.peek()) as f64,
                            len,
                        );
                        select.call(current - 1);
                    },
                    Icon { icon: icons::ARROW_UP, size: IconSize::Sm }
                }
                p { role: "status", "{status_text}" }
                Button {
                    variant: ButtonVariant::Secondary,
                    r#type: ButtonType::Button,
                    disabled: nav_disabled,
                    class: "v-option-wheel__control",
                    "data-stable-hit": "",
                    aria_label: "Next option",
                    onclick: move |_| {
                        let len = items.peek().len();
                        let current = gallery_index(
                            selected_index.peek().unwrap_or_else(|| *local.peek()) as f64,
                            len,
                        );
                        select.call(current + 1);
                    },
                    Icon { icon: icons::ARROW_DOWN, size: IconSize::Sm }
                }
            }
        }
    }
}
