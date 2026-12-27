//! Shared modal overlay lifecycle hook for [`super::dialog`], [`super::drawer`], and
//! [`super::sheet`].
//!
//! Encapsulates top-layer ordering (scrim strictly before panel), ref-counted scroll locking, body
//! `pointer-events: none` while modal, morph and flow appearance mounting, auto-focus with text
//! input selection, focus return on close/unmount, LIFO overlay-stack registration, and ARIA
//! title/description resolution.

use crate::motion::{
    BROWSER, FlowAppearanceKind, MorphCategory, OverlayLayerConfig, browser::dom,
    capture_active_element, focus_first_or_self, restore_focus, use_body_pointer_events_none,
    use_flow_appearance, use_morph, use_overlay_layer, use_scroll_lock, use_top_layer,
};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlInputElement};

/// Parameters controlling [`use_modal_lifecycle`] for a modal surface.
#[derive(Clone, Copy)]
pub(crate) struct ModalLifecycleConfig {
    pub(crate) open: Memo<bool>,
    pub(crate) set_open: Callback<bool>,
    pub(crate) modal: bool,
    pub(crate) portal: bool,
    pub(crate) force_mount: bool,
    pub(crate) flow_kind: FlowAppearanceKind,
    pub(crate) on_exit_complete: Callback<()>,
    pub(crate) trigger: Signal<Option<HtmlElement>>,
    pub(crate) opener_focus: Signal<Option<HtmlElement>>,
    pub(crate) title_ids: Signal<Vec<String>>,
    pub(crate) default_title_id: Memo<String>,
    pub(crate) description_ids: Signal<Vec<String>>,
}

/// Callbacks and resolved ARIA IDs produced by [`use_modal_lifecycle`].
pub(crate) struct ModalLifecycle {
    pub(crate) on_overlay_element: Callback<Option<HtmlElement>>,
    pub(crate) on_content_mount: Callback<MountedEvent>,
    pub(crate) title_id: Option<String>,
    pub(crate) description_id: Option<String>,
    pub(crate) noop_exit: Callback<()>,
}

fn return_focus(
    mut opener_focus: Signal<Option<HtmlElement>>,
    trigger: Signal<Option<HtmlElement>>,
) {
    let opener = opener_focus
        .write()
        .take()
        .or_else(|| trigger.peek().clone());
    if let Some(el) = opener {
        restore_focus(&el);
    }
}

fn return_focus_on_drop(
    mut opener_focus: Signal<Option<HtmlElement>>,
    trigger: Signal<Option<HtmlElement>>,
) {
    let opener = opener_focus
        .try_write()
        .ok()
        .and_then(|mut slot| slot.take())
        .or_else(|| trigger.try_read().ok().and_then(|t| t.clone()));
    if let Some(el) = opener {
        restore_focus(&el);
    }
}

/// Coordinates top-layer stacking, scroll lock, focus management, dismissal, and ARIA IDs for
/// modal dialog, drawer, and sheet content panels.
pub(crate) fn use_modal_lifecycle(config: ModalLifecycleConfig) -> ModalLifecycle {
    let open = config.open;
    let set_open = config.set_open;
    let modal = config.modal;
    let portal = config.portal;
    let force_mount = config.force_mount;
    let trigger = config.trigger;
    let mut opener_focus = config.opener_focus;
    let open_signal: ReadSignal<bool> = open.into();

    let mut overlay_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);

    // Show overlay in the top layer strictly before content so content always stacks above the scrim.
    let overlay_top_active =
        use_memo(move || portal && overlay_el().is_some() && (!force_mount || open()));
    let content_top_active = use_memo(move || {
        portal && overlay_el().is_some() && content_el().is_some() && (!force_mount || open())
    });
    use_top_layer(overlay_el.into(), overlay_top_active.into());
    use_top_layer(content_el.into(), content_top_active.into());

    // Lock body scroll and disable pointer events behind the modal surface while open.
    let modal_open = use_memo(move || modal && open());
    use_scroll_lock(modal_open.into());
    use_body_pointer_events_none(modal_open.into());

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let flow_mount = use_flow_appearance(
        open_signal,
        config.flow_kind,
        (!force_mount).then_some(config.on_exit_complete),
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
        let is_open = open();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if is_open && !*auto_focused.peek() {
            auto_focused.set(true);
            if opener_focus.peek().is_none()
                && let Some(active) = capture_active_element()
                && !content.contains(Some(&active))
            {
                opener_focus.set(Some(active));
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
        } else if !is_open {
            auto_focused.set(false);
        }
    });

    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let is_open = open();
        let prev = was_open.replace(is_open);
        if prev && !is_open && BROWSER {
            return_focus(opener_focus, trigger);
        }
    });
    use_drop(move || {
        if *was_open.peek() && BROWSER {
            return_focus_on_drop(opener_focus, trigger);
        }
    });

    // Register on the shared LIFO overlay stack for single-layer Escape, modal Tab trap, and backdrop dismiss.
    let on_escape = use_callback(move |()| {
        set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |_is_right_click: bool| {
        set_open.call(false);
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(trigger.into()),
        OverlayLayerConfig {
            modal,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let title_id = (config.title_ids)()
        .last()
        .cloned()
        .or_else(|| (!BROWSER).then(|| (config.default_title_id)()));
    let description_id = (config.description_ids)().last().cloned();
    let noop_exit = use_callback(|()| {});

    ModalLifecycle {
        on_overlay_element,
        on_content_mount,
        title_id,
        description_id,
        noop_exit,
    }
}
