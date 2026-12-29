//! Supplementary rich previews anchored beside a link or trigger on hover or focus.
//!
//! Exports [`HoverCard`], [`HoverCardTrigger`], [`HoverCardPortal`], [`HoverCardContent`], and
//! [`HoverCardAppearance`]. Positioning uses [`Side`], [`Align`], [`Sticky`], and [`Padding`]
//! from [`crate::position`] (re-exported at the crate UI root by `popover`).
//!
//! Per D5 and D6, this module uses the shared controlled state hook rather than wrapping
//! `dioxus_primitives::hover_card::HoverCard`. The primitive inserts an extra wrapper `<div>`,
//! renders its trigger as a `<div>` with `role="button"` and `tabindex="0"`, assigns
//! `role="tooltip"` to content, and lacks open/close delay timers, selection containment,
//! `ScrollArea` integration, collision-aware positioning, and top-layer (`popover="manual"`)
//! presentation.

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{dom, timer};
use crate::{Controlled, controlled::use_controlled_state};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        FlowAppearanceKind, MorphCategory, OverlayLayerConfig, use_flow_appearance, use_morph,
        use_overlay_layer, use_overlay_position,
    },
    position::{Align, Padding, PositionOptions, Side, Sticky},
    ui::{ScrollArea, ScrollAreaVariant},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
const BROWSER: bool = true;
const DEFAULT_OPEN_DELAY: f64 = 300.0;
const DEFAULT_CLOSE_DELAY: f64 = 150.0;
const DEFAULT_SIDE_OFFSET: f64 = 8.0;
const DEFAULT_COLLISION_PADDING: f64 = 8.0;

/// Visual surface variant for [`HoverCardContent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HoverCardAppearance {
    /// Identity card sized for a person or author preview.
    Identity,
    /// Excerpt card suited for a short reading preview.
    Preview,
    /// Visual card suited for artwork or media studies.
    Media,
}

impl HoverCardAppearance {
    /// Upstream `data-appearance` attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::Preview => "preview",
            Self::Media => "media",
        }
    }
}

/// Pure `data-state` attribute value matching Radix hover-card states.
fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

/// Pure scroll-ownership decision matching upstream `scrollable && !asChild`.
fn owns_scroll_area(
    appearance: Option<HoverCardAppearance>,
    scrollable: Option<bool>,
    has_as: bool,
) -> bool {
    let resolved = scrollable.unwrap_or(appearance.is_some());
    resolved && !has_as
}

#[derive(Clone, Copy)]
struct HoverCardContext {
    open: Memo<bool>,
    trigger: Signal<Option<HtmlElement>>,
    has_selection: Signal<bool>,
    is_pointer_down_on_content: Signal<bool>,
    on_open: Callback<()>,
    on_close: Callback<()>,
    on_dismiss: Callback<()>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
}

#[cfg(target_arch = "wasm32")]
struct UserSelectGuard {
    body: HtmlElement,
    content: HtmlElement,
    prev_body_user_select: String,
    prev_body_webkit_user_select: String,
    prev_content_user_select: String,
    prev_content_webkit_user_select: String,
}

