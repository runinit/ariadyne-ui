//! Modal confirmation dialog that interrupts the workflow until explicitly confirmed or
//! cancelled.
//!
//! Exports [`AlertDialog`], [`AlertDialogAction`], [`AlertDialogCancel`], [`AlertDialogContent`],
//! [`AlertDialogDescription`], [`AlertDialogFooter`], [`AlertDialogHeader`],
//! [`AlertDialogOverlay`], [`AlertDialogPortal`], [`AlertDialogTitle`] and [`AlertDialogTrigger`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly rather than
//! wrapping `dioxus_primitives::alert_dialog::AlertDialogRoot`. The primitive relies on
//! `document::eval` for focus trapping, injects an extra wrapper `<div>`, omits trigger/overlay/
//! portal/header/footer subparts, and does not integrate with the shared LIFO overlay stack,
//! scroll lock, flow appearance transitions, or browser top layer (`popover="manual"`).

use super::{Button, ButtonVariant};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        FlowAppearanceKind, MorphCategory, OverlayLayerConfig, capture_active_element,
        focus_selector_or_first, restore_focus, use_flow_appearance, use_morph, use_overlay_layer,
        use_scroll_lock, use_top_layer,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const BROWSER: bool = cfg!(target_arch = "wasm32");
static NEXT_ALERT_DIALOG_ID: AtomicUsize = AtomicUsize::new(1);

struct BodyPointerLockState {
    count: usize,
    previous: String,
}

thread_local! {
    static BODY_POINTER_LOCK: RefCell<BodyPointerLockState> = const {
        RefCell::new(BodyPointerLockState {
            count: 0,
            previous: String::new(),
        })
    };
}

/// Ref-counted guard setting `document.body.style.pointerEvents = "none"` while a modal
/// `AlertDialog` is open, matching Radix `DismissableLayer`.
struct BodyPointerLockGuard;

fn acquire_body_pointer_lock() -> BodyPointerLockGuard {
    BODY_POINTER_LOCK.with(|state| {
        let mut state = state.borrow_mut();
        if state.count == 0
            && let Some(body) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.body())
        {
            state.previous = body
                .style()
                .get_property_value("pointer-events")
                .unwrap_or_default();
            let _ = body.style().set_property("pointer-events", "none");
        }
        state.count += 1;
    });
    BodyPointerLockGuard
}

impl Drop for BodyPointerLockGuard {
    fn drop(&mut self) {
        let _ = BODY_POINTER_LOCK.try_with(|state| {
            let mut state = state.borrow_mut();
            state.count = state.count.saturating_sub(1);
            if state.count == 0
                && let Some(body) = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.body())
            {
                let prev = std::mem::take(&mut state.previous);
                if prev.is_empty() {
                    let _ = body.style().remove_property("pointer-events");
                } else {
                    let _ = body.style().set_property("pointer-events", &prev);
                }
            }
        });
    }
}

fn use_body_pointer_lock(active: ReadSignal<bool>) {
    let mut guard = use_hook(|| CopyValue::new(None::<BodyPointerLockGuard>));
    use_effect(move || {
        guard.set(None);
        if BROWSER && active() {
            guard.set(Some(acquire_body_pointer_lock()));
        }
    });
}

#[derive(Clone, Copy)]
struct AlertDialogContext {
    content_id: Memo<String>,
    title_id: Memo<String>,
    description_id: Memo<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    trigger: Signal<Option<HtmlElement>>,
    return_focus: Signal<Option<HtmlElement>>,
    overlay_el: Signal<Option<HtmlElement>>,
    overlay_active: Signal<bool>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
}

/// Marker provided by `AlertDialogContentInner` so `AlertDialogOverlay` delegates top-layer
/// mounting to the content owner, guaranteeing the scrim opens strictly below the dialog surface.
#[derive(Clone, Copy)]
struct ContentOverlayOwner;

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

