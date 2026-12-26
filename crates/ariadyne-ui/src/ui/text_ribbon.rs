//! Measured SVG lettering. Use the root mounted event for access to the host.

use super::reference_text::bounded;
use crate::{
    attributes::{merge, style},
    motion::{
        browser::{dom, frame},
        use_behaviour, use_choreography, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{Element as Host, SvgPathElement, SvgTextContentElement};

/// Path followed by the repeated phrase.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum TextRibbonShape {
    /// Wide closed oval.
    Loop,
    /// Compact square artwork.
    Circle,
    #[default]
    /// Undulating open path.
    Wave,
    /// Single raised curve.
    Arch,
    /// Horizontal baseline.
    Line,
    /// Closed crossing path.
    FigureEight,
}
impl TextRibbonShape {
    fn name(self) -> &'static str {
        match self {
            Self::Loop => "loop",
            Self::Circle => "circle",
            Self::Wave => "wave",
            Self::Arch => "arch",
            Self::Line => "line",
            Self::FigureEight => "figure-eight",
        }
    }
    fn closed(self) -> bool {
        matches!(self, Self::Loop | Self::Circle | Self::FigureEight)
    }
}

/// Direction of automatic travel after a gesture.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum TextRibbonDirection {
    #[default]
    /// Travel toward the start of the path.
    Forward,
    /// Travel toward the end of the path.
    Backward,
}

/// How a hovering pointer changes the pace.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum TextRibbonHoverBehavior {
    #[default]
    /// Hold the current position.
    Pause,
    /// Ease to quarter speed.
    Slow,
    /// Ease to double speed, capped at 120 units per second.
    Quicken,
    /// Keep the current pace.
    None,
}

/// Colour of the guide behind the lettering.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum TextRibbonTone {
    #[default]
    /// Thin border stroke.
    Ink,
    /// Pink accent stroke.
    Pink,
    /// Olive accent stroke.
    Olive,
    /// Blue accent stroke.
    Blue,
    /// Yellow accent stroke.
    Yellow,
}
impl TextRibbonTone {
    fn name(self) -> &'static str {
        match self {
            Self::Ink => "ink",
            Self::Pink => "pink",
            Self::Olive => "olive",
            Self::Blue => "blue",
            Self::Yellow => "yellow",
        }
    }
}

/// Builds the guide in the original 640 by 280 coordinate system.
pub fn text_ribbon_path(shape: TextRibbonShape, curvature: f64) -> String {
    let bend = bounded(curvature, 0., 1., 1.);
    match shape {
        TextRibbonShape::Circle => "M320 52A88 88 0 1 1 320 228A88 88 0 1 1 320 52Z".into(),
        TextRibbonShape::Loop => "M80 150C80 56 560 56 560 150C560 244 80 244 80 150Z".into(),
        TextRibbonShape::Arch => format!("M24 236C104 {0} 536 {0} 616 236", 236. - 198. * bend),
        TextRibbonShape::Line => "M16 152H624".into(),
        TextRibbonShape::FigureEight => concat!(
            "M320 146C390 54 564 52 564 146C564 240 390 238 320 146",
            "C250 54 76 52 76 146C76 240 250 238 320 146Z"
        )
        .into(),
        TextRibbonShape::Wave => format!(
            "M16 162C110 {} 212 {} 320 162S524 {} 624 {}",
            162. - 102. * bend,
            162. - 94. * bend,
            162. + 96. * bend,
            162. - 20. * bend
        ),
    }
}

/// Wraps a signed drag or key step into a single phrase.
pub fn move_ribbon_phase(phase: f64, distance: f64, unit: f64) -> f64 {
    if ![phase, distance, unit].into_iter().all(f64::is_finite) || unit <= 0. {
        return 0.;
    }
    ((phase + distance) % unit + unit) % unit
}

