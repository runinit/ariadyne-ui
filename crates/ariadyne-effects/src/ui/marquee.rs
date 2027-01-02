//! One semantic list with four inert DOM mirrors. Dioxus takes `items: Vec<Element>`
//! in place of Children.toArray so each child gets its own list item without
//! inspecting a virtual node or mounting the same component in a copy.

use super::{Button, ButtonSize, ButtonVariant, Meta};
use crate::{
    attributes::{AsChild, Slot, attributes, merge, style},
    controlled::use_controlled,
    motion::{use_behaviour, use_guidance_motion},
};
use ariadyne_foundation::hooks::{set_if_changed, try_set_if_changed};
use dioxus::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use web_sys::HtmlElement;

/// Direction in the absence of scroll input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarqueeDirection {
    /// Move toward the left edge.
    #[default]
    Left,
    /// Move toward the right edge.
    Right,
}

/// Time to traverse one list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarqueeSpeed {
    /// 44 seconds.
    #[default]
    Slow,
    /// 30 seconds.
    Normal,
    /// 18 seconds.
    Fast,
}

/// Projection of the moving list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarqueePresentation {
    /// Uniform focus.
    #[default]
    Flat,
    /// Perspective and softened edges.
    Depth,
}

/// State retained across frames and reversals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarqueeMotion {
    /// Offset into a single period in CSS pixels.
    pub phase: f64,
    /// Signed strip speed in pixels per second.
    pub velocity: f64,
    /// Decaying vertical scroll speed.
    pub scroll_velocity: f64,
    /// Last significant scroll direction, initially positive.
    pub scroll_direction: f64,
}

impl Default for MarqueeMotion {
    fn default() -> Self {
        Self {
            phase: 0.,
            velocity: 0.,
            scroll_velocity: 0.,
            scroll_direction: 1.,
        }
    }
}

/// Limit scroll impulses, including those arriving within one frame.
pub fn marquee_scroll_velocity(distance: f64, seconds: f64) -> f64 {
    if !(distance + seconds).is_finite() || seconds <= 0. {
        return 0.;
    }
    (distance / seconds.max(0.016)).clamp(-2400., 2400.)
}

/// Ease toward the signed pace without accumulating background-tab time.
pub fn advance_marquee(
    state: MarqueeMotion,
    seconds: f64,
    pace: f64,
    period: f64,
    follow_scroll: bool,
) -> MarqueeMotion {
    if period <= 0.
        || ![
            seconds,
            pace,
            period,
            state.phase,
            state.velocity,
            state.scroll_velocity,
        ]
        .into_iter()
        .all(f64::is_finite)
    {
        return MarqueeMotion::default();
    }
    let dt = seconds.clamp(0., 0.05);
    let scroll_velocity = if follow_scroll {
        state.scroll_velocity * (-dt * 5.).exp()
    } else {
        0.
    };
    let scroll_direction = if !follow_scroll {
        1.
    } else if scroll_velocity.abs() > 30. {
        scroll_velocity.signum()
    } else {
        state.scroll_direction
    };
    let target =
        pace.clamp(-160., 160.) * scroll_direction * (1. + (scroll_velocity.abs() / 800.).min(2.2));
    let velocity = state.velocity + (target - state.velocity) * (1. - (-dt * 6.).exp());
    let phase = ((state.phase + velocity * dt) % period + period) % period;
    MarqueeMotion {
        phase,
        velocity,
        scroll_velocity,
        scroll_direction,
    }
}

fn bounded(value: f64, fallback: f64, low: f64, high: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        fallback
    }
}

/// Compute (blur radius in pixels, opacity) from distance to the viewport center.
pub fn marquee_depth(midpoint: f64, viewport: f64, amount: f64) -> (f64, f64) {
    let depth = bounded(amount, 0.65, 0., 1.);
    let distance = ((midpoint - viewport / 2.).abs() / (viewport / 2.).max(1.)).min(1.);
    (
        distance * distance * depth * 3.,
        1. - distance * depth * 0.28,
    )
}