/// Pure context provider for an alert dialog. Renders no wrapper element.
#[component]
pub fn AlertDialog(
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the alert dialog opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    children: Element,
) -> Element {
    let base_id = use_hook(|| NEXT_ALERT_DIALOG_ID.fetch_add(1, Ordering::Relaxed));
    let content_id = use_memo(move || format!("cojeev-alert-dialog-{base_id}"));
    let title_id = use_memo(move || format!("cojeev-alert-dialog-title-{base_id}"));
    let description_id = use_memo(move || format!("cojeev-alert-dialog-description-{base_id}"));
    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let trigger = use_signal(|| None::<HtmlElement>);
    let return_focus = use_signal(|| None::<HtmlElement>);
    let overlay_el = use_signal(|| None::<HtmlElement>);
    let overlay_active = use_signal(|| *open.peek());

    use_context_provider(|| AlertDialogContext {
        content_id,
        title_id,
        description_id,
        open,
        set_open,
        trigger,
        return_focus,
        overlay_el,
        overlay_active,
    });

    rsx! { {children} }
}

/// Button that opens the alert dialog.
#[component]
pub fn AlertDialogTrigger(
    /// Optional click handler run alongside opening the dialog.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<AlertDialogContext>();
    let is_open = (ctx.open)();
    let controls = is_open.then(|| (ctx.content_id)());

    let mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.trigger.set(el);
    });
    let on_click = use_callback(move |event: MouseEvent| {
        if let Some(cb) = onclick {
            cb.call(event);
        }
        if BROWSER {
            let active = ctx.trigger.peek().clone().or_else(capture_active_element);
            ctx.return_focus.set(active);
        }
        ctx.set_open.call(true);
    });

    let base = attributes!(button {
        r#type: "button",
        aria_haspopup: "dialog",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        "data-state": state_str(is_open),
        "data-slot": "alert-dialog-trigger",
        "data-part": "trigger",
        "data-dialog-open": "",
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

/// Provides optional `force_mount` context for [`AlertDialogContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a portal container.
#[component]
pub fn AlertDialogPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Dimmed backdrop behind [`AlertDialogContent`].
///
/// Clicking the overlay does not dismiss the dialog.
#[component]
pub fn AlertDialogOverlay(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let mut ctx = use_context::<AlertDialogContext>();
    let owned_by_content = try_use_context::<ContentOverlayOwner>().is_some();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();

    let mut standalone_el = use_signal(|| None::<HtmlElement>);
    let standalone_active =
        use_memo(move || !owned_by_content && ((ctx.overlay_active)() || (ctx.open)()));
    use_top_layer(standalone_el.into(), standalone_active.into());

    let flow_mount = use_flow_appearance(open_signal, FlowAppearanceKind::Fade, None);

    let on_mount = use_callback(move |event: MountedEvent| {
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if owned_by_content {
            ctx.overlay_el.set(el);
        } else {
            standalone_el.set(el);
        }
    });

    use_drop(move || {
        if owned_by_content {
            let _ = ctx.overlay_el.try_write().map(|mut slot| *slot = None);
        }
    });

    let base = attributes!(div {
        class: "v-scrim",
        popover: "manual",
        "data-slot": "alert-dialog-overlay",
        "data-part": "overlay",
        "data-state": state_str(is_open),
        aria_hidden: is_open.then_some("true"),
        "data-aria-hidden": is_open.then_some("true"),
        style: "pointer-events: auto",
        onmounted: on_mount,
    });
    let merged = merge(vec![base, attributes]);

    rsx! { div { ..merged } }
}

/// Modal confirmation surface presented in the browser top layer above [`AlertDialogOverlay`].
///
/// Include [`AlertDialogTitle`] and [`AlertDialogDescription`] inside so assistive technology
/// receives an accessible name and description, and include [`AlertDialogCancel`] for initial
/// focus and a clear exit.
#[component]
pub fn AlertDialogContent(
    /// Show a close button positioned in the top-right corner.
    #[props(default)]
    show_close_button: bool,
    /// Override [`AlertDialogPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<AlertDialogContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let mut mounted = use_signal(|| force_mount || *ctx.open.peek());
    let mut exiting = use_signal(|| false);

    use_effect(move || {
        let open = (ctx.open)();
        if open {
            if !*mounted.peek() {
                mounted.set(true);
            }
            if *exiting.peek() {
                exiting.set(false);
            }
            if !*ctx.overlay_active.peek() {
                ctx.overlay_active.set(true);
            }
        } else if *mounted.peek() && !*exiting.peek() {
            exiting.set(true);
        } else if !force_mount && !*mounted.peek() && *ctx.overlay_active.peek() {
            ctx.overlay_active.set(false);
        }
    });

    let top_layer_active = use_memo(move || (ctx.open)() || exiting());
    let on_exit_complete = use_callback(move |()| {
        if !*ctx.open.peek() {
            exiting.set(false);
            ctx.overlay_active.set(false);
            if !force_mount {
                mounted.set(false);
            }
        }
    });

    if !force_mount && !(ctx.open)() && !mounted() {
        return rsx! {};
    }

    rsx! {
        AlertDialogContentInner {
            show_close_button,
            top_layer_active,
            on_exit_complete,
            attributes,
            {children}
        }
    }
}

#[component]
fn AlertDialogContentInner(
    show_close_button: bool,
    top_layer_active: ReadSignal<bool>,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<AlertDialogContext>();
    use_context_provider(|| ContentOverlayOwner);

    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();
    let mut content_el = use_signal(|| None::<HtmlElement>);

    // Lock body scroll and block background pointer events while open.
    use_scroll_lock(open_signal);
    use_body_pointer_lock(open_signal);

    // Mount overlay strictly before content in the browser top layer so the dialog always stacks
    // above its scrim, and wait for overlay before showing content.
    let content_top_active = use_memo(move || top_layer_active() && (ctx.overlay_el)().is_some());
    use_top_layer(ctx.overlay_el.into(), top_layer_active);
    use_top_layer(content_el.into(), content_top_active.into());

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Enter,
        Some(on_exit_complete),
    );

    let on_content_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        content_el.set(el);
    });

    // Focus the cancel action (or first focusable element / content) after entering the top layer.
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (ctx.open)();
        let ready = content_top_active();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && ready && !*auto_focused.peek() {
            auto_focused.set(true);
            focus_selector_or_first(&content, "[data-slot=\"alert-dialog-cancel\"]");
        } else if !open {
            auto_focused.set(false);
        }
    });

    // Capture focus when opened programmatically and return focus when closing or unmounting.
    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (ctx.open)();
        let prev = was_open.replace(open);
        if !BROWSER {
            return;
        }
        if open && !prev && ctx.return_focus.peek().is_none() {
            let active = capture_active_element().or_else(|| ctx.trigger.peek().clone());
            ctx.return_focus.set(active);
        } else if prev && !open {
            return_focus_to_origin(ctx);
        }
    });
    use_drop(move || {
        if *was_open.peek() && BROWSER {
            return_focus_to_origin(ctx);
        }
    });

    // Register as modal on the shared LIFO overlay stack: traps Tab/Shift+Tab, Escape closes,
    // outside pointer interaction never dismisses.
    let on_escape = use_callback(move |()| {
        ctx.set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |_: bool| {});
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(ctx.trigger.into()),
        OverlayLayerConfig {
            modal: true,
            close_on_escape: true,
            close_on_outside_pointer: false,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let base = attributes!(div {
        class: "v-dialog",
        id: (ctx.content_id)(),
        role: "alertdialog",
        aria_modal: "true",
        aria_labelledby: (ctx.title_id)(),
        aria_describedby: (ctx.description_id)(),
        tabindex: "-1",
        popover: "manual",
        "data-slot": "alert-dialog-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        style: "pointer-events: auto",
        onmounted: on_content_mount,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        AlertDialogOverlay {}
        div {
            ..merged,
            {children}
            if show_close_button {
                AlertDialogCancel {
                    aria_label: "Close",
                    class: "absolute right-4 top-4",
                    "×"
                }
            }
        }
    }
}

fn return_focus_to_origin(mut ctx: AlertDialogContext) {
    let target = ctx
        .return_focus
        .try_write()
        .ok()
        .and_then(|mut slot| slot.take())
        .or_else(|| ctx.trigger.try_read().ok().and_then(|slot| slot.clone()));
    if let Some(el) = target {
        restore_focus(&el);
    }
}

/// Header layout slot for [`AlertDialogTitle`].
#[component]
pub fn AlertDialogHeader(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-dialog__head",
        "data-slot": "alert-dialog-header",
        "data-part": "header",
    });
    rsx! { div { ..merge(vec![base, attributes]), {children} } }
}