/// Covers the complete path, including the portion lost to negative offset.
pub fn ribbon_copies(length: f64, unit: f64) -> usize {
    if !length.is_finite() || !unit.is_finite() || length <= 0. || unit <= 0. {
        return 1;
    }
    ((length / unit).ceil() + 2.).clamp(2., 200.) as usize
}

/// Fits whole phrases into closed paths without squeezing an oversized phrase.
pub fn ribbon_period(length: f64, unit: f64, closed: bool) -> f64 {
    if !closed || length <= 0. || unit <= 0. || !(length + unit).is_finite() || unit > length {
        return unit;
    }
    length / (length / unit).round().max(1.)
}

/// Advances automatic travel by at most 50 milliseconds.
pub fn advance_ribbon_phase(phase: f64, seconds: f64, speed: f64, unit: f64) -> f64 {
    if ![phase, seconds, speed, unit]
        .into_iter()
        .all(f64::is_finite)
        || unit <= 0.
    {
        return 0.;
    }
    move_ribbon_phase(0., phase + seconds.clamp(0., 0.05) * speed, unit)
}

#[derive(Clone, Copy)]
struct Drag {
    id: i32,
    x: f64,
    y: f64,
    distance: f64,
    claimed: bool,
}

#[derive(Default)]
struct Travel {
    phase: Cell<f64>,
    target: Cell<f64>,
    velocity: Cell<f64>,
}
impl Travel {
    fn paint(&self, path: &Host, phase: f64) {
        self.phase.set(phase);
        let offset = if phase == 0. { 0. } else { -phase };
        let _ = path.set_attribute("startOffset", &offset.to_string());
    }
    fn play(self: Rc<Self>, path: Host, unit: f64) -> frame::Ticker {
        let previous = Cell::new(None);
        frame::repeat(move |now| {
            let elapsed = (now - previous.replace(Some(now)).unwrap_or(now)) / 1000.;
            let velocity = self.velocity.get();
            let next =
                velocity + (self.target.get() - velocity) * (1. - (-elapsed.min(0.05) * 7.).exp());
            self.velocity.set(next);
            self.paint(
                &path,
                advance_ribbon_phase(self.phase.get(), elapsed, next, unit),
            );
        })
    }
}

#[derive(Clone)]
struct Nodes {
    host: Host,
    path: SvgPathElement,
    sample: SvgTextContentElement,
    words: Host,
}
impl Nodes {
    fn read(host: Host) -> Option<Self> {
        let path: SvgPathElement = host.query_selector("defs path").ok()??.dyn_into().ok()?;
        let sample: SvgTextContentElement = host
            .query_selector(".v-text-ribbon__sample")
            .ok()??
            .dyn_into()
            .ok()?;
        let words_text = host.query_selector(".v-text-ribbon__words").ok()??;
        let words = host.query_selector("textPath").ok()??;
        const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";
        for el in [sample.as_ref(), &words_text] {
            let _ = el.remove_attribute("xml:space");
            let _ = el.set_attribute_ns(Some(XML_NS), "xml:space", "preserve");
        }
        Some(Self {
            host,
            path,
            sample,
            words,
        })
    }
}