/// A pausable ribbon that becomes a static list for interactive content or quiet motion.
#[component]
pub fn Marquee(
    /// One element per semantic list item.
    items: Vec<Element>,
    #[props(default)] direction: MarqueeDirection,
    #[props(default)] speed: MarqueeSpeed,
    /// Override the named speed with 0–160 CSS pixels per second.
    pixels_per_second: Option<f64>,
    #[props(default)] respond_to_scroll: bool,
    /// Follow this scroll viewport instead of the window.
    scroll_target: Option<ReadSignal<Option<HtmlElement>>>,
    #[props(default)] presentation: MarqueePresentation,
    #[props(default = 4.0)] tilt_x: f64,
    #[props(default = -18.0)] tilt_y: f64,
    #[props(default = 1000.0)] perspective: f64,
    #[props(default = 0.65)] depth: f64,
    #[props(default = "Highlights".to_string(), into)] label: String,
    paused: ReadSignal<Option<bool>>,
    #[props(default)] default_paused: bool,
    #[props(default)] on_paused_change: Callback<bool>,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
) -> Element {
    let id = crate::id::use_instance_id("cojeev-marquee");
    let (watch, guidance) = use_guidance_motion();
    let (manual, set_manual) = use_controlled(paused, default_paused, on_paused_change);
    let hovered = use_signal(|| false);
    let focused = use_signal(|| false);
    let content_focused = use_signal(|| false);
    let interactive = use_signal(|| false);
    let mut layout = use_signal(|| None::<Rc<browser::Layout>>);
    let right = direction == MarqueeDirection::Right;
    let projected = presentation == MarqueePresentation::Depth;
    let state = use_hook(|| Rc::new(Cell::new(MarqueeMotion::default())));
    let live_settings = use_hook(|| {
        Rc::new(Cell::new(browser::TickerSettings {
            pace: 0.,
            follow: respond_to_scroll,
            amount: if projected { depth } else { 0. },
        }))
    });
    let active_layout = use_hook(|| Rc::new(RefCell::new(None::<Rc<browser::Layout>>)));
    let focus = use_callback(move |(inside, content): (bool, bool)| {
        try_set_if_changed(focused, inside);
        try_set_if_changed(content_focused, content);
    });
    let state_for_measure = state.clone();
    let settings_for_measure = live_settings.clone();
    let active_for_measure = active_layout.clone();
    let measured = use_callback(move |next: browser::Layout| {
        try_set_if_changed(interactive, next.interactive);
        let next = Rc::new(next);
        next.paint(
            state_for_measure.get().phase,
            settings_for_measure.get().amount,
        );
        *active_for_measure.borrow_mut() = Some(next.clone());
        let same_metrics = layout.try_read().is_ok_and(|cur| {
            cur.as_ref().is_some_and(|prev| {
                prev.period.to_bits() == next.period.to_bits()
                    && prev.width.to_bits() == next.width.to_bits()
                    && prev.interactive == next.interactive
            })
        });
        if !same_metrics {
            let _ = layout.try_write().map(|mut v| *v = Some(next));
        }
    });
    let mount = use_behaviour(move |root| browser::observe(root, measured, focus));
    let period = layout.read().as_ref().map_or(0., |l| l.period);
    let (speed_name, duration) = match speed {
        MarqueeSpeed::Slow => ("slow", 44.),
        MarqueeSpeed::Normal => ("normal", 30.),
        MarqueeSpeed::Fast => ("fast", 18.),
    };
    let pace = pixels_per_second.map_or(period / duration, |v| bounded(v, 28., 0., 160.));
    let visibility = guidance();
    let quiet = visibility.quiet;
    let still = quiet || interactive() || content_focused();
    let running = visibility.in_view
        && visibility.enabled
        && !still
        && !manual()
        && !hovered()
        && !focused()
        && period > 0.
        && pace > 0.;
    let mut driver = use_hook(|| CopyValue::new(None));
    let last_right = use_hook(|| Rc::new(Cell::new(right)));
    let mut listener = use_hook(|| CopyValue::new(None));
    let scroll_state = state.clone();
    use_effect(use_reactive(
        (&running, &respond_to_scroll, &scroll_target),
        move |(active, follow, target)| {
            listener.set(None);
            if active && follow {
                listener.set(browser::scroll(
                    target.and_then(|read| read()),
                    scroll_state.clone(),
                ));
            }
        },
    ));
    let live_inputs = (right, pace, respond_to_scroll, projected, depth);
    let settings_state = state.clone();
    let settings_live = live_settings.clone();
    use_effect(use_reactive(
        &live_inputs,
        move |(right, pace, follow, projected, depth)| {
            if last_right.replace(right) != right {
                let mut motion = settings_state.get();
                motion.scroll_direction = 1.;
                settings_state.set(motion);
            }
            settings_live.set(browser::TickerSettings {
                pace: if right { -pace } else { pace },
                follow,
                amount: if projected { depth } else { 0. },
            });
        },
    ));
    let measure_key = layout
        .read()
        .as_ref()
        .map(|l| (l.period.to_bits(), l.width.to_bits()));
    let run_settings = (running, measure_key, projected, depth);
    let run_layout = active_layout.clone();
    use_effect(use_reactive(
        &run_settings,
        move |(running, _, projected, depth)| {
            driver.set(None);
            let Some(layout) = layout.peek().clone() else {
                return;
            };
            let mut motion = state.get();
            motion.phase = if layout.period > 0. {
                motion.phase % layout.period
            } else {
                0.
            };
            if !running {
                motion.velocity = 0.;
            }
            state.set(motion);
            let amount = if projected { depth } else { 0. };
            layout.paint(motion.phase, amount);
            if running {
                let ticker =
                    browser::Layout::run(run_layout.clone(), state.clone(), live_settings.clone());
                driver.set(Some(ticker));
            }
        },
    ));

    let status = if quiet {
        "Motion is off"
    } else if interactive() {
        "Interactive list"
    } else if manual() {
        "Paused"
    } else if focused() {
        "Paused while focused"
    } else if hovered() {
        "Paused while hovered"
    } else if running {
        "Moving"
    } else {
        "Paused"
    };
    let disabled = quiet || interactive();
    let action = if disabled {
        "Motion paused"
    } else if manual() {
        "Resume motion"
    } else {
        "Pause motion"
    };
    let toggle = use_callback(move |_: MouseEvent| set_manual.call(!manual()));
    let labelledby = (!attributes
        .iter()
        .any(|a| matches!(a.name, "aria-label" | "aria-labelledby")))
    .then(|| format!("{id}-label"));
    let mut base = attributes!(section {
        class: "v-marquee",
        "data-slot": "marquee",
        "data-direction": if right {"right"} else {"left"},
        "data-speed": speed_name,
        "data-presentation": if projected {"depth"} else {"flat"},
        "data-scroll-responsive": respond_to_scroll.then_some("true"),
        "data-motion": if still {"static"} else if running {"running"} else {"paused"},
        "data-content-focused": content_focused().then_some("true"),
        aria_labelledby: labelledby,
        onpointerenter: move |event: PointerEvent| {
            if event.default_action_enabled() && event.data().pointer_type() != "touch" {
                set_if_changed(hovered, true);
            }
        },
        onpointerleave: move |_| {
            set_if_changed(hovered, false);
        },
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            mount.call(event);
        },
    });
    base.extend([
        style(
            "--marquee-tilt-x",
            format!("{}deg", bounded(tilt_x, 4., -15., 15.)),
        ),
        style(
            "--marquee-tilt-y",
            format!("{}deg", bounded(tilt_y, -18., -30., 30.)),
        ),
        style(
            "--marquee-perspective",
            format!(
                "max({}px, var(--marquee-viewport, 0px))",
                bounded(perspective, 1000., 500., 2000.)
            ),
        ),
    ]);
    let span = use_hook(|| {
        AsChild::new(|slot: Slot| {
            rsx! {
                span { ..slot.attributes, {slot.children} }
            }
        })
    });
    rsx! {
        section { ..merge(vec![base, attributes]),
            div { "data-slot": "marquee-header",
                Meta { r#as: Some(span), id: "{id}-label", "{label}" }
                div { "data-slot": "marquee-controls",
                    Meta { r#as: Some(span), "data-slot": "marquee-status", role: "status", "{status}" }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled,
                        aria_controls: "{id}-viewport",
                        onclick: toggle,
                        "{action}"
                    }
                }
            }
            div { "data-slot": "marquee-viewport", id: "{id}-viewport",
                div { "data-slot": "marquee-stage",
                    div { "data-slot": "marquee-track",
                        for position in ["before-outer", "before"] {
                            ul { key: "{position}", "data-slot": "marquee-copy", "data-copy-position": position, "aria-hidden": "true", inert: true }
                        }
                        ul { "data-slot": "marquee-content",
                            for (idx, item) in items.into_iter().enumerate() { li { key: "{idx}", {item} } }
                        }
                        for position in ["after", "after-outer"] {
                            ul { key: "{position}", "data-slot": "marquee-copy", "data-copy-position": position, "aria-hidden": "true", inert: true }
                        }
                    }
                }
            }
        }
    }
}

