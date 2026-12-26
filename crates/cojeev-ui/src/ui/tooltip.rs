//! Contextual hints anchored beside a trigger on hover or focus.
//!
//! Exports [`TooltipProvider`], [`Tooltip`], [`TooltipTrigger`], [`TooltipPortal`] and
//! [`TooltipContent`], plus [`TooltipAppearance`]. Positioning uses [`Side`], [`Align`],
//! [`Sticky`] and [`Padding`] from [`crate::position`] (re-exported at the crate UI root by
//! `popover`).
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` rather than wrapping
//! `dioxus_primitives::tooltip::Tooltip`. The primitive wraps everything in an extra `<div>`,
//! renders its trigger as a `<div>` with `tabindex="0"`, lacks [`TooltipProvider`], shared
//! delay/skip-delay timing, `delayed-open`/`instant-open` states, hoverable grace-area transit,
//! collision-aware positioning, and top-layer (`popover="manual"`) presentation.

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{dom, timer};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        FlowAppearanceKind, MorphCategory, OverlayLayerConfig, use_flow_appearance, use_morph,
        use_overlay_layer, use_overlay_position,
    },
    position::{Align, Padding, PositionOptions, Rect, Side, Sticky},
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::sync::atomic::{AtomicUsize, Ordering};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
const BROWSER: bool = true;
const DEFAULT_DELAY_DURATION: f64 = 220.0;
const DEFAULT_SKIP_DELAY_DURATION: f64 = 300.0;
static NEXT_TOOLTIP_ID: AtomicUsize = AtomicUsize::new(1);

/// Visual surface variant for [`TooltipContent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipAppearance {
    /// Ink callout with a hairline connector pointing toward the trigger.
    Callout,
    /// Horizontal ink hint suited for a label and keyboard shortcut.
    Shortcut,
    /// Paper annotation card with a pink accent bar.
    Annotation,
}

impl TooltipAppearance {
    /// Upstream `data-appearance` attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Callout => "callout",
            Self::Shortcut => "shortcut",
            Self::Annotation => "annotation",
        }
    }
}

/// 2D point in viewport coordinates for pointer grace-area geometry.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

/// Side of a rect through which the pointer exited.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExitSide {
    Top,
    Bottom,
    Left,
    Right,
}

