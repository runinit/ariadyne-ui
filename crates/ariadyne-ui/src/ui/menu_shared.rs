//! Internal shared primitives, navigation/typeahead math, runtime hooks, and presentational
//! shells for [`super::dropdown_menu`], [`super::context_menu`], and [`super::menubar`].

pub(crate) use super::event_helpers::{
    is_key_default_prevented, is_mouse_default_prevented, is_self_key_event,
};
use super::{
    CheckboxState, Direction,
    animated_icon::{AnimatedIcon, IconMotion},
    icon::IconData,
    resolve_direction,
    scroll_area::ScrollAreaList,
    use_direction,
};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        BROWSER, FlowAppearanceKind, FlowOptions, MorphCategory, OverlayLayerConfig,
        PointerGestureResetGuard, browser::dom, use_flow_appearance, use_flow_group, use_morph,
    },
    position::Side,
    surface::render_surface_face,
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::marker::PhantomData;
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, HtmlElement, Node};

pub(crate) const SUB_OPEN_DELAY_MS: f64 = 100.0;
pub(crate) const MENU_CONTENT_SELECTOR: &str = "[data-radix-menu-content]";

pub(crate) fn use_menu_uid() -> usize {
    crate::id::use_instance_uid()
}

pub(crate) fn use_menu_prefixed_id(prefix: &str) -> String {
    crate::id::use_instance_id(prefix)
}

pub(crate) fn use_menu_direction(dir: Option<Direction>) -> Memo<Direction> {
    let resolved = resolve_direction(dir, use_direction());
    use_memo(use_reactive(&resolved, |direction| direction))
}

pub(crate) fn use_menu_open(
    open: crate::Controlled<bool>,
    default_open: bool,
    on_open_change: Callback<bool>,
    disabled: ReadSignal<bool>,
) -> (Memo<bool>, Callback<bool>) {
    let (open, set_open) =
        crate::controlled::use_controlled_state(open, default_open, on_open_change);
    let visible = use_memo(move || !disabled() && open());
    use_effect(move || {
        if disabled() && *open.peek() {
            set_open.call(false);
        }
    });
    let change = use_callback(move |next| {
        if !*disabled.peek() {
            set_open.call(next);
        }
    });
    (visible, change)
}

/// Collision-safe radio-group context parameterized by a per-component zero-sized marker `M`.
pub(crate) struct MenuRadioGroupContext<M> {
    pub(crate) value: Memo<Option<String>>,
    pub(crate) set_value: Callback<Option<String>>,
    _marker: PhantomData<fn() -> M>,
}

impl<M> MenuRadioGroupContext<M> {
    pub(crate) fn new(value: Memo<Option<String>>, set_value: Callback<Option<String>>) -> Self {
        Self {
            value,
            set_value,
            _marker: PhantomData,
        }
    }
}

impl<M> Clone for MenuRadioGroupContext<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for MenuRadioGroupContext<M> {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct TriggerGestureState {
    pub(super) handled_pointer_down: bool,
}

impl TriggerGestureState {
    pub(super) fn on_pointer_down(
        &mut self,
        pointer_type: &str,
        primary: bool,
        ctrl: bool,
        disabled: bool,
        open: bool,
    ) -> Option<bool> {
        if pointer_type != "mouse" {
            self.handled_pointer_down = false;
            return None;
        }
        if disabled || !primary || ctrl {
            return None;
        }
        self.handled_pointer_down = true;
        Some(!open)
    }

    pub(super) fn on_click(&mut self, disabled: bool, open: bool) -> Option<bool> {
        if self.handled_pointer_down {
            self.handled_pointer_down = false;
            return None;
        }
        if disabled {
            return None;
        }
        Some(!open)
    }
}

pub(crate) fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

pub(crate) fn checked_state_str(state: CheckboxState) -> &'static str {
    match state {
        CheckboxState::Checked => "checked",
        CheckboxState::Indeterminate => "indeterminate",
        CheckboxState::Unchecked => "unchecked",
    }
}

