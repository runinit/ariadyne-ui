//! Bounded scrolling containers with organic, rounded, or minimal scrollbars.
//!
//! This module owns the Radix ScrollArea DOM structure instead of wrapping
//! `dioxus_primitives::scroll_area::ScrollArea`, which renders only a bare single `div`
//! without a separate viewport, custom scrollbar rails, thumbs, or corner.
//!
//! Upstream's React `scrollAreaListChildren` (`cloneElement`) helper is omitted; wrap list
//! contents in [`ScrollAreaList`] directly.

use super::scroll_thumb::{
    ScrollbarOwnerGuard, ScrollbarSizes, ThumbSizes, acquire_element_scrollbar,
    acquire_page_scrollbar, get_scroll_position_from_pointer, get_thumb_ratio, get_thumb_size,
    is_scrolling_within_scrollbar_bounds, js_fixed_3, page_scroll_geometry, parse_px_int,
    scroll_thumb_path, scroll_velocity,
};
use super::{Direction, resolve_direction, use_direction};
use crate::attributes::attributes;
use crate::{
    attributes::{merge, style},
    hooks::{set_if_changed, try_set_if_changed},
    motion::{
        BROWSER, Mount,
        animation::Transition,
        browser::{
            dom::{self, ElementExt, Listener, Resizes, StyleExt},
            frame::{self, Ticker},
            lane::LiveLane,
            timer::{self, Timer},
        },
        choreography::spring::{EXPRESSIVE, GENTLE, RESPONSIVE},
        use_behaviour, use_choreography, use_motion_visibility,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions, WheelEvent};

const DEFAULT_SCROLLBAR_SIZE: f64 = 6.0;
const DEFAULT_SCROLLBAR_COLOR: &str = "var(--v-text-2)";
const DEFAULT_LIST_MAX_HEIGHT: &str = "var(--list-scroll-max-height, min(320px, 60dvh))";

/// Visual surface variant of a [`ScrollArea`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollAreaVariant {
    /// Standard canvas surface with hairline border.
    #[default]
    Default,
    /// High-contrast ink surface.
    Ink,
    /// Borderless transparent container for nested lists and panels.
    Plain,
}

impl ScrollAreaVariant {
    fn class_name(self) -> &'static str {
        match self {
            Self::Default => "v-scroll",
            Self::Ink => "v-scroll -ink",
            Self::Plain => "v-scroll -plain",
        }
    }
}

/// Visual paint style for scrollbar thumbs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollbarVariant {
    /// Deforming organic SVG contour with grip dots.
    #[default]
    Organic,
    /// Pill-shaped solid bar.
    Rounded,
    /// Sharp-edged slim bar at reduced opacity.
    Minimal,
}

impl ScrollbarVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Organic => "organic",
            Self::Rounded => "rounded",
            Self::Minimal => "minimal",
        }
    }
}

/// Scrollbar visibility policy matching Radix ScrollArea.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollAreaType {
    /// Visible whenever content overflows on that axis.
    #[default]
    Auto,
    /// Always visible while mounted.
    Always,
    /// Visible while scrolling, then fades after `scroll_hide_delay`.
    Scroll,
    /// Visible while the pointer hovers the scroll area.
    Hover,
}

/// Axis of a [`ScrollBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollOrientation {
    /// Up-and-down scrollbar on the inline-end edge.
    #[default]
    Vertical,
    /// Left-and-right scrollbar on the block-end edge.
    Horizontal,
}

impl ScrollOrientation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }

    fn is_vertical(self) -> bool {
        self == Self::Vertical
    }
}

/// Resolved scrollbar appearance inherited from [`ScrollbarProvider`] or a parent [`ScrollArea`].
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollbarAppearance {
    /// Visible thumb thickness in pixels, clamped to `2..=16`.
    pub scrollbar_size: f64,
    /// CSS colour value or design token for the thumb and active rail.
    pub scrollbar_color: String,
    /// Thumb paint style.
    pub scrollbar_variant: ScrollbarVariant,
}

impl Default for ScrollbarAppearance {
    fn default() -> Self {
        Self {
            scrollbar_size: DEFAULT_SCROLLBAR_SIZE,
            scrollbar_color: DEFAULT_SCROLLBAR_COLOR.to_string(),
            scrollbar_variant: ScrollbarVariant::Organic,
        }
    }
}

fn resolve_appearance(
    size: Option<f64>,
    color: Option<&str>,
    variant: Option<ScrollbarVariant>,
    inherited: &ScrollbarAppearance,
) -> ScrollbarAppearance {
    let raw_size = size.unwrap_or(inherited.scrollbar_size);
    let clamped = if raw_size.is_finite() {
        raw_size.clamp(2.0, 16.0)
    } else {
        DEFAULT_SCROLLBAR_SIZE
    };
    let resolved_color = color
        .map(str::to_string)
        .unwrap_or_else(|| inherited.scrollbar_color.clone());
    ScrollbarAppearance {
        scrollbar_size: clamped,
        scrollbar_color: resolved_color,
        scrollbar_variant: variant.unwrap_or(inherited.scrollbar_variant),
    }
}

fn appearance_style_attrs(appearance: &ScrollbarAppearance) -> Vec<Attribute> {
    let mut attrs = vec![style(
        "--scrollbar-size",
        format!("{}px", js_fixed_3(appearance.scrollbar_size)),
    )];
    if !appearance.scrollbar_color.is_empty() {
        attrs.push(style(
            "--scrollbar-color",
            appearance.scrollbar_color.clone(),
        ));
    }
    attrs
}

#[derive(Clone, Copy)]
struct ScrollbarContext {
    appearance: ReadSignal<ScrollbarAppearance>,
}

fn use_inherited_appearance() -> ScrollbarAppearance {
    try_consume_context::<ScrollbarContext>()
        .map(|ctx| (ctx.appearance)())
        .unwrap_or_default()
}

struct RootPolicyGuard {
    root: HtmlElement,
    previous_policy: Option<String>,
    previous_size: String,
    previous_color: String,
}

impl RootPolicyGuard {
    fn apply(size: f64, color: &str) -> Option<Self> {
        let root = dom::root()?;
        let previous_policy = root.get_attribute("data-scrollbar-policy");
        let previous_size = root.inline("--cojeev-scrollbar-size");
        let previous_color = root.inline("--cojeev-scrollbar-color");
        root.attr("data-scrollbar-policy", "cojeev");
        root.style_to(
            "--cojeev-scrollbar-size",
            &format!("{}px", js_fixed_3(size)),
        );
        let applied_color = if color.is_empty() {
            DEFAULT_SCROLLBAR_COLOR
        } else {
            color
        };
        root.style_to("--cojeev-scrollbar-color", applied_color);
        Some(Self {
            root,
            previous_policy,
            previous_size,
            previous_color,
        })
    }
}

impl Drop for RootPolicyGuard {
    fn drop(&mut self) {
        match &self.previous_policy {
            None => {
                let _ = self.root.remove_attribute("data-scrollbar-policy");
            }
            Some(prev) => self.root.attr("data-scrollbar-policy", prev),
        }
        self.root
            .style_to("--cojeev-scrollbar-size", &self.previous_size);
        self.root
            .style_to("--cojeev-scrollbar-color", &self.previous_color);
    }
}

/// Shares scrollbar thickness, colour, and paint variant across descendants.
///
/// The outermost provider also sets `data-scrollbar-policy="cojeev"` and the fallback CSS
/// variables on `document.documentElement`, restoring prior values on unmount.
#[component]
pub fn ScrollbarProvider(
    /// Visible thumb thickness in pixels (clamped to `2..=16`, default `6`).
    #[props(default)]
    scrollbar_size: ReadSignal<Option<f64>>,
    /// Thumb and active-rail colour or CSS variable.
    #[props(default)]
    scrollbar_color: ReadSignal<Option<String>>,
    /// Thumb paint style (`organic`, `rounded`, or `minimal`).
    #[props(default)]
    scrollbar_variant: ReadSignal<Option<ScrollbarVariant>>,
    children: Element,
) -> Element {
    // Resolve once before providing our own context, or a rerender can read its own memo.
    let parent = try_use_context::<ScrollbarContext>();
    let owns_root_policy = parent.is_none();
    let appearance = use_memo(move || {
        let inherited = parent.map(|ctx| (ctx.appearance)()).unwrap_or_default();
        resolve_appearance(
            scrollbar_size(),
            scrollbar_color().as_deref(),
            scrollbar_variant(),
            &inherited,
        )
    });
    use_context_provider(|| ScrollbarContext {
        appearance: appearance.into(),
    });

    let mut policy_guard = use_hook(|| CopyValue::new(None::<RootPolicyGuard>));
    use_effect(move || {
        if !owns_root_policy || !BROWSER {
            return;
        }
        let current = appearance();
        policy_guard.set(None);
        policy_guard.set(RootPolicyGuard::apply(
            current.scrollbar_size,
            &current.scrollbar_color,
        ));
    });

    children
}

#[derive(Clone, Copy)]
struct ScrollAreaContext {
    scroll_type: ReadSignal<ScrollAreaType>,
    dir: ReadSignal<Direction>,
    scroll_hide_delay: ReadSignal<u32>,
    scroll_area: Signal<Option<HtmlElement>>,
    viewport: Signal<Option<HtmlElement>>,
    content: Signal<Option<HtmlElement>>,
    scrollbar_x: Signal<Option<HtmlElement>>,
    scrollbar_y: Signal<Option<HtmlElement>>,
    scrollbar_x_enabled: Signal<bool>,
    corner_width: Signal<f64>,
    corner_height: Signal<f64>,
}