/// Pure `data-state` attribute value matching Radix tooltip states.
fn state_str(open: bool, was_open_delayed: bool) -> &'static str {
    if !open {
        "closed"
    } else if was_open_delayed {
        "delayed-open"
    } else {
        "instant-open"
    }
}

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn get_exit_side(point: Point, rect: Rect) -> ExitSide {
    let top = (rect.y - point.y).abs();
    let bottom = (rect.y + rect.height - point.y).abs();
    let right = (rect.x + rect.width - point.x).abs();
    let left = (rect.x - point.x).abs();
    let min = top.min(bottom).min(right).min(left);
    if min == left {
        ExitSide::Left
    } else if min == right {
        ExitSide::Right
    } else if min == top {
        ExitSide::Top
    } else {
        ExitSide::Bottom
    }
}

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn get_padded_exit_points(exit_point: Point, exit_side: ExitSide, padding: f64) -> [Point; 2] {
    match exit_side {
        ExitSide::Top => [
            Point {
                x: exit_point.x - padding,
                y: exit_point.y + padding,
            },
            Point {
                x: exit_point.x + padding,
                y: exit_point.y + padding,
            },
        ],
        ExitSide::Bottom => [
            Point {
                x: exit_point.x - padding,
                y: exit_point.y - padding,
            },
            Point {
                x: exit_point.x + padding,
                y: exit_point.y - padding,
            },
        ],
        ExitSide::Left => [
            Point {
                x: exit_point.x + padding,
                y: exit_point.y - padding,
            },
            Point {
                x: exit_point.x + padding,
                y: exit_point.y + padding,
            },
        ],
        ExitSide::Right => [
            Point {
                x: exit_point.x - padding,
                y: exit_point.y - padding,
            },
            Point {
                x: exit_point.x - padding,
                y: exit_point.y + padding,
            },
        ],
    }
}

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn get_points_from_rect(rect: Rect) -> [Point; 4] {
    let (left, top) = (rect.x, rect.y);
    let (right, bottom) = (rect.x + rect.width, rect.y + rect.height);
    [
        Point { x: left, y: top },
        Point { x: right, y: top },
        Point {
            x: right,
            y: bottom,
        },
        Point { x: left, y: bottom },
    ]
}

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn get_hull(points: &[Point]) -> Vec<Point> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x).then_with(|| a.y.total_cmp(&b.y)));
    get_hull_presorted(&sorted)
}

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn get_hull_presorted(points: &[Point]) -> Vec<Point> {
    if points.len() <= 1 {
        return points.to_vec();
    }
    let mut upper: Vec<Point> = Vec::with_capacity(points.len());
    for &p in points {
        while upper.len() >= 2 {
            let q = upper[upper.len() - 1];
            let r = upper[upper.len() - 2];
            if (q.x - r.x) * (p.y - r.y) >= (q.y - r.y) * (p.x - r.x) {
                upper.pop();
            } else {
                break;
            }
        }
        upper.push(p);
    }
    upper.pop();

    let mut lower: Vec<Point> = Vec::with_capacity(points.len());
    for &p in points.iter().rev() {
        while lower.len() >= 2 {
            let q = lower[lower.len() - 1];
            let r = lower[lower.len() - 2];
            if (q.x - r.x) * (p.y - r.y) >= (q.y - r.y) * (p.x - r.x) {
                lower.pop();
            } else {
                break;
            }
        }
        lower.push(p);
    }
    lower.pop();

    if upper.len() == 1 && lower.len() == 1 && upper[0].x == lower[0].x && upper[0].y == lower[0].y
    {
        upper
    } else {
        upper.extend(lower);
        upper
    }
}

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn is_point_in_polygon(point: Point, polygon: &[Point]) -> bool {
    if polygon.is_empty() {
        return false;
    }
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let ii = polygon[i];
        let jj = polygon[j];
        let intersects = (ii.y > point.y) != (jj.y > point.y)
            && point.x < (jj.x - ii.x) * (point.y - ii.y) / (jj.y - ii.y) + ii.x;
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

#[cfg(target_arch = "wasm32")]
fn build_grace_area(exit_point: Point, source: &HtmlElement, target: &HtmlElement) -> Vec<Point> {
    let s = source.get_bounding_client_rect();
    let t = target.get_bounding_client_rect();
    let exit_side = get_exit_side(
        exit_point,
        Rect::new(s.left(), s.top(), s.width(), s.height()),
    );
    let padded = get_padded_exit_points(exit_point, exit_side, 5.0);
    let target_points = get_points_from_rect(Rect::new(t.left(), t.top(), t.width(), t.height()));
    let mut all = Vec::with_capacity(6);
    all.extend_from_slice(&padded);
    all.extend_from_slice(&target_points);
    get_hull(&all)
}

#[cfg(target_arch = "wasm32")]
mod registry {
    use std::{cell::RefCell, rc::Rc};

    type Entry = (usize, Rc<dyn Fn()>);

    thread_local! {
        static OPEN_TOOLTIPS: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
    }

    pub fn register(id: usize, close: Rc<dyn Fn()>) {
        OPEN_TOOLTIPS.with(|list| {
            let mut list = list.borrow_mut();
            list.retain(|(existing, _)| *existing != id);
            list.push((id, close));
        });
    }

    pub fn unregister(id: usize) {
        let _ = OPEN_TOOLTIPS.try_with(|list| {
            list.borrow_mut().retain(|(existing, _)| *existing != id);
        });
    }

    pub fn close_others(opening_id: usize) {
        let closers: Vec<Rc<dyn Fn()>> = OPEN_TOOLTIPS.with(|list| {
            list.borrow()
                .iter()
                .filter(|(id, _)| *id != opening_id)
                .map(|(_, close)| close.clone())
                .collect()
        });
        for close in closers {
            close();
        }
    }
}

#[derive(Clone, Copy)]
struct TooltipProviderContext {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    delay_duration: ReadSignal<f64>,
    skip_delay_duration: ReadSignal<f64>,
    disable_hoverable_content: ReadSignal<bool>,
    is_open_delayed: Signal<bool>,
    is_pointer_in_transit: Signal<bool>,
    active_tooltip: Signal<Option<usize>>,
    #[cfg(target_arch = "wasm32")]
    skip_delay_timer: CopyValue<Option<timer::Timer>>,
}

impl TooltipProviderContext {
    fn on_open(mut self, id: usize) {
        let skip = *self.skip_delay_duration.peek();
        if skip <= 0.0 {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.skip_delay_timer.set(None);
        }
        self.is_open_delayed.set(false);
        self.active_tooltip.set(Some(id));
    }

    fn on_close(mut self, id: usize) {
        let skip = *self.skip_delay_duration.peek();
        if skip <= 0.0 {
            return;
        }
        if *self.active_tooltip.peek() != Some(id) {
            return;
        }
        self.active_tooltip.set(None);
        #[cfg(target_arch = "wasm32")]
        {
            let mut is_open_delayed = self.is_open_delayed;
            self.skip_delay_timer.set(Some(timer::after(skip, move || {
                let _ = is_open_delayed.try_write().map(|mut v| *v = true);
            })));
        }
    }
}

fn use_provider_state(
    delay_duration: ReadSignal<f64>,
    skip_delay_duration: ReadSignal<f64>,
    disable_hoverable_content: ReadSignal<bool>,
) -> TooltipProviderContext {
    let is_open_delayed = use_signal(|| true);
    let is_pointer_in_transit = use_signal(|| false);
    let active_tooltip = use_signal(|| None::<usize>);
    #[cfg(target_arch = "wasm32")]
    let skip_delay_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));

    TooltipProviderContext {
        delay_duration,
        skip_delay_duration,
        disable_hoverable_content,
        is_open_delayed,
        is_pointer_in_transit,
        active_tooltip,
        #[cfg(target_arch = "wasm32")]
        skip_delay_timer,
    }
}