#[cfg(target_arch = "wasm32")]
impl UserSelectGuard {
    fn lock(content: HtmlElement) -> Option<Self> {
        let body = dom::document()?.body()?;
        let body_style = body.style();
        let content_style = content.style();
        let prev_body_user_select = body_style
            .get_property_value("user-select")
            .unwrap_or_default();
        let prev_body_webkit_user_select = body_style
            .get_property_value("-webkit-user-select")
            .unwrap_or_default();
        let prev_content_user_select = content_style
            .get_property_value("user-select")
            .unwrap_or_default();
        let prev_content_webkit_user_select = content_style
            .get_property_value("-webkit-user-select")
            .unwrap_or_default();
        let _ = body_style.set_property("user-select", "none");
        let _ = body_style.set_property("-webkit-user-select", "none");
        let _ = content_style.set_property("user-select", "text");
        let _ = content_style.set_property("-webkit-user-select", "text");
        Some(Self {
            body,
            content,
            prev_body_user_select,
            prev_body_webkit_user_select,
            prev_content_user_select,
            prev_content_webkit_user_select,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for UserSelectGuard {
    fn drop(&mut self) {
        restore_style_prop(&self.body, "user-select", &self.prev_body_user_select);
        restore_style_prop(
            &self.body,
            "-webkit-user-select",
            &self.prev_body_webkit_user_select,
        );
        restore_style_prop(&self.content, "user-select", &self.prev_content_user_select);
        restore_style_prop(
            &self.content,
            "-webkit-user-select",
            &self.prev_content_webkit_user_select,
        );
    }
}

#[cfg(target_arch = "wasm32")]
fn restore_style_prop(el: &HtmlElement, name: &str, previous: &str) {
    let style = el.style();
    if previous.is_empty() {
        let _ = style.remove_property(name);
    } else {
        let _ = style.set_property(name, previous);
    }
}

#[cfg(target_arch = "wasm32")]
fn has_document_selection() -> bool {
    let Some(doc) = dom::document() else {
        return false;
    };
    let Ok(get_sel) = js_sys::Reflect::get(&doc, &wasm_bindgen::JsValue::from_str("getSelection"))
    else {
        return false;
    };
    let Ok(func) = get_sel.dyn_into::<js_sys::Function>() else {
        return false;
    };
    let Ok(selection) = func.call0(&doc) else {
        return false;
    };
    if selection.is_null() || selection.is_undefined() {
        return false;
    }
    let Ok(to_str) = js_sys::Reflect::get(&selection, &wasm_bindgen::JsValue::from_str("toString"))
    else {
        return false;
    };
    let Ok(to_str_fn) = to_str.dyn_into::<js_sys::Function>() else {
        return false;
    };
    to_str_fn
        .call0(&selection)
        .ok()
        .and_then(|v| v.as_string())
        .is_some_and(|s| !s.is_empty())
}

#[cfg(target_arch = "wasm32")]
fn disable_tabbable_descendants(container: &HtmlElement) {
    let Ok(nodes) = container
        .query_selector_all("a, button, input, select, textarea, summary, iframe, [tabindex]")
    else {
        return;
    };
    for i in 0..nodes.length() {
        let Some(node) = nodes.item(i) else {
            continue;
        };
        if let Ok(el) = node.dyn_into::<HtmlElement>()
            && el.tab_index() >= 0
        {
            let _ = el.set_attribute("tabindex", "-1");
        }
    }
}

/// Pure context provider for a hover card. Renders no wrapper element.
#[component]
pub fn HoverCard(
    /// Controlled open state.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the hover card opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Delay in milliseconds from pointer enter or focus until the card opens.
    #[props(default = DEFAULT_OPEN_DELAY)]
    open_delay: ReadSignal<f64>,
    /// Delay in milliseconds from pointer leave or blur until the card closes.
    #[props(default = DEFAULT_CLOSE_DELAY)]
    close_delay: ReadSignal<f64>,
    children: Element,
) -> Element {
    let (open, set_open) = use_controlled_state(open, default_open, on_open_change);
    let trigger = use_signal(|| None::<HtmlElement>);
    let has_selection = use_signal(|| false);
    let is_pointer_down_on_content = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    let mut open_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));
    #[cfg(target_arch = "wasm32")]
    let mut close_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));

    let on_open = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            close_timer.set(None);
            let delay = *open_delay.peek();
            open_timer.set(None);
            open_timer.set(Some(timer::after(delay, move || {
                set_open.call(true);
            })));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = open_delay;
            set_open.call(true);
        }
    });

    let on_close = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            open_timer.set(None);
            if !*has_selection.peek() && !*is_pointer_down_on_content.peek() {
                let delay = *close_delay.peek();
                close_timer.set(None);
                close_timer.set(Some(timer::after(delay, move || {
                    set_open.call(false);
                })));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = close_delay;
            if !*has_selection.peek() && !*is_pointer_down_on_content.peek() {
                set_open.call(false);
            }
        }
    });

    let on_dismiss = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            open_timer.set(None);
            close_timer.set(None);
        }
        set_open.call(false);
    });

    use_drop(move || {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = open_timer.try_write().map(|mut t| *t = None);
            let _ = close_timer.try_write().map(|mut t| *t = None);
        }
    });

    use_context_provider(|| HoverCardContext {
        open,
        trigger,
        has_selection,
        is_pointer_down_on_content,
        on_open,
        on_close,
        on_dismiss,
    });

    rsx! { {children} }
}

