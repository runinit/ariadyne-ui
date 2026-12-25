//! Dismissible contextual panel anchored next to a trigger.
//!
//! Exports [`Popover`], [`PopoverAnchor`], [`PopoverClose`], [`PopoverContent`],
//! [`PopoverPortal`] and [`PopoverTrigger`], plus [`Side`], [`Align`], [`Sticky`] and [`Padding`]
//! re-exported from [`crate::position`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` rather than
//! wrapping `dioxus_primitives::popover::PopoverRoot`. `PopoverRoot` inserts an extra wrapper
//! `<div>`, defaults to `is_modal = true`, forces `aria-modal="true"` and `aria-labelledby`, uses
//! `document::eval` for focus trapping, and lacks `PopoverAnchor`, `PopoverClose`, `as` slot
//! forwarding, collision-aware positioning, and top-layer (`popover="manual"`) presentation.

use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        FlowAppearanceKind, MorphCategory, use_flow_appearance, use_morph, use_overlay_position,
    },
    position::PositionOptions,
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::sync::atomic::{AtomicUsize, Ordering};
use wasm_bindgen::{JsCast, closure::Closure, convert::FromWasmAbi};
use web_sys::{AddEventListenerOptions, EventTarget, HtmlElement, Node};

pub use crate::position::{Align, Padding, Side, Sticky};

const BROWSER: bool = cfg!(target_arch = "wasm32");
static NEXT_POPOVER_ID: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, Copy)]
struct PopoverContext {
    content_id: Memo<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    toggle: Callback<()>,
    trigger: Signal<Option<HtmlElement>>,
    custom_anchor: Signal<Option<HtmlElement>>,
    has_custom_anchor: Signal<bool>,
    modal: bool,
    interacted_outside: Signal<bool>,
    right_click_outside: Signal<bool>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

/// Pure context provider for a popover. Renders no wrapper element.
#[component]
pub fn Popover(
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the popover opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// When `true`, traps keyboard focus inside the popover while open.
    #[props(default)]
    modal: bool,
    children: Element,
) -> Element {
    let content_id = use_hook(|| {
        let id = NEXT_POPOVER_ID.fetch_add(1, Ordering::Relaxed);
        format!("cojeev-popover-{id}")
    });
    let content_id = use_memo(move || content_id.clone());
    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let toggle = use_callback(move |()| {
        let next = !*open.peek();
        set_open.call(next);
    });
    let trigger = use_signal(|| None::<HtmlElement>);
    let custom_anchor = use_signal(|| None::<HtmlElement>);
    let has_custom_anchor = use_signal(|| false);
    let interacted_outside = use_signal(|| false);
    let right_click_outside = use_signal(|| false);

    use_context_provider(|| PopoverContext {
        content_id,
        open,
        set_open,
        toggle,
        trigger,
        custom_anchor,
        has_custom_anchor,
        modal,
        interacted_outside,
        right_click_outside,
    });

    rsx! { {children} }
}

/// Button that opens and closes the popover, acting as its default anchor.
#[component]
pub fn PopoverTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<PopoverContext>();
    let is_open = (ctx.open)();
    let controls = is_open.then(|| (ctx.content_id)());