#[derive(Clone, Copy)]
struct TooltipContext {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    id: usize,
    content_id: Memo<String>,
    custom_content_id: Signal<Option<String>>,
    open: Memo<bool>,
    was_open_delayed: Signal<bool>,
    trigger: Signal<Option<HtmlElement>>,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    disable_hoverable_content: Memo<bool>,
    provider: TooltipProviderContext,
    on_trigger_enter: Callback<()>,
    on_trigger_leave: Callback<()>,
    on_open: Callback<()>,
    on_close: Callback<()>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
}

/// Shares tooltip hover delay and skip-delay state across descendant [`Tooltip`] instances.
///
/// Renders no wrapper element.
#[component]
pub fn TooltipProvider(
    /// Delay in milliseconds before a tooltip opens on pointer hover.
    #[props(default = DEFAULT_DELAY_DURATION)]
    delay_duration: ReadSignal<f64>,
    /// Window in milliseconds after closing where the next tooltip opens without delay.
    #[props(default = DEFAULT_SKIP_DELAY_DURATION)]
    skip_delay_duration: ReadSignal<f64>,
    /// Close tooltips as soon as the pointer leaves the trigger instead of keeping content hoverable.
    #[props(default)]
    disable_hoverable_content: ReadSignal<bool>,
    children: Element,
) -> Element {
    let ctx = use_provider_state(
        delay_duration,
        skip_delay_duration,
        disable_hoverable_content,
    );
    use_context_provider(|| ctx);
    rsx! { {children} }
}