/// Link or custom element that opens its [`HoverCard`] on hover or keyboard focus.
///
/// Renders an `<a>` by default, matching Radix `HoverCard.Trigger`; pass `r#as` to attach trigger
/// behavior to a [`Button`](crate::ui::Button) or other focusable element.
#[component]
pub fn HoverCardTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Caller pointerenter handler, invoked before opening the hover card.
    onpointerenter: Option<EventHandler<PointerEvent>>,
    /// Caller pointerleave handler, invoked before closing the hover card.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Caller focus handler, invoked before opening the hover card.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Caller blur handler, invoked before closing the hover card.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Caller touchstart handler, invoked before suppressing synthetic mouse hover on touch.
    ontouchstart: Option<EventHandler<TouchEvent>>,
    /// Caller mounted handler, invoked before capturing the anchor element.
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<HoverCardContext>();
    let is_open = (ctx.open)();

    let on_mount = use_callback(move |event: MountedEvent| {
        if let Some(caller) = onmounted {
            caller.call(event.clone());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            ctx.trigger.set(el);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = &mut ctx.trigger;
    });

    let handle_pointer_enter = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerenter {
            caller.call(event.clone());
        }
        if event.data().pointer_type() != "touch" {
            ctx.on_open.call(());
        }
    });

    let handle_pointer_leave = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerleave {
            caller.call(event.clone());
        }
        if event.data().pointer_type() != "touch" {
            ctx.on_close.call(());
        }
    });

    let handle_focus = use_callback(move |event: FocusEvent| {
        if let Some(caller) = onfocus {
            caller.call(event);
        }
        ctx.on_open.call(());
    });

    let handle_blur = use_callback(move |event: FocusEvent| {
        if let Some(caller) = onblur {
            caller.call(event);
        }
        ctx.on_close.call(());
    });

    let handle_touch_start = use_callback(move |event: TouchEvent| {
        if let Some(caller) = ontouchstart {
            caller.call(event.clone());
        }
        event.prevent_default();
    });

    let base = attributes!(a {
        "data-state": state_str(is_open),
        "data-slot": "hover-card-trigger",
        "data-part": "trigger",
        onmounted: on_mount,
        onpointerenter: handle_pointer_enter,
        onpointerleave: handle_pointer_leave,
        onfocus: handle_focus,
        onblur: handle_blur,
        ontouchstart: handle_touch_start,
    });
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { a { ..merged, {children} } },
    }
}

