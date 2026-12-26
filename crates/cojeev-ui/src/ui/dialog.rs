//! Modal overlay for a focused decision, editor or illustrated exhibit.
//!
//! Exports [`Dialog`], [`DialogBody`], [`DialogClose`], [`DialogContent`], [`DialogDescription`],
//! [`DialogFooter`], [`DialogHeader`], [`DialogOverlay`], [`DialogPortal`], [`DialogTitle`] and
//! [`DialogTrigger`], plus [`DialogAppearance`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly rather than
//! wrapping `dioxus_primitives::dialog::DialogRoot`. `DialogRoot` inserts an extra wrapper `<div>`,
//! forces `aria-labelledby`/`aria-describedby` unconditionally, loads a JavaScript focus trap via
//! `document::Script` and `document::eval`, and lacks `DialogTrigger`, `DialogOverlay`,
//! `DialogPortal`, `DialogClose`, `as` slot forwarding, and top-layer (`popover="manual"`)
//! presentation.
//!
//! Under D6, modal dialogs live inside `#main` as top-layer `popover="manual"` elements where
//! `hideOthers` cannot hide `#main`, so they emit `aria-modal="true"` for WAI-ARIA 1.2 modal
//! semantics, set `pointer-events: none` on `document.body` while open (restoring it on
//! close/unmount), and mark the scrim with `aria-hidden="true"` and `data-aria-hidden="true"`.

use super::{
    Button, ButtonVariant, Icon, ScrollArea, ScrollAreaType, ScrollAreaVariant, ScrollDirection,
    ScrollbarVariant, icons,
};
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, FlowAppearanceKind, MorphCategory, OverlayLayerConfig, browser::dom,
        capture_active_element, focus_first_or_self, restore_focus, use_flow_appearance, use_morph,
        use_overlay_layer, use_scroll_lock, use_top_layer,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlInputElement};

static NEXT_DIALOG_ID: AtomicUsize = AtomicUsize::new(1);

struct BodyPointerEventsState {
    count: usize,
    previous: String,
}

thread_local! {
    static BODY_POINTER_EVENTS: RefCell<BodyPointerEventsState> = const {
        RefCell::new(BodyPointerEventsState {
            count: 0,
            previous: String::new(),
        })
    };
}

struct BodyPointerEventsGuard(());

fn acquire_body_pointer_events_none() -> BodyPointerEventsGuard {
    BODY_POINTER_EVENTS.with(|state| {
        let mut state = state.borrow_mut();
        if state.count == 0
            && let Some(body) = dom::document().and_then(|d| d.body())
        {
            state.previous = body
                .style()
                .get_property_value("pointer-events")
                .unwrap_or_default();
            let _ = body.style().set_property("pointer-events", "none");
        }
        state.count += 1;
    });
    BodyPointerEventsGuard(())
}

impl Drop for BodyPointerEventsGuard {
    fn drop(&mut self) {
        let _ = BODY_POINTER_EVENTS.try_with(|state| {
            let mut state = state.borrow_mut();
            state.count = state.count.saturating_sub(1);
            if state.count == 0
                && let Some(body) = dom::document().and_then(|d| d.body())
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

fn use_body_pointer_events_none(active: ReadSignal<bool>) {
    let mut guard = use_hook(|| CopyValue::new(None::<BodyPointerEventsGuard>));
    use_effect(move || {
        guard.set(None);
        if BROWSER && active() {
            guard.set(Some(acquire_body_pointer_events_none()));
        }
    });
}

/// Visual surface approach for [`DialogContent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAppearance {
    /// Compact warm-paper slip for confirming a single choice.
    Confirmation,
    /// Medium paper surface suited to editing a short draft.
    Editor,
    /// Wide two-column showcase for an illustration and notes.
    Exhibit,
}

impl DialogAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Confirmation => "confirmation",
            Self::Editor => "editor",
            Self::Exhibit => "exhibit",
        }
    }
}