/// Pure context provider for a tooltip. Renders no wrapper element.
#[component]
pub fn Tooltip(
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the tooltip opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Override [`TooltipProvider`]'s `disable_hoverable_content` setting.
    disable_hoverable_content: Option<bool>,
    /// Override [`TooltipProvider`]'s `delay_duration` setting (in milliseconds).
    delay_duration: Option<f64>,
    children: Element,
) -> Element {
    let existing_provider = try_use_context::<TooltipProviderContext>();
    let fallback_delay = use_signal(|| DEFAULT_DELAY_DURATION);
    let fallback_skip = use_signal(|| DEFAULT_SKIP_DELAY_DURATION);
    let fallback_disable = use_signal(|| false);
    let fallback_provider = use_provider_state(
        fallback_delay.into(),
        fallback_skip.into(),
        fallback_disable.into(),
    );
    let provider = existing_provider.unwrap_or(fallback_provider);

    let id = use_hook(|| NEXT_TOOLTIP_ID.fetch_add(1, Ordering::Relaxed));
    let default_content_id = use_hook(|| format!("cojeev-tooltip-{id}"));
    let custom_content_id = use_signal(|| None::<String>);
    let content_id =
        use_memo(move || custom_content_id().unwrap_or_else(|| default_content_id.clone()));

    let mut was_open_delayed = use_signal(|| false);
    let trigger = use_signal(|| None::<HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut open_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));

    let disable_hover = use_memo(move || {
        disable_hoverable_content.unwrap_or_else(|| (provider.disable_hoverable_content)())
    });

    let wrapped_on_change = use_callback(move |next: bool| {
        if next {
            provider.on_open(id);
            #[cfg(target_arch = "wasm32")]
            registry::close_others(id);
        } else {
            provider.on_close(id);
        }
        on_open_change.call(next);
    });
    let (open, set_open) = use_controlled(open, default_open, wrapped_on_change);

    // Keep provider state and other open tooltips in sync when controlled `open` changes externally.
    let mut prev_open = use_hook(|| CopyValue::new(default_open));
    use_effect(move || {
        let current = open();
        let previous = prev_open.replace(current);
        if current != previous {
            if current {
                provider.on_open(id);
                #[cfg(target_arch = "wasm32")]
                registry::close_others(id);
            } else {
                provider.on_close(id);
            }
        }
    });

    let on_open = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        open_timer.set(None);
        was_open_delayed.set(false);
        set_open.call(true);
    });

    let on_close = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        open_timer.set(None);
        set_open.call(false);
    });

    let on_delayed_open = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            let delay = delay_duration.unwrap_or_else(|| *provider.delay_duration.peek());
            open_timer.set(None);
            open_timer.set(Some(timer::after(delay, move || {
                let _ = was_open_delayed.try_write().map(|mut v| *v = true);
                set_open.call(true);
                open_timer.set(None);
            })));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = delay_duration;
            was_open_delayed.set(true);
            set_open.call(true);
        }
    });

    let on_trigger_enter = use_callback(move |()| {
        if *provider.is_open_delayed.peek() {
            on_delayed_open.call(());
        } else {
            on_open.call(());
        }
    });

    let on_trigger_leave = use_callback(move |()| {
        if *disable_hover.peek() {
            on_close.call(());
        } else {
            #[cfg(target_arch = "wasm32")]
            open_timer.set(None);
        }
    });

    use_context_provider(|| TooltipContext {
        id,
        content_id,
        custom_content_id,
        open,
        was_open_delayed,
        trigger,
        disable_hoverable_content: disable_hover,
        provider,
        on_trigger_enter,
        on_trigger_leave,
        on_open,
        on_close,
    });

    rsx! { {children} }
}

