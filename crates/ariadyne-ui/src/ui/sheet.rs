//! Side surface overlay for focused secondary content while the current page stays in place.
//!
//! Exports [`Sheet`], [`SheetClose`], [`SheetContent`], [`SheetDescription`], [`SheetFooter`],
//! [`SheetHeader`], [`SheetOverlay`], [`SheetPortal`], [`SheetTitle`] and [`SheetTrigger`], plus
//! [`SheetSide`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly rather than
//! wrapping `dioxus_primitives::dialog::DialogRoot`, rendering the scrim and panel in the browser
//! top layer (`popover="manual"`) with overlay stacked strictly before content, modal `Tab`
//! trapping, ref-counted scroll locking, body `pointer-events: none` while open, `aria-modal="true"`,
//! `Fade`/`SlideInline` flow appearances, and RTL-aware `start`/`end` logical edges via
//! [`use_direction`] and [`resolve_direction`].

use super::{
    TextDirection,
    modal_shared::{ModalLifecycleConfig, use_modal_lifecycle},
    resolve_direction, use_direction,
};
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, FlowAppearanceKind, capture_active_element, use_flow_appearance, use_top_layer,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::sync::atomic::{AtomicUsize, Ordering};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

static NEXT_SHEET_ID: AtomicUsize = AtomicUsize::new(1);

/// Logical viewport edge from which [`SheetContent`] enters and to which it is anchored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    /// Inline start edge (left in LTR, right in RTL).
    Start,
    /// Inline end edge (right in LTR, left in RTL).
    #[default]
    End,
}

impl SheetSide {
    /// Returns the `data-side` attribute value (`"start"` or `"end"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

#[derive(Clone, Copy)]
struct SheetContext {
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

/// Pure context provider for a sheet. Renders no wrapper element.
#[component]
pub fn Sheet(
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the sheet opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// When `true`, traps keyboard focus inside the sheet, locks body scroll, and marks
    /// `aria-modal="true"`.
    #[props(default = true)]
    modal: bool,
    children: Element,
) -> Element {
    let base_id = use_hook(|| NEXT_SHEET_ID.fetch_add(1, Ordering::Relaxed));
    let content_id = use_memo(move || format!("cojeev-sheet-{base_id}"));
    let default_title_id = use_memo(move || format!("cojeev-sheet-{base_id}-title"));
    let default_description_id = use_memo(move || format!("cojeev-sheet-{base_id}-description"));
    let title_ids = use_signal(Vec::<String>::new);
    let description_ids = use_signal(Vec::<String>::new);
    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let toggle = use_callback(move |()| {
        let next = !*open.peek();
        set_open.call(next);
    });
    let trigger = use_signal(|| None::<HtmlElement>);
    let opener_focus = use_signal(|| None::<HtmlElement>);

    use_context_provider(|| SheetContext {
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

/// Button that opens and closes the sheet.
#[component]
pub fn SheetTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<SheetContext>();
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
        "data-slot": "sheet-trigger",
        "data-part": "trigger",
        "data-sheet-open": "",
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

/// Provides optional `force_mount` context for [`SheetOverlay`] and [`SheetContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a portal container.
#[component]
pub fn SheetPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Translucent backdrop behind an open [`SheetContent`].
#[component]
pub fn SheetOverlay(
    /// Keep the overlay mounted even while closed.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_context::<SheetContext>();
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
        SheetOverlayInner {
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
fn SheetOverlayInner(
    portal: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    on_element: Option<Callback<Option<HtmlElement>>>,
    attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_context::<SheetContext>();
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
        "data-slot": "sheet-overlay",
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

/// Side-anchored modal surface rendered in the browser top layer above its scrim with focus
/// trapping, body scroll locking, morph outline, RTL-aware logical edges, and inline slide motion.
#[component]
pub fn SheetContent(
    /// Renders a close button in the top-right corner.
    #[props(default)]
    show_close_button: bool,
    /// Logical viewport edge; follows `dir` or the nearest [`DirectionProvider`](super::DirectionProvider).
    #[props(default)]
    side: SheetSide,
    /// Explicit reading direction overriding any surrounding [`DirectionProvider`](super::DirectionProvider).
    #[props(default)]
    dir: ReadSignal<Option<TextDirection>>,
    /// Override [`SheetPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    /// Present the scrim and panel in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<SheetContext>();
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
        SheetContentInner {
            show_close_button,
            side,
            dir,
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
fn SheetContentInner(
    show_close_button: bool,
    side: SheetSide,
    dir: ReadSignal<Option<TextDirection>>,
    force_mount: bool,
    portal: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<SheetContext>();
    let inherited_dir = use_direction();
    let direction = resolve_direction(dir(), inherited_dir);
    let is_open = (ctx.open)();
    let lifecycle = use_modal_lifecycle(ModalLifecycleConfig {
        open: ctx.open,
        set_open: ctx.set_open,
        modal: ctx.modal,
        portal,
        force_mount,
        flow_kind: FlowAppearanceKind::SlideInline,
        on_exit_complete,
        trigger: ctx.trigger,
        opener_focus: ctx.opener_focus,
        title_ids: ctx.title_ids,
        default_title_id: ctx.default_title_id,
        description_ids: ctx.description_ids,
    });

    let mut base = attributes!(div {
        class: "v-sheet",
        id: (ctx.content_id)(),
        role: "dialog",
        aria_modal: ctx.modal.then_some("true"),
        aria_labelledby: lifecycle.title_id,
        aria_describedby: lifecycle.description_id,
        tabindex: "-1",
        "data-slot": "sheet-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        dir: direction.as_str(),
        popover: portal.then_some("manual"),
        onmounted: lifecycle.on_content_mount,
    });
    base.push(style("pointer-events", "auto"));
    let merged = merge(vec![base, attributes]);

    rsx! {
        SheetOverlayInner {
            portal,
            force_mount,
            on_exit_complete: lifecycle.noop_exit,
            on_element: Some(lifecycle.on_overlay_element),
            attributes: Vec::new(),
        }
        div {
            ..merged,
            {children}
            if show_close_button {
                SheetClose {
                    aria_label: "Close",
                    class: "absolute right-4 top-4",
                    "×"
                }
            }
        }
    }
}

/// Top region of a sheet containing its title and optional actions.
#[component]
pub fn SheetHeader(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-dialog__head",
        "data-slot": "sheet-header",
        "data-part": "header",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Bottom action row of a sheet.
#[component]
pub fn SheetFooter(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-dialog__actions",
        "data-slot": "sheet-footer",
        "data-part": "footer",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Accessible heading naming the sheet via `aria-labelledby`.
#[component]
pub fn SheetTitle(
    #[props(extends = GlobalAttributes, extends = h2)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<SheetContext>();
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
        "data-slot": "sheet-title",
        "data-part": "title",
    });
    rsx! {
        h2 { ..merge(vec![base, attributes]), {children} }
    }
}

/// Accessible supporting copy linked to the sheet via `aria-describedby`.
#[component]
pub fn SheetDescription(
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<SheetContext>();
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
        "data-slot": "sheet-description",
        "data-part": "description",
    });
    rsx! {
        p { ..merge(vec![base, attributes]), {children} }
    }
}

/// Button inside [`SheetContent`] that closes the sheet.
#[component]
pub fn SheetClose(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<SheetContext>();
    let on_click = use_callback(move |_: MouseEvent| {
        ctx.set_open.call(false);
    });

    let base = attributes!(button {
        r#type: "button",
        "data-slot": "sheet-close",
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