pub(crate) fn aria_checked_str(state: CheckboxState) -> &'static str {
    match state {
        CheckboxState::Checked => "true",
        CheckboxState::Indeterminate => "mixed",
        CheckboxState::Unchecked => "false",
    }
}

pub(crate) fn toggle_checkbox_state(current: CheckboxState) -> CheckboxState {
    match current {
        CheckboxState::Checked => CheckboxState::Unchecked,
        CheckboxState::Unchecked | CheckboxState::Indeterminate => CheckboxState::Checked,
    }
}

pub(crate) fn item_variant_class(is_danger: bool) -> &'static str {
    if is_danger {
        "v-menu__item -danger"
    } else {
        "v-menu__item"
    }
}

pub(crate) fn find_attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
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

pub(crate) fn resolve_item_identity(
    adornment_id: Option<String>,
    text_value: Option<String>,
    attrs: &[Attribute],
) -> String {
    adornment_id
        .or(text_value)
        .or_else(|| find_attr_text(attrs, "id"))
        .unwrap_or_default()
}

pub(crate) fn sub_preferred_side(rtl: bool) -> Side {
    if rtl { Side::Left } else { Side::Right }
}

pub(crate) fn is_sub_open_key(key: &str, rtl: bool, allow_space: bool) -> bool {
    key == "Enter"
        || (allow_space && key == " ")
        || if rtl {
            key == "ArrowLeft"
        } else {
            key == "ArrowRight"
        }
}

pub(crate) fn is_sub_close_key(key: &str, rtl: bool) -> bool {
    if rtl {
        key == "ArrowRight"
    } else {
        key == "ArrowLeft"
    }
}

/// Vertical navigation command shared across menu panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum MenuNavKey {
    Up,
    Down,
    Home,
    End,
}

/// Computes the next item index along an enabled-item list, clamping at bounds when `!loop_focus`.
pub(crate) fn roving_index(
    current: Option<usize>,
    len: usize,
    key: MenuNavKey,
    loop_focus: bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    match key {
        MenuNavKey::Home => Some(0),
        MenuNavKey::End => Some(last),
        MenuNavKey::Down => match current {
            None => Some(0),
            Some(i) if i + 1 < len => Some(i + 1),
            Some(_) => Some(if loop_focus { 0 } else { last }),
        },
        MenuNavKey::Up => match current {
            None => Some(last),
            Some(0) => Some(if loop_focus { last } else { 0 }),
            Some(i) => Some(i - 1),
        },
    }
}

/// Computes the next enabled index along a list that includes disabled slots, returning `None`
/// past bounds when `!roving_loop`.
pub(crate) fn next_enabled_index(
    current: Option<usize>,
    enabled: &[bool],
    step: isize,
    roving_loop: bool,
) -> Option<usize> {
    if enabled.is_empty() || step == 0 {
        return None;
    }
    let len = enabled.len() as isize;
    let mut idx = match current {
        Some(c) => c as isize + step,
        None if step > 0 => 0,
        None => len - 1,
    };
    for _ in 0..enabled.len() {
        if idx < 0 || idx >= len {
            if !roving_loop {
                return None;
            }
            idx = idx.rem_euclid(len);
        }
        if enabled[idx as usize] {
            return Some(idx as usize);
        }
        idx += step;
    }
    None
}

/// Configures typeahead matching semantics per menu family.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TypeaheadOptions {
    pub(crate) collapse_repeated: bool,
    pub(crate) multi_char_starts_at_current: bool,
    pub(crate) skip_current_on_single_char: bool,
    pub(crate) trim_query: bool,
}

impl TypeaheadOptions {
    pub(crate) const RADIX: Self = Self {
        collapse_repeated: true,
        multi_char_starts_at_current: true,
        skip_current_on_single_char: false,
        trim_query: true,
    };

    pub(crate) const CONTEXT_MENU: Self = Self {
        collapse_repeated: true,
        multi_char_starts_at_current: false,
        skip_current_on_single_char: true,
        trim_query: false,
    };