#[derive(Clone, Copy)]
struct DialogContext {
    content_id: Memo<String>,
    default_title_id: Memo<String>,
    default_description_id: Memo<String>,
    title_ids: Signal<Vec<String>>,
    description_ids: Signal<Vec<String>>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    toggle: Callback<()>,
    modal: bool,
    trigger: Signal<Option<HtmlElement>>,
    opener_focus: Signal<Option<HtmlElement>>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name == name {
            match &attr.value {
                AttributeValue::Text(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

/// Pure context provider for a dialog. Renders no wrapper element.
#[component]
pub fn Dialog(
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the dialog opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// When `true`, traps keyboard focus inside the dialog, locks body scroll, and marks
    /// `aria-modal="true"`.
    #[props(default = true)]
    modal: bool,
    children: Element,
) -> Element {
    let base_id = use_hook(|| NEXT_DIALOG_ID.fetch_add(1, Ordering::Relaxed));
    let content_id = use_memo(move || format!("cojeev-dialog-{base_id}"));
    let default_title_id = use_memo(move || format!("cojeev-dialog-{base_id}-title"));
    let default_description_id = use_memo(move || format!("cojeev-dialog-{base_id}-description"));
    let title_ids = use_signal(Vec::<String>::new);
    let description_ids = use_signal(Vec::<String>::new);
    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let toggle = use_callback(move |()| {
        let next = !*open.peek();
        set_open.call(next);
    });
    let trigger = use_signal(|| None::<HtmlElement>);
    let opener_focus = use_signal(|| None::<HtmlElement>);

    use_context_provider(|| DialogContext {
        content_id,
        default_title_id,
        default_description_id,
        title_ids,
        description_ids,
        open,
        set_open,
        toggle,
        modal,
        trigger,
        opener_focus,
    });

    rsx! { {children} }
}

/// Button that opens and closes the dialog.
#[component]
pub fn DialogTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<DialogContext>();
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
        if !*ctx.open.peek() && BROWSER {
            ctx.opener_focus.set(capture_active_element());
        }
        ctx.toggle.call(());
    });

    let base = attributes!(button {
        r#type: "button",
        aria_haspopup: "dialog",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        "data-state": state_str(is_open),
        "data-slot": "dialog-trigger",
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

/// Provides optional `force_mount` context for [`DialogOverlay`] and [`DialogContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a portal container.
#[component]
pub fn DialogPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Translucent backdrop behind an open [`DialogContent`].
#[component]
pub fn DialogOverlay(
    /// Keep the overlay mounted even while closed.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_context::<DialogContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let is_open = (ctx.open)();
    let mut mounted = use_signal(|| force_mount || *ctx.open.peek());

    use_effect(move || {
        if (force_mount || (ctx.open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    if !force_mount && !is_open && !mounted() {
        return rsx! {};
    }

    rsx! {
        DialogOverlayInner {
            portal: true,
            force_mount,
            on_exit_complete: move |()| {
                if !force_mount && !*ctx.open.peek() {
                    mounted.set(false);
                }
            },
            on_element: None,
            attributes,
        }
    }
}

#[component]
fn DialogOverlayInner(
    portal: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    on_element: Option<Callback<Option<HtmlElement>>>,
    attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_context::<DialogContext>();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();
    let mut el_signal = use_signal(|| None::<HtmlElement>);

    // When rendered standalone (on_element is None), manage our own top-layer guard.
    let owns_top_layer = on_element.is_none();
    let active = use_memo(move || {
        owns_top_layer && portal && el_signal().is_some() && (!force_mount || (ctx.open)())
    });
    use_top_layer(el_signal.into(), active.into());

    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Fade,
        (!force_mount).then_some(on_exit_complete),
    );
    let on_mount = use_callback(move |event: MountedEvent| {
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        el_signal.set(el.clone());
        if let Some(cb) = on_element {
            cb.call(el);
        }
    });

    let mut base = attributes!(div {
        class: "v-scrim",
        "data-slot": "dialog-overlay",
        "data-part": "overlay",
        "data-state": state_str(is_open),
        "data-aria-hidden": ctx.modal.then_some("true"),
        "aria-hidden": ctx.modal.then_some("true"),
        popover: portal.then_some("manual"),
        onmounted: on_mount,
        // Keep focus on the restored trigger when clicking the scrim to dismiss.
        onmousedown: move |event: MouseEvent| event.prevent_default(),
    });
    base.push(style("pointer-events", "auto"));

    rsx! {
        div { ..merge(vec![base, attributes]) }
    }
}

/// Modal dialog panel rendered in the browser top layer above its scrim with focus trapping,
/// body scroll locking, morph outline, and enter/exit flow motion.
#[component]
pub fn DialogContent(
    /// Renders an icon-only close button in the top-right corner.
    #[props(default)]
    show_close_button: bool,
    /// Optional visual composition (`confirmation`, `editor`, or `exhibit`).
    appearance: Option<DialogAppearance>,
    /// Override [`DialogPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    /// Present the scrim and panel in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<DialogContext>();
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
        DialogContentInner {
            show_close_button,
            appearance,
            force_mount,
            portal,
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
fn DialogContentInner(
    show_close_button: bool,
    appearance: Option<DialogAppearance>,
    force_mount: bool,
    portal: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<DialogContext>();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();

    let mut overlay_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);

    // Show overlay in the top layer strictly before content so content always stacks above the scrim.
    let overlay_top_active =
        use_memo(move || portal && overlay_el().is_some() && (!force_mount || (ctx.open)()));
    let content_top_active = use_memo(move || {
        portal && overlay_el().is_some() && content_el().is_some() && (!force_mount || (ctx.open)())
    });
    use_top_layer(overlay_el.into(), overlay_top_active.into());
    use_top_layer(content_el.into(), content_top_active.into());

    // Lock body scroll and disable pointer events behind the modal dialog while open.
    let modal_open = use_memo(move || ctx.modal && (ctx.open)());
    use_scroll_lock(modal_open.into());
    use_body_pointer_events_none(modal_open.into());

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Enter,
        (!force_mount).then_some(on_exit_complete),
    );
    let on_overlay_element = use_callback(move |el: Option<HtmlElement>| {
        overlay_el.set(el);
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

    // Capture focus on open, focus the first tabbable descendant (or content), and restore focus on close.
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
            if ctx.opener_focus.peek().is_none()
                && let Some(active) = capture_active_element()
                && !content.contains(Some(&active))
            {
                ctx.opener_focus.set(Some(active));
            }
            focus_first_or_self(&content);
            // Match Radix FocusScope: select text when auto-focusing an editable text input.
            if let Some(active) = dom::document().and_then(|d| d.active_element())
                && content.contains(Some(&active))
                && let Ok(input) = active.dyn_into::<HtmlInputElement>()
                && !input.read_only()
                && !input.disabled()
                && matches!(
                    input.type_().as_str(),
                    "" | "text" | "search" | "url" | "tel" | "password" | "email"
                )
            {
                input.select();
            }
        } else if !open {
            auto_focused.set(false);
        }
    });

    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (ctx.open)();
        let prev = was_open.replace(open);
        if prev && !open && BROWSER {
            return_focus(ctx);
        }
    });
    use_drop(move || {
        if *was_open.peek() && BROWSER {
            return_focus_on_drop(ctx);
        }
    });

    // Register on the shared LIFO overlay stack for single-layer Escape, modal Tab trap, and backdrop dismiss.
    let modal = ctx.modal;
    let on_escape = use_callback(move |()| {
        ctx.set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |_is_right_click: bool| {
        ctx.set_open.call(false);
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(ctx.trigger.into()),
        OverlayLayerConfig {
            modal,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let title_id = (ctx.title_ids)()
        .last()
        .cloned()
        .or_else(|| (!BROWSER).then(|| (ctx.default_title_id)()));
    let description_id = (ctx.description_ids)().last().cloned();
    let noop_exit = use_callback(|()| {});

    let mut base = attributes!(div {
        class: "v-dialog",
        id: (ctx.content_id)(),
        role: "dialog",
        aria_modal: ctx.modal.then_some("true"),
        aria_labelledby: title_id,
        aria_describedby: description_id,
        tabindex: "-1",
        "data-slot": "dialog-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-appearance": appearance.map(DialogAppearance::as_str),
        "data-morph": appearance.map(|_| "both"),
        "data-r": appearance.map(|_| "css"),
        "data-stable-hit": "",
        popover: portal.then_some("manual"),
        onmounted: on_content_mount,
    });
    base.push(style("pointer-events", "auto"));
    let merged = merge(vec![base, attributes]);

    rsx! {
        DialogOverlayInner {
            portal,
            force_mount,
            on_exit_complete: noop_exit,
            on_element: Some(on_overlay_element),
            attributes: Vec::new(),
        }
        div {
            ..merged,
            {children}
            if show_close_button {
                DialogClose {
                    r#as: |slot: Slot| rsx! {
                        Button {
                            variant: ButtonVariant::Ghost,
                            attributes: merge(vec![
                                attributes!(button {
                                    class: "v-dialog__close",
                                    "aria-label": "Close",
                                }),
                                slot.attributes,
                            ]),
                            {slot.children}
                        }
                    },
                    Icon { icon: icons::X }
                }
            }
        }
    }
}

fn return_focus(mut ctx: DialogContext) {
    let opener = ctx
        .opener_focus
        .write()
        .take()
        .or_else(|| ctx.trigger.peek().clone());
    if let Some(el) = opener {
        restore_focus(&el);
    }
}

fn return_focus_on_drop(mut ctx: DialogContext) {
    let opener = ctx
        .opener_focus
        .try_write()
        .ok()
        .and_then(|mut slot| slot.take())
        .or_else(|| ctx.trigger.try_read().ok().and_then(|t| t.clone()));
    if let Some(el) = opener {
        restore_focus(&el);
    }
}

/// Bounded scrolling body inside [`DialogContent`]; header and actions stay fixed outside it.
#[component]
pub fn DialogBody(
    #[props(default = ScrollAreaVariant::Plain)] variant: ScrollAreaVariant,
    #[props(default = ScrollAreaType::Always)] r#type: ReadSignal<ScrollAreaType>,
    #[props(default)] dir: ReadSignal<ScrollDirection>,
    /// Delay in milliseconds before scroll/hover scrollbars hide.
    #[props(default = 600)]
    scroll_hide_delay: u32,
    /// Visible thumb thickness in pixels, overriding any ancestor `ScrollbarProvider`.
    #[props(default)]
    scrollbar_size: Option<f64>,
    /// Thumb and active-rail colour, overriding any ancestor `ScrollbarProvider`.
    #[props(default)]
    scrollbar_color: Option<String>,
    /// Thumb paint style, overriding any ancestor `ScrollbarProvider`.
    #[props(default)]
    scrollbar_variant: Option<ScrollbarVariant>,
    /// Additional class names appended to the scrolling viewport.
    #[props(default)]
    viewport_class: Option<String>,
    /// Extra attributes forwarded directly to the scrolling viewport element.
    #[props(default)]
    viewport_attributes: Vec<Attribute>,
    /// Optional wrapper receiving the viewport element.
    #[props(default)]
    viewport_wrapper: Option<Callback<Element, Element>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut vp_attrs = viewport_attributes;
    if !vp_attrs.iter().any(|attr| attr.name == "tabindex") {
        vp_attrs.insert(0, Attribute::new("tabindex", "-1", None, false));
    }
    let base = attributes!(div {
        class: "v-dialog__body",
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        ScrollArea {
            variant,
            r#type,
            dir,
            scroll_hide_delay,
            scrollbar_size,
            scrollbar_color,
            scrollbar_variant,
            viewport_class,
            viewport_attributes: vp_attrs,
            viewport_wrapper,
            attributes: merged,
            {children}
        }
    }
}

/// Top region of a dialog containing its title, description and optional stamp.
#[component]
pub fn DialogHeader(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-dialog__head",
        "data-slot": "dialog-header",
        "data-part": "header",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Bottom action row of a dialog.
#[component]
pub fn DialogFooter(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-dialog__actions",
        "data-slot": "dialog-footer",
        "data-part": "footer",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Accessible heading naming the dialog via `aria-labelledby`.
#[component]
pub fn DialogTitle(
    #[props(extends = GlobalAttributes, extends = h2)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<DialogContext>();
    let supplied_id = attr_text(&attributes, "id");
    let resolved_id = supplied_id
        .clone()
        .unwrap_or_else(|| (ctx.default_title_id)());

    let mut registered = use_hook(|| CopyValue::new(None::<String>));
    use_effect(use_reactive((&supplied_id,), move |(supplied,)| {
        let mut ctx = ctx;
        let next = supplied.unwrap_or_else(|| (ctx.default_title_id)());
        let prev = registered.peek().clone();
        if prev.as_deref() == Some(next.as_str()) {
            return;
        }
        if let Some(prev) = prev {
            ctx.title_ids.write().retain(|id| id != &prev);
        }
        ctx.title_ids.write().push(next.clone());
        registered.set(Some(next));
    }));
    use_drop(move || {
        let mut ctx = ctx;
        if let Some(prev) = registered.peek().clone() {
            let _ = ctx
                .title_ids
                .try_write()
                .map(|mut ids| ids.retain(|id| id != &prev));
        }
    });

    let base = attributes!(h2 {
        id: resolved_id,
        class: "v-section",
        "data-slot": "dialog-title",
        "data-part": "title",
    });
    rsx! {
        h2 { ..merge(vec![base, attributes]), {children} }
    }
}

/// Accessible supporting copy linked to the dialog via `aria-describedby`.
#[component]
pub fn DialogDescription(
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<DialogContext>();
    let supplied_id = attr_text(&attributes, "id");
    let resolved_id = supplied_id
        .clone()
        .unwrap_or_else(|| (ctx.default_description_id)());

    let mut registered = use_hook(|| CopyValue::new(None::<String>));
    use_effect(use_reactive((&supplied_id,), move |(supplied,)| {
        let mut ctx = ctx;
        let next = supplied.unwrap_or_else(|| (ctx.default_description_id)());
        let prev = registered.peek().clone();
        if prev.as_deref() == Some(next.as_str()) {
            return;
        }
        if let Some(prev) = prev {
            ctx.description_ids.write().retain(|id| id != &prev);
        }
        ctx.description_ids.write().push(next.clone());
        registered.set(Some(next));
    }));
    use_drop(move || {
        let mut ctx = ctx;
        if let Some(prev) = registered.peek().clone() {
            let _ = ctx
                .description_ids
                .try_write()
                .map(|mut ids| ids.retain(|id| id != &prev));
        }
    });

    let base = attributes!(p {
        id: resolved_id,
        class: "v-body-2",
        "data-slot": "dialog-description",
        "data-part": "description",
    });
    rsx! {
        p { ..merge(vec![base, attributes]), {children} }
    }
}

/// Button inside [`DialogContent`] that closes the dialog.
#[component]
pub fn DialogClose(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<DialogContext>();
    let on_click = use_callback(move |_: MouseEvent| {
        ctx.set_open.call(false);
    });

    let base = attributes!(button {
        r#type: "button",
        "data-slot": "dialog-close",
        "data-part": "close",
        "data-close": "",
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
