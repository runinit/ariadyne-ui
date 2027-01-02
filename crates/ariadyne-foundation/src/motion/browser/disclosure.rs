//! Interruptible height owner for disclosures (`Collapsible`, `Accordion`).
//!
//! Animates `height` between `0px` and `[data-disclosure-inner].offsetHeight`, keeps closed
//! descendants `inert` and `aria-hidden="true"`, watches `data-state` and `[data-disclosure-inner]`
//! size changes, and notifies the caller when a closing animation settles.

use super::{
    dom::{self, StyleExt},
    lane::LiveLane,
};
use crate::motion::{
    animation::Transition,
    choreography::{duration, ease},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

const INNER_SELECTOR: &str = "[data-disclosure-inner]";
const EXIT_RETAIN_BUFFER: f64 = 0.04;

#[doc(hidden)]
#[allow(missing_docs)]
pub struct DisclosureHeight {
    content: HtmlElement,
    original_height: String,
    original_hidden: Option<String>,
    original_inert: bool,
    quiet: Rc<Cell<bool>>,
    sync: Rc<dyn Fn(bool)>,
    _lane: Rc<LiveLane>,
    _changes: Option<dom::Mutations>,
    _resize: Rc<RefCell<Option<dom::Resizes>>>,
}

impl DisclosureHeight {
    /// Settle on entry to quiet mode and seed the lane with the current height on return.
    pub fn set_quiet(&self, quiet: bool) {
        if self.quiet.replace(quiet) != quiet {
            (self.sync)(false);
        }
    }
}

impl Drop for DisclosureHeight {
    fn drop(&mut self) {
        self.content.style_to("height", &self.original_height);
        self.content.style_to("--disclosure-exit-duration", "");
        if self.original_inert {
            let _ = self.content.set_attribute("inert", "");
        } else {
            let _ = self.content.remove_attribute("inert");
        }
        match &self.original_hidden {
            None => {
                let _ = self.content.remove_attribute("aria-hidden");
            }
            Some(value) => {
                let _ = self.content.set_attribute("aria-hidden", value);
            }
        }
    }
}

/// Attaches interruptible height animation and closed-state inertness to `content`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount(
    content: HtmlElement,
    initial_quiet: bool,
    on_exit_complete: Option<Rc<dyn Fn()>>,
) -> DisclosureHeight {
    let original_height = content.inline("height");
    let original_hidden = content.get_attribute("aria-hidden");
    let original_inert = content.has_attribute("inert");

    let style_cache = Rc::new(RefCell::new(dom::CachedStyle::new()));
    let lane = {
        let el = content.clone();
        let style_cache = style_cache.clone();
        Rc::new(LiveLane::new(0.0, move |height| {
            style_cache
                .borrow_mut()
                .set_el(&el, "height", &format!("{}px", height.max(0.0)));
        }))
    };

    let quiet = Rc::new(Cell::new(initial_quiet));
    let initialized = Rc::new(Cell::new(false));
    let last_motion: Rc<Cell<Option<(bool, f64)>>> = Rc::new(Cell::new(None));
    let observed: Rc<RefCell<Option<Element>>> = Rc::new(RefCell::new(None));
    let resize_holder: Rc<RefCell<Option<dom::Resizes>>> = Rc::new(RefCell::new(None));

    let sync: Rc<dyn Fn(bool)> = {
        let content = content.clone();
        let lane = lane.clone();
        let quiet = quiet.clone();
        let observed = observed.clone();
        let last_motion = last_motion.clone();
        let original_hidden = original_hidden.clone();
        let style_cache = style_cache.clone();
        Rc::new(move |animate: bool| {
            let open = content.dataset().get("state").as_deref() == Some("open");
            // Read phase before any attribute or style writes on `content`.
            let target = if open && !quiet.get() {
                observed
                    .borrow()
                    .as_ref()
                    .and_then(|el| el.dyn_ref::<HtmlElement>())
                    .map_or(0.0, |inner| f64::from(inner.offset_height()))
            } else {
                0.0
            };

            // Write phase.
            if !open || original_inert {
                if !content.has_attribute("inert") {
                    let _ = content.set_attribute("inert", "");
                }
            } else if content.has_attribute("inert") {
                let _ = content.remove_attribute("inert");
            }
            if !open {
                if content.get_attribute("aria-hidden").as_deref() != Some("true") {
                    let _ = content.set_attribute("aria-hidden", "true");
                }
            } else {
                match &original_hidden {
                    None => {
                        if content.has_attribute("aria-hidden") {
                            let _ = content.remove_attribute("aria-hidden");
                        }
                    }
                    Some(value) => {
                        if content.get_attribute("aria-hidden").as_deref() != Some(value.as_str()) {
                            let _ = content.set_attribute("aria-hidden", value);
                        }
                    }
                }
            }
            let exit_retain = if quiet.get() {
                "0s".to_string()
            } else {
                format!("{}s", duration::EXIT + EXIT_RETAIN_BUFFER)
            };
            style_cache
                .borrow_mut()
                .set_el(&content, "--disclosure-exit-duration", &exit_retain);

            // Natural height follows content changes without forcing layout on a quiet open.
            if open && quiet.get() {
                lane.stop();
                last_motion.set(None);
                style_cache.borrow_mut().set_el(&content, "height", "auto");
                return;
            }

            if !animate || quiet.get() {
                last_motion.set(Some((open, target)));
                lane.jump(target);
                if !open && let Some(done) = on_exit_complete.as_ref() {
                    done();
                }
                return;
            }

            if last_motion.get() == Some((open, target)) {
                return;
            }
            last_motion.set(Some((open, target)));

            let transition = if open {
                Transition::tween(duration::ENTER, ease::ENTER)
            } else {
                Transition::tween(duration::EXIT, ease::EXIT)
            };
            let on_exit = on_exit_complete.clone();
            let content_ref = content.clone();
            lane.to(target, transition, move || {
                let still_closed = content_ref.dataset().get("state").as_deref() != Some("open");
                if !open
                    && still_closed
                    && let Some(done) = on_exit.as_ref()
                {
                    done();
                }
            });
        })
    };

    let resize = {
        let sync = sync.clone();
        let quiet = quiet.clone();
        let initialized = initialized.clone();
        dom::Resizes::new(move |_| {
            if !quiet.get() {
                sync(initialized.get());
            }
        })
    };
    *resize_holder.borrow_mut() = resize;

    let observe_inner = {
        let content = content.clone();
        let observed = observed.clone();
        let resize_holder = resize_holder.clone();
        move || {
            let inner = content.query_selector(INNER_SELECTOR).ok().flatten();
            let mut prev = observed.borrow_mut();
            if *prev == inner {
                return;
            }
            if let Some(resize) = resize_holder.borrow().as_ref() {
                if let Some(old) = prev.as_ref() {
                    resize.unobserve(old);
                }
                if let Some(next) = inner.as_ref() {
                    resize.observe(next);
                }
            }
            *prev = inner;
        }
    };

    let changes = {
        let sync = sync.clone();
        let observe_inner = observe_inner.clone();
        dom::Mutations::new(move |records| {
            if records.iter().any(|record| record.type_() == "childList") {
                observe_inner();
            }
            sync(true);
        })
    };
    if let Some(changes) = changes.as_ref() {
        changes.attributes_and_children(&content, &["data-state"]);
    }

    observe_inner();
    sync(false);
    initialized.set(true);

    DisclosureHeight {
        content,
        original_height,
        original_hidden,
        original_inert,
        quiet,
        sync,
        _lane: lane,
        _changes: changes,
        _resize: resize_holder,
    }
}