fn spring_transition((stiffness, damping, mass): (f64, f64, f64)) -> Transition {
    Transition::spring(stiffness, damping, mass)
}

fn grip_transform(velocity: f64, orientation: ScrollOrientation) -> String {
    let shift = velocity * 5.0;
    if shift == 0.0 {
        "none".to_string()
    } else if orientation.is_vertical() {
        format!("translateY({shift}px)")
    } else {
        format!("translateX({shift}px)")
    }
}

struct FeedbackState {
    rail: HtmlElement,
    orientation: ScrollOrientation,
    active: Cell<bool>,
    hovered: Cell<bool>,
    dragging: Cell<bool>,
    engagement: LiveLane,
    bend: LiveLane,
    velocity: LiveLane,
    pressure: LiveLane,
    scroll_timer: RefCell<Option<Timer>>,
}

impl FeedbackState {
    fn new(rail: HtmlElement, orientation: ScrollOrientation) -> Rc<Self> {
        let state_cell: Rc<RefCell<Weak<Self>>> = Rc::new(RefCell::new(Weak::new()));
        let make_painter = || {
            let weak_cell = Rc::clone(&state_cell);
            move |_: f64| {
                if let Some(state) = weak_cell.borrow().upgrade() {
                    state.paint();
                }
            }
        };
        let state = Rc::new(Self {
            rail,
            orientation,
            active: Cell::new(false),
            hovered: Cell::new(false),
            dragging: Cell::new(false),
            engagement: LiveLane::new(0.0, make_painter()),
            bend: LiveLane::new(0.0, make_painter()),
            velocity: LiveLane::new(0.0, make_painter()),
            pressure: LiveLane::new(0.0, make_painter()),
            scroll_timer: RefCell::new(None),
        });
        *state_cell.borrow_mut() = Rc::downgrade(&state);
        state
    }

    fn paint(&self) {
        let eng = self.engagement.get();
        let bend = self.bend.get();
        let vel = self.velocity.get();
        let pres = self.pressure.get();
        if let Ok(Some(path)) = self.rail.query_selector(".v-scroll__contour path") {
            path.attr("d", &scroll_thumb_path(eng, bend, vel, pres));
        }
        if let Ok(Some(grip)) = self
            .rail
            .query_selector(".v-scroll__grip")
            .map(|opt| opt.and_then(|el| el.dyn_into::<HtmlElement>().ok()))
        {
            grip.style_to("transform", &grip_transform(vel, self.orientation));
        }
    }

    fn set_active(&self, active: bool) {
        self.active.set(active);
        if !active {
            self.scroll_timer.borrow_mut().take();
            self.engagement.jump(0.0);
            self.bend.jump(0.0);
            self.velocity.jump(0.0);
            self.pressure.jump(0.0);
            let _ = self.rail.remove_attribute("data-scrolling");
            let _ = self.rail.remove_attribute("data-scroll-velocity");
        } else {
            let eng_target = if self.dragging.get() {
                1.0
            } else if self.hovered.get() {
                0.65
            } else {
                0.0
            };
            self.engagement
                .follow(eng_target, spring_transition(RESPONSIVE));
            self.pressure.follow(
                if self.dragging.get() { 1.0 } else { 0.0 },
                spring_transition(EXPRESSIVE),
            );
        }
    }

    fn hover(&self, value: bool) {
        self.hovered.set(value);
        if self.active.get() {
            let eng_target = if self.dragging.get() {
                1.0
            } else if value {
                0.65
            } else {
                0.0
            };
            self.engagement
                .follow(eng_target, spring_transition(RESPONSIVE));
        }
        if !value && !self.dragging.get() {
            self.bend.follow(0.0, spring_transition(GENTLE));
        }
    }

    fn press(&self, value: bool) {
        self.dragging.set(value);
        if self.active.get() {
            self.pressure
                .follow(if value { 1.0 } else { 0.0 }, spring_transition(EXPRESSIVE));
            let eng_target = if value {
                1.0
            } else if self.hovered.get() {
                0.65
            } else {
                0.0
            };
            self.engagement
                .follow(eng_target, spring_transition(RESPONSIVE));
        }
        if !value {
            self.bend.follow(0.0, spring_transition(GENTLE));
        }
    }

    fn point(&self, client_x: f64, client_y: f64) {
        if !self.active.get() {
            return;
        }
        let Ok(Some(thumb)) = self.rail.query_selector(
            r#"[data-slot="scroll-area-thumb"],[data-slot="page-scrollbar-thumb"]"#,
        ) else {
            return;
        };
        let rect = thumb.get_bounding_client_rect();
        let (offset, length) = if self.orientation.is_vertical() {
            (client_y - rect.top(), rect.height())
        } else {
            (client_x - rect.left(), rect.width())
        };
        let target = (offset / length.max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0);
        self.bend.follow(target, spring_transition(GENTLE));
    }

    fn stop(&self) {
        self.scroll_timer.borrow_mut().take();
        self.engagement.stop();
        self.bend.stop();
        self.velocity.stop();
        self.pressure.stop();
    }
}

struct ScrollListenerGuard {
    _listener: Listener,
    feedback: Rc<FeedbackState>,
}

impl Drop for ScrollListenerGuard {
    fn drop(&mut self) {
        self.feedback.scroll_timer.borrow_mut().take();
    }
}

