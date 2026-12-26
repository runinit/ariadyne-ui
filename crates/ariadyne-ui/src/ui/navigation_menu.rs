//! Organizes destination links and optional expandable navigation panels.
//!
//! Exports [`NavigationMenu`], [`NavigationMenuContent`], [`NavigationMenuCount`],
//! [`NavigationMenuGroup`], [`NavigationMenuIndicator`], [`NavigationMenuItem`],
//! [`NavigationMenuLabel`], [`NavigationMenuLink`], [`NavigationMenuList`],
//! [`NavigationMenuTrigger`], and [`NavigationMenuViewport`], plus [`NavigationMenuAppearance`],
//! [`NavigationMenuDir`], and [`NavigationMenuOrientation`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly rather than
//! wrapping `dioxus_primitives::navbar::Navbar` so the DOM, `data-*` attributes, hover delays,
//! directional `data-motion`, focus proxy, indicator track, and viewport measurement match
//! Radix `@radix-ui/react-navigation-menu` and upstream `navigation-menu.css`.
//!
//! Notes on React-to-Dioxus adaptations:
//! - Upstream's `itemText` helper cannot inspect opaque Dioxus [`Element`] children; pass
//!   `adornment_id` on [`NavigationMenuLink`] / [`NavigationMenuTrigger`] when items need distinct
//!   deterministic adornment identities (links fall back to `href`, triggers fall back to the
//!   item's `value`).
//! - Pass `r#as: Some(callback)` (receiving [`Slot`]) instead of `asChild`, and `has_visual: true`
//!   when supplying a custom leading visual inside `children` so the default adornment is skipped.
//! - Upstream's `NavigationMenuRetainedContent` is folded into the viewport/content lifecycle using
//!   `LiveLane` (`opacity` and `scale`) and `use_flow_appearance` (`Fade`).
//! - `NavigationMenuSub` is omitted because it is not listed in the inventory exports.

use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, FlowAppearanceKind, FlowOptions, MorphCategory, OverlayLayerConfig,
        animation::Transition,
        browser::{
            dom::{self, ElementExt, Listener, Resizes},
            lane::LiveLane,
            timer::{self, Timer},
        },
        choreography::{duration, ease},
        focusable_descendants, restore_focus, use_behaviour, use_choreography, use_flow_appearance,
        use_flow_group, use_morph, use_overlay_layer,
    },
    ui::{
        animated_icon::StateChevron,
        item_adornment::{ItemAdornmentValue, adorn_item},
        scroll_area::ScrollAreaList,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{Element as WebElement, HtmlElement, Node};

const CLOSE_DELAY_MS: f64 = 150.0;
const VISUALLY_HIDDEN_STYLE: &str = "position:absolute;border:0;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;word-wrap:normal";

static NEXT_NAV_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_ITEM_ID: AtomicUsize = AtomicUsize::new(1);

/// Layout orientation of a [`NavigationMenu`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavigationMenuOrientation {
    /// Stacked vertical rail (upstream default).
    #[default]
    Vertical,
    /// Horizontal navigation bar.
    Horizontal,
}

impl NavigationMenuOrientation {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

/// Writing direction controlling arrow navigation and directional `data-motion`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavigationMenuDir {
    /// Left-to-right.
    #[default]
    Ltr,
    /// Right-to-left.
    Rtl,
}

impl NavigationMenuDir {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

/// Visual layout treatment of a [`NavigationMenu`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationMenuAppearance {
    /// Visible grouped destination index.
    Directory,
    /// Featured destination preview beside related links.
    Shelf,
    /// Compact disclosure menu.
    Compact,
}

impl NavigationMenuAppearance {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::Shelf => "shelf",
            Self::Compact => "compact",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FocusStep {
    Next,
    Prev,
    First,
    Last,
}

fn trigger_id(base_id: &str, value: &str) -> String {
    format!("{base_id}-trigger-{value}")
}

fn content_id(base_id: &str, value: &str) -> String {
    format!("{base_id}-content-{value}")
}

fn open_state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn motion_direction(
    items: &[String],
    dir: NavigationMenuDir,
    current: &str,
    previous: &str,
    item_value: &str,
) -> Option<&'static str> {
    let mut ordered: Vec<&str> = items.iter().map(String::as_str).collect();
    if dir == NavigationMenuDir::Rtl {
        ordered.reverse();
    }
    let index = ordered.iter().position(|v| *v == current);
    let prev_index = ordered.iter().position(|v| *v == previous);
    let item_index = ordered.iter().position(|v| *v == item_value);
    if index == prev_index {
        return None;
    }
    let is_selected = item_value == current;
    let was_selected = prev_index.is_some() && prev_index == item_index;
    if is_selected && let (Some(i), Some(p)) = (index, prev_index) {
        return Some(if i > p { "from-end" } else { "from-start" });
    }
    if was_selected && let (Some(i), Some(p)) = (index, prev_index) {
        return Some(if i > p { "to-start" } else { "to-end" });
    }
    None
}

fn should_accept_value_change(next: &str, dismissed: bool) -> (bool, bool) {
    if !next.is_empty() && dismissed {
        return (false, true);
    }
    if next.is_empty() {
        return (true, true);
    }
    (true, dismissed)
}

fn key_dismissed_update(key: &Key) -> Option<bool> {
    match key {
        Key::Escape => Some(true),
        Key::Enter => Some(false),
        Key::Character(c) if c == " " => Some(false),
        _ => None,
    }
}

fn key_dismissed_str(key: &str) -> Option<bool> {
    match key {
        "Escape" => Some(true),
        "Enter" | " " => Some(false),
        _ => None,
    }
}

fn entry_key_matches(
    orientation: NavigationMenuOrientation,
    dir: NavigationMenuDir,
    key: &Key,
) -> bool {
    match (orientation, dir) {
        (NavigationMenuOrientation::Horizontal, _) => *key == Key::ArrowDown,
        (NavigationMenuOrientation::Vertical, NavigationMenuDir::Ltr) => *key == Key::ArrowRight,
        (NavigationMenuOrientation::Vertical, NavigationMenuDir::Rtl) => *key == Key::ArrowLeft,
    }
}

fn focus_group_step(dir: NavigationMenuDir, key: &Key) -> Option<FocusStep> {
    match key {
        Key::Home => Some(FocusStep::First),
        Key::End => Some(FocusStep::Last),
        Key::ArrowDown => Some(FocusStep::Next),
        Key::ArrowUp => Some(FocusStep::Prev),
        Key::ArrowRight => Some(if dir == NavigationMenuDir::Rtl {
            FocusStep::Prev
        } else {
            FocusStep::Next
        }),
        Key::ArrowLeft => Some(if dir == NavigationMenuDir::Rtl {
            FocusStep::Next
        } else {
            FocusStep::Prev
        }),
        _ => None,
    }
}

