//! Modal overlay for a focused decision, editor or illustrated exhibit.
//!
//! Exports [`Dialog`], [`DialogBody`], [`DialogClose`], [`DialogContent`], [`DialogDescription`],
//! [`DialogFooter`], [`DialogHeader`], [`DialogOverlay`], [`DialogPortal`], [`DialogTitle`] and
//! [`DialogTrigger`], plus [`DialogAppearance`].
//!
//! Per D5 and D6, this module uses the shared controlled state hook directly rather than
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
    Button, ButtonVariant, Direction, Icon, ScrollArea, ScrollAreaType, ScrollAreaVariant,
    ScrollbarVariant, icons,
    modal_shared::{ModalLifecycleConfig, use_modal_lifecycle},
};
use crate::{Controlled, controlled::use_controlled_state};
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, FlowAppearanceKind, capture_active_element, use_flow_appearance, use_top_layer,
    },
    surface::{
        SurfaceRole, SurfaceStyle, render_surface_face, surface_attributes, use_resolved_surface,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Visual surface approach for [`DialogContent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    #[props(default, into)]
    open: Controlled<bool>,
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
    let base_id = crate::id::use_instance_uid();
    let content_id = use_memo(move || format!("cojeev-dialog-{base_id}"));
    let default_title_id = use_memo(move || format!("cojeev-dialog-{base_id}-title"));
    let default_description_id = use_memo(move || format!("cojeev-dialog-{base_id}-description"));
    let title_ids = use_signal(Vec::<String>::new);
    let description_ids = use_signal(Vec::<String>::new);
    let (open, set_open) = use_controlled_state(open, default_open, on_open_change);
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

pub(super) fn allow_dialog_click(
    disabled: ReadSignal<bool>,
    onclick: Option<EventHandler<MouseEvent>>,
    event: MouseEvent,
) -> bool {
    if *disabled.peek() {
        event.prevent_default();
        return false;
    }
    if let Some(handler) = onclick {
        handler.call(event.clone());
    }
    !super::event_helpers::is_mouse_default_prevented(&event) && !*disabled.peek()
}

/// Button that opens and closes the dialog.
#[component]
pub fn DialogTrigger(
    /// Block activation while disabled.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Runs before toggling. Prevent the default action to cancel.
    onclick: Option<EventHandler<MouseEvent>>,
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
    let on_click = use_callback(move |event: MouseEvent| {
        if !allow_dialog_click(disabled, onclick, event) {
            return;
        }
        if !*ctx.open.peek() && BROWSER {
            ctx.opener_focus.set(capture_active_element());
        }
        ctx.toggle.call(());
    });

    let base = attributes!(button {
        r#type: "button",
        disabled: disabled(),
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
    super::portal::use_portal::<DialogContext>(force_mount);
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
    let force_mount = super::portal::use_force_mount::<DialogContext>(force_mount);
    let Some(on_exit_complete) = super::portal::use_overlay_presence(ctx.open, force_mount) else {
        return rsx! {};
    };

    rsx! {
        DialogOverlayInner {
            portal: true,
            force_mount,
            on_exit_complete,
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
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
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
    let force_mount = super::portal::use_force_mount::<DialogContext>(force_mount);
    let Some(on_exit_complete) = super::portal::use_overlay_presence(ctx.open, force_mount) else {
        return rsx! {};
    };

    rsx! {
        DialogContentInner {
            surface,
            show_close_button,
            appearance,
            force_mount,
            portal,
            on_exit_complete,
            attributes,
            {children}
        }
    }
}

#[component]
fn DialogContentInner(
    surface: Option<SurfaceStyle>,
    show_close_button: bool,
    appearance: Option<DialogAppearance>,
    force_mount: bool,
    portal: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let surface = use_resolved_surface(surface, None, SurfaceRole::Overlay);
    let has_cut_face = surface.is_some_and(SurfaceStyle::uses_polygon_face);
    let ctx = use_context::<DialogContext>();
    let is_open = (ctx.open)();
    let lifecycle = use_modal_lifecycle(ModalLifecycleConfig {
        open: ctx.open,
        set_open: ctx.set_open,
        modal: ctx.modal,
        portal,
        force_mount,
        flow_kind: FlowAppearanceKind::Enter,
        on_exit_complete,
        trigger: ctx.trigger,
        opener_focus: ctx.opener_focus,
        title_ids: ctx.title_ids,
        default_title_id: ctx.default_title_id,
        description_ids: ctx.description_ids,
    });

    let mut base = attributes!(div {
        class: "v-dialog",
        id: (ctx.content_id)(),
        role: "dialog",
        aria_modal: ctx.modal.then_some("true"),
        aria_labelledby: lifecycle.title_id,
        aria_describedby: lifecycle.description_id,
        tabindex: "-1",
        "data-slot": "dialog-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-appearance": appearance.map(DialogAppearance::as_str),
        "data-morph": appearance.map(|_| "both"),
        "data-r": appearance.map(|_| "css"),
        "data-stable-hit": "",
        popover: portal.then_some("manual"),
        onmounted: lifecycle.on_content_mount,
    });
    base.push(style("pointer-events", "auto"));
    let merged = merge(vec![
        base,
        surface_attributes(surface, SurfaceRole::Overlay),
        attributes,
    ]);

    rsx! {
        DialogOverlayInner {
            portal,
            force_mount,
            on_exit_complete: lifecycle.noop_exit,
            on_element: Some(lifecycle.on_overlay_element),
            attributes: Vec::new(),
        }
        div {
            ..merged,
            {render_surface_face(has_cut_face)}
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

/// Bounded scrolling body inside [`DialogContent`]; header and actions stay fixed outside it.
#[component]
pub fn DialogBody(
    #[props(default = ScrollAreaVariant::Plain)] variant: ScrollAreaVariant,
    #[props(default = ScrollAreaType::Always)] r#type: ReadSignal<ScrollAreaType>,
    #[props(default)] dir: Option<Direction>,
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
    let dir = super::resolve_direction(dir, super::use_direction());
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

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::html::{
        HasMouseData, InteractionElementOffset, InteractionLocation, ModifiersInteraction,
        PointerInteraction,
        geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint},
        input_data::{MouseButton, MouseButtonSet},
    };

    struct Click;
    impl InteractionLocation for Click {
        fn client_coordinates(&self) -> ClientPoint {
            ClientPoint::zero()
        }
        fn screen_coordinates(&self) -> ScreenPoint {
            ScreenPoint::zero()
        }
        fn page_coordinates(&self) -> PagePoint {
            PagePoint::zero()
        }
    }
    impl InteractionElementOffset for Click {
        fn element_coordinates(&self) -> ElementPoint {
            ElementPoint::zero()
        }
    }
    impl ModifiersInteraction for Click {
        fn modifiers(&self) -> Modifiers {
            Modifiers::empty()
        }
    }
    impl PointerInteraction for Click {
        fn trigger_button(&self) -> Option<MouseButton> {
            Some(MouseButton::Primary)
        }
        fn held_buttons(&self) -> MouseButtonSet {
            MouseButtonSet::empty()
        }
    }
    impl HasMouseData for Click {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    #[test]
    fn disabled_blocks_caller_and_enabled_caller_can_veto_activation() {
        let mut dom = VirtualDom::new(|| {
            let mut disabled = use_signal(|| false);
            let blocked = use_hook(|| ReadSignal::from(disabled));
            let mut calls = use_signal(|| 0);
            let veto = use_callback(move |event: MouseEvent| {
                calls += 1;
                event.prevent_default();
            });
            let click = || MouseEvent::new(std::rc::Rc::new(MouseData::new(Click)), true);
            assert!(allow_dialog_click(blocked, None, click()));
            assert!(!allow_dialog_click(blocked, Some(veto), click()));
            disabled.set(true);
            assert!(!allow_dialog_click(blocked, Some(veto), click()));
            assert_eq!(*calls.peek(), 1);
            rsx! {}
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn controlled_parent_declining_close_keeps_dialog_open() {
        #[component]
        fn Capture(out: CopyValue<Option<DialogContext>>) -> Element {
            let ctx = use_context::<DialogContext>();
            let mut out = out;
            use_hook(|| out.set(Some(ctx)));
            rsx! {}
        }
        let mut dom = VirtualDom::new(|| {
            let mut requests = use_signal(Vec::<bool>::new);
            let out = use_hook(|| CopyValue::new(None::<DialogContext>));
            use_context_provider(|| (out, requests));
            let on_open_change = use_callback(move |next: bool| requests.write().push(next));
            rsx! {
                Dialog {
                    open: true,
                    default_open: false,
                    on_open_change,
                    Capture { out }
                }
            }
        });
        dom.rebuild_in_place();
        type Captured = (CopyValue<Option<DialogContext>>, Signal<Vec<bool>>);
        let (out, requests) = dom.in_scope(ScopeId::APP, consume_context::<Captured>);
        dom.in_runtime(|| {
            let ctx = (*out.peek()).unwrap();
            assert!((ctx.open)());
            ctx.set_open.call(false);
            assert!((ctx.open)());
            assert_eq!(&*requests.peek(), &[false]);
        });
    }
}