/// Provides optional `force_mount` context for [`HoverCardContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a portal container.
#[component]
pub fn HoverCardPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Floating preview panel anchored beside its [`HoverCardTrigger`] with collision handling, morph
/// surface support, and optional organic scrolling.
#[component]
pub fn HoverCardContent(
    /// Optional visual treatment (`identity`, `preview`, or `media`).
    appearance: Option<HoverCardAppearance>,
    /// Wrap children in an organic [`ScrollArea`]. Defaults to `appearance.is_some()`.
    scrollable: Option<bool>,
    /// Render as another element, receiving slot attributes and children. Disables the owned
    /// [`ScrollArea`].
    r#as: Option<AsChild>,
    /// Preferred side relative to the trigger.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Distance in pixels from the trigger along the main axis.
    #[props(default = DEFAULT_SIDE_OFFSET)]
    side_offset: f64,
    /// Preferred alignment along the cross axis.
    #[props(default = Align::Start)]
    align: Align,
    /// Offset in pixels along the alignment axis.
    #[props(default = 0.0)]
    align_offset: f64,
    /// Flip and shift to stay within the viewport.
    #[props(default = true)]
    avoid_collisions: bool,
    /// Padding kept clear inside the viewport edge.
    #[props(default = Padding::all(DEFAULT_COLLISION_PADDING))]
    collision_padding: Padding,
    /// Whether collision shifting stops at the anchor edge (`Partial`) or always stays visible
    /// (`Always`).
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the hover card when its trigger scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override [`HoverCardPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    /// Caller pointerenter handler, invoked before keeping the card open.
    onpointerenter: Option<EventHandler<PointerEvent>>,
    /// Caller pointerleave handler, invoked before scheduling close.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Caller pointerdown handler, invoked before selection containment.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Caller mounted handler, invoked before positioning and motion hooks.
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<HoverCardContext>();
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
        HoverCardContentInner {
            appearance,
            scrollable,
            r#as,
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
            onpointerenter,
            onpointerleave,
            onpointerdown,
            onmounted,
            attributes,
            {children}
        }
    }
}

#[component]
fn HoverCardContentInner(
    appearance: Option<HoverCardAppearance>,
    scrollable: Option<bool>,
    r#as: Option<AsChild>,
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
    onpointerenter: Option<EventHandler<PointerEvent>>,
    onpointerleave: Option<EventHandler<PointerEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<HoverCardContext>();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();
    let owns_scroll = owns_scroll_area(appearance, scrollable, r#as.is_some());

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let mut contain_selection = use_signal(|| false);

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
        "hover-card",
        portal,
        hide_when_detached,
    );

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Grow,
        (!force_mount).then_some(on_exit_complete),
    );

    // Keep body user-select suppressed only while dragging text inside the hover card.
    #[cfg(target_arch = "wasm32")]
    let mut user_select_guard = use_hook(|| CopyValue::new(None::<UserSelectGuard>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        user_select_guard.set(None);
        if BROWSER
            && contain_selection()
            && let Some(content) = content_el()
        {
            user_select_guard.set(UserSelectGuard::lock(content));
        }
    });

    // Clear selection containment on global pointerup and keep the card open if text is selected.
    #[cfg(target_arch = "wasm32")]
    let mut pointer_up_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    #[cfg(target_arch = "wasm32")]
    let mut selection_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        pointer_up_listener.set(None);
        if !BROWSER || content_el().is_none() {
            return;
        }
        let Some(doc) = dom::document() else {
            return;
        };
        let mut has_selection = ctx.has_selection;
        let mut is_pointer_down = ctx.is_pointer_down_on_content;
        let listener = dom::listen(&doc, "pointerup", move |_: web_sys::PointerEvent| {
            let _ = contain_selection.try_write().map(|mut v| *v = false);
            let _ = is_pointer_down.try_write().map(|mut v| *v = false);
            let _ = selection_timer.try_write().map(|mut t| {
                *t = None;
                *t = Some(timer::after(0.0, move || {
                    if has_document_selection() {
                        let _ = has_selection.try_write().map(|mut v| *v = true);
                    }
                }));
            });
        });
        pointer_up_listener.set(Some(listener));
    });

    // Match Radix by keeping supplementary hover-card descendants out of the Tab order.
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        if BROWSER && let Some(content) = content_el() {
            disable_tabbable_descendants(&content);
        }
    });

    use_drop(move || {
        let _ = ctx.has_selection.try_write().map(|mut v| *v = false);
        let _ = ctx
            .is_pointer_down_on_content
            .try_write()
            .map(|mut v| *v = false);
        #[cfg(target_arch = "wasm32")]
        {
            let _ = selection_timer.try_write().map(|mut t| *t = None);
            let _ = pointer_up_listener.try_write().map(|mut l| *l = None);
            let _ = user_select_guard.try_write().map(|mut g| *g = None);
        }
    });

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            wrapper_el.set(el);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&event, &mut wrapper_el);
    });

    let on_content_mount = use_callback(move |event: MountedEvent| {
        if let Some(caller) = onmounted {
            caller.call(event.clone());
        }
        morph_mount.call(event.clone());
        flow_mount.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            content_el.set(el);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = &mut content_el;
    });

    let handle_pointer_enter = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerenter {
            caller.call(event.clone());
        }
        if event.data().pointer_type() != "touch" {
            ctx.on_open.call(());
        }
    });

    let handle_pointer_leave = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerleave {
            caller.call(event.clone());
        }
        if event.data().pointer_type() != "touch" {
            ctx.on_close.call(());
        }
    });

    let handle_pointer_down = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerdown {
            caller.call(event);
        }
        contain_selection.set(true);
        ctx.has_selection.set(false);
        ctx.is_pointer_down_on_content.set(true);
    });

    let on_escape = use_callback(move |()| {
        ctx.on_dismiss.call(());
    });
    let on_outside_pointer = use_callback(move |_: bool| {
        ctx.on_dismiss.call(());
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

    let base = attributes!(div {
        class: "v-popover",
        "data-slot": "hover-card-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        "data-appearance": appearance.map(HoverCardAppearance::as_str),
        "data-morph": appearance.map(|_| "both"),
        "data-r": appearance.map(|_| "css"),
        "data-scrollable": owns_scroll.then_some("true"),
        onmounted: on_content_mount,
        onpointerenter: handle_pointer_enter,
        onpointerleave: handle_pointer_leave,
        onpointerdown: handle_pointer_down,
    });
    let merged = merge(vec![base, attributes]);

    let body = if owns_scroll {
        rsx! {
            ScrollArea {
                variant: ScrollAreaVariant::Plain,
                class: "v-hovercard-scroll",
                viewport_attributes: attributes!(div { "aria-label": "Preview details" }),
                {children}
            }
        }
    } else {
        children
    };

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            if let Some(render) = r#as {
                {render.call(Slot { attributes: merged, children: body })}
            } else {
                div {
                    ..merged,
                    {body}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_attribute_matches_radix() {
        assert_eq!(state_str(false), "closed");
        assert_eq!(state_str(true), "open");
    }

    #[test]
    fn appearance_values_match_upstream() {
        assert_eq!(HoverCardAppearance::Identity.as_str(), "identity");
        assert_eq!(HoverCardAppearance::Preview.as_str(), "preview");
        assert_eq!(HoverCardAppearance::Media.as_str(), "media");
    }

    #[test]
    fn scroll_ownership_defaults_to_appearance_and_disables_for_as_child() {
        assert!(!owns_scroll_area(None, None, false));
        assert!(owns_scroll_area(
            Some(HoverCardAppearance::Identity),
            None,
            false
        ));
        assert!(owns_scroll_area(None, Some(true), false));
        assert!(!owns_scroll_area(
            Some(HoverCardAppearance::Preview),
            Some(false),
            false
        ));
        assert!(!owns_scroll_area(
            Some(HoverCardAppearance::Media),
            None,
            true
        ));
    }
}