fn use_measure(
    nodes: Signal<Option<Nodes>>,
    shape: TextRibbonShape,
    content: &str,
    size: f64,
    curvature: f64,
    travel: Rc<Travel>,
) -> (f64, usize) {
    let mut measure = use_signal(|| (0., 1usize));
    let read = use_callback(move |()| {
        let Some(n) = nodes.peek().clone() else {
            return;
        };
        let length = f64::from(n.path.get_total_length());
        let natural = f64::from(n.sample.get_computed_text_length());
        let unit = ribbon_period(length, natural, shape.closed());
        if unit > 0. && length > 0. {
            travel.paint(&n.words, travel.phase.get() % unit);
        }
        let next = (unit, ribbon_copies(length, unit));
        if *measure.peek() != next {
            measure.set(next);
        }
    });
    let mut pending = use_hook(|| CopyValue::new(None::<frame::Ticker>));
    let flush = use_callback(move |()| {
        pending.set(None);
        read.call(());
    });
    let schedule = use_callback(move |()| {
        if pending.read().is_none() {
            pending.set(Some(frame::repeat(move |_| flush.call(()))));
        }
    });
    let mut guards = use_hook(|| CopyValue::new(None));
    use_effect(move || {
        let Some(n) = nodes() else { return };
        let resize = dom::Resizes::new(move |_| schedule.call(()));
        if let Some(observer) = &resize {
            observer.observe(&n.host);
        }
        let fonts = dom::document().map(|doc| doc.fonts());
        let loaded = fonts.as_ref().map(|fonts| {
            dom::listen(fonts, "loadingdone", move |_: web_sys::Event| {
                schedule.call(())
            })
        });
        guards.set(Some((resize, loaded)));
        // The component owns the task. The Promise bridge keeps its JS handlers
        // alive even if the task is cancelled before the font finishes loading.
        if let Some(ready) = fonts.and_then(|fonts| fonts.ready().ok()) {
            spawn(async move {
                if ready.await.is_ok() {
                    schedule.call(());
                }
            });
        }
    });
    use_effect(use_reactive(
        (&shape, &content.to_owned(), &size, &curvature),
        move |_| {
            if nodes.read().is_some() {
                read.call(());
            }
        },
    ));
    measure()
}