mod browser {
    use super::{MarqueeMotion, advance_marquee, marquee_depth, marquee_scroll_velocity};
    use crate::motion::browser::{
        dom::{self, ElementExt, StyleExt},
        frame,
    };
    use dioxus::prelude::Callback;
    use std::{
        cell::{Cell, OnceCell, RefCell},
        rc::Rc,
    };
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Element as WebElement, HtmlElement, Node};

    const INTERACTIVE: &str = r#"a[href],button,input,select,textarea,summary,audio[controls],video[controls],[contenteditable]:not([contenteditable="false"]),[tabindex]:not([tabindex="-1"])"#;
    const WATCH: &[&str] = &[
        "href",
        "tabindex",
        "contenteditable",
        "controls",
        "disabled",
        "src",
        "srcset",
        "alt",
        "title",
        "class",
        "style",
        "role",
        "aria-label",
        "aria-checked",
        "aria-pressed",
    ];

    #[derive(Clone, Copy, Default)]
    pub(super) struct TickerSettings {
        pub pace: f64,
        pub follow: bool,
        pub amount: f64,
    }

    pub(super) struct Layout {
        pub period: f64,
        pub width: f64,
        pub interactive: bool,
        track: HtmlElement,
        track_style: RefCell<dom::CachedStyle>,
        positions: Vec<(HtmlElement, f64)>,
        item_styles: RefCell<Vec<dom::CachedStyle>>,
        had_depth: Cell<bool>,
    }

    impl Layout {
        pub fn paint(&self, phase: f64, amount: f64) {
            let offset = 2. * self.period + phase;
            self.track_style.borrow_mut().set_el(
                &self.track,
                "--marquee-transform",
                &format!("translate3d({}px, 0, 0)", -offset),
            );
            if amount <= 0. {
                if self.had_depth.replace(false) {
                    let mut styles = self.item_styles.borrow_mut();
                    for ((item, _), cache) in self.positions.iter().zip(styles.iter_mut()) {
                        cache.set_el(item, "--marquee-item-filter", "none");
                        cache.set_el(item, "--marquee-item-opacity", "1");
                    }
                }
                return;
            }
            self.had_depth.set(true);
            let mut styles = self.item_styles.borrow_mut();
            for ((item, midpoint), cache) in self.positions.iter().zip(styles.iter_mut()) {
                let (blur, opacity) = marquee_depth(midpoint - offset, self.width, amount);
                let filter = if blur > 0. {
                    format!("blur({blur:.2}px)")
                } else {
                    "none".into()
                };
                cache.set_el(item, "--marquee-item-filter", &filter);
                cache.set_el(item, "--marquee-item-opacity", &opacity.to_string());
            }
        }

        pub fn run(
            current: Rc<RefCell<Option<Rc<Self>>>>,
            state: Rc<Cell<MarqueeMotion>>,
            settings: Rc<Cell<TickerSettings>>,
        ) -> frame::Ticker {
            let previous = Cell::new(None);
            frame::repeat(move |now| {
                let Some(layout) = current.borrow().clone() else {
                    return;
                };
                let dt = (now - previous.replace(Some(now)).unwrap_or(now)) / 1000.;
                let opts = settings.get();
                let next = advance_marquee(state.get(), dt, opts.pace, layout.period, opts.follow);
                state.set(next);
                layout.paint(next.phase, opts.amount);
            })
        }
    }

    fn children(parent: &WebElement) -> impl Iterator<Item = WebElement> {
        let nodes = parent.children();
        (0..nodes.length()).filter_map(move |i| nodes.item(i))
    }

    struct Strip {
        root: HtmlElement,
        viewport: HtmlElement,
        track: HtmlElement,
        lists: [WebElement; 5],
    }

    impl Strip {
        fn find(root: HtmlElement) -> Option<Self> {
            let viewport = root
                .query_selector(":scope > [data-slot=marquee-viewport]")
                .ok()??
                .dyn_into()
                .ok()?;
            let track:HtmlElement=root.query_selector(":scope > [data-slot=marquee-viewport] > [data-slot=marquee-stage] > [data-slot=marquee-track]").ok()??.dyn_into().ok()?;
            let lists = children(&track).collect::<Vec<_>>().try_into().ok()?;
            Some(Self {
                root,
                viewport,
                track,
                lists,
            })
        }

        fn copies(&self) -> [&WebElement; 4] {
            let [outer, leading, _, after, last] = &self.lists;
            [outer, leading, after, last]
        }

        fn mirror(&self) {
            let copies = self.copies();
            for copy in copies {
                copy.replace_children_with_node_0();
            }
            for child in children(&self.lists[2]) {
                let Ok(node) = child.clone_node_with_deep(true) else {
                    continue;
                };
                let node: WebElement = node.unchecked_into();
                sanitize(&node);
                for copy in copies {
                    if let Ok(clone) = node.clone_node_with_deep(true) {
                        let _ = copy.append_child(&clone);
                    }
                }
            }
            self.root.attr("data-ready", "true");
        }

        fn measure(&self) -> Layout {
            let width = f64::from(self.viewport.client_width());
            let css = format!("{width}px");
            if self.root.inline("--marquee-viewport") != css {
                self.root.style_to("--marquee-viewport", &css);
            }
            let list = &self.lists[2];
            // Layout width is independent of the stage's perspective.
            let period = match list.unchecked_ref::<HtmlElement>().offset_width() {
                0 => list.get_bounding_client_rect().width(),
                n => f64::from(n),
            };
            let mut positions = Vec::new();
            for (index, parent) in self.lists.iter().enumerate() {
                for item in children(parent) {
                    let item: HtmlElement = item.unchecked_into();
                    let midpoint = index as f64 * period
                        + f64::from(item.offset_left())
                        + f64::from(item.offset_width()) / 2.;
                    positions.push((item, midpoint));
                }
            }
            let item_styles = (0..positions.len())
                .map(|_| dom::CachedStyle::new())
                .collect();
            Layout {
                period,
                width,
                track: self.track.clone(),
                track_style: RefCell::new(dom::CachedStyle::new()),
                positions,
                item_styles: RefCell::new(item_styles),
                interactive: list.query_selector(INTERACTIVE).ok().flatten().is_some(),
                had_depth: Cell::new(true),
            }
        }

        fn focus(&self, target: Option<web_sys::EventTarget>) -> (bool, bool) {
            let next = target.and_then(|t| t.dyn_into::<Node>().ok());
            (
                self.root.contains(next.as_ref()),
                self.lists[2].contains(next.as_ref()),
            )
        }
    }

    impl Drop for Strip {
        fn drop(&mut self) {
            for copy in self.copies() {
                copy.replace_children_with_node_0();
            }
            let _ = self.root.remove_attribute("data-ready");
        }
    }

    fn sanitize(node: &WebElement) {
        for name in [
            "id",
            "name",
            "for",
            "form",
            "aria-labelledby",
            "aria-describedby",
            "aria-controls",
            "aria-owns",
        ] {
            let _ = node.remove_attribute(name);
        }
        if node.is(INTERACTIVE) {
            node.attr("tabindex", "-1");
        }
        for child in children(node) {
            sanitize(&child);
        }
    }

    struct MeasureScheduler {
        id: Cell<Option<i32>>,
        callback: OnceCell<Closure<dyn FnMut(f64)>>,
    }

    impl MeasureScheduler {
        fn schedule(self: &Rc<Self>, strip: &Rc<Strip>, measured: Callback<Layout>) {
            if self.id.get().is_some() {
                return;
            }
            let Some(window) = dom::window() else {
                return;
            };
            let callback = self.callback.get_or_init(|| {
                let weak_self = Rc::downgrade(self);
                let weak_strip = Rc::downgrade(strip);
                Closure::new(move |_: f64| {
                    if let Some(sched) = weak_self.upgrade() {
                        sched.id.set(None);
                    }
                    if let Some(strip) = weak_strip.upgrade() {
                        measured.call(strip.measure());
                    }
                })
            });
            if let Ok(id) = window.request_animation_frame(callback.as_ref().unchecked_ref()) {
                self.id.set(Some(id));
            }
        }
    }

    struct MeasureGuard(Rc<MeasureScheduler>);

    impl Drop for MeasureGuard {
        fn drop(&mut self) {
            if let Some(id) = self.0.id.take()
                && let Some(window) = dom::window()
            {
                let _ = window.cancel_animation_frame(id);
            }
        }
    }

    pub(super) fn observe(
        root: HtmlElement,
        measured: Callback<Layout>,
        focus: Callback<(bool, bool)>,
    ) -> Option<impl Sized> {
        let strip = Rc::new(Strip::find(root)?);
        let fonts = dom::document()?.fonts();
        let list = &strip.lists[2];
        let scheduler = Rc::new(MeasureScheduler {
            id: Cell::new(None),
            callback: OnceCell::new(),
        });
        let make_schedule = || {
            let weak_sched = Rc::downgrade(&scheduler);
            let weak_strip = Rc::downgrade(&strip);
            move || {
                if let (Some(sched), Some(strip)) = (weak_sched.upgrade(), weak_strip.upgrade()) {
                    sched.schedule(&strip, measured);
                }
            }
        };
        let mirror = strip.clone();
        let schedule_mutation = make_schedule();
        let mutations = dom::Mutations::new(move |records| {
            // Depth paint owns the direct li styles. Nested style edits are authored.
            if records.iter().any(|r| {
                r.attribute_name().as_deref() != Some("style")
                    || r.target().and_then(|n| n.parent_element()).as_ref()
                        != Some(&mirror.lists[2])
            }) {
                mirror.mirror();
                schedule_mutation();
            }
        })?;
        mutations.subtree(list, WATCH);
        let schedule_resize = make_schedule();
        let resize = dom::Resizes::new(move |_| schedule_resize())?;
        resize.observe(&strip.viewport);
        resize.observe(list);
        let schedule_fonts = make_schedule();
        let guard = dom::on_fonts_ready_guard(schedule_fonts);
        let schedule_loaded = make_schedule();
        let loading = dom::listen(&fonts, "loadingdone", move |_: web_sys::Event| {
            schedule_loaded();
        });
        let enter = strip.clone();
        let focus_in = dom::capture(&strip.root, "focus", move |event: web_sys::FocusEvent| {
            focus.call(enter.focus(event.target()))
        });
        let leave = strip.clone();
        let focus_out = dom::capture(&strip.root, "blur", move |event: web_sys::FocusEvent| {
            focus.call(leave.focus(event.related_target()))
        });
        strip.mirror();
        scheduler.schedule(&strip, measured);
        let measure_guard = MeasureGuard(scheduler);
        Some((
            measure_guard,
            mutations,
            resize,
            guard,
            loading,
            focus_in,
            focus_out,
        ))
    }

    pub(super) struct Scroll {
        _listener: dom::Listener,
        state: Rc<Cell<MarqueeMotion>>,
    }

    impl Drop for Scroll {
        fn drop(&mut self) {
            self.state.set(MarqueeMotion {
                scroll_velocity: 0.,
                ..self.state.get()
            });
        }
    }

    pub(super) fn scroll(
        target: Option<HtmlElement>,
        state: Rc<Cell<MarqueeMotion>>,
    ) -> Option<Scroll> {
        let window = dom::window()?;
        let source: &web_sys::EventTarget = target.as_ref().map_or(window.as_ref(), AsRef::as_ref);
        let source = source.clone();
        let read = move || {
            target.as_ref().map_or_else(
                || window.scroll_y().unwrap_or_default(),
                |el| f64::from(el.scroll_top()),
            )
        };
        let mut y = read();
        let mut time = dom::now();
        let motion = state.clone();
        let listener = dom::listen(&source, "scroll", move |_: web_sys::Event| {
            let next = read();
            let now = dom::now();
            let scroll_velocity = marquee_scroll_velocity(next - y, (now - time) / 1000.);
            motion.set(MarqueeMotion {
                scroll_velocity,
                ..motion.get()
            });
            y = next;
            time = now;
        });
        Some(Scroll {
            _listener: listener,
            state,
        })
    }
}
