//! Horizontally scrolling slide region with scroll-snap tracking, keyboard navigation,
//! dot indicators, stacked deck helper, and optional organic horizontal scrollbar.
//!
//! Uses [`ScrollArea`] and [`ScrollBar`] when `scrollbar` is enabled on [`CarouselContent`].

use super::{
    Button, ButtonVariant, Icon, IconButton, IconButtonSize, IconButtonVariant, ScrollArea,
    ScrollAreaVariant, ScrollBar, ScrollDirection, ScrollOrientation, icons,
};
#[cfg(target_arch = "wasm32")]
use crate::motion::BROWSER;
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{FlowOptions, use_choreography, use_flow_group},
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as WebElement, HtmlElement, KeyboardEvent, ScrollBehavior, ScrollToOptions};

/// Visual arrangement preset written to `data-presentation` on [`Carousel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarouselPresentation {
    /// Peeking horizontal shelf of cards.
    Shelf,
    /// Full-width reading spread.
    Story,
    /// Spread paired with a miniature index grid.
    Index,
}

impl CarouselPresentation {
    /// Returns the attribute value matching upstream `data-presentation`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shelf => "shelf",
            Self::Story => "story",
            Self::Index => "index",
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, Debug, PartialEq)]
struct ScrollIntent {
    index: usize,
    position: f64,
}

#[derive(Clone, Copy)]
struct CarouselRuntime {
    viewport: Signal<Option<CarouselViewport>>,
    current_ref: CopyValue<usize>,
    #[cfg(target_arch = "wasm32")]
    last_position: CopyValue<f64>,
    #[cfg(target_arch = "wasm32")]
    intent: CopyValue<Option<ScrollIntent>>,
    #[cfg(target_arch = "wasm32")]
    count: Signal<usize>,
    #[cfg(target_arch = "wasm32")]
    current: Signal<usize>,
    #[cfg(target_arch = "wasm32")]
    can_previous: Signal<bool>,
    #[cfg(target_arch = "wasm32")]
    can_next: Signal<bool>,
    quiet: ReadSignal<bool>,
}

#[cfg(target_arch = "wasm32")]
type CarouselViewport = HtmlElement;
#[cfg(not(target_arch = "wasm32"))]
type CarouselViewport = ();

/// Shared state and controls exposed to [`Carousel`] descendants via [`use_carousel`].
#[derive(Clone, Copy)]
pub struct CarouselState {
    /// Number of slide elements currently tracked inside [`CarouselContent`].
    pub count: ReadSignal<usize>,
    /// Zero-based index of the active slide.
    pub current: ReadSignal<usize>,
    /// Whether scrolling toward an earlier slide is possible.
    pub can_previous: ReadSignal<bool>,
    /// Whether scrolling toward a later slide is possible.
    pub can_next: ReadSignal<bool>,
    /// Presentation preset set on the enclosing [`Carousel`], if any.
    pub presentation: ReadSignal<Option<CarouselPresentation>>,
    /// Explicit writing direction set on the enclosing [`Carousel`], if any.
    pub direction: ReadSignal<Option<ScrollDirection>>,
    runtime: CarouselRuntime,
}

impl CarouselState {
    /// Recomputes slide count, current index, and navigation availability from the viewport.
    pub fn update(&self) {
        self.runtime.update();
    }

    /// Moves forward (`direction > 0`) or backward (`direction < 0`) by one slide.
    pub fn scroll(&self, direction: f64) {
        if direction.is_finite() {
            let delta = if direction > 0.0 {
                1isize
            } else if direction < 0.0 {
                -1isize
            } else {
                0isize
            };
            let current = *self.runtime.current_ref.peek() as isize;
            let next = (current + delta).max(0) as usize;
            self.scroll_to(next);
        }
    }

    /// Scrolls to `index`, using instant motion when reduced motion or Motion Off is active.
    pub fn scroll_to(&self, index: usize) {
        let instant = *self.runtime.quiet.peek();
        self.runtime.seek(index, instant);
    }

    /// Updates `--carousel-viewport-width` and snaps immediately to the active slide.
    pub fn refresh(&self) {
        self.runtime.refresh();
    }