    pub(crate) const MENUBAR: Self = Self {
        collapse_repeated: false,
        multi_char_starts_at_current: false,
        skip_current_on_single_char: false,
        trim_query: true,
    };
}

/// Matches a typeahead query against item labels with optional per-item enabled mask.
pub(crate) fn typeahead_match<S: AsRef<str>>(
    labels: &[S],
    enabled: Option<&[bool]>,
    query: &str,
    current: Option<usize>,
    opts: TypeaheadOptions,
) -> Option<usize> {
    if labels.is_empty() || query.is_empty() {
        return None;
    }
    let normalized = if opts.trim_query {
        query.trim().to_lowercase()
    } else {
        query.to_lowercase()
    };
    if normalized.is_empty() {
        return None;
    }
    let chars: Vec<char> = normalized.chars().collect();
    let is_repeated =
        opts.collapse_repeated && chars.len() > 1 && chars.iter().all(|c| *c == chars[0]);
    let search = if is_repeated {
        chars[0].to_string()
    } else {
        normalized
    };
    let single_char = search.chars().count() == 1;
    let len = labels.len();
    let start = match current {
        Some(idx) if opts.multi_char_starts_at_current && !single_char && !is_repeated => idx % len,
        Some(idx) => (idx + 1) % len,
        None => 0,
    };
    for offset in 0..len {
        let idx = (start + offset) % len;
        if let Some(mask) = enabled
            && !mask.get(idx).copied().unwrap_or(false)
        {
            continue;
        }
        if opts.skip_current_on_single_char && single_char && current == Some(idx) {
            continue;
        }
        if labels[idx]
            .as_ref()
            .trim()
            .to_lowercase()
            .starts_with(&search)
        {
            return Some(idx);
        }
    }
    None
}

pub(crate) fn mounted_html_element(event: &MountedEvent) -> Option<HtmlElement> {
    event
        .data()
        .downcast::<DomElement>()
        .and_then(|el| el.clone().dyn_into::<HtmlElement>().ok())
}

/// Computes the menu viewport `scrollTop` that reveals an item, or `None` when none is needed.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn scroll_top_for_item(
    scroll_top: f64,
    scroll_height: f64,
    client_height: f64,
    (item_top, item_bottom): (f64, f64),
    (vp_top, vp_bottom): (f64, f64),
    scale_y: f64,
) -> Option<i32> {
    if ![
        scroll_top,
        scroll_height,
        client_height,
        item_top,
        item_bottom,
        vp_top,
        vp_bottom,
    ]
    .iter()
    .all(|value| value.is_finite())
        || scroll_height <= client_height
    {
        return None;
    }
    if item_top >= vp_top && item_bottom <= vp_bottom {
        return None;
    }
    let taller_than_viewport = item_bottom - item_top > vp_bottom - vp_top;
    let delta = if taller_than_viewport || item_top < vp_top {
        item_top - vp_top
    } else {
        item_bottom - vp_bottom
    };
    // Grow scales client rects, but scrollTop is measured in layout pixels.
    let scale = if scale_y.is_finite() && scale_y > 1e-6 {
        scale_y
    } else {
        1.0
    };
    let target = scroll_top + delta / scale;
    let rounded = target.clamp(0.0, scroll_height - client_height).round() as i32;
    (rounded != scroll_top.round() as i32).then_some(rounded)
}

/// Scrolls only the nearest menu scroll-area viewport so `el` is visible.
#[cfg(target_arch = "wasm32")]
pub(crate) fn scroll_item_into_menu_viewport(el: &HtmlElement) {
    let Ok(Some(viewport_node)) =
        el.closest("[data-radix-scroll-area-viewport],.v-scroll__viewport")
    else {
        return;
    };
    let Ok(viewport) = viewport_node.dyn_into::<HtmlElement>() else {
        return;
    };
    reveal_item(el, &viewport);
}

