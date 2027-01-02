//! What every travelling surface shares: whether it may move, where the last press was, the press
//! pulse and how a surface appears and leaves.

use super::{
    dom::{self, ElementExt, Listener, StyleExt},
    lane::LiveLane,
    store::{self, Subscription},
};
use crate::motion::{
    choreography::Choreography,
    settings::{FlowVariant, MotionMode},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
use wasm_bindgen::JsCast;
use web_sys::{Element, Event, HtmlElement, KeyboardEvent, PointerEvent};

/// Something that must not be pressed or previewed.
pub(super) const DISABLED: &str =
    r#":disabled,[aria-disabled="true"],[data-disabled]:not([data-disabled="false"])"#;

/// Whether nothing may travel, on the whole page or around `el`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn is_quiet(el: Option<&Element>) -> bool {
    dom::reduced()
        || store::settings().is_quiet()
        || el.is_some_and(|el| el.within(r#"[data-flow="off"],[data-no-glide]"#).is_some())
}

/// The character in force around `el`. An ancestor may pin one with `data-flow`.
pub(super) fn variant(el: &Element) -> FlowVariant {
    let settings = store::settings();
    if settings.motion.mode == MotionMode::Off
        || settings.flow.variant == FlowVariant::Off
        || el.within(r#"[data-flow="off"],[data-no-glide]"#).is_some()
    {
        return FlowVariant::Off;
    }
    let pinned = el
        .within("[data-flow]:not(html)")
        .and_then(|pin| pin.get_attribute("data-flow"));
    pinned
        .as_deref()
        .and_then(FlowVariant::parse)
        .unwrap_or(settings.flow.variant)
}

/// A part of the page that follows settings, visibility and the viewport.
pub(super) trait Follower {
    /// Settings or visibility changed.
    fn resolve(&self);
    /// The layout may have moved.
    fn replace(&self);
    fn element(&self) -> &HtmlElement;
}

#[derive(Default)]
struct Environment {
    users: Cell<usize>,
    trigger: Cell<Option<(f64, f64, f64)>>,
    followers: RefCell<Vec<Weak<dyn Follower>>>,
    guards: RefCell<Option<PageGuards>>,
}

struct PageGuards {
    _listeners: Vec<Listener>,
    _reduced: dom::ReducedGuard,
    _visibility: dom::VisibilityChangeGuard,
    _settings: Subscription,
}

thread_local! {
    static ENVIRONMENT: Environment = Environment::default();
}

fn followers() -> Vec<Rc<dyn Follower>> {
    ENVIRONMENT.with(|environment| {
        let mut followers = environment.followers.borrow_mut();
        followers.retain(|follower| follower.strong_count() > 0);
        followers.iter().filter_map(Weak::upgrade).collect()
    })
}

pub(super) fn follow(follower: Weak<dyn Follower>) {
    ENVIRONMENT.with(|environment| environment.followers.borrow_mut().push(follower));
}

/// Settles every travelling surface inside `root` after a layout change.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn replace(root: Option<&HtmlElement>) {
    for follower in followers() {
        if root.is_none_or(|root| root.contains(Some(follower.element()))) {
            follower.replace();
        }
    }
}

/// Where and when the last pointer or keyboard activation happened.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn last_trigger() -> Option<(f64, f64, f64)> {
    ENVIRONMENT.with(|environment| environment.trigger.get())
}

/// Keeps the page-wide listeners alive while a component owns something that travels.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Shared(());

#[doc(hidden)]
#[allow(missing_docs)]
pub fn acquire() -> Shared {
    let first =
        ENVIRONMENT.with(|environment| environment.users.replace(environment.users.get() + 1) == 0);
    if first {
        let guards = watch_page();
        ENVIRONMENT.with(|environment| environment.guards.replace(guards));
        store::apply(&store::settings());
    }
    Shared(())
}

impl Drop for Shared {
    fn drop(&mut self) {
        let _ = ENVIRONMENT.try_with(|environment| {
            environment.users.set(environment.users.get() - 1);
            if environment.users.get() == 0 {
                environment.guards.take();
                environment.trigger.set(None);
            }
        });
    }
}

fn watch_page() -> Option<PageGuards> {
    let window = dom::window()?;
    let resolve = || followers().iter().for_each(|follower| follower.resolve());
    let refresh = move || {
        store::apply(&store::settings());
        resolve();
    };
    let press = |(x, y): (f64, f64)| {
        ENVIRONMENT.with(|environment| environment.trigger.set(Some((x, y, dom::now()))))
    };
    let listeners = vec![
        dom::capture(&window, "pointerdown", move |e: PointerEvent| {
            press(dom::position(&e))
        }),
        dom::capture(&window, "keydown", move |e: KeyboardEvent| {
            if let Some(target) = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .filter(|_| ["Enter", " "].contains(&e.key().as_str()))
            {
                let rect = target.get_bounding_client_rect();
                press((
                    rect.left() + rect.width() / 2.0,
                    rect.top() + rect.height() / 2.0,
                ));
            }
        }),
        dom::listen(&window, "resize", |_: Event| replace(None)),
    ];
    let _visibility = dom::on_visibility_change(resolve);
    let _reduced = dom::on_reduced_shared(refresh);
    Some(PageGuards {
        _listeners: listeners,
        _reduced,
        _visibility,
        _settings: store::subscribe(refresh),
    })
}

/// A short give on release or change. Dropping it puts the element back.
pub(super) struct Pulse {
    lane: LiveLane,
    restore: Rc<dyn Fn()>,
}

/// Items of a group defer to the group's travelling surface and get no pulse.
pub(super) fn pulse_with_done(el: &HtmlElement, on_done: impl FnOnce() + 'static) -> Option<Pulse> {
    if is_quiet(Some(el))
        || dom::hidden()
        || el.within(".v-glide").is_some()
        || el.is(DISABLED)
        || el.within("[inert],[hidden]").is_some()
    {
        return None;
    }
    // With a stable hit area only the drawn outline (or rigid cut surface face) gives.
    let surface: Element = if el.has_attribute("data-stable-hit") {
        el.query_selector("svg.v-morph")
            .ok()
            .flatten()
            .or_else(|| {
                el.query_selector(r#":scope > [data-slot="surface-face"]"#)
                    .ok()
                    .flatten()
            })?
    } else {
        el.clone().into()
    };
    // An SVG element has the same style API as an HTML one.
    let surface: HtmlElement = surface.unchecked_into();
    let original = surface.inline("scale");
    let settings = store::settings();
    let intensity = settings.flow.intensity.min(2.0);
    let painted = surface.clone();
    let lane = LiveLane::new(0.975, move |value| {
        painted.style_to("scale", &(1.0 + (value - 1.0) * intensity).to_string())
    });
    let settled = Rc::new(std::cell::Cell::new(false));
    let restore: Rc<dyn Fn()> = Rc::new({
        let settled = settled.clone();
        move || {
            if !settled.replace(true) {
                surface.style_to("scale", &original);
            }
        }
    });
    let done = restore.clone();
    lane.to(
        1.0,
        Choreography::new(&settings, false).transition,
        move || {
            done();
            on_done();
        },
    );
    Some(Pulse { lane, restore })
}

impl Drop for Pulse {
    fn drop(&mut self) {
        self.lane.stop();
        (self.restore)();
    }
}