    /// Clears any in-flight programmatic scroll intent so user scrolling takes over.
    pub fn interrupt(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            let mut intent = self.runtime.intent;
            intent.set(None);
        }
    }

    /// Re-synchronizes active slide state after scrolling settles.
    pub fn settle(&self) {
        self.runtime.settle();
    }

    #[cfg(target_arch = "wasm32")]
    fn bind_viewport(&self, el: Option<CarouselViewport>) {
        let mut viewport = self.runtime.viewport;
        viewport.set(el);
    }

    fn viewport_signal(&self) -> Signal<Option<CarouselViewport>> {
        self.runtime.viewport
    }
}

impl CarouselRuntime {
    #[cfg(target_arch = "wasm32")]
    fn update(&self) {
        let Some(el) = self.viewport.peek().clone() else {
            return;
        };
        let children = slides_in(&el);
        let room = (f64::from(el.scroll_width()) - f64::from(el.client_width())).max(0.0);
        let scroll_left = read_scroll_left(&el);
        let mut current = *self.current_ref.peek();
        let mut intent_sig = self.intent;
        let current_intent = *intent_sig.peek();
        let last_pos = *self.last_position.peek();

        if let Some(intent) = current_intent {
            current = intent.index;
            if (scroll_left - intent.position).abs() < 2.0 {
                intent_sig.set(None);
            }
        } else if room > 1.0 && (!last_pos.is_finite() || (last_pos - scroll_left).abs() > 0.5) {
            let positions: Vec<f64> = children
                .iter()
                .map(|child| slide_position(&el, child))
                .collect();
            if let Some(nearest) = nearest_slide_index(&positions, scroll_left) {
                current = nearest;
            }
        }

        let count = children.len();
        let clamped = clamp_current(current, count);
        let mut current_ref = self.current_ref;
        current_ref.set(clamped);
        let mut last_position = self.last_position;
        last_position.set(scroll_left);

        let can_prev = room > 1.0 && clamped > 0;
        let can_next = room > 1.0 && clamped + 1 < count;

        if *self.count.peek() != count {
            let mut sig = self.count;
            sig.set(count);
        }
        if *self.current.peek() != clamped {
            let mut sig = self.current;
            sig.set(clamped);
        }
        if *self.can_previous.peek() != can_prev {
            let mut sig = self.can_previous;
            sig.set(can_prev);
        }
        if *self.can_next.peek() != can_next {
            let mut sig = self.can_next;
            sig.set(can_next);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn update(&self) {}

    #[cfg(target_arch = "wasm32")]
    fn seek(&self, index: usize, instant: bool) {
        let Some(el) = self.viewport.peek().clone() else {
            return;
        };
        let children = slides_in(&el);
        let Some(next) = clamp_slide_index(index as isize, children.len()) else {
            self.update();
            return;
        };
        let Some(child) = children.get(next) else {
            self.update();
            return;
        };
        let position = slide_position(&el, child);
        let mut intent_sig = self.intent;
        intent_sig.set(Some(ScrollIntent {
            index: next,
            position,
        }));
        let mut current_ref = self.current_ref;
        current_ref.set(next);

        let options = ScrollToOptions::new();
        options.set_left(position);
        options.set_behavior(if instant {
            ScrollBehavior::Instant
        } else {
            ScrollBehavior::Smooth
        });
        el.scroll_to_with_scroll_to_options(&options);
        self.update();
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn seek(&self, _index: usize, _instant: bool) {}

    #[cfg(target_arch = "wasm32")]
    fn refresh(&self) {
        let Some(el) = self.viewport.peek().clone() else {
            return;
        };
        use crate::motion::browser::dom::StyleExt;
        let width = format!("{}px", el.client_width());
        if el.inline("--carousel-viewport-width") != width {
            el.style_to("--carousel-viewport-width", &width);
        }
        let current = *self.current_ref.peek();
        self.seek(current, true);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn refresh(&self) {}

    #[cfg(target_arch = "wasm32")]
    fn settle(&self) {
        let mut intent_sig = self.intent;
        if intent_sig.peek().is_some() {
            intent_sig.set(None);
            let mut last_position = self.last_position;
            last_position.set(f64::NAN);
            self.update();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn settle(&self) {}
}

/// Returns the enclosing [`Carousel`] state. Panics if called outside a [`Carousel`].
pub fn use_carousel() -> CarouselState {
    use_context::<CarouselState>()
}

/// Clamps `current` to `0..count`, returning `0` when `count == 0`.
#[cfg(any(test, target_arch = "wasm32"))]
fn clamp_current(current: usize, count: usize) -> usize {
    if count == 0 {
        0
    } else {
        current.min(count - 1)
    }
}

/// Clamps a target slide index into `0..count`, returning `None` when empty.
#[cfg(any(test, target_arch = "wasm32"))]
fn clamp_slide_index(index: isize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(index.clamp(0, (count - 1) as isize) as usize)
}

/// Computes the target `scrollLeft` offset for a slide inside a viewport, respecting RTL and
/// scroll padding.
#[cfg(any(test, target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
fn compute_slide_position(
    scroll_left: f64,
    view_left: f64,
    view_right: f64,
    client_left: f64,
    slide_left: f64,
    slide_right: f64,
    scroll_width: f64,
    client_width: f64,
    scroll_padding: f64,
    rtl: bool,
) -> f64 {
    let room = (scroll_width - client_width).max(0.0);
    let left = scroll_left
        + if rtl {
            slide_right - view_right + client_left + scroll_padding
        } else {
            slide_left - view_left - client_left - scroll_padding
        };
    if rtl {
        left.clamp(-room, 0.0)
    } else {
        left.clamp(0.0, room)
    }
}

/// Finds the slide index whose target scroll position is closest to `scroll_left`.
/// Equal distances favor the later slide, matching upstream.
#[cfg(any(test, target_arch = "wasm32"))]
fn nearest_slide_index(positions: &[f64], scroll_left: f64) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (index, &pos) in positions.iter().enumerate() {
        let distance = (pos - scroll_left).abs();
        if best.is_none_or(|(_, best_distance)| distance <= best_distance) {
            best = Some((index, distance));
        }
    }
    best.map(|(index, _)| index)
}

/// Parses a CSS pixel value string, returning `0.0` for missing or non-numeric values.
#[cfg(any(test, target_arch = "wasm32"))]
fn parse_px(value: &str) -> f64 {
    let trimmed = value.trim();
    let numeric = trimmed.strip_suffix("px").unwrap_or(trimmed);
    numeric.parse::<f64>().unwrap_or(0.0)
}

fn find_attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name == name {
            match &attr.value {
                AttributeValue::Text(text) => Some(text.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn parse_direction(value: Option<&str>) -> Option<ScrollDirection> {
    match value {
        Some("rtl") => Some(ScrollDirection::Rtl),
        Some("ltr") => Some(ScrollDirection::Ltr),
        _ => None,
    }
}

fn is_mouse_default_prevented(event: &MouseEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Event>()
            .is_some_and(web_sys::Event::default_prevented)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[cfg(target_arch = "wasm32")]
fn read_scroll_left(el: &WebElement) -> f64 {
    js_sys::Reflect::get(el, &wasm_bindgen::JsValue::from_str("scrollLeft"))
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or_else(|| f64::from(el.scroll_left()))
}

#[cfg(target_arch = "wasm32")]
fn slide_row(viewport: &HtmlElement) -> Option<WebElement> {
    let nodes = viewport.query_selector_all("[data-carousel-items]").ok()?;
    for i in 0..nodes.length() {
        let Some(node) = nodes.item(i).and_then(|n| n.dyn_into::<WebElement>().ok()) else {
            continue;
        };
        if let Ok(Some(closest)) = node.closest(r#"[data-slot="carousel-content"]"#)
            && closest.is_same_node(Some(viewport))
        {
            return Some(node);
        }
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn slides_in(viewport: &HtmlElement) -> Vec<HtmlElement> {
    let row = slide_row(viewport);
    let container: &WebElement = row.as_ref().unwrap_or(viewport);
    let children = container.children();
    (0..children.length())
        .filter_map(|i| children.item(i)?.dyn_into::<HtmlElement>().ok())
        .collect()
}

#[cfg(target_arch = "wasm32")]
fn slide_position(viewport: &HtmlElement, slide: &HtmlElement) -> f64 {
    use crate::motion::browser::dom::ElementExt;
    let view = viewport.get_bounding_client_rect();
    let rect = slide.get_bounding_client_rect();
    let rtl = viewport.computed("direction") == "rtl";
    let padding = if rtl {
        parse_px(&viewport.computed("scroll-padding-right"))
    } else {
        parse_px(&viewport.computed("scroll-padding-left"))
    };
    compute_slide_position(
        read_scroll_left(viewport),
        view.left(),
        view.right(),
        f64::from(viewport.client_left()),
        rect.left(),
        rect.right(),
        f64::from(viewport.scroll_width()),
        f64::from(viewport.client_width()),
        padding,
        rtl,
    )
}

/// Root region for a horizontally scrolling carousel of slides.
#[component]
pub fn Carousel(
    /// Called on mount and whenever the active slide index changes.
    #[props(default)]
    on_index_change: Option<EventHandler<usize>>,
    /// Layout preset reflected to `data-presentation`.
    #[props(default)]
    presentation: ReadSignal<Option<CarouselPresentation>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let choreography = use_choreography();
    let quiet = use_memo(move || choreography().quiet);

    let explicit_dir = parse_direction(find_attr_text(&attributes, "dir").as_deref());
    let mut direction = use_signal(|| explicit_dir);
    use_effect(use_reactive(&explicit_dir, move |next| {
        if *direction.peek() != next {
            direction.set(next);
        }
    }));

    let viewport = use_signal(|| None::<CarouselViewport>);
    let current_ref = use_hook(|| CopyValue::new(0usize));
    #[cfg(target_arch = "wasm32")]
    let last_position = use_hook(|| CopyValue::new(f64::NAN));
    #[cfg(target_arch = "wasm32")]
    let intent = use_hook(|| CopyValue::new(None::<ScrollIntent>));
    let count = use_signal(|| 0usize);
    let current = use_signal(|| 0usize);
    let can_previous = use_signal(|| false);
    let can_next = use_signal(|| false);

    let mut callback_ref = use_hook(|| CopyValue::new(on_index_change));
    callback_ref.set(on_index_change);

    use_effect(move || {
        let active = current();
        if let Some(callback) = *callback_ref.peek() {
            callback.call(active);
        }
    });

    let runtime = CarouselRuntime {
        viewport,
        current_ref,
        #[cfg(target_arch = "wasm32")]
        last_position,
        #[cfg(target_arch = "wasm32")]
        intent,
        #[cfg(target_arch = "wasm32")]
        count,
        #[cfg(target_arch = "wasm32")]
        current,
        #[cfg(target_arch = "wasm32")]
        can_previous,
        #[cfg(target_arch = "wasm32")]
        can_next,
        quiet: quiet.into(),
    };

    use_context_provider(|| CarouselState {
        count: count.into(),
        current: current.into(),
        can_previous: can_previous.into(),
        can_next: can_next.into(),
        presentation,
        direction: direction.into(),
        runtime,
    });

    let base = attributes!(div {
        "data-slot": "carousel",
        "data-part": "root",
        "data-carousel": "",
        "data-presentation": presentation().map(CarouselPresentation::as_str),
        "data-motion": quiet().then_some("off"),
        role: "region",
        "aria-roledescription": "carousel",
        class: "v-carousel",
    });

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Scrollable slide viewport. Set `scrollbar: true` to wrap in [`ScrollArea`] with an organic
/// horizontal [`ScrollBar`].
#[component]
pub fn CarouselContent(
    /// Renders the viewport inside [`ScrollArea`] with a horizontal organic [`ScrollBar`].
    #[props(default)]
    scrollbar: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let carousel = use_carousel();
    let explicit_dir = parse_direction(find_attr_text(&attributes, "dir").as_deref());
    let mut inherited_direction = use_signal(|| ScrollDirection::Ltr);
    let effective_direction =
        use_memo(
            move || match explicit_dir.or_else(|| (carousel.direction)()) {
                Some(dir) => dir,
                None => inherited_direction(),
            },
        );

    let viewport_sig = carousel.viewport_signal();

    #[cfg(target_arch = "wasm32")]
    {
        use crate::motion::browser::dom::{ElementExt, Mutations, Resizes};

        let mut dir_guard = use_hook(|| CopyValue::new(None::<Mutations>));
        use_effect(move || {
            dir_guard.set(None);
            if !BROWSER || !scrollbar || (carousel.direction)().is_some() || explicit_dir.is_some()
            {
                return;
            }
            let Some(vp) = viewport_sig() else { return };
            let Some(root) = vp.within(r#"[data-slot="carousel"]"#) else {
                return;
            };
            let read_root = root.clone();
            let mut read = move || {
                let next = if read_root.computed("direction") == "rtl" {
                    ScrollDirection::Rtl
                } else {
                    ScrollDirection::Ltr
                };
                if *inherited_direction.peek() != next {
                    inherited_direction.set(next);
                }
            };
            read();
            let observer = Mutations::new(move |_| read());
            if let Some(obs) = &observer {
                obs.attributes(&root, &["dir"]);
                for ancestor in root.ancestors() {
                    obs.attributes(&ancestor, &["dir"]);
                }
            }
            dir_guard.set(observer);
        });

        struct ObserveGuard {
            _resizes: Rc<RefCell<Option<Resizes>>>,
            _mutations: Option<Mutations>,
        }

        let mut observe_guard = use_hook(|| CopyValue::new(None::<ObserveGuard>));
        use_effect(move || {
            observe_guard.set(None);
            // Re-subscribe when presentation or direction changes, matching upstream layout effect.
            let _ = (carousel.presentation)();
            let _ = effective_direction();
            if !BROWSER {
                return;
            }
            let Some(el) = viewport_sig() else { return };
            let ro_slot: Rc<RefCell<Option<Resizes>>> = Rc::new(RefCell::new(None));
            let ro_el = el.clone();
            let ro_slot_inner = Rc::clone(&ro_slot);
            let observe = Rc::new(move || {
                // Dropping the previous observer disconnects stale slide targets before re-observing.
                *ro_slot_inner.borrow_mut() = None;
                let ro = Resizes::new(move |_| carousel.refresh());
                if let Some(ref observer) = ro {
                    observer.observe(&ro_el);
                    for slide in slides_in(&ro_el) {
                        observer.observe(&slide);
                    }
                }
                *ro_slot_inner.borrow_mut() = ro;
                carousel.refresh();
            });

            let row = slide_row(&el);
            let row_target: &WebElement = row.as_ref().unwrap_or(&el);
            let mo_observe = Rc::clone(&observe);
            let mutations = Mutations::new(move |_| {
                mo_observe();
            });
            if let Some(obs) = &mutations {
                obs.children(row_target);
            }
            observe();

            observe_guard.set(Some(ObserveGuard {
                _resizes: ro_slot,
                _mutations: mutations,
            }));
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        &mut inherited_direction,
        &viewport_sig,
        &effective_direction,
    );

    #[cfg(target_arch = "wasm32")]
    let mut settle_timer =
        use_hook(|| CopyValue::new(None::<crate::motion::browser::timer::Timer>));
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        let _ = settle_timer.try_write().map(|mut t| *t = None);
    });

    let on_mount = use_callback(move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<WebElement>()
                .cloned()
                .map(|node| node.unchecked_into::<HtmlElement>());
            carousel.bind_viewport(el);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (event, carousel);
    });

    let on_scroll = use_callback(move |_event: Event<ScrollData>| {
        carousel.update();
        #[cfg(target_arch = "wasm32")]
        {
            if BROWSER {
                settle_timer.set(Some(crate::motion::browser::timer::after(
                    140.0,
                    move || {
                        carousel.settle();
                    },
                )));
            }
        }
    });

    let on_pointer_down = use_callback(move |_event: Event<PointerData>| {
        carousel.interrupt();
    });

    let on_wheel = use_callback(move |_event: Event<WheelData>| {
        carousel.interrupt();
    });

    let on_key_down = use_callback(
        move |#[allow(unused_variables)] event: Event<KeyboardData>| {
            #[cfg(target_arch = "wasm32")]
            {
                let data = event.data();
                let ke = data.downcast::<KeyboardEvent>();
                if ke.is_some_and(|e| e.default_prevented()) {
                    return;
                }
                let Some(vp) = carousel.viewport_signal().peek().clone() else {
                    return;
                };
                let is_self_target = ke
                    .and_then(|e| e.target())
                    .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                    .is_some_and(|node| node.is_same_node(Some(&*vp)));
                if !is_self_target {
                    return;
                }
                let key = ke.map(|e| e.key()).unwrap_or_default();
                match key.as_str() {
                    "Home" => {
                        event.prevent_default();
                        carousel.scroll_to(0);
                    }
                    "End" => {
                        event.prevent_default();
                        let count = *carousel.count.peek();
                        if count > 0 {
                            carousel.scroll_to(count - 1);
                        }
                    }
                    "ArrowLeft" | "ArrowRight" => {
                        use crate::motion::browser::dom::ElementExt;
                        event.prevent_default();
                        let step = if key == "ArrowLeft" { -1.0 } else { 1.0 };
                        let dir = if vp.computed("direction") == "rtl" {
                            -1.0
                        } else {
                            1.0
                        };
                        carousel.scroll(step * dir);
                    }
                    _ => {}
                }
            }
        },
    );

    let has_tabindex = attributes.iter().any(|attr| attr.name == "tabindex");
    let has_role = attributes.iter().any(|attr| attr.name == "role");
    let has_aria_label = attributes.iter().any(|attr| attr.name == "aria-label");

    let mut base = attributes!(div {
        "data-slot": "carousel-content",
        "data-part": "viewport",
        onmounted: move |event| on_mount.call(event),
        onscroll: move |event| on_scroll.call(event),
        onpointerdown: move |event| on_pointer_down.call(event),
        onwheel: move |event| on_wheel.call(event),
        onkeydown: move |event| on_key_down.call(event),
    });
    if !has_tabindex {
        base.push(Attribute::new("tabindex", "0", None, false));
    }

    let viewport_wrapper = use_callback(move |viewport: Element| {
        rsx! {
            {viewport}
            ScrollBar { orientation: ScrollOrientation::Horizontal }
        }
    });

    if scrollbar {
        if !has_role {
            base.push(Attribute::new("role", "group", None, false));
        }
        if !has_aria_label {
            base.push(Attribute::new("aria-label", "Slides", None, false));
        }
        let viewport_attributes = merge(vec![base, attributes]);
        let scroll_area_attrs = vec![
            Attribute::new("class", "v-carousel-scroll", None, false),
            style("--h", "none"),
        ];
        rsx! {
            ScrollArea {
                variant: ScrollAreaVariant::Plain,
                dir: effective_direction,
                viewport_class: Some("v-carousel__viewport".to_string()),
                viewport_attributes,
                viewport_wrapper,
                attributes: scroll_area_attrs,
                div { "data-carousel-items": "", class: "v-carousel__items", {children} }
            }
        }
    } else {
        base.push(Attribute::new("class", "v-carousel__track", None, false));
        rsx! {
            div { ..merge(vec![base, attributes]), {children} }
        }
    }
}

/// A single slide inside [`CarouselContent`].
#[component]
pub fn CarouselItem(
    /// Renders the slide attributes onto a caller-supplied element, omitting `data-slot`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut base = attributes!(div {
        "data-carousel-item": "",
        "data-part": "item",
        role: "group",
        "aria-roledescription": "slide",
    });
    if r#as.is_none() {
        base.push(Attribute::new("data-slot", "carousel-item", None, false));
    }
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Row containing [`CarouselDots`], [`CarouselPrevious`], and [`CarouselNext`].
#[component]
pub fn CarouselNavigation(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        "data-slot": "carousel-navigation",
        class: "v-carousel__nav",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Button that scrolls to the previous slide. Always disabled at the start boundary.
#[component]
pub fn CarouselPrevious(
    #[props(default)] variant: IconButtonVariant,
    #[props(default)] size: IconButtonSize,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let carousel = use_carousel();
    let is_disabled = disabled || !(carousel.can_previous)();
    let mut base = attributes!(button {
        "data-slot": "carousel-previous",
        "data-part": "trigger",
        "aria-label": "Previous slide",
        "data-stable-hit": "",
    });
    if is_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    let handle_click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event.clone());
        }
        if !is_mouse_default_prevented(&event) {
            carousel.scroll(-1.0);
        }
    };
    rsx! {
        IconButton {
            variant,
            size,
            onclick: handle_click,
            attributes: merge(vec![base, attributes]),
            {children.unwrap_or_else(|| rsx! { Icon { icon: icons::ARROW_LEFT } })}
        }
    }
}

/// Button that scrolls to the next slide. Always disabled at the end boundary.
#[component]
pub fn CarouselNext(
    #[props(default)] variant: IconButtonVariant,
    #[props(default)] size: IconButtonSize,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let carousel = use_carousel();
    let is_disabled = disabled || !(carousel.can_next)();
    let mut base = attributes!(button {
        "data-slot": "carousel-next",
        "data-part": "trigger",
        "aria-label": "Next slide",
        "data-stable-hit": "",
    });
    if is_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    let handle_click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event.clone());
        }
        if !is_mouse_default_prevented(&event) {
            carousel.scroll(1.0);
        }
    };
    rsx! {
        IconButton {
            variant,
            size,
            onclick: handle_click,
            attributes: merge(vec![base, attributes]),
            {children.unwrap_or_else(|| rsx! { Icon { icon: icons::ARROW_RIGHT } })}
        }
    }
}

/// Group of slide indicator dots. Automatically generates one [`CarouselDot`] per slide when
/// `children` is omitted.
#[component]
pub fn CarouselDots(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let carousel = use_carousel();
    let flow = use_flow_group(FlowOptions::default());
    let base = attributes!(div {
        "data-slot": "carousel-dots",
        "data-flow": "off",
        class: "v-carousel__dots",
        role: "group",
        "aria-label": "Tiles",
        onmounted: move |event| flow.call(event),
    });
    let count = (carousel.count)();
    rsx! {
        div { ..merge(vec![base, attributes]),
            {children.unwrap_or_else(|| rsx! {
                for index in 0..count {
                    CarouselDot { key: "{index}", index }
                }
            })}
        }
    }
}

/// Indicator button that selects a slide by zero-based index.
#[component]
pub fn CarouselDot(
    /// Zero-based target slide index.
    index: usize,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let carousel = use_carousel();
    let count = (carousel.count)();
    let is_current = (carousel.current)() == index;
    let is_disabled = disabled || index >= count;
    let base = attributes!(button {
        "data-slot": "carousel-dot",
        "data-part": "indicator",
        "data-stable-hit": "",
        "data-morph": "none",
        "aria-label": format!("Tile {}", index + 1),
        "aria-current": is_current.then_some("true"),
        class: "v-carousel__dot",
    });
    let handle_click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event.clone());
        }
        if !is_mouse_default_prevented(&event) {
            carousel.scroll_to(index);
        }
    };
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            r#type: "button",
            disabled: is_disabled,
            onclick: handle_click,
            attributes: merge(vec![base, attributes]),
            {children.unwrap_or_else(|| rsx! {
                span { class: "v-carousel__dot-mark", "aria-hidden": "true" }
            })}
        }
    }
}