#[cfg(target_arch = "wasm32")]
pub(super) fn reveal_item(el: &HtmlElement, viewport: &HtmlElement) {
    let item_rect = el.get_bounding_client_rect();
    let viewport_rect = viewport.get_bounding_client_rect();
    let height = viewport.offset_height();
    let scale_y = if height > 0 && viewport_rect.height() > 0.0 {
        viewport_rect.height() / f64::from(height)
    } else {
        1.0
    };
    let Some(next) = scroll_top_for_item(
        viewport.scroll_top() as f64,
        viewport.scroll_height() as f64,
        viewport.client_height() as f64,
        (item_rect.top(), item_rect.bottom()),
        (viewport_rect.top(), viewport_rect.bottom()),
        scale_y,
    ) else {
        return;
    };
    viewport.set_scroll_top(next);
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn scroll_item_into_menu_viewport(_el: &HtmlElement) {}

/// Focuses a menu item without scrolling the page, revealing it only inside its menu viewport.
pub(crate) fn focus_menu_item_in_viewport(el: &HtmlElement) {
    #[cfg(target_arch = "wasm32")]
    {
        crate::motion::focus_no_scroll(el);
        scroll_item_into_menu_viewport(el);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = el;
    }
}

/// A click can follow a handled or cancelled pointer-down even after prevent_default.
pub(crate) fn suppress_trailing_click(
    event: &PointerEvent,
    mut handled: Signal<bool>,
    mut guard: CopyValue<Option<PointerGestureResetGuard>>,
) {
    if !*handled.peek() {
        handled.set(true);
    }
    guard.set(Some(PointerGestureResetGuard::arm_for_pointer(
        Some(event.data().pointer_id()),
        move || {
            let _ = handled.try_write().map(|mut v| *v = false);
        },
    )));
}

pub(crate) fn is_el_disabled(el: &HtmlElement) -> bool {
    el.has_attribute("disabled") || el.has_attribute("data-disabled")
}

pub(crate) fn direct_owned_elements<'a>(
    container: &'a HtmlElement,
    item_selector: &str,
    owner_selector: &'a str,
    skip_hidden: bool,
) -> impl DoubleEndedIterator<Item = HtmlElement> + 'a {
    let list = container.query_selector_all(item_selector).ok();
    let len = list.as_ref().map_or(0, |nodes| nodes.length());
    (0..len).filter_map(move |i| {
        let el = list.as_ref()?.item(i)?.dyn_into::<HtmlElement>().ok()?;
        if skip_hidden && el.hidden() {
            return None;
        }
        let owner = el.closest(owner_selector).ok()??;
        owner.is_same_node(Some(container.as_ref())).then_some(el)
    })
}

pub(crate) fn active_item_index(items: &[HtmlElement]) -> Option<usize> {
    let active = dom::document()?.active_element()?;
    items
        .iter()
        .position(|item| item.is_same_node(Some(active.as_ref())))
}

pub(crate) fn key_event_owned_by(
    event: &KeyboardEvent,
    content: &HtmlElement,
    owner_selector: &str,
) -> bool {
    let target = event
        .data()
        .downcast::<web_sys::KeyboardEvent>()
        .and_then(|e| e.target())
        .and_then(|t| t.dyn_into::<DomElement>().ok());
    target.is_none_or(|t| {
        t.closest(owner_selector)
            .ok()
            .flatten()
            .is_none_or(|owner| owner.is_same_node(Some(content.as_ref())))
    })
}

/// Manages exit-animation mount persistence for a menu panel.
#[derive(Clone, Copy)]
pub(crate) struct MenuPresence {
    pub(crate) should_mount: bool,
    pub(crate) on_exit_complete: Callback<()>,
}

pub(crate) fn use_menu_presence(open: Memo<bool>, force_mount: bool) -> MenuPresence {
    let mut present = use_signal(move || *open.peek());
    use_effect(move || {
        let is_open = open();
        if is_open && !*present.peek() {
            present.set(true);
        } else if !is_open && !BROWSER && *present.peek() {
            present.set(false);
        }
    });
    let on_exit_complete = use_callback(move |()| {
        if !*open.peek() {
            let _ = present.try_write().map(|mut p| *p = false);
        }
    });
    MenuPresence {
        should_mount: force_mount || open() || present(),
        on_exit_complete,
    }
}