    let mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.trigger.set(el);
    });
    let on_click = use_callback(move |_: MouseEvent| {
        ctx.toggle.call(());
    });

    let base = attributes!(button {
        r#type: "button",
        aria_haspopup: "dialog",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        "data-state": state_str(is_open),
        "data-slot": "popover-trigger",
        "data-part": "trigger",
        onmounted: mount,
        onclick: on_click,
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

/// Optional custom anchor element replacing [`PopoverTrigger`] as the positioning reference.
#[component]
pub fn PopoverAnchor(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<PopoverContext>();
    use_effect(move || {
        if !*ctx.has_custom_anchor.peek() {
            ctx.has_custom_anchor.set(true);
        }
    });
    use_drop(move || {
        ctx.has_custom_anchor.set(false);
        ctx.custom_anchor.set(None);
    });

    let mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.custom_anchor.set(el);
    });

    let base = attributes!(div {
        "data-slot": "popover-anchor",
        "data-part": "anchor",
        onmounted: mount,
    });
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Provides optional `force_mount` context for [`PopoverContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a portal container.
#[component]
pub fn PopoverPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Button inside [`PopoverContent`] that closes the popover.
#[component]
pub fn PopoverClose(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<PopoverContext>();
    let on_click = use_callback(move |_: MouseEvent| {
        ctx.interacted_outside.set(false);
        ctx.right_click_outside.set(false);
        ctx.set_open.call(false);
    });

    let base = attributes!(button {
        r#type: "button",
        "data-slot": "popover-close",
        "data-part": "close",
        onclick: on_click,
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

/// Floating popover panel positioned around its anchor with collision handling and flow
/// appearance motion.
#[component]
pub fn PopoverContent(
    /// Preferred side relative to the anchor.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Distance in pixels from the anchor along the main axis.
    #[props(default = 6.0)]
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
    #[props(default)]
    collision_padding: Padding,
    /// Whether collision shifting stops at the anchor edge (`Partial`) or always stays visible
    /// (`Always`).
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the overlay when its anchor scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override [`PopoverPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<PopoverContext>();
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
        PopoverContentInner {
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
fn PopoverContentInner(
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
    let mut ctx = use_context::<PopoverContext>();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let anchor_el = use_memo(move || {
        if (ctx.has_custom_anchor)() {
            (ctx.custom_anchor)()
        } else {
            (ctx.trigger)()
        }
    });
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
        anchor_el.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "popover",
        portal,
        hide_when_detached,
    );

    let morph_mount = use_morph(MorphCategory::Surfaces);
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
        morph_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        content_el.set(el);
    });

    // Focus the first focusable descendant (or content itself) when opening.
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (ctx.open)();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && !*auto_focused.peek() {
            auto_focused.set(true);
            focus_first_or_self(&content);
        } else if !open {
            auto_focused.set(false);
        }
    });

    // Return focus to the trigger when closing unless an outside interaction intentionally moved
    // focus elsewhere.
    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (ctx.open)();
        let prev = was_open.replace(open);
        if prev && !open && BROWSER {
            return_focus_if_allowed(ctx);
        }
    });
    use_drop(move || {
        if *was_open.peek() && BROWSER {
            return_focus_if_allowed(ctx);
        }
    });

    // Global Escape, outside pointer-down, and optional modal Tab-trap listeners while open.
    let mut listeners = use_hook(|| CopyValue::new(None::<Vec<ActiveListener>>));
    use_effect(move || {
        listeners.set(None);
        if !BROWSER || !(ctx.open)() {
            return;
        }
        let Some(content) = content_el() else {
            return;
        };
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let doc_target: EventTarget = document.clone().into();
        let trigger_el = ctx.trigger.peek().clone();
        let modal = ctx.modal;

        let on_keydown = {
            let content = content.clone();
            ActiveListener::new(
                &doc_target,
                "keydown",
                true,
                false,
                move |e: web_sys::KeyboardEvent| {
                    if e.key() == "Escape" && !e.default_prevented() {
                        e.prevent_default();
                        ctx.interacted_outside.set(false);
                        ctx.right_click_outside.set(false);
                        ctx.set_open.call(false);
                        return;
                    }
                    if modal && e.key() == "Tab" {
                        trap_tab(&content, &document, &e);
                    }
                },
            )
        };

        let on_pointerdown = {
            let content = content.clone();
            ActiveListener::new(
                &doc_target,
                "pointerdown",
                true,
                true,
                move |e: web_sys::PointerEvent| {
                    let Some(target) = e.target().and_then(|t| t.dyn_into::<Node>().ok()) else {
                        return;
                    };
                    if content.contains(Some(&target)) {
                        return;
                    }
                    if trigger_el
                        .as_ref()
                        .is_some_and(|trigger| trigger.contains(Some(&target)))
                    {
                        return;
                    }
                    if modal {
                        let is_right_click = e.button() == 2 || (e.button() == 0 && e.ctrl_key());
                        ctx.right_click_outside.set(is_right_click);
                    } else {
                        ctx.interacted_outside.set(true);
                    }
                    ctx.set_open.call(false);
                },
            )
        };

        listeners.set(Some(vec![on_keydown, on_pointerdown]));
    });

    let base = attributes!(div {
        class: "v-popover",
        id: (ctx.content_id)(),
        role: "dialog",
        tabindex: "-1",
        "data-slot": "popover-content",
        "data-part": "content",
        "data-state": state_str(is_open),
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
                {children}
            }
        }
    }
}