fn read_scroll_pos(el: &web_sys::Element, vertical: bool) -> f64 {
    let key = if vertical { "scrollTop" } else { "scrollLeft" };
    js_sys::Reflect::get(el, &wasm_bindgen::JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or_else(|| {
            if vertical {
                f64::from(el.scroll_top())
            } else {
                f64::from(el.scroll_left())
            }
        })
}

fn write_scroll_pos(el: &web_sys::Element, vertical: bool, pos: f64) {
    let options = ScrollToOptions::new();
    if vertical {
        options.set_top(pos);
    } else {
        options.set_left(pos);
    }
    options.set_behavior(ScrollBehavior::Instant);
    el.scroll_to_with_scroll_to_options(&options);
}

fn sample_scroll_velocity(
    feedback: &Rc<FeedbackState>,
    owner: &web_sys::Element,
    previous: &Cell<f64>,
    last_time: &Cell<f64>,
) {
    let next = read_scroll_pos(owner, feedback.orientation.is_vertical());
    let now = dom::now();
    let delta = next - previous.get();
    let impulse = scroll_velocity(delta, now - last_time.get());
    previous.set(next);
    last_time.set(now);
    if delta == 0.0 {
        return;
    }
    feedback.rail.attr(
        "data-direction",
        if delta > 0.0 { "forward" } else { "backward" },
    );
    if !feedback.active.get() {
        return;
    }
    feedback.rail.attr("data-scrolling", "true");
    feedback
        .rail
        .attr("data-scroll-velocity", &js_fixed_3(impulse));
    feedback
        .velocity
        .follow(impulse, spring_transition(RESPONSIVE));
    let timer_feedback = Rc::downgrade(feedback);
    *feedback.scroll_timer.borrow_mut() = Some(timer::after(120.0, move || {
        if let Some(fb) = timer_feedback.upgrade() {
            fb.velocity.follow(0.0, spring_transition(RESPONSIVE));
            let _ = fb.rail.remove_attribute("data-scrolling");
            let _ = fb.rail.remove_attribute("data-scroll-velocity");
        }
    }));
}

fn attach_scroll_velocity_listener(
    feedback: Rc<FeedbackState>,
    owner: web_sys::Element,
    document_scroll: bool,
) -> Option<ScrollListenerGuard> {
    let orientation = feedback.orientation;
    let previous = Rc::new(Cell::new(read_scroll_pos(
        &owner,
        orientation.is_vertical(),
    )));
    let last_time = Rc::new(Cell::new(dom::now()));
    let target: web_sys::EventTarget = if document_scroll {
        dom::window()?.into()
    } else {
        owner.clone().into()
    };
    let feedback_clone = Rc::clone(&feedback);
    let listener = dom::listen(&target, "scroll", move |_: web_sys::Event| {
        sample_scroll_velocity(&feedback_clone, &owner, &previous, &last_time);
    });
    Some(ScrollListenerGuard {
        _listener: listener,
        feedback,
    })
}

struct ScrollFeedback {
    watch_vis: Mount,
    state: Signal<Option<Rc<FeedbackState>>>,
    active: ReadSignal<bool>,
    dragging: ReadSignal<bool>,
    set_dragging: Callback<bool>,
}

fn use_scroll_feedback(
    document_scroll: bool,
    explicit_owner: Option<ReadSignal<Option<HtmlElement>>>,
    viewport_owner: Option<Signal<Option<HtmlElement>>>,
    attach_scroll_listener: bool,
) -> ScrollFeedback {
    let choreography = use_choreography();
    let (watch_vis, stage) = use_motion_visibility();
    let mut dragging = use_signal(|| false);
    let feedback = use_signal(|| None::<Rc<FeedbackState>>);
    let active = use_memo(move || {
        let s = stage();
        !choreography().quiet && s.enabled && s.in_view
    });

    // Keep feedback active state synchronized with motion preferences and intersection visibility.
    use_effect(move || {
        let is_active = active();
        if let Some(fb) = feedback() {
            fb.set_active(is_active);
        }
    });

    let mut scroll_guard = use_hook(|| CopyValue::new(None::<ScrollListenerGuard>));
    use_effect(move || {
        scroll_guard.set(None);
        if !BROWSER || !attach_scroll_listener {
            return;
        }
        let Some(fb) = feedback() else { return };
        let owner: Option<web_sys::Element> = if let Some(explicit) = explicit_owner {
            explicit().map(Into::into)
        } else if document_scroll {
            dom::document().and_then(|d| d.scrolling_element())
        } else if let Some(vp) = viewport_owner {
            vp().map(Into::into)
        } else {
            fb.rail
                .within(r#"[data-slot="scroll-area"]"#)
                .and_then(|root| {
                    root.query_selector("[data-radix-scroll-area-viewport]")
                        .ok()
                        .flatten()
                })
        };
        if let Some(owner) = owner {
            scroll_guard.set(attach_scroll_velocity_listener(fb, owner, document_scroll));
        }
    });

    let set_dragging = use_callback(move |value: bool| {
        dragging.set(value);
        if let Some(fb) = feedback.peek().as_ref() {
            fb.press(value);
        }
    });

    ScrollFeedback {
        watch_vis,
        state: feedback,
        active: active.into(),
        dragging: dragging.into(),
        set_dragging,
    }
}

#[component]
fn ScrollThumbPaint(orientation: ScrollOrientation) -> Element {
    let view_box = if orientation.is_vertical() {
        "0 0 20 100"
    } else {
        "0 0 100 20"
    };
    let transform = (!orientation.is_vertical()).then_some("matrix(0 1 1 0 0 0)");
    let initial_d = use_hook(|| scroll_thumb_path(0.0, 0.0, 0.0, 0.0));
    rsx! {
        svg {
            class: "v-scroll__contour",
            view_box,
            preserve_aspect_ratio: "none",
            "aria-hidden": "true",
            "focusable": "false",
            path { d: initial_d, transform }
        }
        span {
            class: "v-scroll__grip",
            "aria-hidden": "true",
            style: "transform:none",
            i {}
            i {}
            i {}
        }
    }
}

fn find_attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                AttributeValue::Text(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn normalize_overflow_attrs(attrs: Vec<Attribute>) -> Vec<Attribute> {
    let mut out = Vec::with_capacity(attrs.len());
    for attr in attrs {
        if attr.name == "overflow"
            && attr.namespace == Some("style")
            && let AttributeValue::Text(text) = &attr.value
        {
            let parts: Vec<&str> = text.split_whitespace().collect();
            if let Some(first) = parts.first() {
                let second = parts.get(1).copied().unwrap_or(first);
                out.push(style("overflow-x", first.to_string()));
                out.push(style("overflow-y", second.to_string()));
                continue;
            }
        }
        out.push(attr);
    }
    out
}

/// Bounded viewport with custom Cojeev scrollbars.
#[component]
pub fn ScrollArea(
    #[props(default)] variant: ScrollAreaVariant,
    #[props(default)] r#type: ReadSignal<ScrollAreaType>,
    #[props(default)] dir: Option<Direction>,
    /// Delay in milliseconds before scroll/hover scrollbars hide.
    #[props(default = 600)]
    scroll_hide_delay: u32,
    /// Visible thumb thickness in pixels, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_size: Option<f64>,
    /// Thumb and active-rail colour, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_color: Option<String>,
    /// Thumb paint style, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_variant: Option<ScrollbarVariant>,
    /// Additional class names appended to the scrolling viewport.
    #[props(default)]
    viewport_class: Option<String>,
    /// Extra attributes forwarded directly to the scrolling viewport element.
    #[props(default)]
    viewport_attributes: Vec<Attribute>,
    /// Optional wrapper receiving the viewport element, for example to place a horizontal [`ScrollBar`].
    #[props(default)]
    viewport_wrapper: Option<Callback<Element, Element>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root_aria_label = find_attr_text(&attributes, "aria-label");
    let vp_role =
        find_attr_text(&viewport_attributes, "role").unwrap_or_else(|| "region".to_string());
    let vp_has_role = !viewport_attributes.iter().any(|a| a.name == "role");
    let vp_aria_label = if viewport_attributes.iter().any(|a| a.name == "aria-label") {
        None
    } else {
        Some(root_aria_label.unwrap_or_else(|| "Scrollable content".to_string()))
    };
    let vp_has_tabindex = !viewport_attributes.iter().any(|a| a.name == "tabindex");
    let vp_class = match viewport_class {
        Some(extra) if !extra.is_empty() => format!("v-scroll__viewport {extra}"),
        _ => "v-scroll__viewport".to_string(),
    };
    let mut vp_base = attributes!(div { class: vp_class });
    if vp_has_role {
        vp_base.push(Attribute::new("role", vp_role, None, false));
    }
    if let Some(label) = vp_aria_label {
        vp_base.push(Attribute::new("aria-label", label, None, false));
    }
    if vp_has_tabindex {
        vp_base.push(Attribute::new("tabindex", "0", None, false));
    }

    rsx! {
        ScrollAreaCore {
            variant,
            r#type,
            dir,
            scroll_hide_delay,
            scrollbar_size,
            scrollbar_color,
            scrollbar_variant,
            viewport_base: vp_base,
            viewport_attributes,
            viewport_wrapper,
            attributes,
            {children}
        }
    }
}

/// Internal list scrollport: its owning menu or listbox retains focus and ARIA semantics.
#[component]
pub fn ScrollAreaList(
    /// Maximum height CSS length for the list scrollport.
    #[props(default = DEFAULT_LIST_MAX_HEIGHT.to_string())]
    max_height: String,
    #[props(default)] variant: ScrollAreaVariant,
    #[props(default)] r#type: ReadSignal<ScrollAreaType>,
    #[props(default)] dir: Option<Direction>,
    #[props(default = 600)] scroll_hide_delay: u32,
    #[props(default)] scrollbar_size: Option<f64>,
    #[props(default)] scrollbar_color: Option<String>,
    #[props(default)] scrollbar_variant: Option<ScrollbarVariant>,
    #[props(default)] viewport_class: Option<String>,
    #[props(default)] viewport_attributes: Vec<Attribute>,
    #[props(default)] viewport_wrapper: Option<Callback<Element, Element>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let vp_class = match viewport_class {
        Some(extra) if !extra.is_empty() => format!("v-scroll__viewport {extra}"),
        _ => "v-scroll__viewport".to_string(),
    };
    let mut vp_base = attributes!(div { class: vp_class });
    if !viewport_attributes.iter().any(|a| a.name == "tabindex") {
        vp_base.push(Attribute::new("tabindex", "-1", None, false));
    }
    let mut list_attrs = vec![
        Attribute::new("class", "v-list-scroll", None, false),
        style("--h", max_height),
    ];
    list_attrs.extend(attributes);
    let effective_variant = if variant == ScrollAreaVariant::Default {
        ScrollAreaVariant::Plain
    } else {
        variant
    };
    rsx! {
        ScrollAreaCore {
            variant: effective_variant,
            r#type,
            dir,
            scroll_hide_delay,
            scrollbar_size,
            scrollbar_color,
            scrollbar_variant,
            viewport_base: vp_base,
            viewport_attributes,
            viewport_wrapper,
            attributes: list_attrs,
            {children}
        }
    }
}

#[component]
fn ScrollAreaCore(
    variant: ScrollAreaVariant,
    r#type: ReadSignal<ScrollAreaType>,
    dir: Option<Direction>,
    scroll_hide_delay: u32,
    scrollbar_size: Option<f64>,
    scrollbar_color: Option<String>,
    scrollbar_variant: Option<ScrollbarVariant>,
    viewport_base: Vec<Attribute>,
    viewport_attributes: Vec<Attribute>,
    viewport_wrapper: Option<Callback<Element, Element>>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let direction = resolve_direction(dir, use_direction());
    let dir = use_memo(use_reactive(&direction, |dir| dir));
    let parent = try_use_context::<ScrollbarContext>();
    let appearance = use_memo(use_reactive(
        (&scrollbar_size, &scrollbar_color, &scrollbar_variant),
        move |(size, color, variant)| {
            let inherited = parent.map(|ctx| (ctx.appearance)()).unwrap_or_default();
            resolve_appearance(size, color.as_deref(), variant, &inherited)
        },
    ));
    use_context_provider(|| ScrollbarContext {
        appearance: appearance.into(),
    });

    let scroll_area = use_signal(|| None::<HtmlElement>);
    let mut viewport = use_signal(|| None::<HtmlElement>);
    let mut content = use_signal(|| None::<HtmlElement>);
    let scrollbar_x = use_signal(|| None::<HtmlElement>);
    let scrollbar_y = use_signal(|| None::<HtmlElement>);
    let scrollbar_x_enabled = use_signal(|| false);
    let corner_width = use_signal(|| 0.0);
    let corner_height = use_signal(|| 0.0);
    let hide_delay = use_signal(|| scroll_hide_delay);

    let ctx = use_context_provider(|| ScrollAreaContext {
        scroll_type: r#type,
        dir: dir.into(),
        scroll_hide_delay: hide_delay.into(),
        scroll_area,
        viewport,
        content,
        scrollbar_x,
        scrollbar_y,
        scrollbar_x_enabled,
        corner_width,
        corner_height,
    });

    let mount_root = use_behaviour(move |el: HtmlElement| {
        let mut sa = ctx.scroll_area;
        sa.set(Some(el));
        struct Guard(Signal<Option<HtmlElement>>);
        impl Drop for Guard {
            fn drop(&mut self) {
                let _ = self.0.try_write().map(|mut s| *s = None);
            }
        }
        Guard(sa)
    });
    let mount_viewport = use_callback(move |event: MountedEvent| {
        viewport.set(
            event
                .data()
                .downcast::<web_sys::Element>()
                .map(|el| el.clone().unchecked_into()),
        );
    });
    let mount_content = use_callback(move |event: MountedEvent| {
        content.set(
            event
                .data()
                .downcast::<web_sys::Element>()
                .map(|el| el.clone().unchecked_into()),
        );
    });

    let current = appearance();
    let mut root_base = vec![
        Attribute::new("dir", dir().as_str(), None, false),
        Attribute::new("data-slot", "scroll-area", None, false),
        Attribute::new("data-part", "root", None, false),
        Attribute::new(
            "data-scrollbar-variant",
            current.scrollbar_variant.as_str(),
            None,
            false,
        ),
        Attribute::new("class", variant.class_name(), None, false),
        style("position", "relative"),
        style(
            "--radix-scroll-area-corner-width",
            format!("{}px", js_fixed_3(corner_width())),
        ),
        style(
            "--radix-scroll-area-corner-height",
            format!("{}px", js_fixed_3(corner_height())),
        ),
    ];
    root_base.extend(appearance_style_attrs(&current));
    root_base.extend(attributes!(div {
        onmounted: move |event| mount_root.call(event),
    }));

    let vp_merged_base = {
        let mut list = viewport_base;
        list.push(Attribute::new(
            "data-radix-scroll-area-viewport",
            "",
            None,
            false,
        ));
        list.push(Attribute::new(
            "data-slot",
            "scroll-area-viewport",
            None,
            false,
        ));
        list.push(Attribute::new("data-part", "viewport", None, false));
        list.push(style(
            "overflow-x",
            if scrollbar_x_enabled() {
                "scroll"
            } else {
                "hidden"
            },
        ));
        list.push(style("overflow-y", "scroll"));
        list.extend(attributes!(div {
            onmounted: move |event| mount_viewport.call(event),
        }));
        list
    };
    let normalized_vp_attrs = normalize_overflow_attrs(viewport_attributes);

    let viewport_el = rsx! {
        div { ..merge(vec![vp_merged_base, normalized_vp_attrs]),
            div {
                style: "min-width:100%;display:table",
                onmounted: move |event| mount_content.call(event),
                {children}
            }
        }
    };

    rsx! {
        div { ..merge(vec![root_base, attributes]),
            if let Some(wrapper) = viewport_wrapper {
                {wrapper.call(viewport_el)}
            } else {
                {viewport_el}
            }
            ScrollBar {
                scrollbar_size: current.scrollbar_size,
                scrollbar_color: current.scrollbar_color.clone(),
                scrollbar_variant: current.scrollbar_variant,
            }
            ScrollAreaCorner {}
        }
    }
}

#[component]
fn ScrollAreaCorner() -> Element {
    let ctx = use_context::<ScrollAreaContext>();
    let has_both = (ctx.scrollbar_x)().is_some() && (ctx.scrollbar_y)().is_some();
    let show = (ctx.scroll_type)() != ScrollAreaType::Scroll && has_both;
    let cw = ctx.corner_width;
    let ch = ctx.corner_height;

    let mut resize_guard = use_hook(|| CopyValue::new(None::<Resizes>));
    use_effect(move || {
        resize_guard.set(None);
        if !BROWSER {
            return;
        }
        let sx = (ctx.scrollbar_x)();
        let sy = (ctx.scrollbar_y)();
        if !show {
            set_if_changed(cw, 0.0);
            set_if_changed(ch, 0.0);
            return;
        }
        let measure = {
            let sx = sx.clone();
            let sy = sy.clone();
            move || {
                let h = sx.as_ref().map_or(0.0, |el| f64::from(el.offset_height()));
                let w = sy.as_ref().map_or(0.0, |el| f64::from(el.offset_width()));
                set_if_changed(cw, w);
                set_if_changed(ch, h);
            }
        };
        measure();
        let observer = Resizes::new(move |_| measure());
        if let Some(obs) = &observer {
            if let Some(el) = &sx {
                obs.observe(el);
            }
            if let Some(el) = &sy {
                obs.observe(el);
            }
        }
        resize_guard.set(observer);
    });

    let width = cw();
    let height = ch();
    if !show || width <= 0.0 || height <= 0.0 {
        return rsx! {};
    }
    let dir = (ctx.dir)();
    let inline_style = match dir {
        Direction::Ltr => {
            format!("width:{width}px;height:{height}px;position:absolute;right:0;bottom:0")
        }
        Direction::Rtl => {
            format!("width:{width}px;height:{height}px;position:absolute;left:0;bottom:0")
        }
    };
    rsx! {
        div {
            "data-slot": "scroll-area-corner",
            style: inline_style,
        }
    }
}

struct DragState {
    pointer_id: i32,
    pointer_offset: f64,
    rail_left: f64,
    rail_top: f64,
    prev_user_select: String,
    prev_scroll_behavior: String,
}

fn read_thumb_sizes(viewport: &HtmlElement, rail: &HtmlElement, vertical: bool) -> ThumbSizes {
    let content = if vertical {
        f64::from(viewport.scroll_height())
    } else {
        f64::from(viewport.scroll_width())
    };
    let vp_size = if vertical {
        f64::from(viewport.offset_height())
    } else {
        f64::from(viewport.offset_width())
    };
    let rail_size = if vertical {
        f64::from(rail.client_height())
    } else {
        f64::from(rail.client_width())
    };
    let (pad_start, pad_end) = if vertical {
        (
            parse_px_int(&rail.computed("padding-top")),
            parse_px_int(&rail.computed("padding-bottom")),
        )
    } else {
        (
            parse_px_int(&rail.computed("padding-left")),
            parse_px_int(&rail.computed("padding-right")),
        )
    };
    ThumbSizes {
        content,
        viewport: vp_size,
        scrollbar: ScrollbarSizes {
            size: rail_size,
            padding_start: pad_start,
            padding_end: pad_end,
        },
    }
}

fn parse_px_float(value: &str) -> f64 {
    value
        .trim()
        .strip_suffix("px")
        .unwrap_or(value.trim())
        .parse::<f64>()
        .unwrap_or_else(|_| parse_px_int(value))
}

fn sync_thumb_transform(rail: &HtmlElement, viewport: &HtmlElement, vertical: bool) -> bool {
    let position = read_scroll_pos(viewport, vertical);
    let Ok(Some(thumb)) = rail
        .query_selector(r#"[data-slot="scroll-area-thumb"]"#)
        .map(|opt| opt.and_then(|el| el.dyn_into::<HtmlElement>().ok()))
    else {
        return false;
    };
    let (pad_start, pad_end) = if vertical {
        (
            parse_px_float(&rail.computed("padding-top")),
            parse_px_float(&rail.computed("padding-bottom")),
        )
    } else {
        (
            parse_px_float(&rail.computed("padding-left")),
            parse_px_float(&rail.computed("padding-right")),
        )
    };
    let rail_len = if vertical {
        f64::from(rail.client_height())
    } else {
        f64::from(rail.client_width())
    };
    // Use floating-point thumb sizing rather than rounded offsetHeight so bottom-pinned scrollports
    // match Radix's getThumbOffsetFromScroll transform without sub-pixel drift.
    let thumb_len = get_thumb_size(&ThumbSizes {
        content: if vertical {
            f64::from(viewport.scroll_height())
        } else {
            f64::from(viewport.scroll_width())
        },
        viewport: if vertical {
            f64::from(viewport.offset_height())
        } else {
            f64::from(viewport.offset_width())
        },
        scrollbar: ScrollbarSizes {
            size: rail_len,
            padding_start: pad_start,
            padding_end: pad_end,
        },
    });
    let travel = (rail_len - (pad_start + pad_end) - thumb_len).max(0.0);
    let max_scroll = if vertical {
        (f64::from(viewport.scroll_height()) - f64::from(viewport.offset_height())).max(0.0)
    } else {
        (f64::from(viewport.scroll_width()) - f64::from(viewport.offset_width())).max(0.0)
    };
    let reversed = !vertical && rail.computed("direction") == "rtl";
    let clamped = if reversed {
        position.clamp(-max_scroll, 0.0)
    } else {
        position.clamp(0.0, max_scroll)
    };
    let offset = if max_scroll > 0.0 {
        clamped / max_scroll * travel
    } else {
        0.0
    };
    let transform = if vertical {
        format!("translate3d(0, {offset}px, 0)")
    } else {
        format!("translate3d({offset}px, 0, 0)")
    };
    thumb.style_to("transform", &transform);
    true
}

/// Custom scrollbar rail and thumb for a [`ScrollArea`].
#[component]
pub fn ScrollBar(
    #[props(default)] orientation: ScrollOrientation,
    /// Keep the scrollbar element mounted even when hidden.
    #[props(default)]
    force_mount: bool,
    /// Visible thumb thickness in pixels, overriding the enclosing [`ScrollArea`] or provider.
    #[props(default)]
    scrollbar_size: Option<f64>,
    /// Thumb and active-rail colour, overriding the enclosing [`ScrollArea`] or provider.
    #[props(default)]
    scrollbar_color: Option<String>,
    /// Thumb paint style, overriding the enclosing [`ScrollArea`] or provider.
    #[props(default)]
    scrollbar_variant: Option<ScrollbarVariant>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_context::<ScrollAreaContext>();
    let inherited = use_inherited_appearance();
    let appearance = resolve_appearance(
        scrollbar_size,
        scrollbar_color.as_deref(),
        scrollbar_variant,
        &inherited,
    );
    let is_horizontal = !orientation.is_vertical();
    let vertical = orientation.is_vertical();

    // ScrollAreaCore always mounts its vertical bar. Only horizontal bars are optional.
    let mut enabled_guard = use_hook(|| CopyValue::new(None::<Signal<bool>>));
    use_effect(move || {
        if is_horizontal {
            let mut target = ctx.scrollbar_x_enabled;
            target.set(true);
            enabled_guard.set(Some(target));
        }
    });
    use_drop(move || {
        if let Some(mut target) = enabled_guard.take() {
            let _ = target.try_write().map(|mut v| *v = false);
        }
    });

    fn schedule_debounced_resize(
        raf_slot: &Rc<RefCell<Option<Ticker>>>,
        timer_slot: &Rc<RefCell<Option<Timer>>>,
        run: impl FnMut() + Clone + 'static,
    ) {
        raf_slot.borrow_mut().take();
        timer_slot.borrow_mut().take();
        let raf = Rc::clone(raf_slot);
        let timer = Rc::clone(timer_slot);
        *raf_slot.borrow_mut() = Some(frame::repeat(move |_| {
            raf.borrow_mut().take();
            *timer.borrow_mut() = Some(timer::after(10.0, run.clone()));
        }));
    }

    struct VisGuard {
        _resize: Option<Resizes>,
        _listeners: Vec<Listener>,
        timers: Vec<Rc<RefCell<Option<Timer>>>>,
        tickers: Vec<Rc<RefCell<Option<Ticker>>>>,
    }
    impl Drop for VisGuard {
        fn drop(&mut self) {
            for t in &self.timers {
                t.borrow_mut().take();
            }
            for t in &self.tickers {
                t.borrow_mut().take();
            }
        }
    }

    // Track visibility based on ScrollAreaType.
    let visible = use_signal(|| false);
    let mut vis_guard = use_hook(|| CopyValue::new(None::<VisGuard>));
    use_effect(move || {
        vis_guard.set(None);
        if !BROWSER {
            return;
        }
        let scroll_type = (ctx.scroll_type)();
        let hide_delay = f64::from((ctx.scroll_hide_delay)());
        match scroll_type {
            ScrollAreaType::Always => {
                set_if_changed(visible, true);
            }
            ScrollAreaType::Auto => {
                let Some(vp) = (ctx.viewport)() else { return };
                let measure = {
                    let vp = vp.clone();
                    move || {
                        let overflow = if is_horizontal {
                            vp.offset_width() < vp.scroll_width()
                        } else {
                            vp.offset_height() < vp.scroll_height()
                        };
                        set_if_changed(visible, overflow);
                    }
                };
                let debounce: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
                let resize_raf: Rc<RefCell<Option<Ticker>>> = Rc::new(RefCell::new(None));
                let resize_timer = Rc::clone(&debounce);
                let raf_slot = Rc::clone(&resize_raf);
                let observer = Resizes::new(move |_| {
                    schedule_debounced_resize(&raf_slot, &resize_timer, measure.clone());
                });
                if let Some(obs) = &observer {
                    obs.observe(&vp);
                    if let Some(content) = (ctx.content)() {
                        obs.observe(&content);
                    }
                }
                vis_guard.set(Some(VisGuard {
                    _resize: observer,
                    _listeners: Vec::new(),
                    timers: vec![debounce],
                    tickers: vec![resize_raf],
                }));
            }
            ScrollAreaType::Hover => {
                let Some(root) = (ctx.scroll_area)() else {
                    return;
                };
                let hide_timer: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
                let enter_timer = Rc::clone(&hide_timer);
                let enter = dom::listen(&root, "pointerenter", move |_: web_sys::Event| {
                    enter_timer.borrow_mut().take();
                    try_set_if_changed(visible, true);
                });
                let leave_timer = Rc::clone(&hide_timer);
                let leave = dom::listen(&root, "pointerleave", move |_: web_sys::Event| {
                    *leave_timer.borrow_mut() = Some(timer::after(hide_delay, move || {
                        try_set_if_changed(visible, false);
                    }));
                });
                vis_guard.set(Some(VisGuard {
                    _resize: None,
                    _listeners: vec![enter, leave],
                    timers: vec![hide_timer],
                    tickers: Vec::new(),
                }));
            }
            ScrollAreaType::Scroll => {
                let Some(vp) = (ctx.viewport)() else { return };
                let prev = Rc::new(Cell::new(if is_horizontal {
                    vp.scroll_left()
                } else {
                    vp.scroll_top()
                }));
                let end_timer: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
                let vp_clone = vp.clone();
                let scroll_timer = Rc::clone(&end_timer);
                let on_scroll = dom::listen(&vp, "scroll", move |_: web_sys::Event| {
                    let pos = if is_horizontal {
                        vp_clone.scroll_left()
                    } else {
                        vp_clone.scroll_top()
                    };
                    if pos != prev.get() {
                        prev.set(pos);
                        try_set_if_changed(visible, true);
                        *scroll_timer.borrow_mut() =
                            Some(timer::after(100.0 + hide_delay, move || {
                                try_set_if_changed(visible, false);
                            }));
                    }
                });
                vis_guard.set(Some(VisGuard {
                    _resize: None,
                    _listeners: vec![on_scroll],
                    timers: vec![end_timer],
                    tickers: Vec::new(),
                }));
            }
        }
    });

    let is_visible = visible() || (ctx.scroll_type)() == ScrollAreaType::Always;
    let should_render = force_mount || is_visible;

    let mut rail_el = use_signal(|| None::<HtmlElement>);
    let mut sizes = use_signal(ThumbSizes::default);
    let drag_state = use_hook(|| Rc::new(RefCell::new(None::<DragState>)));
    let thumb_pointer_offset = use_hook(|| Rc::new(Cell::new(0.0)));

    let ScrollFeedback {
        watch_vis,
        state: mut feedback,
        active,
        dragging,
        set_dragging,
    } = use_scroll_feedback(false, None, Some(ctx.viewport), true);

    let mount_rail = use_behaviour(move |el: HtmlElement| {
        let mut slot = if is_horizontal {
            ctx.scrollbar_x
        } else {
            ctx.scrollbar_y
        };
        slot.set(Some(el.clone()));
        rail_el.set(Some(el.clone()));
        let fb = FeedbackState::new(el, orientation);
        fb.set_active(*active.peek());
        feedback.set(Some(Rc::clone(&fb)));
        struct Guard(
            Signal<Option<HtmlElement>>,
            Signal<Option<HtmlElement>>,
            Rc<FeedbackState>,
            Signal<Option<Rc<FeedbackState>>>,
        );
        impl Drop for Guard {
            fn drop(&mut self) {
                let _ = self.0.try_write().map(|mut s| *s = None);
                let _ = self.1.try_write().map(|mut s| *s = None);
                self.2.stop();
                let _ = self.3.try_write().map(|mut s| *s = None);
            }
        }
        Guard(slot, rail_el, fb, feedback)
    });

    // Measure thumb sizes, follow scroll position on rAF until settled, and intercept wheel over the rail.
    struct TrackingGuard {
        _resize: Option<Resizes>,
        _scroll: Option<Listener>,
        _wheel: Option<Listener>,
        ticker: Rc<RefCell<Option<Ticker>>>,
        resize_raf: Rc<RefCell<Option<Ticker>>>,
        resize_timer: Rc<RefCell<Option<Timer>>>,
    }
    impl Drop for TrackingGuard {
        fn drop(&mut self) {
            self.ticker.borrow_mut().take();
            self.resize_raf.borrow_mut().take();
            self.resize_timer.borrow_mut().take();
        }
    }
    let mut tracking_guard = use_hook(|| CopyValue::new(None::<TrackingGuard>));
    use_effect(move || {
        tracking_guard.set(None);
        if !BROWSER {
            return;
        }
        let (Some(rail), Some(vp)) = (rail_el(), (ctx.viewport)()) else {
            return;
        };
        let sync_sizes = {
            let rail = rail.clone();
            let vp = vp.clone();
            move || {
                let next = read_thumb_sizes(&vp, &rail, vertical);
                if *sizes.peek() != next {
                    sizes.set(next);
                }
                sync_thumb_transform(&rail, &vp, vertical);
            }
        };

        let ticker: Rc<RefCell<Option<Ticker>>> = Rc::new(RefCell::new(None));
        let prev_pos = Rc::new(Cell::new(f64::NAN));
        let scroll_vp = vp.clone();
        let scroll_rail = rail.clone();
        let scroll_ticker = Rc::clone(&ticker);
        let on_scroll = dom::listen(&vp, "scroll", move |_: web_sys::Event| {
            sync_thumb_transform(&scroll_rail, &scroll_vp, vertical);
            if scroll_ticker.borrow().is_some() {
                return;
            }
            let r = scroll_rail.clone();
            let v = scroll_vp.clone();
            let p = Rc::clone(&prev_pos);
            let t = Rc::clone(&scroll_ticker);
            *scroll_ticker.borrow_mut() = Some(frame::repeat(move |_| {
                let current = read_scroll_pos(&v, vertical);
                let moved = current != p.get();
                p.set(current);
                sync_thumb_transform(&r, &v, vertical);
                if !moved {
                    t.borrow_mut().take();
                }
            }));
        });

        let wheel_vp = vp.clone();
        let wheel_rail = rail.clone();
        let on_wheel = dom::listen_active(&rail, "wheel", move |event: WheelEvent| {
            let current_sizes = read_thumb_sizes(&wheel_vp, &wheel_rail, vertical);
            let max_scroll = current_sizes.content - current_sizes.viewport;
            let next = if vertical {
                let pos = read_scroll_pos(&wheel_vp, true) + event.delta_y();
                write_scroll_pos(&wheel_vp, true, pos);
                pos
            } else {
                let pos = read_scroll_pos(&wheel_vp, false) + event.delta_x();
                write_scroll_pos(&wheel_vp, false, pos);
                pos
            };
            if is_scrolling_within_scrollbar_bounds(next, max_scroll) {
                event.prevent_default();
            }
        });

        let resize_raf: Rc<RefCell<Option<Ticker>>> = Rc::new(RefCell::new(None));
        let resize_timer: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
        let resize_raf_slot = Rc::clone(&resize_raf);
        let resize_slot = Rc::clone(&resize_timer);
        let observer = Resizes::new(move |_| {
            schedule_debounced_resize(&resize_raf_slot, &resize_slot, sync_sizes.clone());
        });
        if let Some(obs) = &observer {
            obs.observe(&vp);
            obs.observe(&rail);
            if let Some(content) = (ctx.content)() {
                obs.observe(&content);
            }
        }
        tracking_guard.set(Some(TrackingGuard {
            _resize: observer,
            _scroll: Some(on_scroll),
            _wheel: Some(on_wheel),
            ticker,
            resize_raf,
            resize_timer,
        }));
    });

    let thumb_mount = use_callback(move |_: MountedEvent| {
        if let (Some(rail), Some(vp)) = (rail_el.peek().as_ref(), (ctx.viewport)().as_ref()) {
            sync_thumb_transform(rail, vp, vertical);
        }
    });

    if !should_render {
        return rsx! {};
    }

    let current_sizes = sizes();
    let ratio = get_thumb_ratio(current_sizes.viewport, current_sizes.content);
    let has_thumb = ratio > 0.0 && ratio < 1.0;
    let thumb_px = get_thumb_size(&current_sizes);
    let dir = (ctx.dir)();

    let mut base = vec![
        Attribute::new(
            "data-state",
            if is_visible { "visible" } else { "hidden" },
            None,
            false,
        ),
        Attribute::new("data-orientation", orientation.as_str(), None, false),
        Attribute::new("data-slot", "scroll-area-scrollbar", None, false),
        Attribute::new(
            "data-motion",
            if active() { "on" } else { "off" },
            None,
            false,
        ),
        Attribute::new(
            "data-scrollbar-variant",
            appearance.scrollbar_variant.as_str(),
            None,
            false,
        ),
        Attribute::new("class", "v-scroll__bar", None, false),
        style("position", "absolute"),
    ];
    if dragging() {
        base.push(Attribute::new("data-dragging", "true", None, false));
    }
    if vertical {
        base.push(style("top", "0"));
        match dir {
            Direction::Ltr => base.push(style("right", "0")),
            Direction::Rtl => base.push(style("left", "0")),
        }
        base.push(style("bottom", "var(--radix-scroll-area-corner-height)"));
        base.push(style(
            "--radix-scroll-area-thumb-height",
            format!("{thumb_px}px"),
        ));
    } else {
        base.push(style("bottom", "0"));
        match dir {
            Direction::Ltr => {
                base.push(style("left", "0"));
                base.push(style("right", "var(--radix-scroll-area-corner-width)"));
            }
            Direction::Rtl => {
                base.push(style("left", "var(--radix-scroll-area-corner-width)"));
                base.push(style("right", "0"));
            }
        }
        base.push(style(
            "--radix-scroll-area-thumb-width",
            format!("{thumb_px}px"),
        ));
    }
    base.extend(appearance_style_attrs(&appearance));

    let drag_down = Rc::clone(&drag_state);
    let drag_move = Rc::clone(&drag_state);
    let drag_up = Rc::clone(&drag_state);

    let on_pointer_enter = move |event: Event<PointerData>| {
        if let Some(fb) = feedback.peek().as_ref() {
            fb.hover(true);
            let coords = event.data().client_coordinates();
            fb.point(coords.x, coords.y);
        }
    };
    let on_pointer_leave = move |_: Event<PointerData>| {
        if let Some(fb) = feedback.peek().as_ref() {
            fb.hover(false);
        }
    };
    let down_offset = Rc::clone(&thumb_pointer_offset);
    let on_pointer_down = move |event: Event<PointerData>| {
        if event.data().trigger_button() != Some(dioxus::html::input_data::MouseButton::Primary) {
            return;
        }
        let coords = event.data().client_coordinates();
        if let (Some(rail), Some(vp)) = (rail_el.peek().as_ref(), (ctx.viewport)().as_ref()) {
            let rect = rail.get_bounding_client_rect();
            let current_sizes = read_thumb_sizes(vp, rail, vertical);
            let pointer_offset = down_offset.get();
            let prev_user_select = dom::document()
                .and_then(|d| d.body())
                .map(|b| b.inline("-webkit-user-select"))
                .unwrap_or_default();
            if let Some(body) = dom::document().and_then(|d| d.body()) {
                body.style_to("-webkit-user-select", "none");
            }
            let prev_scroll_behavior = vp.inline("scroll-behavior");
            vp.style_to("scroll-behavior", "auto");
            let _ = rail.set_pointer_capture(event.data().pointer_id());
            let pointer_pos = if vertical {
                coords.y - rect.top()
            } else {
                coords.x - rect.left()
            };
            let target_pos =
                get_scroll_position_from_pointer(pointer_pos, pointer_offset, &current_sizes, dir);
            write_scroll_pos(vp, vertical, target_pos);
            *drag_down.borrow_mut() = Some(DragState {
                pointer_id: event.data().pointer_id(),
                pointer_offset,
                rail_left: rect.left(),
                rail_top: rect.top(),
                prev_user_select,
                prev_scroll_behavior,
            });
        }
        set_dragging.call(true);
        if let Some(fb) = feedback.peek().as_ref() {
            fb.point(coords.x, coords.y);
        }
    };
    let on_pointer_move = move |event: Event<PointerData>| {
        let coords = event.data().client_coordinates();
        if let Some(drag) = drag_move.borrow().as_ref()
            && drag.pointer_id == event.data().pointer_id()
            && let (Some(rail), Some(vp)) = (rail_el.peek().as_ref(), (ctx.viewport)().as_ref())
        {
            let current_sizes = read_thumb_sizes(vp, rail, vertical);
            let pointer_pos = if vertical {
                coords.y - drag.rail_top
            } else {
                coords.x - drag.rail_left
            };
            let target_pos = get_scroll_position_from_pointer(
                pointer_pos,
                drag.pointer_offset,
                &current_sizes,
                dir,
            );
            write_scroll_pos(vp, vertical, target_pos);
        }
        if let Some(fb) = feedback.peek().as_ref() {
            fb.point(coords.x, coords.y);
        }
    };
    let finish_drag_up = Rc::clone(&drag_up);
    let finish_drag_cancel = Rc::clone(&drag_up);
    let finish_drag_lost = Rc::clone(&drag_up);
    let finish_drag = move |state: &Rc<RefCell<Option<DragState>>>, pointer_id: i32| {
        if let Some(drag) = state.borrow_mut().take() {
            if let Some(rail) = rail_el.peek().as_ref()
                && rail.has_pointer_capture(pointer_id)
            {
                let _ = rail.release_pointer_capture(pointer_id);
            }
            if let Some(body) = dom::document().and_then(|d| d.body()) {
                body.style_to("-webkit-user-select", &drag.prev_user_select);
            }
            if let Some(vp) = (ctx.viewport)().as_ref() {
                vp.style_to("scroll-behavior", &drag.prev_scroll_behavior);
            }
        }
        set_dragging.call(false);
    };

    let drag_thumb_down = Rc::clone(&thumb_pointer_offset);
    let drag_thumb_up = Rc::clone(&thumb_pointer_offset);

    base.extend(attributes!(div {
        onmounted: move |event: MountedEvent| {
            watch_vis.call(event.clone());
            mount_rail.call(event);
        },
    }));

    let handlers = attributes!(div {
        onpointerenter: on_pointer_enter,
        onpointerleave: on_pointer_leave,
        onpointerdown: on_pointer_down,
        onpointermove: on_pointer_move,
        onpointerup: move |e| finish_drag(&finish_drag_up, e.data().pointer_id()),
        onpointercancel: move |e| finish_drag(&finish_drag_cancel, e.data().pointer_id()),
        onlostpointercapture: move |e| finish_drag(&finish_drag_lost, e.data().pointer_id()),
    });

    rsx! {
        div {
            ..merge(vec![base, handlers, attributes]),
            if has_thumb {
                div {
                    "data-state": "visible",
                    "data-slot": "scroll-area-thumb",
                    "data-part": "thumb",
                    class: "v-scroll__thumb",
                    style: "width:var(--radix-scroll-area-thumb-width);height:var(--radix-scroll-area-thumb-height);transform:translate3d(0px, 0px, 0px)",
                    onmounted: thumb_mount,
                    onpointerdown: move |event: Event<PointerData>| {
                        if let Some(rail) = rail_el.peek().as_ref()
                            && let Ok(Some(thumb)) =
                                rail.query_selector(r#"[data-slot="scroll-area-thumb"]"#)
                        {
                            let rect = thumb.get_bounding_client_rect();
                            let coords = event.data().client_coordinates();
                            let offset = if vertical {
                                coords.y - rect.top()
                            } else {
                                coords.x - rect.left()
                            };
                            drag_thumb_down.set(offset);
                        }
                    },
                    onpointerup: move |_| {
                        drag_thumb_up.set(0.0);
                    },
                    if appearance.scrollbar_variant == ScrollbarVariant::Organic {
                        ScrollThumbPaint { orientation }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct OwnedMetrics {
    max_scroll: f64,
    thumb_size: f64,
    thumb_offset: f64,
    travel: f64,
    scroll_top: f64,
    viewport: f64,
    native_fallback: bool,
}

struct OwnedDrag {
    pointer_id: i32,
    grab_offset: f64,
}

fn scroll_owner_to(owner: &web_sys::Element, top: f64) {
    let options = ScrollToOptions::new();
    options.set_top(top);
    options.set_behavior(ScrollBehavior::Instant);
    owner.scroll_to_with_scroll_to_options(&options);
}

/// Overlay scrollbar synchronized to the document viewport. Mount once near the application root.
#[component]
pub fn PageScrollBar(
    /// Visible thumb thickness in pixels, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_size: Option<f64>,
    /// Thumb and active-rail colour, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_color: Option<String>,
    /// Thumb paint style, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_variant: Option<ScrollbarVariant>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        OwnedScrollBar {
            is_document: true,
            scrollbar_size,
            scrollbar_color,
            scrollbar_variant,
            attributes,
        }
    }
}

/// Overlay scrollbar mounted beside an existing native scrolling element inside a positioned parent.
#[component]
pub fn ElementScrollBar(
    /// Target native scrolling element. `None` while attaching never falls back to the document.
    scroll_element: ReadSignal<Option<HtmlElement>>,
    /// Increment or change to force a re-measure after controlled content updates.
    #[props(default)]
    refresh_key: ReadSignal<u64>,
    /// Visible thumb thickness in pixels, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_size: Option<f64>,
    /// Thumb and active-rail colour, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_color: Option<String>,
    /// Thumb paint style, overriding any ancestor [`ScrollbarProvider`].
    #[props(default)]
    scrollbar_variant: Option<ScrollbarVariant>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        OwnedScrollBar {
            is_document: false,
            scroll_element,
            refresh_key,
            scrollbar_size,
            scrollbar_color,
            scrollbar_variant,
            attributes,
        }
    }
}

#[component]
fn OwnedScrollBar(
    is_document: bool,
    #[props(default)] scroll_element: ReadSignal<Option<HtmlElement>>,
    #[props(default)] refresh_key: ReadSignal<u64>,
    #[props(default)] scrollbar_size: Option<f64>,
    #[props(default)] scrollbar_color: Option<String>,
    #[props(default)] scrollbar_variant: Option<ScrollbarVariant>,
    attributes: Vec<Attribute>,
) -> Element {
    let inherited = use_inherited_appearance();
    let appearance = resolve_appearance(
        scrollbar_size,
        scrollbar_color.as_deref(),
        scrollbar_variant,
        &inherited,
    );
    let generated_id = crate::id::use_instance_id("page-scroll");
    let controlled_id = use_signal(|| generated_id.clone());
    let mut metrics = use_hook(|| CopyValue::new(OwnedMetrics::default()));
    let layout_state = use_signal(|| (0.0_f64, false));
    let mut rail_el = use_signal(|| None::<HtmlElement>);
    let mut thumb_el = use_hook(|| CopyValue::new(None::<HtmlElement>));
    let thumb_style = use_hook(|| Rc::new(RefCell::new(dom::CachedStyle::new())));
    let drag = use_hook(|| Rc::new(RefCell::new(None::<OwnedDrag>)));

    let explicit_owner = (!is_document).then_some(scroll_element);
    let ScrollFeedback {
        watch_vis,
        state: mut feedback,
        active,
        dragging,
        set_dragging,
    } = use_scroll_feedback(is_document, explicit_owner, None, false);

    let mount_rail = use_behaviour(move |el: HtmlElement| {
        rail_el.set(Some(el.clone()));
        let fb = FeedbackState::new(el, ScrollOrientation::Vertical);
        fb.set_active(*active.peek());
        feedback.set(Some(Rc::clone(&fb)));
        struct Guard(
            Signal<Option<HtmlElement>>,
            Rc<FeedbackState>,
            Signal<Option<Rc<FeedbackState>>>,
        );
        impl Drop for Guard {
            fn drop(&mut self) {
                let _ = self.0.try_write().map(|mut s| *s = None);
                self.1.stop();
                let _ = self.2.try_write().map(|mut s| *s = None);
            }
        }
        Guard(rail_el, fb, feedback)
    });

    struct OwnedObserverGuard {
        _resize: Option<Resizes>,
        _listeners: Vec<Listener>,
        _owner_guard: ScrollbarOwnerGuard,
        _frame: Rc<RefCell<Option<frame::OnceHandle>>>,
        owner: web_sys::Element,
        previous_id: Option<String>,
        generated_id: String,
    }

    impl Drop for OwnedObserverGuard {
        fn drop(&mut self) {
            self._frame.borrow_mut().take();
            if self.previous_id.is_none()
                && self.owner.get_attribute("id").as_deref() == Some(self.generated_id.as_str())
            {
                let _ = self.owner.remove_attribute("id");
            }
        }
    }

    let paint_thumb = {
        let thumb_style = Rc::clone(&thumb_style);
        move |thumb: &HtmlElement, m: OwnedMetrics| {
            let Ok(mut cache) = thumb_style.try_borrow_mut() else {
                return;
            };
            cache.set_el(thumb, "height", &format!("{}px", m.thumb_size));
            cache.set_el(
                thumb,
                "transform",
                &format!("translateY({}px)", m.thumb_offset),
            );
        }
    };

    let mut observer_guard = use_hook(|| CopyValue::new(None::<OwnedObserverGuard>));
    let gen_id_effect = generated_id.clone();
    use_effect(move || {
        let _ = refresh_key();
        observer_guard.set(None);
        if !BROWSER {
            return;
        }
        let Some(rail) = rail_el() else { return };
        let owner: web_sys::Element = if is_document {
            let Some(el) = dom::document()
                .and_then(|d| d.scrolling_element().or_else(|| d.document_element()))
            else {
                return;
            };
            el
        } else {
            let Some(el) = scroll_element() else {
                return;
            };
            el.into()
        };
        let previous_id = owner.get_attribute("id");
        if previous_id.is_none() {
            owner.attr("id", &gen_id_effect);
        }
        let owner_guard = if is_document {
            acquire_page_scrollbar(&owner)
        } else {
            acquire_element_scrollbar(&owner)
        };
        let id_value = previous_id.clone().unwrap_or_else(|| gen_id_effect.clone());
        let pending_frame: Rc<RefCell<Option<frame::OnceHandle>>> = Rc::new(RefCell::new(None));
        let last_valuenow: Rc<Cell<Option<i64>>> = Rc::new(Cell::new(None));
        let mut measure = {
            let owner = owner.clone();
            let rail = rail.clone();
            let id_value = id_value.clone();
            let last_valuenow = Rc::clone(&last_valuenow);
            let paint_thumb = paint_thumb.clone();
            move || {
                try_set_if_changed(controlled_id, id_value.clone());
                let scroll_top = read_scroll_pos(&owner, true);
                let client_height = f64::from(owner.client_height());
                let geom = page_scroll_geometry(
                    f64::from(owner.scroll_height()),
                    client_height,
                    rail.get_bounding_client_rect().height(),
                    scroll_top,
                );
                let native_fallback =
                    !is_document && owner.scroll_width() > owner.client_width() + 1;
                if !is_document {
                    owner.attr(
                        "data-element-scrollbar",
                        if native_fallback {
                            "horizontal"
                        } else {
                            "mounted"
                        },
                    );
                }
                let next = OwnedMetrics {
                    max_scroll: geom.max_scroll,
                    thumb_size: geom.thumb_size,
                    thumb_offset: geom.thumb_offset,
                    travel: geom.travel,
                    scroll_top,
                    viewport: client_height,
                    native_fallback,
                };
                if metrics.try_read().is_ok_and(|m| *m != next) {
                    let _ = metrics.try_write().map(|mut m| *m = next);
                }
                if let Some(thumb) = thumb_el.try_read().ok().and_then(|slot| slot.clone()) {
                    paint_thumb(&thumb, next);
                }
                let valuenow = scroll_top.clamp(0.0, geom.max_scroll).round() as i64;
                if last_valuenow.get() != Some(valuenow) {
                    last_valuenow.set(Some(valuenow));
                    rail.attr("aria-valuenow", &valuenow.to_string());
                }
                try_set_if_changed(layout_state, (geom.max_scroll, native_fallback));
            }
        };
        measure();
        let schedule = {
            let pending_frame = Rc::clone(&pending_frame);
            let measure = measure.clone();
            move || {
                if pending_frame.borrow().is_some() {
                    return;
                }
                let slot = Rc::clone(&pending_frame);
                let mut m = measure.clone();
                *pending_frame.borrow_mut() = Some(frame::once(move |_| {
                    slot.borrow_mut().take();
                    m();
                }));
            }
        };
        let resize = Resizes::new({
            let schedule = schedule.clone();
            move |_| schedule()
        });
        if let Some(obs) = &resize {
            obs.observe(&owner);
            obs.observe(&rail);
            if is_document && let Some(body) = dom::document().and_then(|d| d.body()) {
                obs.observe(&body);
            }
        }
        let mut listeners = Vec::new();
        let source: web_sys::EventTarget = if is_document {
            match dom::window() {
                Some(w) => w.into(),
                None => return,
            }
        } else {
            owner.clone().into()
        };
        let s1 = schedule.clone();
        let vel_owner = owner.clone();
        let vel_prev = Cell::new(read_scroll_pos(&owner, true));
        let vel_time = Cell::new(dom::now());
        listeners.push(dom::listen(&source, "scroll", move |_: web_sys::Event| {
            if let Ok(Some(fb)) = feedback.try_read().map(|g| g.clone()) {
                sample_scroll_velocity(&fb, &vel_owner, &vel_prev, &vel_time);
            }
            s1();
        }));
        let s2 = schedule.clone();
        listeners.push(dom::listen(&source, "input", move |_: web_sys::Event| s2()));
        if let Some(window) = dom::window() {
            let s3 = schedule.clone();
            listeners.push(dom::listen(&window, "resize", move |_: web_sys::Event| {
                s3()
            }));
            if let Some(vv) = window.visual_viewport() {
                let s4 = schedule;
                listeners.push(dom::listen(&vv, "resize", move |_: web_sys::Event| s4()));
            }
        }
        observer_guard.set(Some(OwnedObserverGuard {
            _resize: resize,
            _listeners: listeners,
            _owner_guard: owner_guard,
            _frame: pending_frame,
            owner,
            previous_id,
            generated_id: gen_id_effect.clone(),
        }));
    });

    let (max_scroll, native_fallback) = layout_state();
    let initial_scroll_top = metrics.try_read().map_or(0.0, |m| m.scroll_top);
    let has_overflow = (is_document || scroll_element().is_some()) && max_scroll > 0.0;
    let aria_label = find_attr_text(&attributes, "aria-label").unwrap_or_else(|| {
        if is_document {
            "Page scroll position".to_string()
        } else {
            "Text scroll position".to_string()
        }
    });

    let mut base = vec![
        Attribute::new(
            "data-slot",
            if is_document {
                "page-scrollbar"
            } else {
                "element-scrollbar"
            },
            None,
            false,
        ),
        Attribute::new(
            "data-overflow",
            if has_overflow { "true" } else { "false" },
            None,
            false,
        ),
        Attribute::new(
            "data-motion",
            if active() { "on" } else { "off" },
            None,
            false,
        ),
        Attribute::new(
            "data-scrollbar-variant",
            appearance.scrollbar_variant.as_str(),
            None,
            false,
        ),
        Attribute::new("role", "scrollbar", None, false),
        Attribute::new("aria-label", aria_label, None, false),
        Attribute::new("aria-controls", controlled_id(), None, false),
        Attribute::new("aria-orientation", "vertical", None, false),
        Attribute::new("aria-valuemin", "0", None, false),
        Attribute::new("aria-valuemax", max_scroll.round().to_string(), None, false),
        Attribute::new(
            "aria-valuenow",
            initial_scroll_top
                .clamp(0.0, max_scroll)
                .round()
                .to_string(),
            None,
            false,
        ),
        Attribute::new(
            "tabindex",
            if has_overflow && !native_fallback {
                "0"
            } else {
                "-1"
            },
            None,
            false,
        ),
        Attribute::new("class", "v-page-scrollbar", None, false),
    ];
    if native_fallback {
        base.push(Attribute::new("data-native-fallback", "true", None, false));
    }
    if dragging() {
        base.push(Attribute::new("data-dragging", "true", None, false));
    }
    if !has_overflow || native_fallback {
        base.push(Attribute::new("aria-hidden", "true", None, false));
    }
    base.extend(appearance_style_attrs(&appearance));
    base.extend(attributes!(div {
        onmounted: move |event: MountedEvent| {
            watch_vis.call(event.clone());
            mount_rail.call(event);
        },
    }));

    let resolve_owner = move || -> Option<web_sys::Element> {
        if is_document {
            dom::document().and_then(|d| d.scrolling_element().or_else(|| d.document_element()))
        } else {
            scroll_element.peek().clone().map(Into::into)
        }
    };

    let move_scroll = move |client_y: f64, grab_offset: f64| {
        let Some(rail) = rail_el.peek().clone() else {
            return;
        };
        let Some(owner) = resolve_owner() else {
            return;
        };
        let m = *metrics.peek();
        let position = client_y - rail.get_bounding_client_rect().top() - grab_offset;
        let target = if m.travel > 0.0 {
            position / m.travel * m.max_scroll
        } else {
            0.0
        };
        scroll_owner_to(&owner, target.clamp(0.0, m.max_scroll));
    };

    let drag_down = Rc::clone(&drag);
    let drag_move = Rc::clone(&drag);
    let drag_up = Rc::clone(&drag);
    let drag_cancel = Rc::clone(&drag);
    let drag_lost = Rc::clone(&drag);

    let handlers = attributes!(div {
        onpointerenter: move |event: Event<PointerData>| {
            if let Some(fb) = feedback.peek().as_ref() {
                fb.hover(true);
                let coords = event.data().client_coordinates();
                fb.point(coords.x, coords.y);
            }
        },
        onpointerleave: move |_| {
            if let Some(fb) = feedback.peek().as_ref() {
                fb.hover(false);
            }
        },
        onpointerdown: move |event: Event<PointerData>| {
            if event.data().trigger_button() != Some(dioxus::html::input_data::MouseButton::Primary)
            {
                return;
            }
            let m = *metrics.peek();
            if m.max_scroll <= 0.0 {
                return;
            }
            let coords = event.data().client_coordinates();
            if let Some(rail) = rail_el.peek().clone() {
                let rect = rail.get_bounding_client_rect();
                let relative = coords.y - rect.top() - m.thumb_offset;
                let on_thumb = rail
                    .query_selector(r#"[data-slot="page-scrollbar-thumb"]"#)
                    .ok()
                    .flatten()
                    .is_some_and(|thumb| {
                        let t_rect = thumb.get_bounding_client_rect();
                        coords.y >= t_rect.top() && coords.y <= t_rect.bottom()
                    });
                let grab_offset = if on_thumb {
                    relative
                } else {
                    m.thumb_size / 2.0
                };
                *drag_down.borrow_mut() = Some(OwnedDrag {
                    pointer_id: event.data().pointer_id(),
                    grab_offset,
                });
                let _ = rail.set_pointer_capture(event.data().pointer_id());
                event.prevent_default();
                set_dragging.call(true);
                move_scroll(coords.y, grab_offset);
                if let Some(fb) = feedback.peek().as_ref() {
                    fb.point(coords.x, coords.y);
                }
            }
        },
        onpointermove: move |event: Event<PointerData>| {
            let coords = event.data().client_coordinates();
            if let Some(active_drag) = drag_move.borrow().as_ref()
                && active_drag.pointer_id == event.data().pointer_id()
            {
                move_scroll(coords.y, active_drag.grab_offset);
            }
            if let Some(fb) = feedback.peek().as_ref() {
                fb.point(coords.x, coords.y);
            }
        },
        onpointerup: move |event: Event<PointerData>| {
            drag_up.borrow_mut().take();
            set_dragging.call(false);
            if let Some(rail) = rail_el.peek().as_ref()
                && rail.has_pointer_capture(event.data().pointer_id())
            {
                let _ = rail.release_pointer_capture(event.data().pointer_id());
            }
        },
        onpointercancel: move |_| {
            drag_cancel.borrow_mut().take();
            set_dragging.call(false);
        },
        onlostpointercapture: move |_| {
            drag_lost.borrow_mut().take();
            set_dragging.call(false);
        },
        onkeydown: move |event: Event<KeyboardData>| {
            let m = *metrics.peek();
            let target = match event.data().key() {
                Key::ArrowDown => Some(m.scroll_top + 48.0),
                Key::ArrowUp => Some(m.scroll_top - 48.0),
                Key::PageDown => Some(m.scroll_top + m.viewport * 0.9),
                Key::PageUp => Some(m.scroll_top - m.viewport * 0.9),
                Key::Home => Some(0.0),
                Key::End => Some(m.max_scroll),
                Key::Character(ref ch) if ch == " " => {
                    let sign = if event.data().modifiers().shift() {
                        -1.0
                    } else {
                        1.0
                    };
                    Some(m.scroll_top + m.viewport * 0.9 * sign)
                }
                _ => None,
            };
            if let Some(top) = target
                && let Some(owner) = resolve_owner()
            {
                event.prevent_default();
                scroll_owner_to(&owner, top.clamp(0.0, m.max_scroll));
            }
        },
    });

    let thumb_mount_style = Rc::clone(&thumb_style);
    let mount_thumb = use_behaviour(move |el: HtmlElement| {
        thumb_el.set(Some(el.clone()));
        if let Ok(mut cache) = thumb_mount_style.try_borrow_mut() {
            cache.clear();
            let m = *metrics.peek();
            cache.set_el(&el, "height", &format!("{}px", m.thumb_size));
            cache.set_el(
                &el,
                "transform",
                &format!("translateY({}px)", m.thumb_offset),
            );
        }
        struct ClearThumb(CopyValue<Option<HtmlElement>>);
        impl Drop for ClearThumb {
            fn drop(&mut self) {
                let _ = self.0.try_write().map(|mut slot| *slot = None);
            }
        }
        ClearThumb(thumb_el)
    });

    rsx! {
        div {
            ..merge(vec![base, handlers, attributes]),
            div {
                "data-slot": "page-scrollbar-thumb",
                style: "height:0px;transform:translateY(0px)",
                onmounted: mount_thumb,
                if appearance.scrollbar_variant == ScrollbarVariant::Organic {
                    ScrollThumbPaint { orientation: ScrollOrientation::Vertical }
                }
            }
        }
    }
}