/// Attaches a capture-phase window `pointerdown` listener while `active()` is `true`, cleaning
/// up on deactivation and component drop.
pub(crate) fn use_window_pointerdown_capture(
    active: Memo<bool>,
    on_target: impl FnMut(Option<Node>) + 'static,
) {
    let on_target = use_callback(on_target);
    let mut listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    use_effect(move || {
        listener.set(None);
        if !BROWSER || !active() {
            return;
        }
        if let Some(win) = dom::window() {
            let l = dom::capture(&win, "pointerdown", move |e: web_sys::PointerEvent| {
                let node = e.target().and_then(|t| t.dyn_into::<Node>().ok());
                on_target.call(node);
            });
            listener.set(Some(l));
        }
    });
    use_drop(move || {
        let _ = listener.try_write().map(|mut l| *l = None);
    });
}

/// Composes the three standard menu surface hooks (`use_morph(Surfaces)`, `use_flow_group`,
/// `use_flow_appearance(Grow)`) into a single `onmounted` callback.
pub(crate) fn use_menu_surface_motion(
    open: ReadSignal<bool>,
    force_mount: bool,
    on_exit_complete: Callback<()>,
) -> Callback<MountedEvent> {
    let morph = use_morph(MorphCategory::Surfaces);
    let flow_group = use_flow_group(FlowOptions {
        kind: None,
        items: Some(".v-menu__item"),
        active: Some("[data-highlighted]"),
    });
    let exit_cb = (!force_mount).then_some(on_exit_complete);
    let appearance = use_flow_appearance(open, FlowAppearanceKind::Grow, exit_cb);
    use_callback(move |event: MountedEvent| {
        morph.call(event.clone());
        flow_group.call(event.clone());
        appearance.call(event);
    })
}

/// Mount motion before registering the panel for focus and outside-click handling.
pub(super) fn use_menu_mounts(
    mut wrapper: Signal<Option<HtmlElement>>,
    surface_mount: Callback<MountedEvent>,
    mut register: impl FnMut(Option<HtmlElement>) + 'static,
) -> (Callback<MountedEvent>, Callback<MountedEvent>) {
    let on_wrapper = use_callback(move |event: MountedEvent| {
        wrapper.set(mounted_html_element(&event));
    });
    let on_content = use_callback(move |event: MountedEvent| {
        surface_mount.call(event.clone());
        register(mounted_html_element(&event));
    });
    (on_wrapper, on_content)
}

/// Fires `on_open` once on each rising edge of `open()` once `content_el()` is mounted.
pub(crate) fn use_menu_open_focus(
    open: Memo<bool>,
    content_el: Signal<Option<HtmlElement>>,
    on_open: impl Fn(HtmlElement) + 'static,
) {
    let on_open = use_callback(on_open);
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if !open() {
            auto_focused.set(false);
            return;
        }
        if *auto_focused.peek() {
            return;
        }
        if let Some(el) = content_el() {
            auto_focused.set(true);
            if BROWSER {
                on_open.call(el);
            }
        }
    });
}

pub(crate) fn menu_overlay_layer_config(modal: bool) -> OverlayLayerConfig {
    OverlayLayerConfig {
        modal,
        close_on_escape: true,
        close_on_outside_pointer: true,
        ignore_toast_viewport: true,
    }
}