fn return_focus_if_allowed(mut ctx: PopoverContext) {
    let skip = if ctx.modal {
        *ctx.right_click_outside.peek()
    } else {
        *ctx.interacted_outside.peek()
    };
    ctx.interacted_outside.set(false);
    ctx.right_click_outside.set(false);
    if !skip && let Some(trigger) = ctx.trigger.peek().as_ref() {
        let _ = trigger.focus();
    }
}

fn focusable_descendants(container: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = container.query_selector_all(
        "a[href],area[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),textarea:not([disabled]),iframe,[tabindex]:not([tabindex=\"-1\"]),[contenteditable=\"true\"]",
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in 0..list.length() {
        let Some(node) = list.item(i) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        if el.hidden() || el.get_attribute("aria-hidden").as_deref() == Some("true") {
            continue;
        }
        if el.closest("[inert],[hidden]").ok().flatten().is_some() {
            continue;
        }
        if el.tag_name() == "INPUT" && el.get_attribute("type").as_deref() == Some("hidden") {
            continue;
        }
        if el.tab_index() < 0 {
            continue;
        }
        out.push(el);
    }
    out
}

fn focus_first_or_self(content: &HtmlElement) {
    let candidates = focusable_descendants(content);
    let active = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element());
    if active.is_some_and(|el| content.contains(Some(&el))) {
        return;
    }
    if let Some(first) = candidates.first() {
        let _ = first.focus();
    } else {
        let _ = content.focus();
    }
}

fn trap_tab(content: &HtmlElement, document: &web_sys::Document, event: &web_sys::KeyboardEvent) {
    let candidates = focusable_descendants(content);
    if candidates.is_empty() {
        event.prevent_default();
        let _ = content.focus();
        return;
    }
    let active = document.active_element();
    let Some(first) = candidates.first() else {
        return;
    };
    let Some(last) = candidates.last() else {
        return;
    };
    let active_in_content = active.as_ref().is_some_and(|el| content.contains(Some(el)));
    let is_first = active
        .as_ref()
        .is_some_and(|el| el.is_same_node(Some(first.as_ref())));
    let is_last = active
        .as_ref()
        .is_some_and(|el| el.is_same_node(Some(last.as_ref())));
    let is_container = active
        .as_ref()
        .is_some_and(|el| el.is_same_node(Some(content.as_ref())));

    if event.shift_key() {
        if !active_in_content || is_first || is_container {
            event.prevent_default();
            let _ = last.focus();
        }
    } else if !active_in_content || is_last {
        event.prevent_default();
        let _ = first.focus();
    }
}

struct ActiveListener {
    target: EventTarget,
    name: &'static str,
    capture: bool,
    callback: wasm_bindgen::JsValue,
    _closure: Box<dyn std::any::Any>,
}

impl ActiveListener {
    fn new<E: FromWasmAbi + 'static>(
        target: &EventTarget,
        name: &'static str,
        capture: bool,
        passive: bool,
        f: impl FnMut(E) + 'static,
    ) -> Self {
        let closure = Closure::<dyn FnMut(E)>::new(f);
        let callback = closure.as_ref().clone();
        let options = AddEventListenerOptions::new();
        options.set_capture(capture);
        options.set_passive(passive);
        let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
            name,
            callback.unchecked_ref(),
            &options,
        );
        Self {
            target: target.clone(),
            name,
            capture,
            callback,
            _closure: Box::new(closure),
        }
    }
}

impl Drop for ActiveListener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.unchecked_ref(),
            self.capture,
        );
    }
}
