//! A group of controls whose active item sits on one surface that travels between them.
//!
//! The group gets three layers as its first children: the travelling surface, a preview under the
//! pointer and a trail. Dioxus does not know them, as with the outlines in `morph`. The stylesheet
//! paints them from custom properties on the group, which are all that moves.

use super::{
    dom::{self, ElementExt, Listener, Mutations, Resizes, StyleExt, Visibility},
    flow::{self, DISABLED, Follower, Shared},
    lane::LiveLane,
    store,
    timer::{self, Timer},
};
use crate::motion::{
    animation::Transition,
    choreography::{duration, ease, paced, spring},
    geometry::{fixed, js_round},
    settings::FlowVariant,
};
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::{Rc, Weak},
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, Event, FocusEvent, HtmlElement, KeyboardEvent, Node, PointerEvent};

const GROUPS: &str = r#"[role="tablist"],[data-filters],.v-seg,.v-pager,.v-weekdays,.v-tabs,.v-nav,.v-quest__opts,.v-iradios,.v-menu,.v-cmd__list,.v-list,.v-carousel__dots,.v-cal__grid,[data-flow-group],[data-flow-fields],[data-flow-owned]"#;
/// Groups whose items are not found by [`ITEMS`].
const SPECIAL: [(&str, &str); 5] = [
    (".v-menu", ".v-menu__item"),
    (".v-cmd__list", ".v-menu__item"),
    (".v-list", ".v-item"),
    (".v-carousel__dots", "button"),
    (".v-cal__grid", ".v-cal__d"),
];
const ITEMS: &str = r#"button,[role="tab"],label,.v-nav__item,.v-item,[role="radio"]"#;
const FIELDS: &str = ".v-input,.v-textarea,.v-igroup,.v-native,.v-otp input";
const ACTIVE: &str = r#"[aria-selected="true"],[aria-pressed="true"],[aria-checked="true"],[aria-current="page"],[aria-current="true"],[aria-current="step"],.-on,.-selected,label:has(input:checked),[data-state="active"],[data-state="on"],[data-state="checked"]"#;
const MENU: &str = r#".v-menu,.v-cmd__list,[role="menu"],[role="listbox"]"#;
const LAYERS: [&str; 3] = ["v-glide__pill", "v-glide__hover", "v-glide__trail"];
const PHASES: [&str; 4] = ["-phase1", "-gather", "-shoot", "-lead"];
/// Attributes the group writes on its host. Suspending restores the first three.
const OWNED: [&str; 5] = [
    "data-flow-kind",
    "data-flow-v",
    "data-dir",
    "data-flow-owned",
    "data-flow-engine",
];

/// What the travelling surface of a group looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowKind {
    /// Behind the whole item.
    Pill,
    /// A line below the item.
    Bar,
    /// Behind the field that has focus.
    Fill,
}

/// How to find the items of a group. Everything has a default that suits the group's markup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlowOptions {
    /// The look of the travelling surface.
    pub kind: Option<FlowKind>,
    /// A CSS selector for the items.
    pub items: Option<&'static str>,
    /// A CSS selector for the item the surface belongs to.
    pub active: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct Place {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    radius: String,
}

impl Place {
    fn geometry_differs(&self, other: &Self) -> bool {
        [
            self.x - other.x,
            self.y - other.y,
            self.w - other.w,
            self.h - other.h,
        ]
        .iter()
        .any(|d| d.abs() > 0.5)
    }
    fn differs(&self, other: &Self) -> bool {
        self.geometry_differs(other) || self.radius != other.radius
    }
    /// A round drop in the middle, `size` across.
    fn drop(&self, size: f64) -> Self {
        Self {
            x: self.x + self.w / 2.0 - size / 2.0,
            y: self.y + self.h / 2.0 - size / 2.0,
            w: size,
            h: size,
            radius: "999px".into(),
        }
    }
    fn union(&self, other: &Self) -> Self {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Self {
            x,
            y,
            w: (self.x + self.w).max(other.x + other.w) - x,
            h: (self.y + self.h).max(other.y + other.h) - y,
            radius: self.radius.clone(),
        }
    }
}

/// Distinguishes an explicit square (`0px`) surface from an unspecified radius, which falls back
/// to a pill (`999px`).
fn resolve_item_radius(
    computed_radius: &str,
    control_radius_var: &str,
    inline_radius: &str,
    explicit_surface: bool,
) -> String {
    let trimmed = computed_radius.trim();
    let is_zero = trimmed.is_empty()
        || trimmed
            .split_ascii_whitespace()
            .all(|token| matches!(token, "0" | "0px"));
    if !is_zero {
        return trimmed.to_string();
    }
    if !control_radius_var.trim().is_empty() || !inline_radius.trim().is_empty() || explicit_surface
    {
        "0px".to_string()
    } else {
        "999px".to_string()
    }
}

