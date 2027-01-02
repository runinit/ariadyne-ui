//! The pulse of a control that is not part of a group.

use super::{
    dom::{self, ElementExt, Listener, Mutations},
    flow::{self, DISABLED, Pulse, Shared},
    store::{self, Subscription},
};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Element, Event, HtmlElement, KeyboardEvent};

/// Changes of `data-state` that mean the user switched something.
const SWITCHES: [(&str, &str); 6] = [
    ("checked", "unchecked"),
    ("unchecked", "checked"),
    ("on", "off"),
    ("off", "on"),
    ("open", "closed"),
    ("closed", "open"),
];

type Pulses = Rc<RefCell<Vec<(HtmlElement, Pulse)>>>;

/// Pulses its element on release and on change until dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Press {
    _pulses: Pulses,
    _listeners: Vec<Listener>,
    _reduced: dom::ReducedGuard,
    _visibility: dom::VisibilityChangeGuard,
    _states: Option<Mutations>,
    _settings: Subscription,
    _shared: Shared,
}

fn start(pulses: &Pulses, el: &HtmlElement) {
    // Take the running pulse out first: dropping it restores the scale the new one records.
    let running = {
        let mut pulses = pulses.borrow_mut();
        pulses
            .iter()
            .position(|(target, _)| target == el)
            .map(|at| pulses.swap_remove(at))
    };
    drop(running);
    let weak = Rc::downgrade(pulses);
    let target = el.clone();
    if let Some(pulse) = flow::pulse_with_done(el, move || {
        if let Some(pulses) = weak.upgrade()
            && let Ok(mut list) = pulses.try_borrow_mut()
            && let Some(at) = list.iter().position(|(item, _)| item == &target)
        {
            let done = list.swap_remove(at);
            drop(list);
            drop(done);
        }
    }) {
        pulses.borrow_mut().push((el.clone(), pulse));
    }
}

/// The part of a control that shows a change.
fn target(el: &HtmlElement, event: &Event) -> Option<HtmlElement> {
    let source = event
        .target()
        .and_then(|t| t.dyn_into::<HtmlElement>().ok());
    if el.is(".v-slider,.v-sliderwrap")
        || source
            .as_ref()
            .is_some_and(|s| s.is(r#".v-slider,[role="slider"]"#))
    {
        return el
            .within(".v-sliderwrap")?
            .query_selector("output")
            .ok()??
            .dyn_into()
            .ok();
    }
    let Some(source) = source.filter(|s| s.is(r#"input[type="checkbox"],input[type="radio"]"#))
    else {
        return Some(el.clone());
    };
    match source.within(".v-switch,.v-check,.v-radio,.v-iradio,.v-quest__opt") {
        Some(host) if host.is(".v-check,.v-radio") => Some(source),
        Some(host) => host.dyn_into().ok(),
        None => Some(el.clone()),
    }
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount(el: HtmlElement) -> Press {
    let shared = flow::acquire();
    let pulses = Pulses::default();
    let pulse = {
        let (pulses, el) = (pulses.clone(), el.clone());
        move || start(&pulses, &el)
    };
    let change = {
        let (pulses, el) = (pulses.clone(), el.clone());
        move |event: Event| {
            if let Some(target) = target(&el, &event) {
                start(&pulses, &target);
            }
        }
    };
    let quiet = {
        let (pulses, el) = (pulses.clone(), el.clone());
        move || {
            if flow::is_quiet(Some(&el)) || dom::hidden() {
                drop(pulses.take());
            }
        }
    };
    let (up, key, reduced, hidden) = (pulse.clone(), pulse.clone(), quiet.clone(), quiet.clone());
    let listeners = vec![
        dom::capture(&el, "pointerup", move |_: Event| up()),
        dom::capture(&el, "keyup", move |e: KeyboardEvent| {
            if ["Enter", " "].contains(&e.key().as_str()) {
                key();
            }
        }),
        dom::capture(&el, "change", change.clone()),
        dom::capture(&el, "input", change),
    ];
    let _reduced = dom::on_reduced_shared(reduced);
    let _visibility = dom::on_visibility_change(hidden);

    let states = Mutations::new({
        let (pulses, el) = (pulses.clone(), el.clone());
        move |records| {
            if el.is(DISABLED) || el.is("[inert],[hidden]") {
                drop(pulses.take());
                return;
            }
            // Walk back from the present value to compare each change with the one before it.
            let mut next: Vec<(String, Option<String>)> = Vec::new();
            let mut changed = false;
            for record in records.iter().rev() {
                let Some(name) = record.attribute_name() else {
                    continue;
                };
                let at = next
                    .iter()
                    .position(|(seen, _)| *seen == name)
                    .unwrap_or_else(|| {
                        next.push((name.clone(), Element::get_attribute(&el, &name)));
                        next.len() - 1
                    });
                let old = record.old_value();
                let new = std::mem::replace(&mut next[at].1, old.clone());
                changed |= match name.as_str() {
                    "data-state" => old
                        .as_deref()
                        .zip(new.as_deref())
                        .is_some_and(|change| SWITCHES.contains(&change)),
                    "aria-checked" | "aria-pressed" => old != new,
                    _ => false,
                };
            }
            if changed {
                start(&pulses, &el);
            }
        }
    });
    if let Some(states) = &states {
        states.attributes(
            &el,
            &[
                "data-state",
                "aria-checked",
                "aria-pressed",
                "disabled",
                "aria-disabled",
                "data-disabled",
                "inert",
                "hidden",
            ],
        );
    }
    Press {
        _pulses: pulses,
        _listeners: listeners,
        _reduced,
        _visibility,
        _states: states,
        _settings: store::subscribe(quiet),
        _shared: shared,
    }
}