/// Element that opens its [`Tooltip`] on hover or keyboard focus.
///
/// Renders a `<button>` by default without forcing `type`, matching Radix `Tooltip.Trigger`; pass
/// `r#as` to attach trigger behavior to a [`Button`](crate::ui::Button), link, or custom element.
#[component]
pub fn TooltipTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Caller pointermove handler, invoked before tooltip hover tracking.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Caller pointerleave handler, invoked before tooltip leave tracking.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Caller pointerdown handler, invoked before tooltip dismissal.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Caller focus handler, invoked before opening the tooltip.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Caller blur handler, invoked before closing the tooltip.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Caller click handler, invoked before closing the tooltip.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Caller mounted handler, invoked before capturing the anchor element.
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<TooltipContext>();
    let is_open = (ctx.open)();
    let state = state_str(is_open, (ctx.was_open_delayed)());
    let describedby = is_open.then(|| (ctx.content_id)());

    let mut is_pointer_down = use_hook(|| CopyValue::new(false));
    let mut has_pointer_move_opened = use_hook(|| CopyValue::new(false));
    #[cfg(target_arch = "wasm32")]
    let mut pointer_up_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));

    let on_mount = use_callback(move |event: MountedEvent| {
        if let Some(caller) = onmounted {
            caller.call(event.clone());
        }
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.trigger.set(el);
    });

    let handle_pointer_move = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointermove {
            caller.call(event.clone());
        }
        if event.data().pointer_type() == "touch" {
            return;
        }
        if !*has_pointer_move_opened.peek() && !*ctx.provider.is_pointer_in_transit.peek() {
            ctx.on_trigger_enter.call(());
            has_pointer_move_opened.set(true);
        }
    });

    let handle_pointer_leave = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerleave {
            caller.call(event);
        }
        ctx.on_trigger_leave.call(());
        has_pointer_move_opened.set(false);
    });

    let handle_pointer_down = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerdown {
            caller.call(event);
        }
        if *ctx.open.peek() {
            ctx.on_close.call(());
        }
        is_pointer_down.set(true);
        #[cfg(target_arch = "wasm32")]
        if let Some(doc) = dom::document() {
            // Never drop the listener from inside its own closure; replace it on the next
            // pointerdown or drop it when the trigger unmounts.
            pointer_up_listener.set(None);
            let listener = dom::listen(&doc, "pointerup", move |_: web_sys::PointerEvent| {
                let _ = is_pointer_down.try_write().map(|mut v| *v = false);
            });
            pointer_up_listener.set(Some(listener));
        }
    });

    let handle_focus = use_callback(move |event: FocusEvent| {
        if let Some(caller) = onfocus {
            caller.call(event);
        }
        if !*is_pointer_down.peek() {
            ctx.on_open.call(());
        }
    });

    let handle_blur = use_callback(move |event: FocusEvent| {
        if let Some(caller) = onblur {
            caller.call(event);
        }
        ctx.on_close.call(());
    });

    let handle_click = use_callback(move |event: MouseEvent| {
        if let Some(caller) = onclick {
            caller.call(event);
        }
        ctx.on_close.call(());
    });

    let base = attributes!(button {
        aria_describedby: describedby,
        "data-state": state,
        "data-slot": "tooltip-trigger",
        "data-part": "trigger",
        onmounted: on_mount,
        onpointermove: handle_pointer_move,
        onpointerleave: handle_pointer_leave,
        onpointerdown: handle_pointer_down,
        onfocus: handle_focus,
        onblur: handle_blur,
        onclick: handle_click,
    });
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { button { ..merged, {children} } },
    }
}