fn use_boundaries(
    mut quiet: Signal<bool>,
    mut focused: Signal<bool>,
    finish: Callback<bool>,
) -> crate::motion::Mount {
    let check = use_callback(move |el: Host| {
        let next = el
            .closest(r#"[data-flow="off"],[data-no-glide]"#)
            .ok()
            .flatten()
            .is_some();
        if *quiet.peek() != next {
            quiet.set(next);
        }
    });
    let focus = use_callback(move |value| focused.set(value));
    use_behaviour(move |host| {
        let el: Host = host.into();
        check.call(el.clone());
        let root = el.clone();
        let observer = dom::Mutations::new(move |_| check.call(root.clone()));
        if let Some(obs) = &observer {
            let mut ancestor = Some(el.clone());
            while let Some(node) = ancestor {
                obs.attributes(&node, &["data-flow", "data-no-glide"]);
                ancestor = node.parent_element();
            }
        }
        let enter = dom::capture(&el, "focus", move |_: web_sys::FocusEvent| focus.call(true));
        let root = el.clone();
        let leave = dom::capture(&el, "blur", move |event: web_sys::FocusEvent| {
            let next = event
                .related_target()
                .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
            if !root.contains(next.as_ref()) {
                focus.call(false);
            }
        });
        let blur = dom::window()
            .map(|w| dom::listen(&w, "blur", move |_: web_sys::Event| finish.call(true)));
        let visibility = dom::document().map(|doc| {
            dom::listen(&doc, "visibilitychange", move |_: web_sys::Event| {
                if dom::hidden() {
                    finish.call(true)
                }
            })
        });
        (observer, enter, leave, blur, visibility)
    })
}

fn pointer(event: &PointerEvent) -> Option<web_sys::PointerEvent> {
    event.data().downcast::<web_sys::PointerEvent>().cloned()
}

/// Draws an accessible phrase once and repeats decorative copies along an SVG path.
/// Pair automatic travel with a visible pause control.
#[component]
pub fn TextRibbon(
    /// Phrase to display and announce.
    #[props(into)]
    text: String,
    /// Path geometry.
    #[props(default)]
    shape: TextRibbonShape,
    /// Opt in to automatic travel.
    #[props(default)]
    auto: bool,
    /// Suspend automatic travel while preserving manual positioning.
    #[props(default)]
    paused: bool,
    /// SVG units per second, bounded to 0–120.
    #[props(default = 28.)]
    speed: f64,
    /// Control the heading externally, or omit for local gesture control.
    direction: Option<TextRibbonDirection>,
    /// Called when a gesture requests a different heading.
    on_direction_change: Option<Callback<TextRibbonDirection>>,
    /// Bend of the wave or arch from flat to full.
    #[props(default = 1.)]
    curvature: f64,
    /// Response to non-touch hover.
    #[props(default)]
    hover_behavior: TextRibbonHoverBehavior,
    /// Enable pointer and keyboard positioning.
    #[props(default)]
    draggable: bool,
    /// Letter size in SVG units, bounded to 24–56.
    #[props(default = 40.)]
    font_size: f64,
    /// Delimiter between copies.
    #[props(into, default = " · ".to_string())]
    separator: String,
    /// Draw the guide under the words.
    #[props(default = true)]
    guide: bool,
    /// Guide accent.
    #[props(default)]
    tone: TextRibbonTone,
    /// Additional attributes and event handlers on the host.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    use TextRibbonDirection::{Backward, Forward};
    use TextRibbonHoverBehavior::{Pause, Quicken, Slow};
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    let id = use_hook(|| format!("ribbon-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let size = bounded(font_size, 24., 56., 40.);
    let pace = bounded(speed, 0., 120., 28.);
    let content = if text.trim().is_empty() {
        String::new()
    } else {
        format!("{text}{separator}")
    };
    let empty = content.is_empty();
    let circle = shape == TextRibbonShape::Circle;
    let mut nodes = use_signal(|| None::<Nodes>);
    let travel = use_hook(|| Rc::new(Travel::default()));
    let (unit, count) = use_measure(nodes, shape, &content, size, curvature, travel.clone());
    let (watch, stage) = use_motion_visibility();
    let timing = use_choreography();
    let quiet = use_signal(|| false);
    let focused = use_signal(|| false);
    let mut hovered = use_signal(|| false);
    let mut drag = use_hook(|| CopyValue::new(None::<Drag>));
    let mut dragging = use_signal(|| false);
    let mut local = use_signal(|| Forward);
    let heading = match direction {
        Some(value) => value,
        None => local(),
    };
    let change = use_callback(move |next| {
        if direction.is_none() {
            local.set(next);
        }
        if next != heading
            && let Some(cb) = on_direction_change
        {
            cb.call(next);
        }
    });
    let finish = use_callback(move |cancelled: bool| {
        let Some(g) = drag.write().take() else { return };
        dragging.set(false);
        if !cancelled && g.distance.abs() > 2. {
            change.call(if g.distance < 0. { Forward } else { Backward });
        }
        if let Some(n) = nodes.peek().as_ref()
            && n.host.has_pointer_capture(g.id)
        {
            let _ = n.host.release_pointer_capture(g.id);
        }
    });
    let boundaries = use_boundaries(quiet, focused, finish);
    let visible = stage();
    use_effect(use_reactive(
        (&draggable, &visible.in_view),
        move |(enabled, in_view)| {
            if !enabled || !in_view {
                finish.call(true);
            }
        },
    ));
    let dragging_now = dragging() && draggable && visible.in_view;
    let hover_paused = hovered() && hover_behavior == Pause;
    let running = auto
        && !paused
        && !hover_paused
        && !focused()
        && !dragging_now
        && !timing().quiet
        && !quiet()
        && visible.enabled
        && visible.in_view
        && unit > 0.
        && pace > 0.;
    let multiplier = match (hovered(), hover_behavior) {
        (true, Slow) => 0.25,
        (true, Quicken) => 2.,
        _ => 1.,
    };
    travel
        .target
        .set((pace * multiplier).min(120.) * if heading == Forward { 1. } else { -1. });
    let mut ticker = use_hook(|| CopyValue::new(None::<frame::Ticker>));
    let playback = travel.clone();
    use_effect(use_reactive((&running, &unit), move |(active, period)| {
        ticker.set(None);
        if active && let Some(n) = nodes() {
            ticker.set(Some(playback.clone().play(n.words, period)));
        } else {
            playback.velocity.set(0.);
        }
    }));
    let shift = use_callback(move |distance: Option<f64>| {
        if let Some(n) = nodes.peek().as_ref() {
            let phase = travel.phase.get();
            travel.paint(
                &n.words,
                move_ribbon_phase(phase, distance.unwrap_or(-phase), unit),
            );
        }
    });
    let mount = use_callback(move |event: MountedEvent| {
        if let Some(el) = event.data().downcast::<Host>() {
            nodes.set(Nodes::read(el.clone()));
        }
        watch.call(event.clone());
        boundaries.call(event);
    });
    let enter = use_callback(move |event: PointerEvent| {
        if event.default_action_enabled()
            && pointer(&event)
                .is_some_and(|e| !e.default_prevented() && e.pointer_type() != "touch")
        {
            hovered.set(true);
        }
    });
    let down = use_callback(move |event: PointerEvent| {
        if !draggable || empty || drag.read().is_some() || !event.default_action_enabled() {
            return;
        }
        let Some(e) = pointer(&event) else { return };
        if e.default_prevented() || !e.is_primary() || e.button() != 0 {
            return;
        }
        let Some(n) = nodes.peek().clone() else {
            return;
        };
        let (x, y) = dom::position(&e);
        let id = e.pointer_id();
        drag.set(Some(Drag {
            id,
            x,
            y,
            distance: 0.,
            claimed: e.pointer_type() != "touch",
        }));
        let _ = n.host.set_pointer_capture(id);
        dragging.set(true);
    });
    let motion = use_callback(move |event: PointerEvent| {
        let Some(mut g) = *drag.read() else { return };
        let Some(e) = pointer(&event) else { return };
        if g.id != e.pointer_id() || !event.default_action_enabled() || e.default_prevented() {
            return;
        }
        let (x, y) = dom::position(&e);
        let (dx, dy) = (x - g.x, y - g.y);
        if !g.claimed {
            if dy.abs() > 6. && dy.abs() > dx.abs() {
                finish.call(true);
                return;
            }
            if dx.abs() < 6. {
                return;
            }
            g.claimed = true;
        }
        let Some(n) = nodes.peek().clone() else {
            return;
        };
        let width = n.host.get_bounding_client_rect().width().max(1.);
        let units = if circle { 280. } else { 640. };
        shift.call(Some(-dx * units / width));
        g.distance += dx;
        g.x = x;
        g.y = y;
        drag.set(Some(g));
    });
    let end = use_callback(move |(event, lost): (PointerEvent, bool)| {
        let Some(e) = pointer(&event) else { return };
        if drag.read().is_some_and(|g| g.id == e.pointer_id()) {
            finish.call(lost || !event.default_action_enabled() || e.default_prevented());
        }
    });
    let key = use_callback(move |event: KeyboardEvent| {
        if !draggable || !event.default_action_enabled() {
            return;
        }
        let data = event.data();
        let Some(e) = data.downcast::<web_sys::KeyboardEvent>() else {
            return;
        };
        if e.default_prevented() || e.alt_key() || e.ctrl_key() || e.meta_key() {
            return;
        }
        let Some(n) = nodes.peek().clone() else {
            return;
        };
        if e.target().as_ref() != Some(n.host.as_ref()) {
            return;
        }
        match e.key().as_str() {
            "ArrowLeft" | "ArrowRight" => {
                event.prevent_default();
                let forward = e.key() == "ArrowLeft";
                let step = size * if e.shift_key() { 2. } else { 1. };
                shift.call(Some(if forward { step } else { -step }));
                change.call(if forward { Forward } else { Backward });
            }
            "Home" => {
                event.prevent_default();
                shift.call(None);
            }
            _ => {}
        }
    });
    let mut base = attributes!(div {
        role: draggable.then_some("group"),
        tabindex: draggable.then_some("0"),
        "aria-label": draggable.then_some("Move text ribbon"),
        "aria-keyshortcuts": draggable.then_some("ArrowLeft ArrowRight Home"),
        "data-slot": "text-ribbon",
        "data-shape": shape.name(),
        "data-tone": tone.name(),
        "data-running": if running { "true" } else { "false" },
        "data-draggable": draggable.then_some("true"),
        "data-dragging": dragging_now.then_some("true"),
        "data-direction": if heading == Forward { "forward" } else { "backward" },
        class: "v-text-ribbon",
        onmounted: mount,
        onpointerenter: enter,
        onpointerleave: move |_| hovered.set(false),
        onpointerdown: down,
        onpointermove: motion,
        onpointerup: move |e| end.call((e, false)),
        onpointercancel: move |_| finish.call(true),
        onlostpointercapture: move |e| end.call((e, true)),
        onkeydown: key,
    });
    base.push(style("--ribbon-size", format!("{size}px")));
    let words = content.repeat(count);
    rsx! {
        div { ..merge(vec![base, attributes]),
            span { class: "v-text-ribbon__accessible", "{text}" }
            svg {
                view_box: if circle { "180 0 280 280" } else { "0 0 640 280" },
                "aria-hidden": "true",
                "focusable": "false",
                defs { path { id: "{id}", d: text_ribbon_path(shape, curvature) } }
                if guide {
                    r#use { href: "#{id}", class: "v-text-ribbon__guide" }
                }
                text { class: "v-text-ribbon__sample", "xml:space": "preserve", "{content}" }
                text {
                    class: "v-text-ribbon__words",
                    "xml:space": "preserve",
                    text_length: (unit > 0.).then_some(unit * count as f64),
                    length_adjust: "spacingAndGlyphs",
                    textPath { href: "#{id}", start_offset: "0", "{words}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copies_cover_the_full_negative_offset_cycle() {
        for path in [608., 940., 1300.] {
            for phrase in [12., 250., 2000.] {
                let count = ribbon_copies(path, phrase);
                assert!(count as f64 * phrase - phrase >= path);
                assert!(count <= 200);
            }
        }
        assert_eq!(ribbon_copies(f64::NAN, 0.), 1);
    }
    #[test]
    fn dragging_wraps_and_curves_are_bounded() {
        assert_eq!(move_ribbon_phase(28., -1000., 300.), 228.);
        assert_eq!(move_ribbon_phase(228., 1000., 300.), 28.);
        assert_eq!(move_ribbon_phase(2., f64::INFINITY, 300.), 0.);
        use TextRibbonShape::*;
        assert_eq!(text_ribbon_path(Wave, -4.), text_ribbon_path(Wave, 0.));
        assert_eq!(text_ribbon_path(Arch, 4.), text_ribbon_path(Arch, 1.));
        assert!(text_ribbon_path(Circle, 1.).ends_with('Z'));
    }
    #[test]
    fn playback_wraps_both_ways_and_caps_stalls() {
        assert_eq!(advance_ribbon_phase(249., 0.05, 40., 250.), 1.);
        assert_eq!(advance_ribbon_phase(1., 0.05, -40., 250.), 249.);
        assert_eq!(advance_ribbon_phase(10., 900., 40., 250.), 12.);
        assert_eq!(advance_ribbon_phase(10., 0.03, 40., 0.), 0.);
    }
    #[test]
    fn closed_periods_meet_at_phrase_boundaries() {
        for width in [400., 720., 1200.] {
            let unit = ribbon_period(1200., width, true);
            assert_eq!(1200. / unit, (1200. / unit).round());
        }
        assert_eq!(ribbon_period(1200., 720., false), 720.);
        assert_eq!(ribbon_period(1200., 9000., true), 9000.);
    }
}