/// Footer layout slot grouping [`AlertDialogCancel`] and [`AlertDialogAction`].
#[component]
pub fn AlertDialogFooter(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-dialog__actions",
        "data-slot": "alert-dialog-footer",
        "data-part": "footer",
    });
    rsx! { div { ..merge(vec![base, attributes]), {children} } }
}

/// Accessible title element linked to [`AlertDialogContent`] via `aria-labelledby`.
#[component]
pub fn AlertDialogTitle(
    #[props(extends = GlobalAttributes, extends = h2)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<AlertDialogContext>();
    let base = attributes!(h2 {
        id: (ctx.title_id)(),
        class: "v-section",
        "data-slot": "alert-dialog-title",
        "data-part": "title",
    });
    rsx! { h2 { ..merge(vec![base, attributes]), {children} } }
}

/// Accessible description element linked to [`AlertDialogContent`] via `aria-describedby`.
#[component]
pub fn AlertDialogDescription(
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<AlertDialogContext>();
    let base = attributes!(p {
        id: (ctx.description_id)(),
        class: "v-body-2",
        "data-slot": "alert-dialog-description",
        "data-part": "description",
    });
    rsx! { p { ..merge(vec![base, attributes]), {children} } }
}

/// Primary confirmation button inside [`AlertDialogFooter`]. Closes the dialog when clicked.
#[component]
pub fn AlertDialogAction(
    /// Optional click handler run when confirming.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<AlertDialogContext>();
    let on_click = use_callback(move |event: MouseEvent| {
        ctx.set_open.call(false);
        if let Some(cb) = onclick {
            cb.call(event);
        }
    });

    match r#as {
        Some(render) => {
            let base = attributes!(button {
                r#type: "button",
                "data-slot": "alert-dialog-action",
                "data-part": "action",
                onclick: on_click,
            });
            render.call(Slot {
                attributes: merge(vec![base, attributes]),
                children,
            })
        }
        None => {
            let base = attributes!(button {
                "data-slot": "alert-dialog-action",
                "data-part": "action",
            });
            rsx! {
                Button {
                    variant: ButtonVariant::Danger,
                    onclick: on_click,
                    attributes: merge(vec![base, attributes]),
                    {children}
                }
            }
        }
    }
}

/// Safe dismissal button inside [`AlertDialogFooter`]. Receives initial focus when the dialog
/// opens and closes the dialog when clicked.
#[component]
pub fn AlertDialogCancel(
    /// Optional click handler run when cancelling.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<AlertDialogContext>();
    let on_click = use_callback(move |event: MouseEvent| {
        ctx.set_open.call(false);
        if let Some(cb) = onclick {
            cb.call(event);
        }
    });

    match r#as {
        Some(render) => {
            let base = attributes!(button {
                r#type: "button",
                "data-slot": "alert-dialog-cancel",
                "data-part": "action",
                onclick: on_click,
            });
            render.call(Slot {
                attributes: merge(vec![base, attributes]),
                children,
            })
        }
        None => {
            let base = attributes!(button {
                "data-slot": "alert-dialog-cancel",
                "data-part": "action",
            });
            rsx! {
                Button {
                    variant: ButtonVariant::Secondary,
                    onclick: on_click,
                    attributes: merge(vec![base, attributes]),
                    {children}
                }
            }
        }
    }
}