/// Provides optional `force_mount` context for [`TooltipContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a portal container.
#[component]
pub fn TooltipPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Floating tooltip content positioned around its [`TooltipTrigger`] with collision handling and
/// grow appearance motion.
#[component]
pub fn TooltipContent(
    /// Optional visual surface variant (`callout`, `shortcut`, `annotation`).
    appearance: Option<TooltipAppearance>,
    /// Optional custom element id; keeps the trigger's `aria-describedby` in sync.
    id: Option<String>,
    /// Preferred side relative to the trigger.
    #[props(default = Side::Top)]
    side: Side,
    /// Distance in pixels from the trigger along the main axis.
    #[props(default = 8.0)]
    side_offset: f64,
    /// Preferred alignment along the cross axis.
    #[props(default = Align::Center)]
    align: Align,
    /// Offset in pixels along the alignment axis.
    #[props(default = 0.0)]
    align_offset: f64,
    /// Flip and shift to stay within the viewport.
    #[props(default = true)]
    avoid_collisions: bool,
    /// Padding kept clear inside the viewport edge.
    #[props(default)]
    collision_padding: Padding,
    /// Whether collision shifting stops at the anchor edge (`Partial`) or always stays visible
    /// (`Always`).
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the tooltip when its trigger scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override [`TooltipPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<TooltipContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let mut mounted = use_signal(|| force_mount || *ctx.open.peek());

    use_effect(move || {
        if (force_mount || (ctx.open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    if !force_mount && !(ctx.open)() && !mounted() {
        return rsx! {};
    }

    rsx! {
        TooltipContentInner {
            appearance,
            id,
            side,
            side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            force_mount,
            on_exit_complete: move |()| {
                if !force_mount && !*ctx.open.peek() {
                    mounted.set(false);
                }
            },
            attributes,
            {children}
        }
    }
}

#[component]
fn TooltipContentInner(
    appearance: Option<TooltipAppearance>,
    id: Option<String>,
    side: Side,
    side_offset: f64,
    align: Align,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<TooltipContext>();
    let is_open = (ctx.open)();
    let state = state_str(is_open, (ctx.was_open_delayed)());
    let open_signal: ReadSignal<bool> = ctx.open.into();

    // Keep custom `id` synced with `TooltipTrigger`'s `aria-describedby`.
    use_effect(use_reactive((&id,), move |(custom_id,)| {
        if *ctx.custom_content_id.peek() != custom_id {
            ctx.custom_content_id.set(custom_id);
        }
    }));
    use_drop(move || {
        let _ = ctx.custom_content_id.try_write().map(|mut v| *v = None);
        let _ = ctx
            .provider
            .is_pointer_in_transit
            .try_write()
            .map(|mut v| *v = false);
        #[cfg(target_arch = "wasm32")]
        registry::unregister(ctx.id);
    });

    // Register with the global open-tooltip registry so opening another tooltip dismisses this one.
    #[cfg(target_arch = "wasm32")]
    use_hook(move || {
        let on_close = ctx.on_close;
        let open = ctx.open;
        registry::register(
            ctx.id,
            std::rc::Rc::new(move || {
                if *open.peek() {
                    on_close.call(());
                }
            }),
        );
    });

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let options = use_memo(move || PositionOptions {
        side,
        align,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        arrow_width: 0.0,
        arrow_height: 0.0,
        rtl: false,
    });

    use_overlay_position(
        ctx.trigger.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "tooltip",
        portal,
        hide_when_detached,
    );

    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Grow,
        (!force_mount).then_some(on_exit_complete),
    );

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        wrapper_el.set(el);
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        content_el.set(el);
    });

    // Dismiss on Escape or outside pointer-down without trapping focus or moving focus away from
    // the trigger.
    let on_escape = use_callback(move |()| {
        ctx.on_close.call(());
    });
    let on_outside_pointer = use_callback(move |_: bool| {
        ctx.on_close.call(());
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(ctx.trigger.into()),
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    // Dismiss when an ancestor scrollable container holding the trigger scrolls.
    #[cfg(target_arch = "wasm32")]
    let mut scroll_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        scroll_listener.set(None);
        if !BROWSER || !(ctx.open)() {
            return;
        }
        let Some(trigger) = (ctx.trigger)() else {
            return;
        };
        let Some(window) = dom::window() else {
            return;
        };
        let on_close = ctx.on_close;
        scroll_listener.set(Some(dom::capture(
            &window,
            "scroll",
            move |event: web_sys::Event| {
                let contains_trigger = event
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                    .is_some_and(|node| node.contains(Some(trigger.as_ref())));
                if contains_trigger {
                    on_close.call(());
                }
            },
        )));
    });

    // Hoverable content grace-area tracking between trigger and tooltip content.
    #[cfg(target_arch = "wasm32")]
    let mut hover_listeners = use_hook(|| CopyValue::new(None::<(dom::Listener, dom::Listener)>));
    #[cfg(target_arch = "wasm32")]
    let mut grace_area = use_hook(|| CopyValue::new(None::<Vec<Point>>));
    #[cfg(target_arch = "wasm32")]
    let mut transit_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        hover_listeners.set(None);
        transit_listener.set(None);
        grace_area.set(None);
        if !BROWSER || !(ctx.open)() || (ctx.disable_hoverable_content)() {
            ctx.provider.is_pointer_in_transit.set(false);
            return;
        }
        let (Some(trigger), Some(content)) = ((ctx.trigger)(), content_el()) else {
            return;
        };
        let Some(doc) = dom::document() else {
            return;
        };
        let is_in_transit = ctx.provider.is_pointer_in_transit;
        let on_close = ctx.on_close;
        let (trigger_for_move, content_for_move) = (trigger.clone(), content.clone());
        let start_transit = std::rc::Rc::new(
            move |event: web_sys::PointerEvent, source: &HtmlElement, target: &HtmlElement| {
                let mut grace_area = grace_area;
                let mut transit_listener = transit_listener;
                let mut is_in_transit = is_in_transit;
                let (x, y) = dom::position(&event);
                let polygon = build_grace_area(Point { x, y }, source, target);
                grace_area.set(Some(polygon));
                let _ = is_in_transit.try_write().map(|mut v| *v = true);
                let (trigger_check, content_check) =
                    (trigger_for_move.clone(), content_for_move.clone());
                let move_listener = dom::listen(
                    &doc,
                    "pointermove",
                    move |move_event: web_sys::PointerEvent| {
                        let Some(poly) = grace_area.peek().clone() else {
                            return;
                        };
                        let (mx, my) = dom::position(&move_event);
                        let target_node = move_event
                            .target()
                            .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
                        let entered_target = target_node.as_ref().is_some_and(|node| {
                            trigger_check.contains(Some(node)) || content_check.contains(Some(node))
                        });
                        if entered_target {
                            grace_area.set(None);
                            let _ = is_in_transit.try_write().map(|mut v| *v = false);
                        } else if !is_point_in_polygon(Point { x: mx, y: my }, &poly) {
                            grace_area.set(None);
                            let _ = is_in_transit.try_write().map(|mut v| *v = false);
                            on_close.call(());
                        }
                    },
                );
                transit_listener.set(Some(move_listener));
            },
        );
        let (trigger_a, content_a, start_a) =
            (trigger.clone(), content.clone(), start_transit.clone());
        let trigger_leave =
            dom::listen(&trigger, "pointerleave", move |e: web_sys::PointerEvent| {
                start_a(e, &trigger_a, &content_a);
            });
        let (trigger_b, content_b, start_b) = (trigger, content, start_transit);
        let content_leave = dom::listen(
            &content_b.clone(),
            "pointerleave",
            move |e: web_sys::PointerEvent| {
                start_b(e, &content_b, &trigger_b);
            },
        );
        hover_listeners.set(Some((trigger_leave, content_leave)));
    });

    let aria_label = attributes.iter().find_map(|attr| {
        if attr.name == "aria-label" {
            match &attr.value {
                dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    });
    let resolved_id = id.unwrap_or_else(|| (ctx.content_id)());

    let base = attributes!(div {
        class: "v-tip -show",
        id: aria_label.is_none().then_some(resolved_id.clone()),
        role: aria_label.is_none().then_some("tooltip"),
        "data-slot": "tooltip-content",
        "data-part": "content",
        "data-appearance": appearance.map(TooltipAppearance::as_str),
        "data-state": state,
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        onmounted: on_content_mount,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div {
                ..merged,
                if appearance.is_some() {
                    TooltipPaint {}
                }
                {children}
                if let Some(label) = aria_label {
                    span {
                        id: resolved_id,
                        role: "tooltip",
                        style: "position:absolute;border:0px;width:1px;height:1px;padding:0px;margin:-1px;overflow:hidden;clip:rect(0px,0px,0px,0px);white-space:nowrap;word-wrap:normal",
                        {label}
                    }
                }
            }
        }
    }
}

#[component]
fn TooltipPaint() -> Element {
    let mount = use_morph(MorphCategory::Surfaces);
    rsx! {
        span {
            class: "v-tooltip-paint",
            "data-morph": "both",
            "data-r": "css",
            "aria-hidden": "true",
            onmounted: mount,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_attribute_matches_radix_states() {
        assert_eq!(state_str(false, false), "closed");
        assert_eq!(state_str(false, true), "closed");
        assert_eq!(state_str(true, false), "instant-open");
        assert_eq!(state_str(true, true), "delayed-open");
    }

    #[test]
    fn exit_side_picks_nearest_rect_edge() {
        let rect = Rect::new(100.0, 200.0, 80.0, 40.0);
        assert_eq!(
            get_exit_side(Point { x: 101.0, y: 220.0 }, rect),
            ExitSide::Left
        );
        assert_eq!(
            get_exit_side(Point { x: 179.0, y: 220.0 }, rect),
            ExitSide::Right
        );
        assert_eq!(
            get_exit_side(Point { x: 140.0, y: 201.0 }, rect),
            ExitSide::Top
        );
        assert_eq!(
            get_exit_side(Point { x: 140.0, y: 239.0 }, rect),
            ExitSide::Bottom
        );
    }

    #[test]
    fn padded_exit_points_offset_inward_on_exit_axis() {
        let p = Point { x: 100.0, y: 50.0 };
        assert_eq!(
            get_padded_exit_points(p, ExitSide::Top, 5.0),
            [Point { x: 95.0, y: 55.0 }, Point { x: 105.0, y: 55.0 },]
        );
        assert_eq!(
            get_padded_exit_points(p, ExitSide::Bottom, 5.0),
            [Point { x: 95.0, y: 45.0 }, Point { x: 105.0, y: 45.0 },]
        );
        assert_eq!(
            get_padded_exit_points(p, ExitSide::Left, 5.0),
            [Point { x: 105.0, y: 45.0 }, Point { x: 105.0, y: 55.0 },]
        );
        assert_eq!(
            get_padded_exit_points(p, ExitSide::Right, 5.0),
            [Point { x: 95.0, y: 45.0 }, Point { x: 95.0, y: 55.0 },]
        );
    }

    #[test]
    fn convex_hull_and_point_in_polygon_cover_transit_corridor() {
        let trigger = Rect::new(100.0, 200.0, 100.0, 40.0);
        let content = Rect::new(80.0, 140.0, 140.0, 40.0);
        let padded = get_padded_exit_points(Point { x: 150.0, y: 200.0 }, ExitSide::Top, 5.0);
        let mut pts = Vec::new();
        pts.extend_from_slice(&padded);
        pts.extend_from_slice(&get_points_from_rect(content));
        let hull = get_hull(&pts);

        assert!(is_point_in_polygon(Point { x: 150.0, y: 190.0 }, &hull));
        assert!(is_point_in_polygon(Point { x: 120.0, y: 160.0 }, &hull));
        assert!(!is_point_in_polygon(Point { x: 10.0, y: 10.0 }, &hull));
        assert!(!is_point_in_polygon(Point { x: 250.0, y: 190.0 }, &hull));
        assert_eq!(get_points_from_rect(trigger).len(), 4);
    }
}