/// Decorative stacked-card deck container.
#[component]
pub fn CarouselDeck(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        "data-slot": "carousel-deck",
        class: "v-deck",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_helpers_handle_empty_and_bounds() {
        assert_eq!(clamp_current(3, 0), 0);
        assert_eq!(clamp_current(5, 4), 3);
        assert_eq!(clamp_current(1, 4), 1);

        assert_eq!(clamp_slide_index(0, 0), None);
        assert_eq!(clamp_slide_index(-2, 4), Some(0));
        assert_eq!(clamp_slide_index(2, 4), Some(2));
        assert_eq!(clamp_slide_index(9, 4), Some(3));
    }

    #[test]
    fn slide_position_ltr_and_rtl() {
        let ltr = compute_slide_position(
            0.0, 10.0, 310.0, 0.0, 306.0, 586.0, 900.0, 300.0, 2.0, false,
        );
        assert_eq!(ltr, 294.0);

        let ltr_clamped = compute_slide_position(
            0.0, 10.0, 310.0, 0.0, 800.0, 1080.0, 900.0, 300.0, 2.0, false,
        );
        assert_eq!(ltr_clamped, 600.0);

        let rtl =
            compute_slide_position(0.0, 10.0, 310.0, 0.0, -280.0, 14.0, 900.0, 300.0, 2.0, true);
        assert_eq!(rtl, -294.0);

        let rtl_clamped = compute_slide_position(
            0.0, 10.0, 310.0, 0.0, -900.0, -600.0, 900.0, 300.0, 2.0, true,
        );
        assert_eq!(rtl_clamped, -600.0);
    }

    #[test]
    fn nearest_slide_prefers_later_on_tie() {
        assert_eq!(nearest_slide_index(&[0.0, 300.0, 600.0], 150.0), Some(1));
        assert_eq!(nearest_slide_index(&[0.0, 300.0, 600.0], 400.0), Some(1));
        assert_eq!(nearest_slide_index(&[], 0.0), None);
    }

    #[test]
    fn parse_px_handles_units_and_invalid() {
        assert_eq!(parse_px("8px"), 8.0);
        assert_eq!(parse_px("2.5px"), 2.5);
        assert_eq!(parse_px("auto"), 0.0);
        assert_eq!(parse_px(""), 0.0);
    }
}