fn parse_style_declarations(text: Option<&str>) -> Vec<(String, &str)> {
    let mut entries = Vec::new();
    let Some(text) = text else {
        return entries;
    };
    for part in text.split(';') {
        let Some((name, value)) = part.split_once(':') else {
            continue;
        };
        let key = name.trim().to_ascii_lowercase();
        if !key.is_empty() {
            entries.push((key, value.trim()));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    entries
}

fn is_engine_owned_style_prop(name: &str) -> bool {
    name.starts_with("--glide-")
        || name.starts_with("--hov-")
        || name.starts_with("--trail-")
        || name.starts_with("--flow-")
        || matches!(
            name,
            "--mpad"
                | "--mfill"
                | "--mstroke"
                | "transform"
                | "scale"
                | "opacity"
                | "transition-property"
        )
}

/// Returns `true` when two inline style strings differ only in engine-owned animation properties.
fn style_diff_is_engine_only(old: Option<&str>, new: Option<&str>) -> bool {
    let filter = |text| {
        parse_style_declarations(text)
            .into_iter()
            .filter(|(name, _)| !is_engine_owned_style_prop(name))
            .collect::<Vec<_>>()
    };
    filter(old) == filter(new)
}

fn is_inherited_surface_style_prop(name: &str) -> bool {
    name == "--v-control-radius"
        || name.starts_with("--v-cut-")
        || name.starts_with("--v-density")
        || name == "border-radius"
        || name.starts_with("border-start-")
        || name.starts_with("border-end-")
}

/// Returns `true` when two ancestor inline style strings differ in inherited radius, cut, or
/// density properties.
fn style_diff_affects_inherited_surface(old: Option<&str>, new: Option<&str>) -> bool {
    let filter = |text| {
        parse_style_declarations(text)
            .into_iter()
            .filter(|(name, _)| is_inherited_surface_style_prop(name))
            .collect::<Vec<_>>()
    };
    filter(old) != filter(new)
}

/// The spring each character travels with.
fn travel(variant: FlowVariant, speed: f64) -> Transition {
    use FlowVariant::*;
    let spring = match variant {
        Glide | Off => (420.0, 38.0, 0.8),
        Stretch => (330.0, 30.0, 0.9),
        Jelly => (235.0, 20.0, 1.0),
        Comet => (370.0, 31.0, 0.8),
        Drop => (310.0, 27.0, 0.9),
        Rubber => (270.0, 23.0, 1.0),
        Pebble => (230.0, 27.0, 1.1),
        Ripple => (350.0, 33.0, 0.9),
        Halo => (285.0, 31.0, 1.0),
    };
    paced(spring, speed)
}

/// Inline custom properties of the group, with what was there before.
struct Styles {
    el: HtmlElement,
    original: RefCell<Vec<(String, String)>>,
}

impl Styles {
    fn write(&self, name: &str, value: &str) {
        let current = self.el.inline(name);
        let mut original = self.original.borrow_mut();
        if !original.iter().any(|(known, _)| known == name) {
            original.push((name.into(), current.clone()));
        }
        if current != value {
            let style = self.el.style();
            let _ = if value.is_empty() {
                style.remove_property(name).map(|_| ())
            } else {
                style.set_property(name, value)
            };
        }
    }
    fn restore(&self) {
        for (name, value) in &*self.original.borrow() {
            self.el.style_to(name, value);
        }
    }
}

/// One layer (`span.v-glide__pill`, `.v-glide__hover`, or `.v-glide__trail`): x, y, width, height
/// and opacity. Writes directly onto the layer element so per-frame updates invalidate only the
/// layer and its inner `<i>` instead of every descendant of the group host.
struct Layer {
    el: HtmlElement,
    radius_prop: String,
    last_radius: RefCell<String>,
    lanes: [LiveLane; 5],
    placed: Cell<bool>,
}

/// Formats integer thousandths (`milli / 1000`) with a suffix, matching `js_round(v * 1e3) / 1e3`
/// without `core::fmt::float`.
fn format_milli(out: &mut String, milli: i64, unit: &str) {
    out.clear();
    if milli < 0 {
        out.push('-');
    }
    let abs = milli.unsigned_abs();
    let whole = abs / 1000;
    let frac = (abs % 1000) as u16;
    use std::fmt::Write;
    let _ = write!(out, "{whole}");
    if frac != 0 {
        out.push('.');
        if frac.is_multiple_of(100) {
            out.push((b'0' + (frac / 100) as u8) as char);
        } else if frac.is_multiple_of(10) {
            out.push((b'0' + (frac / 100) as u8) as char);
            out.push((b'0' + ((frac / 10) % 10) as u8) as char);
        } else {
            out.push((b'0' + (frac / 100) as u8) as char);
            out.push((b'0' + ((frac / 10) % 10) as u8) as char);
            out.push((b'0' + (frac % 10) as u8) as char);
        }
    }
    out.push_str(unit);
}

impl Layer {
    fn new(prefix: &'static str, el: HtmlElement) -> Rc<Self> {
        let lanes = ["x", "y", "w", "h", "o"].map(|key| {
            let name = format!("--{prefix}-{key}");
            let target = el.clone();
            let clamp_zero = matches!(key, "w" | "h");
            let unit = if key == "o" { "" } else { "px" };
            let last_milli = Cell::new(None::<i64>);
            let scratch = RefCell::new(String::with_capacity(16));
            LiveLane::new(0.0, move |value| {
                // A reversal may overshoot below nothing.
                let value = if clamp_zero { value.max(0.0) } else { value };
                let milli = js_round(value * 1e3) as i64;
                if last_milli.replace(Some(milli)) == Some(milli) {
                    return;
                }
                let mut buf = scratch.borrow_mut();
                format_milli(&mut buf, milli, unit);
                let _ = target.style().set_property(&name, &buf);
            })
        });
        Rc::new(Self {
            el,
            radius_prop: format!("--{prefix}-r"),
            last_radius: RefCell::new(String::new()),
            lanes,
            placed: Cell::new(false),
        })
    }

    fn paint(&self, place: &Place, immediate: bool, transition: Transition, speed: f64) {
        let immediate = !self.placed.replace(true) || immediate;
        for (lane, value) in self.lanes.iter().zip([place.x, place.y, place.w, place.h]) {
            if immediate {
                lane.jump(value);
            } else {
                lane.to(value, transition, || {});
            }
        }
        let mut last_radius = self.last_radius.borrow_mut();
        if *last_radius != place.radius {
            let _ = self
                .el
                .style()
                .set_property(&self.radius_prop, &place.radius);
            last_radius.clear();
            last_radius.push_str(&place.radius);
        }
        if immediate {
            self.lanes[4].jump(1.0);
        } else {
            self.lanes[4].to(1.0, Transition::tween(0.12 / speed, ease::OUT), || {});
        }
    }

    /// Fades out, then gives up its place: a transparent layer still takes part in scrolling.
    fn hide(self: &Rc<Self>, immediate: bool) {
        if !self.placed.get() && self.lanes[4].get() == 0.0 {
            return;
        }
        if immediate {
            self.lanes[4].jump(0.0);
            return self.clear();
        }
        let layer = Rc::downgrade(self);
        self.lanes[4].to(
            0.0,
            Transition::tween(duration::QUICK, ease::OUT),
            move || {
                if let Some(layer) = layer.upgrade() {
                    layer.clear();
                }
            },
        );
    }

    fn clear(&self) {
        self.lanes[..4].iter().for_each(|lane| lane.jump(0.0));
        self.placed.set(false);
    }

    fn stop(&self) {
        self.lanes.iter().for_each(LiveLane::stop);
    }

    fn is_running(&self) -> bool {
        self.lanes[..4].iter().any(LiveLane::is_running)
    }
}

/// Whether `item` is laid out, interactive, and not clipped out by a collapsing disclosure.
fn item_visible(item: &Element) -> bool {
    if item
        .within(r#"[hidden],[inert],[aria-hidden="true"]"#)
        .is_some()
        || item.get_client_rects().length() == 0
    {
        return false;
    }
    if let Some(disclosure) =
        item.within(r#"[data-slot="collapsible-content"],[data-slot="accordion-content"]"#)
    {
        // A top-layer overlay opened from inside a disclosure keeps that DOM ancestor while
        // visually escaping its clip box; only clip items that stay inside the disclosure layer.
        let top_layer_inside_disclosure = item
            .within(r#"[popover="manual"],[data-radix-popper-content-wrapper]"#)
            .is_some_and(|overlay| disclosure.contains(Some(&overlay)));
        if !top_layer_inside_disclosure {
            let clip = disclosure.get_bounding_client_rect();
            let rect = item.get_bounding_client_rect();
            if rect.bottom() > clip.bottom() + 1.0 || rect.top() < clip.top() - 1.0 {
                return false;
            }
        }
    }
    true
}

/// The give of the surface as it arrives. Dropping it puts the element back.
struct Landing {
    _lane: LiveLane,
    bloom: Option<(LiveLane, HtmlElement)>,
    el: HtmlElement,
    transform: String,
}

impl Landing {
    fn new(el: &HtmlElement, variant: FlowVariant, horizontal: bool, allow_bloom: bool) -> Self {
        use FlowVariant::*;
        let flow = store::settings().flow;
        // Only these characters offer an intensity; the rest land at their authored strength.
        let intensity = if matches!(variant, Jelly | Pebble | Ripple | Halo) {
            flow.intensity.min(2.0)
        } else {
            1.0
        };
        let stretch = intensity
            * match variant {
                Jelly => 0.13,
                Drop => -0.08,
                Pebble => 0.07,
                _ => 0.045,
            };
        let (along, across) = (stretch, -stretch * 0.55);
        let (x, y) = if horizontal {
            (along, across)
        } else {
            (across, along)
        };
        let transform = el.inline("transform");
        let base = match transform.as_str() {
            "" | "none" => String::new(),
            transform => format!("{transform} "),
        };
        let painted = el.clone();
        let paint = move |progress: f64| {
            let left = 1.0 - progress;
            let skew = if variant == Pebble {
                format!(" skewX({}deg)", -4.0 * intensity * left)
            } else {
                String::new()
            };
            painted.style_to(
                "transform",
                &format!(
                    "{base}scaleX({}) scaleY({}){skew}",
                    1.0 + x * left,
                    1.0 + y * left
                ),
            );
        };
        let lane = LiveLane::new(0.0, paint);
        lane.jump(0.0);
        let (done, original) = (el.clone(), transform.clone());
        lane.to(1.0, paced(spring::EXPRESSIVE, flow.speed), move || {
            done.style_to("transform", &original);
        });
        let blooms = allow_bloom && matches!(variant, Ripple | Halo) && intensity > 0.0;
        Self {
            _lane: lane,
            bloom: blooms
                .then(|| bloom(el, variant == Ripple, intensity, flow.speed))
                .flatten(),
            el: el.clone(),
            transform,
        }
    }
}

impl Drop for Landing {
    fn drop(&mut self) {
        self.el.style_to("transform", &self.transform);
        if let Some((_, aura)) = &self.bloom {
            aura.remove();
        }
    }
}

/// Computes bounded `(scale_x, scale_y)` factors so the outer bloom stays within ~12px per edge
/// on wide rows (e.g. sidebar items or wide tabs) while matching `1 + 0.3 * intensity` on compact pills.
fn bloom_target_scale(width: f64, height: f64, intensity: f64) -> (f64, f64) {
    let max_expand = 24.0 * intensity;
    let cap = 0.3 * intensity;
    let dx = if width > 1.0 {
        (max_expand / width).min(cap)
    } else {
        cap
    };
    let dy = if height > 1.0 {
        (max_expand / height).min(cap)
    } else {
        cap
    };
    (1.0 + dx, 1.0 + dy)
}

/// A ring or glow that opens outwards. Intensity sizes it.
fn bloom(
    el: &HtmlElement,
    ring: bool,
    intensity: f64,
    speed: f64,
) -> Option<(LiveLane, HtmlElement)> {
    let aura: HtmlElement = dom::document()?
        .create_element("span")
        .ok()?
        .dyn_into()
        .ok()?;
    let rect = el.get_bounding_client_rect();
    let (sx, sy) = bloom_target_scale(rect.width(), rect.height(), intensity);
    let shadow = if ring {
        format!("inset 0 0 0 {}px", 1.0 + intensity)
    } else {
        format!("0 0 {}px {}px", 12.0 * intensity, 4.0 * intensity)
    };
    aura.attr(
        "style",
        &format!("position:absolute;inset:0;border-radius:inherit;pointer-events:none;box-shadow:{shadow} var(--v-pink)"),
    );
    let _ = el.append_child(&aura);
    let painted = aura.clone();
    let lane = LiveLane::new(0.0, move |progress| {
        painted.style_to(
            "transform",
            &format!(
                "scale({}, {})",
                1.0 + (sx - 1.0) * progress,
                1.0 + (sy - 1.0) * progress
            ),
        );
        painted.style_to("opacity", &(0.6 * (1.0 - progress)).to_string());
    });
    lane.jump(0.0);
    let done = aura.clone();
    lane.to(
        1.0,
        Transition::tween(0.5 / speed, ease::SETTLE),
        move || done.remove(),
    );
    Some((lane, aura))
}

/// Milliseconds of a phase, cached from the root stylesheet.
fn token(name: &'static str, fallback: f64) -> f64 {
    store::root_token_ms(name, fallback)
}

struct Group {
    this: Weak<Self>,
    el: HtmlElement,
    kind: FlowKind,
    options: FlowOptions,
    items: &'static str,
    is_menu: bool,
    attributes: Vec<(&'static str, Option<String>)>,
    /// The caller put the marker class there, so it stays.
    was_glide: bool,
    styles: Rc<Styles>,
    /// Pill, hover and trail.
    layers: [HtmlElement; 3],
    glide: Rc<Layer>,
    hover: Rc<Layer>,
    trail: Rc<Layer>,
    landing: RefCell<Option<Landing>>,
    previewed: RefCell<Option<Element>>,
    phases: RefCell<Vec<Timer>>,
    /// The active item, and the marker attribute it had before.
    marked: RefCell<Option<(HtmlElement, Option<String>)>>,
    previous: RefCell<Option<Place>>,
    /// Longer journeys take a little longer.
    stretch: Cell<f64>,
    resized: RefCell<Option<Timer>>,
    still: RefCell<Option<Timer>>,
    attached: Cell<bool>,
    reseat: Cell<bool>,
    initial: Cell<bool>,
    in_view: Cell<bool>,
    pointer_down: Cell<bool>,
    guards: RefCell<Guards>,
}

const AROUND_ATTRS: &[&str] = &[
    "data-flow",
    "data-no-glide",
    "hidden",
    "open",
    "data-state",
    "data-density",
];

struct PendingGroup {
    group: Weak<Group>,
    resolve: bool,
    animate: bool,
}

#[derive(Default)]
struct FlowBatch {
    pending: RefCell<Vec<PendingGroup>>,
    scheduled: Cell<bool>,
    closure: OnceCell<Closure<dyn FnMut(JsValue)>>,
}

thread_local! {
    static FLOW_BATCH: FlowBatch = const {
        FlowBatch {
            pending: RefCell::new(Vec::new()),
            scheduled: Cell::new(false),
            closure: OnceCell::new(),
        }
    };
}

fn schedule_group(group: &Rc<Group>, resolve: bool, animate: bool) {
    let weak = Rc::downgrade(group);
    FLOW_BATCH.with(|batch| {
        let mut pending = batch.pending.borrow_mut();
        if let Some(entry) = pending.iter_mut().find(|item| item.group.ptr_eq(&weak)) {
            entry.resolve |= resolve;
            entry.animate |= animate;
        } else {
            pending.push(PendingGroup {
                group: weak,
                resolve,
                animate,
            });
        }
        drop(pending);
        if batch.scheduled.replace(true) {
            return;
        }
        let cb = batch
            .closure
            .get_or_init(|| Closure::new(|_: JsValue| flush_group_batch()));
        let _ = js_sys::Promise::resolve(&JsValue::UNDEFINED).then(cb);
    });
}

fn flush_group_batch() {
    let pending: Vec<PendingGroup> = FLOW_BATCH.with(|batch| {
        batch.scheduled.set(false);
        std::mem::take(&mut *batch.pending.borrow_mut())
    });
    if pending.is_empty() {
        return;
    }
    let mut seated: Vec<(Rc<Group>, bool, Vec<HtmlElement>)> = Vec::new();
    for entry in pending {
        let Some(group) = entry.group.upgrade() else {
            continue;
        };
        if entry.resolve {
            if !group.prepare_resolve() {
                continue;
            }
        } else if flow::variant(&group.el) == FlowVariant::Off {
            group.suspend();
            continue;
        }
        if !group.el.is_connected() {
            continue;
        }
        if let Some(candidates) = group.seat() {
            let animate = entry.animate && !group.reseat.replace(false) && !group.initial.get();
            seated.push((group, animate, candidates));
        }
    }
    // Read phase: compute all active rects and radii before any group writes styles or attributes.
    let plans: Vec<(Rc<Group>, PlacementPlan)> = seated
        .into_iter()
        .map(|(group, animate, candidates)| {
            let plan = group.read_placement(&candidates, animate);
            (group, plan)
        })
        .collect();
    // Write phase.
    for (group, plan) in plans {
        group.apply_placement(plan);
    }
}

enum PlacementPlan {
    Clear,
    Keep,
    Initial {
        active: HtmlElement,
        mark_active: bool,
        place: Place,
    },
    RadiusOnly {
        active: HtmlElement,
        mark_active: bool,
        place: Place,
    },
    Reposition {
        active: HtmlElement,
        mark_active: bool,
        place: Place,
        animate: bool,
    },
    Travel {
        active: HtmlElement,
        mark_active: bool,
        place: Place,
        origin: Place,
        variant: FlowVariant,
    },
}

fn is_morph_node(node: &Node) -> bool {
    node.dyn_ref::<Element>().is_some_and(|el| {
        el.tag_name().eq_ignore_ascii_case("svg") && el.class_list().contains("v-morph")
    })
}

fn is_morph_child_list(record: &web_sys::MutationRecord) -> bool {
    if record.type_() != "childList" {
        return false;
    }
    let added = record.added_nodes();
    let removed = record.removed_nodes();
    let total = added.length() + removed.length();
    if total == 0 {
        return false;
    }
    let all_morph = |list: web_sys::NodeList| {
        (0..list.length()).all(|i| list.item(i).is_some_and(|node| is_morph_node(&node)))
    };
    all_morph(added) && all_morph(removed)
}

#[derive(Default)]
struct Guards {
    _listeners: Vec<Listener>,
    _mutations: Vec<Mutations>,
    _ancestor_watch: Option<dom::AncestorWatch>,
    _resizes: Option<Resizes>,
    _visibility: Option<Visibility>,
    _fonts_ready: Option<dom::FontsReadyGuard>,
}

/// A running group. Dropping it restores the host.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct FlowGroup {
    group: Rc<Group>,
    _shared: Shared,
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount(el: HtmlElement, options: FlowOptions) -> Option<FlowGroup> {
    let shared = flow::acquire();
    let kind = options.kind.unwrap_or_else(|| {
        if el.has_attribute("data-flow-fields") {
            FlowKind::Fill
        } else if el.class_list().contains("-underline") {
            FlowKind::Bar
        } else {
            FlowKind::Pill
        }
    });
    let special = || SPECIAL.iter().find(|(group, _)| el.is(group));
    let items = options.items.unwrap_or_else(|| match kind {
        FlowKind::Fill => FIELDS,
        _ => special().map_or(ITEMS, |(_, items)| items),
    });
    let document = dom::document()?;
    let layer = |class: &str| -> Option<HtmlElement> {
        let span: HtmlElement = document.create_element("span").ok()?.dyn_into().ok()?;
        span.set_class_name(class);
        span.attr("aria-hidden", "true");
        let _ = span.append_child(&*document.create_element("i").ok()?);
        Some(span)
    };
    let styles = Rc::new(Styles {
        el: el.clone(),
        original: RefCell::default(),
    });
    let layers = [layer(LAYERS[0])?, layer(LAYERS[1])?, layer(LAYERS[2])?];
    let group = Rc::new_cyclic(|this| Group {
        this: this.clone(),
        kind,
        options,
        items,
        is_menu: el.is(MENU),
        attributes: OWNED.map(|name| (name, el.get_attribute(name))).to_vec(),
        was_glide: el.class_list().contains("v-glide"),
        glide: Layer::new("glide", layers[0].clone()),
        hover: Layer::new("hov", layers[1].clone()),
        trail: Layer::new("trail", layers[2].clone()),
        layers,
        styles,
        landing: RefCell::default(),
        previewed: RefCell::default(),
        phases: RefCell::default(),
        marked: RefCell::default(),
        previous: RefCell::default(),
        stretch: Cell::new(1.0),
        resized: RefCell::default(),
        still: RefCell::default(),
        attached: Cell::new(false),
        reseat: Cell::new(false),
        initial: Cell::new(true),
        in_view: Cell::new(true),
        pointer_down: Cell::new(false),
        guards: RefCell::default(),
        el,
    });
    group.el.attr("data-flow-owned", "");
    group.el.attr("data-flow-engine", "motion");
    group.watch();
    let follower: Rc<dyn Follower> = group.clone();
    flow::follow(Rc::downgrade(&follower));
    schedule_group(&group, true, false);
    group.await_fonts();
    Some(FlowGroup {
        group,
        _shared: shared,
    })
}

impl Drop for FlowGroup {
    fn drop(&mut self) {
        let group = &self.group;
        group.guards.take();
        group.suspend();
        for timer in [&group.resized, &group.still] {
            timer.take();
        }
        for (name, value) in &group.attributes {
            restore(&group.el, name, value.as_deref());
        }
    }
}

fn restore(el: &Element, name: &str, value: Option<&str>) {
    match value {
        Some(value) => el.attr(name, value),
        None => {
            let _ = el.remove_attribute(name);
        }
    }
}

impl Follower for Group {
    fn resolve(&self) {
        if let Some(group) = self.this.upgrade() {
            schedule_group(&group, true, false);
        }
    }
    fn replace(&self) {
        if let Some(group) = self.this.upgrade() {
            schedule_group(&group, false, false);
        }
    }
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

impl Group {
    /// Runs `f` with the group, unless it is gone by then.
    fn later(&self, f: impl Fn(&Self) + 'static) -> impl Fn() + Clone + 'static {
        let (group, f) = (self.this.clone(), Rc::new(f));
        move || {
            if let Some(group) = group.upgrade() {
                f(&group);
            }
        }
    }

    fn watch(&self) {
        let el = &self.el;
        let queue: Rc<dyn Fn()> = Rc::new(self.later(|group| group.queue()));
        let unhover: Rc<dyn Fn()> = Rc::new(self.later(|group| group.end_hover()));
        let on =
            |name: &'static str, run: Rc<dyn Fn()>| dom::listen(el, name, move |_: Event| run());
        let hover = {
            let group = self.this.clone();
            move |event: &Event| {
                if let Some(group) = group.upgrade() {
                    group.preview(event.target().and_then(|t| t.dyn_into().ok()));
                }
            }
        };
        let (by_key, by_focus, by_blur, blurred) =
            (queue.clone(), queue.clone(), queue.clone(), unhover.clone());
        let (focused, touched, host) = (hover.clone(), unhover.clone(), el.clone());
        let on_pointer_down: Rc<dyn Fn()> = Rc::new(self.later(|group| {
            group.pointer_down.set(true);
            group.end_hover();
        }));
        let clear_pointer_down: Rc<dyn Fn()> =
            Rc::new(self.later(|group| group.pointer_down.set(false)));
        let on_pointer_leave: Rc<dyn Fn()> = Rc::new(self.later(|group| {
            group.pointer_down.set(false);
            group.end_hover();
        }));
        let on_click: Rc<dyn Fn()> = Rc::new(self.later(|group| {
            group.pointer_down.set(false);
            group.queue();
        }));
        let focus_group = self.this.clone();
        let mut listeners = vec![
            on("click", on_click),
            on("change", queue.clone()),
            on("input", queue.clone()),
            on("pointerleave", on_pointer_leave),
            on("pointerdown", on_pointer_down),
            on("pointerup", clear_pointer_down.clone()),
            on("pointercancel", clear_pointer_down.clone()),
            on("keydown", clear_pointer_down),
            dom::listen(el, "keyup", move |e: KeyboardEvent| {
                let key = e.key();
                if key.contains("Arrow") || ["Home", "End", " ", "Enter"].contains(&key.as_str()) {
                    by_key();
                }
            }),
            dom::listen(el, "focusin", move |e: Event| {
                by_focus();
                if focus_group
                    .upgrade()
                    .is_some_and(|group| !group.pointer_down.get())
                {
                    focused(&e);
                }
            }),
            dom::listen(el, "focusout", move |e: FocusEvent| {
                let next = e.related_target().and_then(|t| t.dyn_into::<Node>().ok());
                if !host.contains(next.as_ref()) {
                    blurred();
                    by_blur();
                }
            }),
            dom::listen(el, "pointerover", move |e: PointerEvent| {
                if e.pointer_type() == "touch" {
                    touched();
                } else {
                    hover(&e);
                }
            }),
            on("scroll", unhover.clone()),
        ];
        for parent in el.ancestors() {
            let unhover = unhover.clone();
            listeners.push(dom::listen(&parent, "scroll", move |_: Event| unhover()));
        }

        let group = self.this.clone();
        let own = Mutations::new(move |records| {
            if let Some(group) = group.upgrade() {
                group.changed(&records);
            }
        });
        if let Some(own) = &own {
            own.subtree(
                el,
                &[
                    "aria-selected",
                    "aria-pressed",
                    "aria-checked",
                    "aria-current",
                    "data-state",
                    "data-highlighted",
                    "checked",
                    "class",
                    "style",
                    "data-control-shape",
                    "data-surface-corners",
                    "data-surface-cut",
                    "data-flow",
                    "data-no-glide",
                    "data-flow-hover",
                    "hidden",
                    "inert",
                    "aria-hidden",
                    "open",
                ],
            );
        }
        let ancestor_watch = {
            let group = self.this.clone();
            dom::AncestorWatch::new(el.as_ref(), None, AROUND_ATTRS, move || {
                if let Some(group) = group.upgrade() {
                    schedule_group(&group, true, false);
                }
            })
        };
        let doc_root = dom::root();
        let group = self.this.clone();
        let around_style = Mutations::new(move |records| {
            let Some(group) = group.upgrade() else {
                return;
            };
            let revealing = doc_root
                .as_ref()
                .is_some_and(|r| r.has_attribute("data-theme-reveal"));
            let mut needs_queue = false;
            for record in &records {
                let Some(target) = record.target().and_then(|t| t.dyn_into::<Element>().ok())
                else {
                    continue;
                };
                if revealing
                    && doc_root
                        .as_ref()
                        .is_some_and(|r| r.is_same_node(Some(&target)))
                {
                    continue;
                }
                let current_style = target.get_attribute("style");
                if style_diff_affects_inherited_surface(
                    record.old_value().as_deref(),
                    current_style.as_deref(),
                ) {
                    needs_queue = true;
                }
            }
            if needs_queue {
                group.queue();
            }
        });
        if let Some(around_style) = &around_style {
            for parent in el.ancestors() {
                around_style.attributes(&parent, &["style"]);
            }
        }
        let resized = self.later(|group| {
            group.end_hover();
            group.place(false);
            if group.resized.borrow().is_none() {
                let settle = group.later(|group| {
                    group.resized.take();
                    group.place(false);
                });
                group.resized.replace(Some(timer::after(16.0, settle)));
            }
        });
        let resizes = Resizes::new(move |_| resized());
        if let Some(resizes) = &resizes {
            resizes.observe(el);
        }
        let group = self.this.clone();
        let visibility = dom::Visibility::new(el, 0.0, move |in_view| {
            if let Some(group) = group.upgrade() {
                group.seen(in_view);
            }
        });
        let fonts_ready = self.guards.borrow_mut()._fonts_ready.take();
        self.guards.replace(Guards {
            _listeners: listeners,
            _mutations: own.into_iter().chain(around_style).collect(),
            _ancestor_watch: ancestor_watch,
            _resizes: resizes,
            _visibility: visibility,
            _fonts_ready: fonts_ready,
        });
    }

    /// Text changes width when its font arrives. Until then nothing is worth animating. Call this
    /// after measuring, which is what makes the browser ask for the font.
    fn await_fonts(&self) {
        if dom::fonts_settled() {
            self.initial.set(false);
            return;
        }
        let ready = self.later(|group| {
            group.initial.set(false);
            if let Some(rc) = group.this.upgrade() {
                schedule_group(&rc, false, false);
            }
        });
        self.guards.borrow_mut()._fonts_ready = Some(dom::on_fonts_ready_guard(ready));
    }

    fn changed(&self, records: &[web_sys::MutationRecord]) {
        // A new `class` from the component drops our marker. Without it the layers would take part
        // in the group's layout.
        if self.attached.get() && !self.el.class_list().contains("v-glide") {
            let _ = self.el.class_list().add_1("v-glide");
            self.previous.take();
            self.reseat.set(true);
            self.queue();
        }
        let name = |record: &web_sys::MutationRecord| record.attribute_name().unwrap_or_default();
        let on_host =
            |record: &web_sys::MutationRecord| record.target().as_ref() == Some(&**self.el);
        let ours = |record: &web_sys::MutationRecord| {
            if is_morph_child_list(record) {
                return true;
            }
            let target = record.target().and_then(|t| t.dyn_into::<Element>().ok());
            let layer = |el: &Element| self.layers.iter().any(|layer| **layer == *el);
            let engine_style = name(record) == "style"
                && style_diff_is_engine_only(
                    record.old_value().as_deref(),
                    target
                        .as_ref()
                        .and_then(|el| el.get_attribute("style"))
                        .as_deref(),
                );
            let morph_marker_class = name(record) == "class"
                && target.as_ref().is_some_and(|el| {
                    super::morph::same_class_set_except_markers(
                        record.old_value().as_deref(),
                        el.get_attribute("class").as_deref(),
                    )
                });
            target.is_some_and(|el| {
                layer(&el)
                    || el.parent_element().is_some_and(|p| layer(&p))
                    || el.within("svg.v-morph").is_some()
                    || engine_style
                    || morph_marker_class
            }) || (on_host(record) && name(record) == "class")
        };
        if records.iter().all(ours) {
            return;
        }
        if records
            .iter()
            .any(|r| on_host(r) && ["data-flow", "data-no-glide"].contains(&name(r).as_str()))
            && let Some(group) = self.this.upgrade()
        {
            schedule_group(&group, true, false);
        }
        if records
            .iter()
            .any(|r| r.type_() == "childList" && !is_morph_child_list(r))
        {
            // The previewed item may be gone without the pointer having left it.
            self.previewed.take();
            self.hover.hide(true);
            if self.layers[0].parent_node().as_ref() != Some(&**self.el) {
                self.reseat.set(true);
            }
        }
        self.queue();
    }

    fn seen(&self, in_view: bool) {
        self.in_view.set(in_view);
        if in_view {
            return self.place(false);
        }
        self.end_phases();
        if let Some(place) = &*self.previous.borrow() {
            self.paint(place, true);
        }
        self.hover.hide(true);
    }

    /// Looks again in the next microtask, after the component has rendered its answer to an event.
    fn queue(&self) {
        if let Some(group) = self.this.upgrade() {
            schedule_group(&group, false, true);
        }
    }

    /// Whether nothing may be seen to move.
    fn quiet(&self) -> bool {
        flow::is_quiet(Some(&self.el)) || dom::hidden() || !self.in_view.get()
    }

    fn owns(&self, item: &Element) -> bool {
        if item.within(GROUPS).as_ref() != Some(&*self.el) {
            return false;
        }
        if self.kind != FlowKind::Fill {
            return true;
        }
        let inside = |el: &Element| **el != **self.el && self.el.contains(Some(el));
        let nested = item
            .parent_element()
            .and_then(|parent| parent.within(FIELDS));
        !item.within("form,fieldset").is_some_and(|el| inside(&el))
            && !nested.is_some_and(|el| self.el.contains(Some(&el)))
    }

    fn candidates(&self) -> Vec<HtmlElement> {
        let Ok(found) = self.el.query_selector_all(self.items) else {
            return Vec::new();
        };
        (0..found.length())
            .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
            .filter(|item| self.owns(item))
            .collect()
    }

    fn active(&self, candidates: &[HtmlElement]) -> Option<HtmlElement> {
        let focus = dom::document().and_then(|d| d.active_element());
        let focused = |item: &HtmlElement| {
            focus
                .as_ref()
                .is_some_and(|focus| item.contains(Some(focus)))
        };
        if self.kind == FlowKind::Fill {
            let chosen = self.options.active.and_then(|selector| {
                candidates
                    .iter()
                    .find(|item| item.is(selector) && item_visible(item))
                    .cloned()
            });
            return chosen.or_else(|| {
                candidates
                    .iter()
                    .find(|item| focused(item) && item_visible(item))
                    .cloned()
            });
        }
        candidates
            .iter()
            .find(|item| {
                let matches = item.is(self.options.active.unwrap_or(ACTIVE))
                    || (self.is_menu
                        && (focus.as_ref() == Some(&***item)
                            || item.has_attribute("data-highlighted")));
                matches && item_visible(item)
            })
            .cloned()
    }

    /// Seat the layers and return the items they can travel between.
    fn seat(&self) -> Option<Vec<HtmlElement>> {
        let candidates = self.candidates();
        let has = |selector: &str, input: &str| {
            candidates.iter().any(|item| {
                item.is(selector) || item.query_selector(input).ok().flatten().is_some()
            })
        };
        let single = self.kind == FlowKind::Fill
            || !has(r#"[role="checkbox"]"#, r#"input[type="checkbox"]"#)
            || has(r#"[role="radio"]"#, r#"input[type="radio"]"#);
        if candidates.len() < 2 || !single {
            self.detach();
            for name in ["data-flow-v", "data-flow-kind"] {
                let _ = self.el.remove_attribute(name);
            }
            return None;
        }
        let mut changed = !self.attached.replace(true);
        if changed {
            let _ = self.el.class_list().add_1("v-glide");
            self.el.attr(
                "data-flow-kind",
                match self.kind {
                    FlowKind::Pill => "pill",
                    FlowKind::Bar => "bar",
                    FlowKind::Fill => "fill",
                },
            );
            self.el
                .attr("data-flow-v", flow::variant(&self.el).as_str());
            self.hold_still();
        }
        for layer in self.layers.iter().rev() {
            if layer.parent_node().as_ref() != Some(&**self.el) {
                let _ = self.el.prepend_with_node_1(layer);
                changed = true;
            }
        }
        // Custom selectors may depend on the host class or child order.
        Some(if changed {
            self.candidates()
        } else {
            candidates
        })
    }

    /// Takes the layers and markers off again.
    fn detach(&self) {
        self.end_phases();
        self.previewed.take();
        self.hover.hide(true);
        self.layers.iter().for_each(|layer| layer.remove());
        self.unmark();
        self.previous.take();
        self.attached.set(false);
        if !self.was_glide {
            let _ = self.el.class_list().remove_1("v-glide");
        }
    }

    fn suspend(&self) {
        self.detach();
        self.still.take();
        let _ = self.el.remove_attribute("data-flow-still");
        for (name, value) in &self.attributes[..3] {
            restore(&self.el, name, value.as_deref());
        }
        self.styles.restore();
    }

    fn unmark(&self) {
        if let Some((item, before)) = self.marked.take() {
            restore(&item, "data-glide-active", before.as_deref());
        }
    }

    /// Switches the stylesheet's own transitions off for a moment.
    fn hold_still(&self) {
        let duration = token("--t-flow-still", 60.0);
        self.el.attr("data-flow-still", "");
        let el = self.el.clone();
        self.still.replace(Some(timer::after(duration, move || {
            let _ = el.remove_attribute("data-flow-still");
        })));
    }

    fn end_phases(&self) {
        self.glide.stop();
        self.trail.stop();
        self.landing.take();
        self.phases.take();
        for phase in PHASES {
            let _ = self.layers[0].class_list().remove_1(phase);
        }
    }

    fn end_hover(&self) {
        self.previewed.take();
        if self.attached.get() {
            self.hover
                .hide(flow::is_quiet(Some(&self.el)) || dom::hidden());
        }
    }

    /// Where a box in the viewport is in the group's own scrolled coordinates.
    fn local(&self, el: &Element, radius: String) -> Place {
        let (rect, group) = (
            el.get_bounding_client_rect(),
            self.el.get_bounding_client_rect(),
        );
        let offset = |v: f64, origin: f64, border: i32, scroll: i32| {
            v - origin - f64::from(border) + f64::from(scroll)
        };
        Place {
            x: offset(
                rect.left(),
                group.left(),
                self.el.client_left(),
                self.el.scroll_left(),
            ),
            y: offset(
                rect.top(),
                group.top(),
                self.el.client_top(),
                self.el.scroll_top(),
            ),
            w: rect.width(),
            h: rect.height(),
            radius,
        }
    }

    fn around(&self, item: &Element) -> Place {
        let style = dom::computed_style(item);
        let prop = |name: &str| {
            style
                .as_ref()
                .and_then(|s| s.get_property_value(name).ok())
                .unwrap_or_default()
        };
        let computed_radius = prop("border-radius");
        let control_radius_var = prop("--v-control-radius");
        let inline_radius = item
            .dyn_ref::<HtmlElement>()
            .map(|el| el.inline("border-radius"))
            .unwrap_or_default();
        let explicit_surface = item.has_attribute("data-surface-corners")
            || item.has_attribute("data-surface-cut")
            || item.is(r#".v-btn,[data-appearance="row"],[data-appearance="editorial"]"#);
        let radius = resolve_item_radius(
            &computed_radius,
            &control_radius_var,
            &inline_radius,
            explicit_surface,
        );
        let place = self.local(item, radius);
        if self.kind == FlowKind::Bar {
            return Place {
                y: place.y + place.h - 2.5,
                h: 2.5,
                radius: "2px".into(),
                ..place
            };
        }
        place
    }

    fn paint(&self, place: &Place, immediate: bool) {
        let speed = store::settings().flow.speed;
        let variant = if self.is_menu {
            FlowVariant::Glide
        } else {
            flow::variant(&self.el)
        };
        let transition = travel(variant, speed);
        let immediate = immediate || self.quiet();
        self.glide.paint(place, immediate, transition, speed);
        self.trail
            .paint(place, immediate, transition.after(0.045 / speed), speed);
    }

    /// Shows the preview under `target`, or hides it.
    fn preview(&self, target: Option<Element>) {
        let settings = store::settings();
        let item = target
            .and_then(|target| target.within(self.items))
            .filter(|item| {
                self.in_view.get()
                    && settings.flow.hover
                    && self.attached.get()
                    && self.el.within(r#"[data-flow-hover="off"]"#).is_none()
                    && flow::variant(&self.el) != FlowVariant::Off
                    && self.el.contains(Some(item))
                    && self.owns(item)
                    && item_visible(item)
                    && !item.has_attribute("data-glide-active")
                    && !item.is(DISABLED)
            });
        let Some(item) = item else {
            return self.end_hover();
        };
        if self.previewed.borrow().as_ref() == Some(&item) {
            return;
        }
        self.previewed.replace(Some(item.clone()));
        let speed = settings.flow.speed;
        self.hover.paint(
            &self.around(&item),
            self.quiet(),
            travel(flow::variant(&self.el), speed),
            speed,
        );
    }

    fn land(&self) {
        if self.is_menu {
            return;
        }
        let variant = self
            .el
            .get_attribute("data-flow-v")
            .and_then(|v| FlowVariant::parse(&v))
            .unwrap_or(FlowVariant::Glide);
        if variant == FlowVariant::Glide || self.quiet() {
            return;
        }
        self.landing.take();
        let horizontal = self.el.get_attribute("data-dir").as_deref() != Some("y");
        let face = self.layers[0].first_element_child();
        self.landing.replace(
            face.and_then(|face| face.dyn_into().ok())
                .map(|face| Landing::new(&face, variant, horizontal, true)),
        );
    }

    /// Ends one phase of a journey after `delay` and starts the next. The last one lands.
    fn phase(&self, delay: f64, ends: &'static str, then: Option<&'static str>, to: Place) {
        let scale = self.stretch.get() / store::settings().flow.speed;
        let run = self.later(move |group| {
            let _ = group.layers[0].class_list().remove_1(ends);
            if let Some(next) = then {
                let _ = group.layers[0].class_list().add_1(next);
            }
            group.paint(&to, false);
            if then.is_none() {
                group.phases.borrow_mut().clear();
                group.land();
            }
        });
        self.phases
            .borrow_mut()
            .push(timer::after(delay * scale, run));
    }

    fn prepare_resolve(&self) -> bool {
        let variant = flow::variant(&self.el);
        if variant == FlowVariant::Off {
            self.suspend();
            return false;
        }
        let shown = self.el.get_attribute("data-flow-v");
        let changed = shown.is_some_and(|shown| shown != variant.as_str());
        if changed || dom::hidden() || dom::reduced() {
            self.end_phases();
            self.previous.take();
            self.hold_still();
        }
        self.el.attr("data-flow-v", variant.as_str());
        true
    }

    fn read_placement(&self, candidates: &[HtmlElement], animate: bool) -> PlacementPlan {
        let last = self.marked.borrow().as_ref().map(|(item, _)| item.clone());
        let Some(active) = self.active(candidates) else {
            return PlacementPlan::Clear;
        };
        let mark_active = last.as_ref() != Some(&active);
        let place = self.around(&active);
        let previous = self.previous.borrow().clone();
        let selection_changed = last.is_some_and(|last| last != active);
        let Some(previous) = previous else {
            return PlacementPlan::Initial {
                active,
                mark_active,
                place,
            };
        };
        if !place.differs(&previous) {
            return PlacementPlan::Keep;
        }
        // Radius-only updates at identical box dimensions snap the indicator corners cleanly
        // without restarting travel phases or landing squash.
        if !place.geometry_differs(&previous) {
            return PlacementPlan::RadiusOnly {
                active,
                mark_active,
                place,
            };
        }
        // Same active item moved by layout (e.g. a sibling Collapsible height animation or a
        // Sidebar width transition): stay glued to the item when settled, or steer cleanly if a
        // selection travel is still mid-flight.
        if !selection_changed {
            return PlacementPlan::Reposition {
                active,
                mark_active,
                place,
                animate,
            };
        }
        // A change of selection always travels, whatever noticed it.
        // Menus track ephemeral pointer/keyboard highlight (like sidebar hover), so keep
        // their movement a clean glide without phased distortion or outer bloom.
        let variant = if self.is_menu {
            FlowVariant::Glide
        } else {
            self.el
                .get_attribute("data-flow-v")
                .and_then(|v| FlowVariant::parse(&v))
                .unwrap_or(FlowVariant::Glide)
        };
        use FlowVariant::{Drop, Rubber, Stretch};
        // A journey in phases starts from what is on screen now, not from where the last one led.
        let origin =
            if matches!(variant, Stretch | Drop | Rubber) && !flow::is_quiet(Some(&self.el)) {
                self.local(&self.layers[0], self.layers[0].computed("border-radius"))
            } else {
                previous
            };
        PlacementPlan::Travel {
            active,
            mark_active,
            place,
            origin,
            variant,
        }
    }

    fn apply_mark(&self, active: &HtmlElement, mark_active: bool) {
        if mark_active {
            self.unmark();
            let before = active.get_attribute("data-glide-active");
            if before.is_none() {
                active.attr("data-glide-active", "");
            }
            self.marked.replace(Some((active.clone(), before)));
            self.hover
                .hide(flow::is_quiet(Some(&self.el)) || !self.in_view.get());
        }
    }

    fn apply_placement(&self, plan: PlacementPlan) {
        use FlowVariant::{Drop, Off, Rubber, Stretch};
        match plan {
            PlacementPlan::Clear => {
                let last = self.marked.borrow().as_ref().map(|(item, _)| item.clone());
                self.unmark();
                self.end_phases();
                let gone = last.is_some_and(|last| !self.el.contains(Some(&last)));
                let immediate = flow::is_quiet(Some(&self.el)) || gone;
                self.glide.hide(immediate);
                self.trail.hide(immediate);
                self.previous.take();
            }
            PlacementPlan::Keep => {}
            PlacementPlan::Initial {
                active,
                mark_active,
                place,
            } => {
                self.apply_mark(&active, mark_active);
                self.end_phases();
                self.paint(&place, true);
                self.previous.replace(Some(place));
            }
            PlacementPlan::RadiusOnly {
                active,
                mark_active,
                place,
            } => {
                self.apply_mark(&active, mark_active);
                self.previous.replace(Some(place.clone()));
                self.paint(&place, true);
            }
            PlacementPlan::Reposition {
                active,
                mark_active,
                place,
                animate,
            } => {
                self.apply_mark(&active, mark_active);
                let in_flight = self.glide.is_running() || !self.phases.borrow().is_empty();
                self.previous.replace(Some(place.clone()));
                if !in_flight || !animate || self.quiet() {
                    self.end_phases();
                    self.paint(&place, true);
                } else {
                    self.landing.take();
                    self.phases.take();
                    for phase in PHASES {
                        let _ = self.layers[0].class_list().remove_1(phase);
                    }
                    self.paint(&place, false);
                }
            }
            PlacementPlan::Travel {
                active,
                mark_active,
                place,
                origin,
                variant,
            } => {
                self.apply_mark(&active, mark_active);
                self.end_phases();
                self.previous.replace(Some(place.clone()));
                if self.quiet() || variant == Off {
                    self.paint(&place, true);
                    return;
                }
                let (dx, dy) = (place.x - origin.x, place.y - origin.y);
                let horizontal = dx.abs() >= dy.abs();
                self.el.attr("data-dir", if horizontal { "x" } else { "y" });
                let scale = (0.8 + dx.hypot(dy) / 600.0).clamp(0.8, 1.25);
                self.stretch.set(scale);
                self.styles.write("--glide-d", &fixed(scale, 2));
                let begin = |class: &str, place: &Place| {
                    let _ = self.layers[0].class_list().add_1(class);
                    self.paint(place, false);
                };
                match variant {
                    Stretch => {
                        begin("-phase1", &place.union(&origin));
                        self.phase(token("--t-flow-stretch-p1", 165.0), "-phase1", None, place);
                    }
                    Drop => {
                        let size = place.h.clamp(6.0, 12.0);
                        begin("-gather", &origin.drop(size));
                        let gather = token("--t-flow-drop-gather", 140.0);
                        let shoot = token("--t-flow-drop-shoot", 180.0);
                        self.phase(gather, "-gather", Some("-shoot"), place.drop(size));
                        self.phase(gather + shoot, "-shoot", None, place);
                    }
                    Rubber => {
                        // The front edge goes first; the back edge follows.
                        let reach = |from: f64, size: f64, to: f64, next: f64| {
                            if to >= from {
                                (from, to + next - from)
                            } else {
                                (to, from + size - to)
                            }
                        };
                        let mut lead = Place {
                            radius: place.radius.clone(),
                            ..origin.clone()
                        };
                        if horizontal {
                            (lead.x, lead.w) = reach(origin.x, origin.w, place.x, place.w);
                        } else {
                            (lead.y, lead.h) = reach(origin.y, origin.h, place.y, place.h);
                        }
                        begin("-lead", &lead);
                        self.phase(token("--t-flow-rubber-lead", 200.0), "-lead", None, place);
                    }
                    _ => {
                        self.paint(&place, false);
                        self.land();
                    }
                }
            }
        }
    }

    /// Moves the surface to the active item.
    fn place(&self, animate: bool) {
        if flow::variant(&self.el) == FlowVariant::Off {
            return self.suspend();
        }
        if !self.el.is_connected() {
            return;
        }
        let Some(candidates) = self.seat() else {
            return;
        };
        let plan = self.read_placement(&candidates, animate);
        self.apply_placement(plan);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Place, bloom_target_scale, format_milli, resolve_item_radius,
        style_diff_affects_inherited_surface, style_diff_is_engine_only,
    };

    #[test]
    fn bloom_scale_caps_horizontal_expansion_on_wide_rows() {
        // Wide menu/sidebar row: stays within ~12px per side instead of expanding +56px.
        let (sx, sy) = bloom_target_scale(374.0, 44.0, 1.0);
        assert!((sx - 1.0) * 374.0 <= 24.5);
        assert!((sy - 1.3).abs() < 1e-9);
        // Compact pill matches 1 + 0.3 * intensity on both axes.
        let (cx, cy) = bloom_target_scale(60.0, 40.0, 1.0);
        assert!((cx - 1.3).abs() < 1e-9);
        assert!((cy - 1.3).abs() < 1e-9);
    }

    #[test]
    fn format_milli_matches_rounded_thousandths() {
        let mut buf = String::new();
        for (milli, unit, expected) in [
            (0, "px", "0px"),
            (0, "", "0"),
            (1000, "", "1"),
            (1500, "px", "1.5px"),
            (1050, "px", "1.05px"),
            (1234, "px", "1.234px"),
            (-250, "px", "-0.25px"),
            (-5, "", "-0.005"),
        ] {
            format_milli(&mut buf, milli, unit);
            assert_eq!(buf, expected, "milli={milli} unit={unit}");
        }
    }

    #[test]
    fn place_differs_detects_radius_only_changes() {
        let soft = Place {
            x: 10.0,
            y: 4.0,
            w: 80.0,
            h: 36.0,
            radius: "8px".into(),
        };
        let square = Place {
            radius: "0px".into(),
            ..soft.clone()
        };
        assert!(!soft.geometry_differs(&square));
        assert!(soft.differs(&square));
        assert!(!soft.differs(&soft.clone()));
    }

    #[test]
    fn resolve_item_radius_preserves_explicit_square_over_pill_fallback() {
        assert_eq!(resolve_item_radius("8px", "8px", "", true), "8px");
        assert_eq!(resolve_item_radius("0px", "0px", "", false), "0px");
        assert_eq!(resolve_item_radius("0px", "", "0px", false), "0px");
        assert_eq!(resolve_item_radius("0px", "", "", true), "0px");
        assert_eq!(
            resolve_item_radius("0px 0px 0px 0px", "0px", "", false),
            "0px"
        );
        assert_eq!(resolve_item_radius("0px", "", "", false), "999px");
        assert_eq!(resolve_item_radius("", "", "", false), "999px");
    }

    #[test]
    fn style_diff_filters_engine_writes_and_detects_surface_changes() {
        assert!(style_diff_is_engine_only(
            Some("--glide-d: 1.00; color: red;"),
            Some("--glide-d: 1.12; --mpad: 10px; color: red; transform: scale(0.98);")
        ));
        assert!(!style_diff_is_engine_only(
            Some("--v-control-radius: 8px; --glide-d: 1.00;"),
            Some("--v-control-radius: 0px; --glide-d: 1.00;")
        ));
        assert!(style_diff_affects_inherited_surface(
            Some("--v-control-radius: 8px;"),
            Some("--v-control-radius: 0px;")
        ));
        assert!(style_diff_affects_inherited_surface(
            Some("color: red;"),
            Some("color: red; --v-cut-se: 8px;")
        ));
        assert!(!style_diff_affects_inherited_surface(
            Some("color: red; --v-canvas: #fff;"),
            Some("color: blue; --v-canvas: #000;")
        ));
    }
}