fn indicator_style(
    orientation: NavigationMenuOrientation,
    offset: i32,
    size: i32,
) -> Vec<(&'static str, String)> {
    match orientation {
        NavigationMenuOrientation::Horizontal => vec![
            ("position", "absolute".to_string()),
            ("left", "0".to_string()),
            ("width", format!("{size}px")),
            ("transform", format!("translateX({offset}px)")),
            (
                "--radix-navigation-menu-indicator-translate-x",
                format!("{offset}px"),
            ),
        ],
        NavigationMenuOrientation::Vertical => vec![
            ("position", "absolute".to_string()),
            ("top", "0".to_string()),
            ("height", format!("{size}px")),
            ("transform", format!("translateY({offset}px)")),
            (
                "--radix-navigation-menu-indicator-translate-y",
                format!("{offset}px"),
            ),
        ],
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

fn is_key_default_prevented(event: &KeyboardEvent) -> bool {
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

fn focus_first_connected(candidates: &[HtmlElement]) -> bool {
    let prev = dom::document().and_then(|d| d.active_element());
    for candidate in candidates {
        if !candidate.is_connected() {
            continue;
        }
        if prev
            .as_ref()
            .is_some_and(|p| p.is_same_node(Some(candidate)))
        {
            return true;
        }
        let _ = candidate.focus();
        let now = dom::document().and_then(|d| d.active_element());
        if now.as_ref() != prev.as_ref() {
            return true;
        }
    }
    false
}

fn focus_group_items(root: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(
        "[data-slot=\"navigation-menu-list\"] [data-slot=\"navigation-menu-trigger\"]:not([disabled]), [data-slot=\"navigation-menu-list\"] [data-slot=\"navigation-menu-link\"]",
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for idx in 0..list.length() {
        if let Some(el) = list.get(idx).and_then(|n| n.dyn_into::<HtmlElement>().ok()) {
            out.push(el);
        }
    }
    out
}

fn move_focus_in_group(current: &HtmlElement, root: &HtmlElement, step: FocusStep) {
    let mut candidates = focus_group_items(root);
    if candidates.is_empty() {
        return;
    }
    match step {
        FocusStep::First => {
            let _ = focus_first_connected(&candidates);
        }
        FocusStep::Last => {
            candidates.reverse();
            let _ = focus_first_connected(&candidates);
        }
        FocusStep::Next => {
            if let Some(idx) = candidates
                .iter()
                .position(|el| el.is_same_node(Some(current)))
            {
                let rest = candidates[idx + 1..].to_vec();
                let _ = focus_first_connected(&rest);
            }
        }
        FocusStep::Prev => {
            candidates.reverse();
            if let Some(idx) = candidates
                .iter()
                .position(|el| el.is_same_node(Some(current)))
            {
                let rest = candidates[idx + 1..].to_vec();
                let _ = focus_first_connected(&rest);
            }
        }
    }
}

fn move_content_entry_focus(content: &HtmlElement, from_end: bool) {
    let mut candidates = focusable_descendants(content);
    if from_end {
        candidates.reverse();
    }
    let _ = focus_first_connected(&candidates);
}

#[derive(Clone, PartialEq)]
struct ViewportContentEntry {
    value: String,
    force_mount: bool,
    attributes: Vec<Attribute>,
    children: Element,
    r#as: Option<AsChild>,
}

#[derive(Clone, PartialEq)]
struct IndicatorConfig {
    force_mount: bool,
    attributes: Vec<Attribute>,
    children: Element,
}

#[derive(Default)]
struct NavTimers {
    open: Option<Timer>,
    close: Option<Timer>,
    skip_delay: Option<Timer>,
}

struct NavCaptureGuard {
    _pointerover: Listener,
    _click: Listener,
    _keydown: Listener,
}

impl Drop for NavCaptureGuard {
    fn drop(&mut self) {}
}

struct TimerGuard(Rc<RefCell<NavTimers>>);

impl Drop for TimerGuard {
    fn drop(&mut self) {
        let mut t = self.0.borrow_mut();
        t.open = None;
        t.close = None;
        t.skip_delay = None;
    }
}

#[derive(Clone, Copy)]
struct NavigationMenuContext {
    base_id: Memo<String>,
    value: Memo<String>,
    previous_value: Signal<String>,
    on_item_select: Callback<String>,
    on_item_dismiss: Callback<()>,
    on_trigger_enter: Callback<String>,
    on_trigger_leave: Callback<()>,
    on_content_enter: Callback<()>,
    on_content_leave: Callback<()>,
    orientation: ReadSignal<NavigationMenuOrientation>,
    dir: ReadSignal<NavigationMenuDir>,
    root_el: Signal<Option<HtmlElement>>,
    has_viewport: Signal<bool>,
    item_order: Signal<Vec<String>>,
    trigger_els: Signal<Vec<(String, HtmlElement)>>,
    content_els: Signal<Vec<(String, HtmlElement)>>,
    proxy_els: Signal<Vec<(String, HtmlElement)>>,
    escape_closed_item: Signal<Option<String>>,
    viewport_entries: Signal<Vec<ViewportContentEntry>>,
    indicator_config: Signal<Option<IndicatorConfig>>,
    indicator_track_el: Signal<Option<HtmlElement>>,
    set_active_viewport_content: Callback<Option<HtmlElement>>,
    active_viewport_content: Signal<Option<HtmlElement>>,
    active_viewport_size: Signal<Option<(i32, i32)>>,
}

#[derive(Clone, Copy)]
struct NavigationItemContext {
    value: Memo<String>,
    was_escape_close: Signal<bool>,
}

/// Root navigation container supporting grouped links, expandable panels, hover delays,
/// directional transitions, and keyboard navigation.
#[component]
pub fn NavigationMenu(
    /// Controlled active item value (`""` when all panels are closed).
    value: ReadSignal<Option<String>>,
    /// Initial active item value when uncontrolled.
    #[props(default)]
    default_value: String,
    /// Called whenever the active item value changes.
    #[props(default)]
    on_value_change: Callback<String>,
    /// Layout orientation (`vertical` by default).
    #[props(default)]
    orientation: ReadSignal<NavigationMenuOrientation>,
    /// Writing direction (`ltr` by default).
    #[props(default)]
    dir: ReadSignal<NavigationMenuDir>,
    /// Visual layout treatment (`directory`, `shelf`, or `compact`).
    #[props(default)]
    appearance: Option<NavigationMenuAppearance>,
    /// Milliseconds to wait before opening a panel on hover.
    #[props(default = 200.0)]
    delay_duration: f64,
    /// Milliseconds after closing during which subsequent hover opens skip `delay_duration`.
    #[props(default = 300.0)]
    skip_delay_duration: f64,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base_id = use_hook(|| {
        let id = NEXT_NAV_ID.fetch_add(1, Ordering::Relaxed);
        format!("cojeev-nav-{id}")
    });
    let base_id = use_memo(move || base_id.clone());

    let mut dismissed = use_hook(|| CopyValue::new(false));
    let mut is_open_delayed = use_hook(|| CopyValue::new(true));
    let timers = use_hook(|| Rc::new(RefCell::new(NavTimers::default())));
    let _timer_guard = use_hook({
        let timers = timers.clone();
        move || CopyValue::new(Rc::new(TimerGuard(timers)))
    });

    let timers_for_change = timers.clone();
    let wrapped_on_change = use_callback(move |next: String| {
        let (accept, next_dismissed) = should_accept_value_change(&next, *dismissed.peek());
        dismissed.set(next_dismissed);
        if !accept {
            return;
        }
        let is_open = !next.is_empty();
        if BROWSER {
            let mut t = timers_for_change.borrow_mut();
            t.skip_delay = None;
            if is_open {
                if skip_delay_duration > 0.0 {
                    is_open_delayed.set(false);
                }
            } else if skip_delay_duration > 0.0 {
                let mut delayed_flag = is_open_delayed;
                t.skip_delay = Some(timer::after(skip_delay_duration, move || {
                    delayed_flag.set(true);
                }));
            }
        }
        on_value_change.call(next);
    });

    let (raw_value, set_value) = use_controlled(value, default_value, wrapped_on_change);
    let mut previous_value = use_signal(|| raw_value.peek().clone());
    let mut tracked_current = use_hook(|| CopyValue::new(raw_value.peek().clone()));
    let mut last_open_trigger = use_signal(|| None::<HtmlElement>);
    let trigger_els = use_signal(Vec::<(String, HtmlElement)>::new);
    let content_els = use_signal(Vec::<(String, HtmlElement)>::new);
    let proxy_els = use_signal(Vec::<(String, HtmlElement)>::new);
    let item_order = use_signal(Vec::<String>::new);
    let mut escape_closed_item = use_signal(|| None::<String>);
    let mut root_el = use_signal(|| None::<HtmlElement>);
    let has_viewport = use_signal(|| false);
    let viewport_entries = use_signal(Vec::<ViewportContentEntry>::new);
    let indicator_config = use_signal(|| None::<IndicatorConfig>);
    let indicator_track_el = use_signal(|| None::<HtmlElement>);
    let mut active_viewport_content = use_signal(|| None::<HtmlElement>);
    let active_viewport_size = use_signal(|| None::<(i32, i32)>);

    use_effect(move || {
        let cur = raw_value();
        let prev = tracked_current.peek().clone();
        if cur != prev {
            previous_value.set(prev);
            tracked_current.set(cur.clone());
        }
        if !cur.is_empty()
            && let Some((_, el)) = trigger_els.peek().iter().find(|(k, _)| k == &cur)
        {
            last_open_trigger.set(Some(el.clone()));
        }
    });

    let apply_value = use_callback(move |next: String| {
        let (accept, next_dismissed) = should_accept_value_change(&next, *dismissed.peek());
        dismissed.set(next_dismissed);
        if accept {
            set_value.call(next);
        }
    });

    let set_dismissed = use_callback(move |flag: bool| {
        dismissed.set(flag);
    });

    let close_now = use_callback(move |()| {
        dismissed.set(true);
        set_value.call(String::new());
    });

    let start_close_timer = use_callback({
        let timers = timers.clone();
        move |()| {
            if !BROWSER {
                return;
            }
            let mut t = timers.borrow_mut();
            t.close = Some(timer::after(CLOSE_DELAY_MS, move || {
                close_now.call(());
            }));
        }
    });

    let open_now = use_callback({
        let timers = timers.clone();
        move |item_value: String| {
            timers.borrow_mut().close = None;
            apply_value.call(item_value);
        }
    });

    let on_trigger_enter = use_callback({
        let timers = timers.clone();
        move |item_value: String| {
            if !BROWSER {
                return;
            }
            timers.borrow_mut().open = None;
            if !*is_open_delayed.peek() {
                open_now.call(item_value);
                return;
            }
            if *raw_value.peek() == item_value {
                timers.borrow_mut().close = None;
            } else {
                let timers_inner = timers.clone();
                timers.borrow_mut().open = Some(timer::after(delay_duration, move || {
                    timers_inner.borrow_mut().close = None;
                    apply_value.call(item_value);
                }));
            }
        }
    });

    let on_trigger_leave = use_callback({
        let timers = timers.clone();
        move |()| {
            if !BROWSER {
                return;
            }
            timers.borrow_mut().open = None;
            start_close_timer.call(());
        }
    });

    let on_content_enter = use_callback({
        let timers = timers.clone();
        move |()| {
            timers.borrow_mut().close = None;
        }
    });

    let on_content_leave = use_callback(move |()| {
        start_close_timer.call(());
    });

    let on_item_select = use_callback({
        let timers = timers.clone();
        move |item_value: String| {
            timers.borrow_mut().open = None;
            timers.borrow_mut().close = None;
            dismissed.set(false);
            let cur = raw_value.peek().clone();
            let next = if cur == item_value {
                dismissed.set(true);
                String::new()
            } else {
                item_value
            };
            set_value.call(next);
        }
    });

    let on_item_dismiss = use_callback({
        let timers = timers.clone();
        move |()| {
            timers.borrow_mut().open = None;
            timers.borrow_mut().close = None;
            dismissed.set(true);
            set_value.call(String::new());
        }
    });

    let set_active_viewport_content = use_callback(move |node: Option<HtmlElement>| {
        active_viewport_content.set(node);
    });

    use_context_provider(|| NavigationMenuContext {
        base_id,
        value: raw_value,
        previous_value,
        on_item_select,
        on_item_dismiss,
        on_trigger_enter,
        on_trigger_leave,
        on_content_enter,
        on_content_leave,
        orientation,
        dir,
        root_el,
        has_viewport,
        item_order,
        trigger_els,
        content_els,
        proxy_els,
        escape_closed_item,
        viewport_entries,
        indicator_config,
        indicator_track_el,
        set_active_viewport_content,
        active_viewport_content,
        active_viewport_size,
    });

    let open_signal = use_memo(move || !raw_value().is_empty());
    let on_escape = use_callback(move |()| {
        let cur = raw_value.peek().clone();
        if !cur.is_empty() {
            escape_closed_item.set(Some(cur.clone()));
        }
        on_item_dismiss.call(());
        if let Some(trigger) = last_open_trigger.peek().as_ref() {
            restore_focus(trigger);
        }
    });
    let on_outside_pointer = use_callback(move |_is_right_click: bool| {
        on_item_dismiss.call(());
    });
    use_overlay_layer(
        open_signal.into(),
        root_el.into(),
        None,
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let flow_mount = use_flow_group(FlowOptions {
        kind: None,
        items: Some(".v-nav__item"),
        active: Some(r#"[aria-current="page"]"#),
    });

    let capture_mount = use_behaviour(move |el: HtmlElement| {
        if !BROWSER {
            return None;
        }
        let target: web_sys::EventTarget = el.into();
        let on_pointerover = dom::capture(
            &target,
            "pointerover",
            move |event: web_sys::PointerEvent| {
                if event.default_prevented() {
                    return;
                }
                let trigger = event
                    .target()
                    .and_then(|t| t.dyn_into::<WebElement>().ok())
                    .and_then(|el| el.within(r#"[data-slot="navigation-menu-trigger"]"#));
                let Some(trigger) = trigger else {
                    return;
                };
                let from_inside = event
                    .related_target()
                    .and_then(|rt| rt.dyn_into::<Node>().ok())
                    .is_some_and(|node| trigger.contains(Some(&node)));
                if !from_inside {
                    set_dismissed.call(false);
                }
            },
        );
        let on_click = dom::capture(&target, "click", move |event: web_sys::MouseEvent| {
            if !event.default_prevented() {
                set_dismissed.call(false);
            }
        });
        let on_keydown = dom::capture(&target, "keydown", move |event: web_sys::KeyboardEvent| {
            if !event.default_prevented()
                && let Some(flag) = key_dismissed_str(&event.key())
            {
                set_dismissed.call(flag);
            }
        });
        Some(NavCaptureGuard {
            _pointerover: on_pointerover,
            _click: on_click,
            _keydown: on_keydown,
        })
    });

    let onmounted = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        root_el.set(el);
        flow_mount.call(event.clone());
        capture_mount.call(event);
    });

    let has_aria_label = attributes
        .iter()
        .any(|a| a.name == "aria-label" || a.name == "aria-labelledby");
    let mut base = attributes!(nav {
        class: "v-nav",
        dir: dir().as_str(),
        "data-orientation": orientation().as_str(),
        "data-slot": "navigation-menu",
        "data-appearance": appearance.map(NavigationMenuAppearance::as_str),
        "data-part": "root",
        onmounted: onmounted,
        onkeydown: move |event: Event<KeyboardData>| {
            if !is_key_default_prevented(&event)
                && let Some(flag) = key_dismissed_update(&event.data().key())
            {
                set_dismissed.call(flag);
            }
        },
    });
    if !has_aria_label {
        base.push(Attribute::new("aria-label", "Main", None, false));
    }

    rsx! {
        nav { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Ordered list of navigation items, wrapped in the relative positioning track used by
/// [`NavigationMenuIndicator`].
#[component]
pub fn NavigationMenuList(
    #[props(extends = GlobalAttributes, extends = ul)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<NavigationMenuContext>();
    let indicator = (ctx.indicator_config)();

    let on_track_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.indicator_track_el.set(el);
    });

    let base = attributes!(ul {
        dir: (ctx.dir)().as_str(),
        "data-slot": "navigation-menu-list",
        "data-orientation": (ctx.orientation)().as_str(),
    });

    rsx! {
        div {
            style: "position: relative;",
            onmounted: on_track_mount,
            ul { ..merge(vec![base, attributes]),
                {children}
            }
            if let Some(cfg) = indicator {
                NavigationMenuIndicatorImpl { cfg }
            }
        }
    }
}

/// Individual item wrapper linking a [`NavigationMenuTrigger`] with its [`NavigationMenuContent`].
#[component]
pub fn NavigationMenuItem(
    /// Unique value identifying this item inside the menu.
    #[props(default)]
    value: Option<String>,
    #[props(extends = GlobalAttributes, extends = li)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<NavigationMenuContext>();
    let auto_id = use_hook(|| {
        let id = NEXT_ITEM_ID.fetch_add(1, Ordering::Relaxed);
        format!("nav-item-{id}")
    });
    let item_value = use_memo(move || {
        value
            .as_deref()
            .filter(|v| !v.is_empty())
            .unwrap_or(&auto_id)
            .to_string()
    });
    let was_escape_close = use_signal(|| false);

    use_effect(move || {
        let v = item_value();
        if !ctx.item_order.peek().contains(&v) {
            ctx.item_order.write().push(v);
        }
    });
    use_drop(move || {
        let v = item_value.peek().clone();
        let _ = ctx
            .item_order
            .try_write()
            .map(|mut order| order.retain(|item| item != &v));
    });

    use_context_provider(|| NavigationItemContext {
        value: item_value,
        was_escape_close,
    });

    let base = attributes!(li {
        "data-slot": "navigation-menu-item",
    });

    rsx! {
        li { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Destination link inside a [`NavigationMenu`].
#[component]
pub fn NavigationMenuLink(
    /// Destination URL.
    #[props(default)]
    href: Option<String>,
    /// Marks this link as the current page (`aria-current="page"`, `data-active=""`).
    #[props(default)]
    active: bool,
    /// Optional adornment override (`None` = auto adornment unless `has_visual` is `true`).
    #[props(default)]
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for the automatic adornment.
    #[props(default)]
    adornment_id: Option<String>,
    /// Set to `true` when `children` already includes a leading visual icon.
    #[props(default)]
    has_visual: bool,
    /// Fired when the link is selected.
    #[props(default)]
    on_select: Callback<()>,
    /// Fired when the link is clicked.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let morph_mount = use_morph(MorphCategory::Nav);
    let mut link_el = use_signal(|| None::<HtmlElement>);

    let identity = adornment_id
        .as_deref()
        .or(href.as_deref())
        .unwrap_or("")
        .to_string();
    let content = adorn_item(children, adornment, &identity, has_visual, None);

    let onmounted = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        link_el.set(el);
        morph_mount.call(event);
    });

    let mut base = attributes!(a {
        class: "v-nav__item",
        "data-slot": "navigation-menu-link",
        "data-part": "item",
        "data-radix-collection-item": "",
        "data-active": active.then_some(""),
        "aria-current": active.then_some("page"),
        onmounted: onmounted,
        onclick: move |event: Event<MouseData>| {
            if let Some(handler) = onclick.as_ref() {
                handler.call(event.clone());
            }
            on_select.call(());
            if !event.data().modifiers().meta() && !is_mouse_default_prevented(&event) {
                ctx.on_item_dismiss.call(());
            }
        },
        onkeydown: move |event: Event<KeyboardData>| {
            if let Some(step) = focus_group_step((ctx.dir)(), &event.data().key())
                && let (Some(current), Some(root)) = (link_el.peek().as_ref(), ctx.root_el.peek().as_ref())
            {
                event.prevent_default();
                move_focus_in_group(current, root, step);
            }
        },
    });
    if let Some(href) = href {
        base.push(Attribute::new("href", href, None, false));
    }
    let merged = merge(vec![base, attributes]);

    if let Some(render) = r#as {
        return render.call(Slot {
            attributes: merged,
            children: content,
        });
    }

    rsx! {
        a { ..merged,
            {content}
        }
    }
}

/// Visual section heading inside a [`NavigationMenu`].
#[component]
pub fn NavigationMenuGroup(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-nav__group",
        "data-slot": "navigation-menu-group",
        "data-part": "group",
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Compact badge showing an item count inside a [`NavigationMenu`].
#[component]
pub fn NavigationMenuCount(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph_mount = use_morph(MorphCategory::Pills);
    let base = attributes!(span {
        class: "v-nav__count",
        "data-slot": "navigation-menu-count",
        "data-part": "indicator",
        onmounted: morph_mount,
    });
    rsx! {
        span { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Flex-growing text label inside a navigation item.
#[component]
pub fn NavigationMenuLabel(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-nav__label",
        "data-slot": "navigation-menu-label",
    });
    rsx! {
        span { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Button that expands or collapses the panel for its parent [`NavigationMenuItem`].
#[component]
pub fn NavigationMenuTrigger(
    /// Disables pointer and keyboard activation.
    #[props(default)]
    disabled: bool,
    /// Optional adornment override (`None` = auto adornment unless `has_visual` is `true`).
    #[props(default)]
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for the automatic adornment.
    #[props(default)]
    adornment_id: Option<String>,
    /// Set to `true` when `children` already includes a leading visual icon.
    #[props(default)]
    has_visual: bool,
    /// Displays the trailing disclosure chevron (`true` by default).
    #[props(default = true)]
    chevron: bool,
    /// Fired when the trigger is clicked.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Fired on pointer move.
    #[props(default)]
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Fired on pointer leave.
    #[props(default)]
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Fired on key down.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<NavigationMenuContext>();
    let mut item_ctx = use_context::<NavigationItemContext>();
    let mut trigger_el = use_signal(|| None::<HtmlElement>);
    let mut was_click_close = use_hook(|| CopyValue::new(false));
    let mut has_pointer_move_opened = use_hook(|| CopyValue::new(false));

    let item_value = item_ctx.value;
    let is_open = use_memo(move || (ctx.value)() == item_value());
    let base_id = ctx.base_id;
    let trig_id = use_memo(move || trigger_id(&base_id(), &item_value()));
    let cont_id = use_memo(move || content_id(&base_id(), &item_value()));

    use_effect(move || {
        let closed = (ctx.escape_closed_item)();
        if closed.as_deref() == Some(item_value().as_str()) {
            item_ctx.was_escape_close.set(true);
            ctx.escape_closed_item.set(None);
        }
    });

    use_drop(move || {
        let v = item_value.peek().clone();
        let _ = ctx
            .trigger_els
            .try_write()
            .map(|mut list| list.retain(|(k, _)| k != &v));
        let _ = ctx
            .proxy_els
            .try_write()
            .map(|mut list| list.retain(|(k, _)| k != &v));
    });

    let identity = adornment_id
        .as_deref()
        .unwrap_or(&item_value.peek())
        .to_string();
    let trailing = chevron.then(|| {
        let open_val = is_open();
        rsx! { StateChevron { open: Some(open_val) } }
    });
    let content = adorn_item(children, adornment, &identity, has_visual, trailing);

    let onmounted = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        trigger_el.set(el.clone());
        let v = item_value.peek().clone();
        let mut list = ctx.trigger_els.write();
        list.retain(|(k, _)| k != &v);
        if let Some(el) = el {
            list.push((v, el));
        }
    });

    let on_proxy_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        let v = item_value.peek().clone();
        let mut list = ctx.proxy_els.write();
        list.retain(|(k, _)| k != &v);
        if let Some(el) = el {
            list.push((v, el));
        }
    });

    let open = is_open();
    let has_vp = (ctx.has_viewport)();

    let base = attributes!(button {
        id: trig_id(),
        class: "v-nav__item",
        r#type: "button",
        disabled: disabled,
        "data-slot": "navigation-menu-trigger",
        "data-part": "trigger",
        "data-radix-collection-item": "",
        "data-disabled": disabled.then_some("true"),
        "data-state": open_state_str(open),
        "aria-expanded": if open { "true" } else { "false" },
        "aria-controls": open.then_some(cont_id()),
        onmounted: onmounted,
        onpointerenter: move |_| {
            was_click_close.set(false);
            item_ctx.was_escape_close.set(false);
        },
        onpointermove: move |event: Event<PointerData>| {
            if let Some(handler) = onpointermove.as_ref() {
                handler.call(event.clone());
            }
            if event.data().pointer_type() != "mouse"
                || disabled
                || *was_click_close.peek()
                || *item_ctx.was_escape_close.peek()
                || *has_pointer_move_opened.peek()
            {
                return;
            }
            ctx.on_trigger_enter.call(item_value.peek().clone());
            has_pointer_move_opened.set(true);
        },
        onpointerleave: move |event: Event<PointerData>| {
            if let Some(handler) = onpointerleave.as_ref() {
                handler.call(event.clone());
            }
            if event.data().pointer_type() != "mouse" || disabled {
                return;
            }
            ctx.on_trigger_leave.call(());
            has_pointer_move_opened.set(false);
        },
        onclick: move |event: Event<MouseData>| {
            if let Some(handler) = onclick.as_ref() {
                handler.call(event.clone());
            }
            if disabled {
                return;
            }
            let was_open = *is_open.peek();
            ctx.on_item_select.call(item_value.peek().clone());
            was_click_close.set(was_open);
        },
        onkeydown: move |event: Event<KeyboardData>| {
            if let Some(handler) = onkeydown.as_ref() {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) {
                return;
            }
            let key = event.data().key();
            if *is_open.peek() && entry_key_matches((ctx.orientation)(), (ctx.dir)(), &key) {
                let v = item_value.peek().clone();
                if let Some((_, content_node)) = ctx.content_els.peek().iter().find(|(k, _)| k == &v) {
                    event.prevent_default();
                    move_content_entry_focus(content_node, false);
                    return;
                }
            }
            if let Some(step) = focus_group_step((ctx.dir)(), &key)
                && let (Some(current), Some(root)) =
                    (trigger_el.peek().as_ref(), ctx.root_el.peek().as_ref())
            {
                event.prevent_default();
                move_focus_in_group(current, root, step);
            }
        },
    });
    let merged = merge(vec![base, attributes]);

    let trigger_node = if let Some(render) = r#as {
        render.call(Slot {
            attributes: merged,
            children: content,
        })
    } else {
        rsx! {
            button { ..merged,
                {content}
            }
        }
    };

    rsx! {
        {trigger_node}
        if open {
            span {
                "aria-hidden": "true",
                tabindex: "0",
                style: VISUALLY_HIDDEN_STYLE,
                onmounted: on_proxy_mount,
                onfocus: move |event: Event<FocusData>| {
                    if !BROWSER {
                        return;
                    }
                    let v = item_value.peek().clone();
                    let Some((_, content_node)) =
                        ctx.content_els.peek().iter().find(|(k, _)| k == &v).cloned()
                    else {
                        return;
                    };
                    let prev_focused = event
                        .data()
                        .downcast::<web_sys::FocusEvent>()
                        .and_then(|fe| fe.related_target())
                        .and_then(|rt| rt.dyn_into::<Node>().ok());
                    let from_trigger = prev_focused.as_ref().is_some_and(|node| {
                        trigger_el
                            .peek()
                            .as_ref()
                            .is_some_and(|trig| trig.is_same_node(Some(node)))
                    });
                    let from_content = prev_focused
                        .as_ref()
                        .is_some_and(|node| content_node.contains(Some(node)));
                    if from_trigger || !from_content {
                        move_content_entry_focus(&content_node, !from_trigger);
                    }
                },
            }
            if has_vp {
                span { "aria-owns": cont_id() }
            }
        }
    }
}

/// Expandable panel content associated with a [`NavigationMenuItem`].
#[component]
pub fn NavigationMenuContent(
    /// Keeps the panel mounted in the DOM when closed.
    #[props(default)]
    force_mount: bool,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<NavigationMenuContext>();
    let item_ctx = use_context::<NavigationItemContext>();
    let item_value = item_ctx.value;
    let is_open = use_memo(move || (ctx.value)() == item_value());
    let has_vp = (ctx.has_viewport)();

    let wrapped_children = rsx! {
        ScrollAreaList {
            {children}
        }
    };

    use_effect(use_reactive(
        (&wrapped_children, &attributes, &force_mount, &r#as),
        move |(wrapped_children, attributes, force_mount, r#as)| {
            let v = item_value.peek().clone();
            let entry = ViewportContentEntry {
                value: v.clone(),
                force_mount,
                attributes,
                children: wrapped_children,
                r#as,
            };
            let mut list = ctx.viewport_entries.write();
            if let Some(existing) = list.iter_mut().find(|e| e.value == v) {
                if *existing != entry {
                    *existing = entry;
                }
            } else {
                list.push(entry);
            }
        },
    ));

    use_drop(move || {
        let v = item_value.peek().clone();
        let _ = ctx
            .viewport_entries
            .try_write()
            .map(|mut list| list.retain(|e| e.value != v));
    });

    let mut mounted = use_signal(|| *is_open.peek());
    let timing = use_choreography();
    use_effect(move || {
        if has_vp || force_mount {
            return;
        }
        if is_open() {
            mounted.set(true);
        } else if timing().quiet {
            mounted.set(false);
        }
    });
    let on_exit_done = use_callback(move |_val: String| {
        if !*is_open.peek() {
            mounted.set(false);
        }
    });

    if has_vp {
        return rsx! {};
    }

    if force_mount {
        return rsx! {
            NavigationMenuContentImpl {
                value: item_value(),
                present: is_open(),
                is_active_viewport_item: false,
                force_mount: true,
                r#as,
                attributes,
                {wrapped_children}
            }
        };
    }

    rsx! {
        if is_open() || mounted() {
            NavigationMenuContentImpl {
                value: item_value(),
                present: is_open(),
                is_active_viewport_item: false,
                force_mount: false,
                on_exit_done: Some(on_exit_done),
                r#as,
                attributes,
                {wrapped_children}
            }
        }
    }
}

#[component]
fn NavigationMenuContentImpl(
    value: String,
    present: bool,
    is_active_viewport_item: bool,
    force_mount: bool,
    #[props(default)] on_exit_done: Option<Callback<String>>,
    r#as: Option<AsChild>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<NavigationMenuContext>();
    let timing = use_choreography();
    let mut host_el = use_signal(|| None::<HtmlElement>);
    let mut prev_motion = use_hook(|| CopyValue::new(None::<&'static str>));
    let mut lane = use_hook(|| CopyValue::new(None::<Rc<LiveLane>>));

    let cur_val = (ctx.value)();
    let prev_val = (ctx.previous_value)();
    let order = (ctx.item_order)();
    let dir = (ctx.dir)();
    let orientation = (ctx.orientation)();
    let motion_attr = {
        let is_selected = value == cur_val;
        let was_selected = value == prev_val;
        if is_selected || was_selected {
            let next = motion_direction(&order, dir, &cur_val, &prev_val, &value);
            prev_motion.set(next);
            next
        } else {
            *prev_motion.peek()
        }
    };

    let trig_id = trigger_id(&(ctx.base_id)(), &value);
    let cont_id = content_id(&(ctx.base_id)(), &value);

    let value_for_effect = value.clone();
    use_effect(use_reactive((&present,), move |(present,)| {
        if !BROWSER {
            return;
        }
        let Some(el) = host_el() else {
            return;
        };
        let t = timing();
        if force_mount {
            return;
        }
        let initial = el
            .style()
            .get_property_value("opacity")
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(if present { 0.0 } else { 1.0 });
        let existing = lane.peek().clone();
        let driver = match existing {
            Some(existing) => existing,
            None => {
                let target_el = el.clone();
                let created = Rc::new(LiveLane::new(initial, move |v| {
                    let style = target_el.style();
                    let _ = style.set_property("opacity", &format!("{}", v.clamp(0.0, 1.0)));
                    let _ = style.set_property("scale", &format!("{}", 0.975 + 0.025 * v));
                }));
                lane.set(Some(created.clone()));
                created
            }
        };
        driver.jump(driver.get());
        let done_value = value_for_effect.clone();
        if t.quiet {
            driver.jump(if present { 1.0 } else { 0.0 });
            if !present && let Some(cb) = on_exit_done {
                cb.call(done_value);
            }
        } else {
            let transition = if present {
                t.transition
            } else {
                Transition::tween(duration::EXIT, ease::EXIT)
            };
            driver.to(if present { 1.0 } else { 0.0 }, transition, move || {
                if !present && let Some(cb) = on_exit_done {
                    cb.call(done_value);
                }
            });
        }
    }));

    use_effect(use_reactive(
        (&is_active_viewport_item, &host_el),
        move |(active, host_el)| {
            if active && let Some(node) = host_el() {
                ctx.set_active_viewport_content.call(Some(node));
            }
        },
    ));

    let value_for_drop = value.clone();
    use_drop(move || {
        let _ = lane.try_write().map(|mut l| *l = None);
        let _ = ctx
            .content_els
            .try_write()
            .map(|mut list| list.retain(|(k, _)| k != &value_for_drop));
    });

    let value_for_mount = value.clone();
    let onmounted = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        host_el.set(el.clone());
        let mut list = ctx.content_els.write();
        list.retain(|(k, _)| k != &value_for_mount);
        if let Some(node) = el {
            list.push((value_for_mount.clone(), node.clone()));
            if is_active_viewport_item {
                ctx.set_active_viewport_content.call(Some(node));
            }
        }
    });

    let value_for_key = value.clone();
    let exiting = !present && !force_mount;
    let mut base = attributes!(div {
        id: cont_id,
        dir: dir.as_str(),
        "aria-labelledby": trig_id,
        "data-slot": "navigation-menu-content",
        "data-part": "content",
        "data-state": open_state_str(present),
        "data-orientation": orientation.as_str(),
        "data-motion": motion_attr,
        "data-motion-exiting": exiting.then_some("true"),
        inert: exiting.then_some(""),
        "aria-hidden": exiting.then_some("true"),
        onmounted: onmounted,
        onpointerenter: move |_| {
            ctx.on_content_enter.call(());
        },
        onpointerleave: move |event: Event<PointerData>| {
            if event.data().pointer_type() == "mouse" {
                ctx.on_content_leave.call(());
            }
        },
        onkeydown: move |event: Event<KeyboardData>| {
            if !BROWSER {
                return;
            }
            let data = event.data();
            if data.modifiers().alt() || data.modifiers().ctrl() || data.modifiers().meta() {
                return;
            }
            if data.key() != Key::Tab {
                return;
            }
            let Some(container) = host_el.peek().clone() else {
                return;
            };
            let candidates = focusable_descendants(&container);
            let active = dom::document().and_then(|d| d.active_element());
            let index = active
                .as_ref()
                .and_then(|a| candidates.iter().position(|c| c.is_same_node(Some(a))));
            let next_candidates = if data.modifiers().shift() {
                match index {
                    Some(idx) => candidates[..idx].iter().rev().cloned().collect(),
                    None => Vec::new(),
                }
            } else {
                match index {
                    Some(idx) => candidates[idx + 1..].to_vec(),
                    None => candidates,
                }
            };
            if focus_first_connected(&next_candidates) {
                event.prevent_default();
            } else if let Some((_, proxy)) =
                ctx.proxy_els.peek().iter().find(|(k, _)| k == &value_for_key)
            {
                let _ = proxy.focus();
            }
        },
    });
    if force_mount && !present {
        base.push(style("pointer-events", "none"));
    }
    let merged = merge(vec![base, attributes]);

    if let Some(render) = r#as {
        return render.call(Slot {
            attributes: merged,
            children,
        });
    }

    rsx! {
        div { ..merged,
            {children}
        }
    }
}

/// Shared viewport surface that measures and renders active [`NavigationMenuContent`] panels.
#[component]
pub fn NavigationMenuViewport(
    /// Keeps the viewport mounted when closed.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let mut ctx = use_context::<NavigationMenuContext>();
    let timing = use_choreography();
    let is_open = use_memo(move || !(ctx.value)().is_empty());
    let mut mounted = use_signal(|| *is_open.peek());
    let mut exiting_values = use_signal(Vec::<String>::new);
    let mut prev_active = use_hook(|| CopyValue::new(String::new()));

    use_effect(move || {
        ctx.has_viewport.set(true);
    });
    use_drop(move || {
        let _ = ctx.has_viewport.try_write().map(|mut flag| *flag = false);
        let _ = ctx
            .active_viewport_content
            .try_write()
            .map(|mut el| *el = None);
        let _ = ctx
            .active_viewport_size
            .try_write()
            .map(|mut sz| *sz = None);
    });

    use_effect(move || {
        let cur = (ctx.value)();
        let prev = prev_active.peek().clone();
        if cur != prev {
            if !prev.is_empty() && !timing.peek().quiet {
                let mut exiting = exiting_values.write();
                if !exiting.contains(&prev) {
                    exiting.push(prev);
                }
            }
            if !cur.is_empty() {
                exiting_values.write().retain(|v| v != &cur);
            }
            prev_active.set(cur.clone());
        }
        if !cur.is_empty() {
            mounted.set(true);
        } else if timing().quiet {
            exiting_values.write().clear();
            mounted.set(false);
        }
    });

    let on_flow_exit = use_callback(move |()| {
        if !*is_open.peek() && exiting_values.peek().is_empty() {
            mounted.set(false);
        }
    });
    let flow_mount =
        use_flow_appearance(is_open.into(), FlowAppearanceKind::Fade, Some(on_flow_exit));

    let on_viewport_resize = use_callback(move |next: (i32, i32)| {
        if *ctx.active_viewport_size.peek() != Some(next) {
            ctx.active_viewport_size.set(Some(next));
        }
    });

    let mut resize_guard = use_hook(|| CopyValue::new(None::<Resizes>));
    use_effect(move || {
        resize_guard.set(None);
        if !BROWSER {
            return;
        }
        let Some(node) = (ctx.active_viewport_content)() else {
            return;
        };
        let measure = {
            let node = node.clone();
            move || {
                on_viewport_resize.call((node.offset_width(), node.offset_height()));
            }
        };
        measure();
        if let Some(observer) = Resizes::new(move |_| measure()) {
            let el: &WebElement = node.as_ref();
            observer.observe(el);
            resize_guard.set(Some(observer));
        }
    });

    let on_viewport_mount = use_callback(move |event: MountedEvent| {
        flow_mount.call(event);
    });

    let on_item_exit_done = use_callback(move |val: String| {
        exiting_values.write().retain(|v| v != &val);
        if !*is_open.peek() && exiting_values.peek().is_empty() {
            mounted.set(false);
        }
    });

    if !(force_mount || is_open() || mounted()) {
        return rsx! {};
    }

    let open = is_open();
    let cur = (ctx.value)();
    let prev = (ctx.previous_value)();
    let active_content_value = if open { cur.as_str() } else { prev.as_str() };
    let size = (ctx.active_viewport_size)();
    let entries = (ctx.viewport_entries)();
    let exiting = exiting_values();

    let mut base = attributes!(div {
        "data-slot": "navigation-menu-viewport",
        "data-part": "viewport",
        "data-state": open_state_str(open),
        "data-orientation": (ctx.orientation)().as_str(),
        onmounted: on_viewport_mount,
        onpointerenter: move |_| {
            ctx.on_content_enter.call(());
        },
        onpointerleave: move |event: Event<PointerData>| {
            if event.data().pointer_type() == "mouse" {
                ctx.on_content_leave.call(());
            }
        },
    });
    base.push(style("transform-origin", "50% 0px"));
    if !open {
        base.push(style("pointer-events", "none"));
    }
    if let Some((w, h)) = size {
        base.push(style(
            "--radix-navigation-menu-viewport-width",
            format!("{w}px"),
        ));
        base.push(style(
            "--radix-navigation-menu-viewport-height",
            format!("{h}px"),
        ));
    }

    rsx! {
        div { ..merge(vec![base, attributes]),
            for entry in entries {
                {
                    let val = entry.value.clone();
                    let is_active = active_content_value == val;
                    let is_exiting = exiting.contains(&val);
                    if entry.force_mount || is_active || is_exiting {
                        rsx! {
                            NavigationMenuContentImpl {
                                key: "{val}",
                                value: val,
                                present: is_active && open,
                                is_active_viewport_item: is_active,
                                force_mount: entry.force_mount,
                                on_exit_done: Some(on_item_exit_done),
                                r#as: entry.r#as,
                                attributes: entry.attributes.clone(),
                                {entry.children.clone()}
                            }
                        }
                    } else {
                        rsx! {}
                    }
                }
            }
        }
    }
}

/// Optional visual indicator rendered inside the [`NavigationMenuList`] track that follows the
/// active trigger.
#[component]
pub fn NavigationMenuIndicator(
    /// Keeps the indicator mounted when no panel is open.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<NavigationMenuContext>();
    use_effect(use_reactive(
        (&force_mount, &attributes, &children),
        move |(force_mount, attributes, children)| {
            ctx.indicator_config.set(Some(IndicatorConfig {
                force_mount,
                attributes,
                children,
            }));
        },
    ));
    use_drop(move || {
        let _ = ctx.indicator_config.try_write().map(|mut c| *c = None);
    });
    rsx! {}
}

#[component]
fn NavigationMenuIndicatorImpl(cfg: IndicatorConfig) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let is_visible = !(ctx.value)().is_empty();
    let orientation = (ctx.orientation)();
    let mut geom = use_signal(|| None::<(i32, i32)>);
    let mut resize_guard = use_hook(|| CopyValue::new(None::<Resizes>));

    let on_indicator_measure = use_callback(move |next: (i32, i32)| {
        if *geom.peek() != Some(next) {
            geom.set(Some(next));
        }
    });

    let raf_state = use_hook(|| {
        Rc::new(RefCell::new(
            None::<(i32, wasm_bindgen::closure::Closure<dyn FnMut()>)>,
        ))
    });
    let cancel_raf = {
        let raf_state = raf_state.clone();
        move || {
            if let Some((id, _)) = raf_state.borrow_mut().take()
                && let Some(win) = dom::window()
            {
                let _ = win.cancel_animation_frame(id);
            }
        }
    };
    use_drop({
        let cancel_raf = cancel_raf.clone();
        move || cancel_raf()
    });

    use_effect(move || {
        resize_guard.set(None);
        cancel_raf();
        if !BROWSER {
            return;
        }
        let cur = (ctx.value)();
        let active_trigger = ctx
            .trigger_els
            .peek()
            .iter()
            .find(|(k, _)| k == &cur)
            .map(|(_, el)| el.clone());
        let Some(trigger) = active_trigger else {
            return;
        };
        let track = ctx.indicator_track_el.peek().clone();
        let orient = (ctx.orientation)();
        let observe_trigger = trigger.clone();
        let raf_state = raf_state.clone();
        let schedule = move || {
            if let Some((id, _)) = raf_state.borrow_mut().take()
                && let Some(win) = dom::window()
            {
                let _ = win.cancel_animation_frame(id);
            }
            let Some(win) = dom::window() else {
                return;
            };
            let trig = trigger.clone();
            let cb = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                let next = if orient == NavigationMenuOrientation::Horizontal {
                    (trig.offset_left(), trig.offset_width())
                } else {
                    (trig.offset_top(), trig.offset_height())
                };
                on_indicator_measure.call(next);
            });
            if let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                *raf_state.borrow_mut() = Some((id, cb));
            }
        };
        if let Some(observer) = Resizes::new(move |_| schedule()) {
            let trig_el: &WebElement = observe_trigger.as_ref();
            observer.observe(trig_el);
            if let Some(track) = track.as_ref() {
                let track_el: &WebElement = track.as_ref();
                observer.observe(track_el);
            }
            resize_guard.set(Some(observer));
        }
    });

    if !(cfg.force_mount || is_visible) {
        return rsx! {};
    }
    let Some((offset, size)) = geom() else {
        return rsx! {};
    };

    let mut base = attributes!(div {
        "aria-hidden": "true",
        "data-slot": "navigation-menu-indicator",
        "data-part": "indicator",
        "data-state": if is_visible { "visible" } else { "hidden" },
        "data-orientation": orientation.as_str(),
    });
    for (name, val) in indicator_style(orientation, offset, size) {
        base.push(style(name, val));
    }

    rsx! {
        div { ..merge(vec![base, cfg.attributes]),
            {cfg.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_follow_radix_naming() {
        assert_eq!(
            trigger_id("nav-1", "collections"),
            "nav-1-trigger-collections"
        );
        assert_eq!(
            content_id("nav-1", "collections"),
            "nav-1-content-collections"
        );
    }

    #[test]
    fn motion_direction_handles_ltr_and_rtl() {
        let items = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        // LTR moving forward a -> c
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Ltr, "c", "a", "c"),
            Some("from-end")
        );
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Ltr, "c", "a", "a"),
            Some("to-start")
        );
        // LTR moving backward c -> a
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Ltr, "a", "c", "a"),
            Some("from-start")
        );
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Ltr, "a", "c", "c"),
            Some("to-end")
        );
        // RTL reverses order
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Rtl, "c", "a", "c"),
            Some("from-start")
        );
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Rtl, "c", "a", "a"),
            Some("to-end")
        );
        // Opening from closed or closing to closed yields None
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Ltr, "a", "", "a"),
            None
        );
        assert_eq!(
            motion_direction(&items, NavigationMenuDir::Ltr, "", "a", "a"),
            None
        );
    }

    #[test]
    fn dismissed_guard_matches_upstream_recovery_rules() {
        assert_eq!(should_accept_value_change("a", true), (false, true));
        assert_eq!(should_accept_value_change("a", false), (true, false));
        assert_eq!(should_accept_value_change("", false), (true, true));
        assert_eq!(should_accept_value_change("", true), (true, true));
        assert_eq!(key_dismissed_update(&Key::Escape), Some(true));
        assert_eq!(key_dismissed_update(&Key::Enter), Some(false));
        assert_eq!(
            key_dismissed_update(&Key::Character(" ".to_string())),
            Some(false)
        );
        assert_eq!(key_dismissed_update(&Key::Tab), None);
    }

    #[test]
    fn entry_key_and_focus_steps_respect_orientation_and_dir() {
        assert!(entry_key_matches(
            NavigationMenuOrientation::Horizontal,
            NavigationMenuDir::Ltr,
            &Key::ArrowDown
        ));
        assert!(entry_key_matches(
            NavigationMenuOrientation::Vertical,
            NavigationMenuDir::Ltr,
            &Key::ArrowRight
        ));
        assert!(entry_key_matches(
            NavigationMenuOrientation::Vertical,
            NavigationMenuDir::Rtl,
            &Key::ArrowLeft
        ));
        assert!(!entry_key_matches(
            NavigationMenuOrientation::Vertical,
            NavigationMenuDir::Ltr,
            &Key::ArrowLeft
        ));
        assert_eq!(
            focus_group_step(NavigationMenuDir::Ltr, &Key::ArrowRight),
            Some(FocusStep::Next)
        );
        assert_eq!(
            focus_group_step(NavigationMenuDir::Rtl, &Key::ArrowRight),
            Some(FocusStep::Prev)
        );
        assert_eq!(
            focus_group_step(NavigationMenuDir::Ltr, &Key::Home),
            Some(FocusStep::First)
        );
        assert_eq!(
            focus_group_step(NavigationMenuDir::Ltr, &Key::End),
            Some(FocusStep::Last)
        );
    }

    #[test]
    fn indicator_style_emits_axis_variables() {
        let horiz = indicator_style(NavigationMenuOrientation::Horizontal, 24, 120);
        assert!(horiz.contains(&("width", "120px".to_string())));
        assert!(horiz.contains(&("transform", "translateX(24px)".to_string())));
        assert!(horiz.contains(&(
            "--radix-navigation-menu-indicator-translate-x",
            "24px".to_string()
        )));
        let vert = indicator_style(NavigationMenuOrientation::Vertical, 40, 44);
        assert!(vert.contains(&("height", "44px".to_string())));
        assert!(vert.contains(&("transform", "translateY(40px)".to_string())));
        assert!(vert.contains(&(
            "--radix-navigation-menu-indicator-translate-y",
            "40px".to_string()
        )));
    }
}