pub(crate) fn render_menu_group(
    slot: &'static str,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        role: "group",
        "data-slot": slot,
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

pub(crate) fn render_menu_label(
    slot: &'static str,
    inset: bool,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-menu__group",
        "data-slot": slot,
        "data-part": "group",
        "data-inset": inset.then_some("true"),
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

pub(crate) fn render_menu_separator(slot: &'static str, attributes: Vec<Attribute>) -> Element {
    let base = attributes!(div {
        class: "v-menu__sep",
        role: "separator",
        aria_orientation: "horizontal",
        "data-slot": slot,
        "data-part": "separator",
    });
    rsx! {
        div { ..merge(vec![base, attributes]) }
    }
}

pub(crate) fn render_menu_shortcut(
    slot: &'static str,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        "data-slot": slot,
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

pub(crate) fn render_menu_item_indicator(
    slot: &'static str,
    visible: bool,
    data_state: &'static str,
    icon: IconData,
) -> Element {
    rsx! {
        span { class: "v-menu__check", "aria-hidden": "true",
            if visible {
                span {
                    "data-slot": slot,
                    "data-part": "indicator",
                    "data-state": data_state,
                    AnimatedIcon { icon, preset: IconMotion::Validation }
                }
            }
        }
    }
}

/// Renders a standard popper for menus without a custom surface.
pub(crate) fn render_menu_popper_shell(
    dir: &str,
    portal: bool,
    on_wrapper_mount: Callback<MountedEvent>,
    content_attrs: Vec<Attribute>,
    children: Element,
) -> Element {
    render_menu_popper_shell_with_surface(
        dir,
        portal,
        on_wrapper_mount,
        content_attrs,
        false,
        children,
    )
}

/// Keeps the optional panel face outside the scrolling menu viewport.
pub(crate) fn render_menu_popper_shell_with_surface(
    dir: &str,
    portal: bool,
    on_wrapper_mount: Callback<MountedEvent>,
    content_attrs: Vec<Attribute>,
    has_cut_face: bool,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: "{dir}",
            popover: portal.then_some("manual"),
            onmounted: move |event| on_wrapper_mount.call(event),
            div { ..content_attrs,
                {render_surface_face(has_cut_face)}
                ScrollAreaList { {children} }
            }
        }
    }
}

pub(crate) fn render_slot_div(
    r#as: Option<AsChild>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! {
            div { ..attributes, {children} }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabling_hides_the_popup_and_blocks_pending_changes_before_rerender() {
        let mut dom = VirtualDom::new(|| {
            let disabled = use_signal(|| false);
            let mut calls = use_signal(Vec::new);
            let change = use_callback(move |next| calls.write().push(next));
            let (visible, set) = use_menu_open(
                crate::Controlled::Value(true),
                false,
                change,
                disabled.into(),
            );
            provide_context((disabled, visible, set, calls));
            rsx! {}
        });
        dom.rebuild_in_place();
        type Controls = (Signal<bool>, Memo<bool>, Callback<bool>, Signal<Vec<bool>>);
        let (mut disabled, visible, set, calls) =
            dom.in_scope(ScopeId::APP, consume_context::<Controls>);
        dom.in_runtime(|| {
            assert!(visible());
            disabled.set(true);
            assert!(!visible());
            set.call(true);
            set.call(false);
            assert!(calls.peek().is_empty());
            disabled.set(false);
            set.call(false);
            assert_eq!(&*calls.peek(), &[false]);
        });
    }

    #[test]
    fn roving_index_respects_bounds_and_looping() {
        assert_eq!(roving_index(None, 3, MenuNavKey::Down, false), Some(0));
        assert_eq!(roving_index(None, 3, MenuNavKey::Up, false), Some(2));
        assert_eq!(roving_index(Some(2), 3, MenuNavKey::Down, false), Some(2));
        assert_eq!(roving_index(Some(2), 3, MenuNavKey::Down, true), Some(0));
        assert_eq!(roving_index(Some(0), 3, MenuNavKey::Up, false), Some(0));
        assert_eq!(roving_index(Some(0), 3, MenuNavKey::Up, true), Some(2));
        assert_eq!(roving_index(Some(1), 3, MenuNavKey::Home, false), Some(0));
        assert_eq!(roving_index(Some(1), 3, MenuNavKey::End, false), Some(2));
        assert_eq!(roving_index(None, 0, MenuNavKey::Down, true), None);
    }

    #[test]
    fn next_enabled_index_skips_disabled_and_respects_loop() {
        let mask = [true, false, true, false];
        assert_eq!(next_enabled_index(Some(0), &mask, 1, false), Some(2));
        assert_eq!(next_enabled_index(Some(2), &mask, 1, false), None);
        assert_eq!(next_enabled_index(Some(2), &mask, 1, true), Some(0));
        assert_eq!(next_enabled_index(Some(0), &mask, -1, true), Some(2));
    }

    #[test]
    fn scroll_top_for_item_handles_visibility_bounds_and_clamping() {
        // Non-scrollable viewport.
        assert_eq!(
            scroll_top_for_item(0.0, 121.0, 121.0, (100.0, 140.0), (88.0, 209.0), 1.0),
            None
        );
        // Already fully visible.
        assert_eq!(
            scroll_top_for_item(0.0, 204.0, 121.0, (100.0, 140.0), (88.0, 209.0), 1.0),
            None
        );
        // Below the viewport (the reproduced 390x220 drop-down case).
        assert_eq!(
            scroll_top_for_item(0.0, 204.0, 121.0, (234.0, 280.0), (88.0, 209.0), 1.0),
            Some(71)
        );
        // Above the viewport.
        assert_eq!(
            scroll_top_for_item(100.0, 500.0, 200.0, (40.0, 70.0), (100.0, 300.0), 1.0),
            Some(40)
        );
        // Taller than the viewport aligns its top to the viewport top.
        assert_eq!(
            scroll_top_for_item(10.0, 500.0, 100.0, (80.0, 280.0), (50.0, 150.0), 1.0),
            Some(40)
        );
        // Clamped to the top and bottom limits.
        assert_eq!(
            scroll_top_for_item(20.0, 204.0, 121.0, (10.0, 40.0), (88.0, 209.0), 1.0),
            Some(0)
        );
        assert_eq!(
            scroll_top_for_item(0.0, 204.0, 121.0, (500.0, 540.0), (88.0, 209.0), 1.0),
            Some(83)
        );
        // Target rounds to the current scroll position.
        assert_eq!(
            scroll_top_for_item(0.0, 204.0, 121.0, (100.0, 209.2), (88.0, 209.0), 1.0),
            None
        );
    }

    #[test]
    fn scroll_top_for_item_unscales_before_rounding_in_both_directions() {
        for scale in [0.94, 0.96, 1.0] {
            let viewport = (50.0, 50.0 + 200.0 * scale);
            let below = (viewport.1 + 80.0 * scale, viewport.1 + 120.0 * scale);
            assert_eq!(
                scroll_top_for_item(0.0, 320.0, 200.0, below, viewport, scale),
                Some(120)
            );
            let above = (viewport.0 - 60.0 * scale, viewport.0 - 20.0 * scale);
            assert_eq!(
                scroll_top_for_item(90.0, 320.0, 200.0, above, viewport, scale),
                Some(30)
            );
        }
        let rounded =
            |bottom| scroll_top_for_item(5.0, 300.0, 100.0, (60.0, bottom), (0.0, 94.0), 0.94);
        assert_eq!(rounded(94.46), None);
        assert_eq!(rounded(94.48), Some(6));
    }

    #[test]
    fn scroll_top_for_item_falls_back_to_layout_pixels_for_invalid_scale() {
        for scale in [0.0, -1.0, 1e-12, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                scroll_top_for_item(10.0, 300.0, 100.0, (80.0, 112.0), (0.0, 100.0), scale),
                Some(22)
            );
        }
    }

    #[test]
    fn scroll_top_for_item_rejects_non_finite_inputs() {
        assert_eq!(
            scroll_top_for_item(f64::NAN, 204.0, 121.0, (234.0, 280.0), (88.0, 209.0), 1.0),
            None
        );
        assert_eq!(
            scroll_top_for_item(
                0.0,
                f64::INFINITY,
                121.0,
                (234.0, 280.0),
                (88.0, 209.0),
                1.0
            ),
            None
        );
        assert_eq!(
            scroll_top_for_item(0.0, 204.0, f64::NAN, (234.0, 280.0), (88.0, 209.0), 1.0),
            None
        );
        assert_eq!(
            scroll_top_for_item(0.0, 204.0, 121.0, (f64::NAN, 280.0), (88.0, 209.0), 1.0),
            None
        );
        assert_eq!(
            scroll_top_for_item(
                0.0,
                204.0,
                121.0,
                (234.0, f64::INFINITY),
                (88.0, 209.0),
                1.0
            ),
            None
        );
        assert_eq!(
            scroll_top_for_item(0.0, 204.0, 121.0, (234.0, 280.0), (f64::NAN, 209.0), 1.0),
            None
        );
        assert_eq!(
            scroll_top_for_item(
                0.0,
                204.0,
                121.0,
                (234.0, 280.0),
                (88.0, f64::NEG_INFINITY),
                1.0
            ),
            None
        );
    }

    #[test]
    fn typeahead_supports_radix_context_and_menubar_modes() {
        let labels = ["Apple", "Apricot", "Banana"];
        assert_eq!(
            typeahead_match(&labels, None, "z", Some(0), TypeaheadOptions::RADIX),
            None
        );
        assert_eq!(
            typeahead_match(&labels, None, "a", Some(0), TypeaheadOptions::RADIX),
            Some(1)
        );
        assert_eq!(
            typeahead_match(&labels, None, "aa", Some(0), TypeaheadOptions::RADIX),
            Some(1)
        );
        assert_eq!(
            typeahead_match(&labels, None, "ap", Some(0), TypeaheadOptions::RADIX),
            Some(0)
        );
        assert_eq!(
            typeahead_match(&labels, None, "b", Some(2), TypeaheadOptions::CONTEXT_MENU),
            None
        );
        let mask = [true, false, true];
        assert_eq!(
            typeahead_match(
                &labels,
                Some(&mask),
                "a",
                Some(0),
                TypeaheadOptions::MENUBAR
            ),
            Some(0)
        );
    }

    #[test]
    fn trigger_gesture_mouse_open_swallowed_click_escape_then_touch_opens_once() {
        let mut state = TriggerGestureState::default();
        let mut open = false;

        assert_eq!(
            state.on_pointer_down("mouse", true, false, false, open),
            Some(true)
        );
        open = true;
        assert!(open);
        assert!(state.handled_pointer_down);

        state.handled_pointer_down = false;
        open = false;
        assert!(!state.handled_pointer_down);

        assert_eq!(
            state.on_pointer_down("touch", true, false, false, open),
            None
        );
        assert!(!state.handled_pointer_down);
        assert_eq!(state.on_click(false, open), Some(true));
        open = true;
        assert!(open);
        assert!(!state.handled_pointer_down);
    }

    #[test]
    fn trigger_gesture_mouse_open_swallowed_click_escape_then_programmatic_click_opens() {
        let mut state = TriggerGestureState::default();
        let mut open = false;

        assert_eq!(
            state.on_pointer_down("mouse", true, false, false, open),
            Some(true)
        );
        open = true;
        assert!(open);
        state.handled_pointer_down = false;
        open = false;

        assert_eq!(state.on_click(false, open), Some(true));
        open = true;
        assert!(open);
        assert!(!state.handled_pointer_down);
    }

    #[test]
    fn trigger_gesture_mouse_close_trailing_click_does_not_reopen() {
        let mut state = TriggerGestureState::default();
        let mut open = true;

        assert_eq!(
            state.on_pointer_down("mouse", true, false, false, open),
            Some(false)
        );
        open = false;
        assert!(state.handled_pointer_down);

        assert_eq!(state.on_click(false, open), None);
        assert!(!open);
        assert!(!state.handled_pointer_down);
    }

    #[test]
    fn trigger_gesture_touch_pointerdown_then_click_opens_once() {
        let mut state = TriggerGestureState::default();
        let mut open = false;

        assert_eq!(
            state.on_pointer_down("touch", true, false, false, open),
            None
        );
        assert!(!state.handled_pointer_down);
        assert_eq!(state.on_click(false, open), Some(true));
        open = true;
        assert_eq!(state.on_click(false, open), Some(false));
        open = false;
        assert!(!open);
        assert!(!state.handled_pointer_down);
    }
}
