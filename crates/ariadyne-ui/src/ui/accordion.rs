//! Expandable stacked sections with interruptible height motion and optional compositions.
//!
//! Exports [`Accordion`], [`AccordionContent`], [`AccordionIndicator`], [`AccordionItem`],
//! [`AccordionTrigger`], [`AccordionAppearance`], [`AccordionMode`], and
//! [`AccordionOrientation`].
//!
//! Per D5, this module uses `Controlled` rather than wrapping
//! `dioxus_primitives::accordion::Accordion`, which lacks controlled values, emits `data-open`
//! instead of Radix's `data-state="open"|"closed"`, omits the `<h3>` header element required by
//! the stylesheet, drops closed content immediately instead of retaining it for the exit height
//! animation, and uses positional indices instead of string values.
//!
//! Upstream `type` is renamed to `mode` to avoid the Rust keyword. Single mode uses `value`,
//! `default_value`, and `on_value_change`; multiple mode uses `values`, `default_values`, and
//! `on_values_change`.

use super::{
    Direction, Icon, event_helpers::is_mouse_default_prevented, icons, resolve_direction,
    use_direction,
};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{BROWSER, MorphCategory, use_choreography, use_disclosure_height, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Optional structural composition for an [`Accordion`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccordionAppearance {
    /// Quiet question cards with plus/minus indicators.
    Faq,
    /// Numbered reading column connected by a dashed spine.
    Chapters,
    /// Preview-led cards with room for a supporting motif.
    Editorial,
}

impl AccordionAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Faq => "faq",
            Self::Chapters => "chapters",
            Self::Editorial => "editorial",
        }
    }
}

/// Expansion model for an [`Accordion`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionMode {
    /// At most one item may be open at a time.
    #[default]
    Single,
    /// Any number of items may be open at once.
    Multiple,
}

/// Layout and arrow-key navigation axis for an [`Accordion`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionOrientation {
    /// Vertical stack navigated with Up and Down arrow keys.
    #[default]
    Vertical,
    /// Horizontal row navigated with Left and Right arrow keys.
    Horizontal,
}

impl AccordionOrientation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

#[derive(Clone, Copy)]
struct AccordionContext {
    mode: Memo<AccordionMode>,
    collapsible: ReadSignal<bool>,
    single_value: Memo<Option<String>>,
    set_single_value: Callback<Option<String>>,
    multi_values: Memo<Vec<String>>,
    set_multi_values: Callback<Vec<String>>,
    disabled: ReadSignal<bool>,
    orientation: ReadSignal<AccordionOrientation>,
    appearance: Memo<Option<AccordionAppearance>>,
}

#[derive(Clone, Copy)]
struct AccordionItemContext {
    value: Signal<String>,
    open: Memo<bool>,
    disabled: Memo<bool>,
    trigger_id: Signal<String>,
    content_id: Signal<String>,
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn is_item_open(mode: AccordionMode, single: Option<&str>, multi: &[String], value: &str) -> bool {
    match mode {
        AccordionMode::Single => single == Some(value),
        AccordionMode::Multiple => multi.iter().any(|item| item == value),
    }
}

fn next_single_value(
    current: Option<&str>,
    item: &str,
    collapsible: bool,
) -> Option<Option<String>> {
    if current == Some(item) {
        collapsible.then_some(None)
    } else {
        Some(Some(item.to_string()))
    }
}

fn next_multi_values(current: &[String], item: &str) -> Vec<String> {
    if current.iter().any(|value| value == item) {
        current
            .iter()
            .filter(|value| value.as_str() != item)
            .cloned()
            .collect()
    } else {
        let mut next = current.to_vec();
        next.push(item.to_string());
        next
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn accordion_key_target(
    current: usize,
    count: usize,
    key: &str,
    orientation: AccordionOrientation,
    rtl: bool,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let next = match key {
        "Home" => 0,
        "End" => count - 1,
        "ArrowDown" if orientation == AccordionOrientation::Vertical => (current + 1) % count,
        "ArrowUp" if orientation == AccordionOrientation::Vertical => (current + count - 1) % count,
        "ArrowRight" if orientation == AccordionOrientation::Horizontal => {
            if rtl {
                (current + count - 1) % count
            } else {
                (current + 1) % count
            }
        }
        "ArrowLeft" if orientation == AccordionOrientation::Horizontal => {
            if rtl {
                (current + 1) % count
            } else {
                (current + count - 1) % count
            }
        }
        _ => return None,
    };
    Some(next)
}

#[cfg(target_arch = "wasm32")]
fn is_trigger_disabled(el: &HtmlElement) -> bool {
    el.has_attribute("disabled")
        || el
            .get_attribute("data-disabled")
            .is_some_and(|value| value != "false")
}

#[cfg(target_arch = "wasm32")]
fn owned_enabled_triggers(root: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(nodes) = root.query_selector_all(r#"[data-slot="accordion-trigger"]"#) else {
        return Vec::new();
    };
    let mut triggers = Vec::with_capacity(nodes.length() as usize);
    for idx in 0..nodes.length() {
        let Some(node) = nodes.item(idx) else {
            continue;
        };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let owned = el
            .closest(r#"[data-slot="accordion"]"#)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(root)));
        if owned && !is_trigger_disabled(&el) {
            triggers.push(el);
        }
    }
    triggers
}

#[cfg(target_arch = "wasm32")]
fn handle_roving_key(
    event: &KeyboardEvent,
    root: Option<&HtmlElement>,
    orientation: AccordionOrientation,
    rtl: bool,
) {
    let Some(root) = root else { return };
    let key = match event.key() {
        Key::Home => "Home",
        Key::End => "End",
        Key::ArrowDown => "ArrowDown",
        Key::ArrowUp => "ArrowUp",
        Key::ArrowLeft => "ArrowLeft",
        Key::ArrowRight => "ArrowRight",
        _ => return,
    };
    let data = event.data();
    let Some(web_ev) = data.downcast::<web_sys::KeyboardEvent>() else {
        return;
    };
    let Some(target) = web_ev
        .target()
        .and_then(|t| t.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    let triggers = owned_enabled_triggers(root);
    let Some(current) = triggers
        .iter()
        .position(|el| el.is_same_node(Some(&target)))
    else {
        return;
    };
    let Some(next) = accordion_key_target(current, triggers.len(), key, orientation, rtl) else {
        return;
    };
    event.prevent_default();
    let _ = triggers[next].focus();
}

#[cfg(not(target_arch = "wasm32"))]
fn handle_roving_key(
    _event: &KeyboardEvent,
    _root: Option<&HtmlElement>,
    _orientation: AccordionOrientation,
    _rtl: bool,
) {
}

/// Root container coordinating one or more [`AccordionItem`] panels.
#[component]
pub fn Accordion(
    /// Whether one item or multiple items may be open at once.
    #[props(default)]
    mode: AccordionMode,
    /// In single mode, allows closing the currently open item. Ignored in multiple mode.
    #[props(default)]
    collapsible: ReadSignal<bool>,
    /// Controlled open item value in single mode.
    #[props(default, into)]
    value: crate::Controlled<Option<String>>,
    /// Initial open item value in single mode when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Called with the newly open item value in single mode (`None` when collapsed).
    #[props(default)]
    on_value_change: Callback<Option<String>>,
    /// Controlled open item values in multiple mode.
    #[props(default, into)]
    values: crate::Controlled<Vec<String>>,
    /// Initial open item values in multiple mode when uncontrolled.
    default_values: Option<Vec<String>>,
    /// Called with the updated open item values in multiple mode.
    #[props(default)]
    on_values_change: Callback<Vec<String>>,
    /// Disables all items and keyboard navigation within the accordion.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Arrow-key navigation axis.
    #[props(default)]
    orientation: ReadSignal<AccordionOrientation>,
    /// Reading direction overriding the nearest [`super::DirectionProvider`].
    #[props(default)]
    dir: Option<Direction>,
    /// Optional structural composition (`faq`, `chapters`, or `editorial`). Omit for painted cards.
    appearance: Option<AccordionAppearance>,
    /// Caller keydown handler invoked before accordion roving focus.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let timing = use_choreography();
    let resolved_direction = resolve_direction(dir, use_direction());
    let direction = use_memo(use_reactive(&resolved_direction, |d| d));
    let mode_memo = use_memo(use_reactive(&mode, |m| m));
    let appearance_memo = use_memo(use_reactive(&appearance, |a| a));
    let (single_value, set_single_value) =
        crate::controlled::use_controlled_state(value, default_value, on_value_change);
    let (multi_values, set_multi_values) = crate::controlled::use_controlled_state(
        values,
        default_values.unwrap_or_default(),
        on_values_change,
    );
    let root_el = use_signal(|| None::<HtmlElement>);

    use_context_provider(|| AccordionContext {
        mode: mode_memo,
        collapsible,
        single_value,
        set_single_value,
        multi_values,
        set_multi_values,
        disabled,
        orientation,
        appearance: appearance_memo,
    });

    let on_mounted = use_callback(move |event: MountedEvent| {
        let _ = (&event, root_el);
        #[cfg(target_arch = "wasm32")]
        {
            let mut root_el = root_el;
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .map(|el| el.unchecked_into::<HtmlElement>());
            root_el.set(el);
        }
    });

    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if *disabled.peek() {
            return;
        }
        if let Some(handler) = onkeydown.as_ref() {
            handler.call(event.clone());
        }
        if super::event_helpers::is_key_default_prevented(&event) {
            return;
        }
        let el = root_el.peek().clone();
        handle_roving_key(
            &event,
            el.as_ref(),
            *orientation.peek(),
            *direction.peek() == Direction::Rtl,
        );
    });

    let quiet = timing().quiet;
    let base = attributes!(div {
        class: "v-acc",
        "data-slot": "accordion",
        "data-part": "root",
        "data-appearance": appearance.map(AccordionAppearance::as_str),
        "data-orientation": orientation().as_str(),
        "data-motion-quiet": quiet.then_some("true"),
        "data-motion": quiet.then_some("off"),
        onmounted: on_mounted,
        onkeydown: on_key_down,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// One collapsible section inside an [`Accordion`].
#[component]
pub fn AccordionItem(
    /// Unique value identifying this item within the [`Accordion`].
    #[props(into)]
    value: String,
    /// Disables toggling this item.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called when a pointer enters this item.
    onpointerenter: Option<EventHandler<PointerEvent>>,
    /// Called when a pointer leaves this item.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Called when focus enters this item or one of its descendants.
    onfocusin: Option<EventHandler<FocusEvent>>,
    /// Called when focus leaves this item or one of its descendants.
    onfocusout: Option<EventHandler<FocusEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<AccordionContext>();
    let morph = use_morph(MorphCategory::Cards);
    let mut value_signal = use_signal(|| value.clone());
    if *value_signal.peek() != value {
        value_signal.set(value);
    }

    let id = crate::id::use_instance_uid();
    let default_trigger_id = format!("cojeev-accordion-trigger-{id}");
    let default_content_id = format!("cojeev-accordion-content-{id}");
    let trigger_id = use_signal(move || default_trigger_id.clone());
    let content_id = use_signal(move || default_content_id.clone());

    let open = use_memo(move || {
        let current = value_signal();
        is_item_open(
            (ctx.mode)(),
            ctx.single_value.read().as_deref(),
            &(ctx.multi_values)(),
            &current,
        )
    });
    let item_disabled = use_memo(move || (ctx.disabled)() || disabled());

    use_context_provider(|| AccordionItemContext {
        value: value_signal,
        open,
        disabled: item_disabled,
        trigger_id,
        content_id,
    });

    let is_open = open();
    let is_disabled = item_disabled();
    let orientation = (ctx.orientation)().as_str();
    let appearance = (ctx.appearance)();
    let mut base = attributes!(div {
        "data-slot": "accordion-item",
        "data-part": "item",
        "data-state": state_str(is_open),
        "data-orientation": orientation,
        "data-disabled": is_disabled.then_some("true"),
        "data-stable-hit": "",
        "data-morph": appearance.map(|_| "fill"),
        "data-tier": appearance.map(|_| "card"),
        "data-r": match appearance {
            Some(AccordionAppearance::Chapters) => Some("12"),
            Some(_) => Some("18"),
            None => None,
        },
        onmounted: morph,
    });
    base.extend(
        onpointerenter
            .into_iter()
            .flat_map(|onpointerenter| attributes!(div { onpointerenter })),
    );
    base.extend(
        onpointerleave
            .into_iter()
            .flat_map(|onpointerleave| attributes!(div { onpointerleave })),
    );
    base.extend(
        onfocusin
            .into_iter()
            .flat_map(|onfocusin| attributes!(div { onfocusin })),
    );
    base.extend(
        onfocusout
            .into_iter()
            .flat_map(|onfocusout| attributes!(div { onfocusout })),
    );

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Header button that toggles its [`AccordionItem`].
///
/// Standard triggers append [`AccordionIndicator`] unless `indicator` is supplied. When using
/// `r#as`, supply a single caller-owned button element and its contents; no extra sibling is added.
#[component]
pub fn AccordionTrigger(
    /// Optional element ID overriding the generated ID referenced by `aria-labelledby`.
    id: ReadSignal<Option<String>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Optional replacement for the default [`AccordionIndicator`]. Ignored when `r#as` is set.
    indicator: Option<Element>,
    /// Caller click handler invoked before toggling. Calling `prevent_default()` skips the toggle.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<AccordionContext>();
    let mut item = use_context::<AccordionItemContext>();
    let default_id = use_hook(|| item.trigger_id.peek().clone());
    let trigger_id = use_memo(move || id().unwrap_or_else(|| default_id.clone()));

    use_effect(move || {
        let next = trigger_id();
        if *item.trigger_id.peek() != next {
            item.trigger_id.set(next);
        }
    });

    let is_open = (item.open)();
    let is_disabled = (item.disabled)();
    let is_collapsible = (ctx.mode)() == AccordionMode::Multiple || (ctx.collapsible)();
    let orientation = (ctx.orientation)().as_str();
    let controls = is_open.then(|| (item.content_id)());

    let on_click = use_callback(move |event: MouseEvent| {
        if *item.disabled.peek() {
            return;
        }
        if let Some(handler) = onclick.as_ref() {
            handler.call(event.clone());
        }
        if is_mouse_default_prevented(&event) {
            return;
        }
        let key = item.value.peek().clone();
        match *ctx.mode.peek() {
            AccordionMode::Single => {
                let current = ctx.single_value.peek().clone();
                if let Some(next) =
                    next_single_value(current.as_deref(), &key, *ctx.collapsible.peek())
                {
                    ctx.set_single_value.call(next);
                }
            }
            AccordionMode::Multiple => {
                let current = ctx.multi_values.peek().clone();
                ctx.set_multi_values.call(next_multi_values(&current, &key));
            }
        }
    });

    let base = attributes!(button {
        id: trigger_id(),
        r#type: "button",
        "data-slot": "accordion-trigger",
        "data-part": "trigger",
        "data-radix-collection-item": "",
        "data-state": state_str(is_open),
        "data-orientation": orientation,
        "data-disabled": is_disabled.then_some("true"),
        disabled: is_disabled,
        "aria-expanded": if is_open { "true" } else { "false" },
        "aria-controls": controls,
        "aria-disabled": (is_open && !is_collapsible).then_some("true"),
        onclick: on_click,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        h3 {
            class: "contents",
            "data-orientation": orientation,
            "data-state": state_str(is_open),
            "data-disabled": is_disabled.then_some("true"),
            match r#as {
                Some(render) => render.call(Slot {
                    attributes: merged,
                    children,
                }),
                None => rsx! {
                    button { ..merged,
                        {children}
                        if let Some(indicator) = indicator {
                            {indicator}
                        } else {
                            AccordionIndicator {}
                        }
                    }
                },
            }
        }
    }
}

/// Expandable region controlled by an [`AccordionTrigger`].
///
/// Keeps closed content mounted briefly during the exit height animation when motion is enabled,
/// while marking closed descendants `inert` and `aria-hidden="true"`.
#[component]
pub fn AccordionContent(
    /// Optional element ID overriding the generated ID referenced by `aria-controls`.
    id: ReadSignal<Option<String>>,
    /// Keeps the content mounted and visible to the height driver even when closed.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<AccordionContext>();
    let mut item = use_context::<AccordionItemContext>();
    let timing = use_choreography();
    let default_id = use_hook(|| item.content_id.peek().clone());
    let content_id = use_memo(move || id().unwrap_or_else(|| default_id.clone()));

    use_effect(move || {
        let next = content_id();
        if *item.content_id.peek() != next {
            item.content_id.set(next);
        }
    });

    let is_open = (item.open)();
    let is_disabled = (item.disabled)();
    let orientation = (ctx.orientation)().as_str();
    let mut retained = use_signal(|| is_open);
    let on_exit_complete = use_callback(move |()| {
        if !*item.open.peek() && *retained.peek() {
            retained.set(false);
        }
    });
    let mount = use_disclosure_height(Some(on_exit_complete));

    use_effect(move || {
        let open = (item.open)();
        let quiet = timing().quiet;
        if open {
            if !*retained.peek() {
                retained.set(true);
            }
        } else if (quiet || !BROWSER) && *retained.peek() {
            retained.set(false);
        }
    });

    let present = is_open || retained() || force_mount;
    let base = attributes!(div {
        id: content_id(),
        role: "region",
        class: "v-acc__body",
        "data-slot": "accordion-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-orientation": orientation,
        "data-disabled": is_disabled.then_some("true"),
        "aria-labelledby": (item.trigger_id)(),
        hidden: !present,
        onmounted: mount,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            if present {
                div {
                    "data-slot": "accordion-content-inner",
                    "data-disclosure-inner": "true",
                    {children}
                }
            }
        }
    }
}

/// Directional indicator rendered inside a standard [`AccordionTrigger`].
///
/// Renders a plus sign in [`AccordionAppearance::Faq`] and a chevron otherwise.
#[component]
pub fn AccordionIndicator(
    #[props(extends = GlobalAttributes, extends = svg)] attributes: Vec<Attribute>,
) -> Element {
    let appearance = try_use_context::<AccordionContext>().and_then(|ctx| (ctx.appearance)());
    let icon = if appearance == Some(AccordionAppearance::Faq) {
        icons::PLUS
    } else {
        icons::CHEVRON_DOWN
    };
    let base = attributes!(svg {
        "data-slot": "accordion-indicator",
        "data-part": "indicator",
        "aria-hidden": "true",
        class: "v-chev",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        Icon {
            icon,
            feedback: false,
            attributes: merged,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controlled_empty_overrides_defaults_and_ids_repeat_per_tree() {
        fn render() -> String {
            let mut dom = VirtualDom::new(|| {
                rsx! {
                    Accordion { value: crate::Controlled::Value(None), default_value: "a",
                        AccordionItem { value: "a", AccordionTrigger { "One" } }
                    }
                    Accordion { mode: AccordionMode::Multiple,
                        values: crate::Controlled::Value(vec![]), default_values: vec!["b".to_owned()],
                        AccordionItem { value: "b", AccordionTrigger { "Two" } }
                    }
                }
            });
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        }
        let html = render();
        assert_eq!(html, render());
        assert_eq!(html.matches("aria-expanded=\"false\"").count(), 2, "{html}");
        assert!(
            html.contains("cojeev-accordion-trigger-0")
                && html.contains("cojeev-accordion-trigger-1"),
            "{html}"
        );
    }

    #[test]
    fn single_and_multiple_open_matching() {
        assert!(!is_item_open(AccordionMode::Single, None, &[], ""));
        assert!(is_item_open(AccordionMode::Single, Some(""), &[], ""));
        assert!(!is_item_open(AccordionMode::Single, Some("a"), &[], "b"));
        assert!(is_item_open(AccordionMode::Single, Some("a"), &[], "a"));

        let multi = vec!["a".to_string(), "c".to_string()];
        assert!(is_item_open(AccordionMode::Multiple, None, &multi, "a"));
        assert!(!is_item_open(AccordionMode::Multiple, None, &multi, "b"));
        assert!(is_item_open(AccordionMode::Multiple, None, &multi, "c"));
    }

    #[test]
    fn single_toggle_respects_collapsible() {
        assert_eq!(
            next_single_value(Some("a"), "b", false),
            Some(Some("b".to_string()))
        );
        assert_eq!(next_single_value(Some("a"), "a", false), None);
        assert_eq!(next_single_value(Some("a"), "a", true), Some(None));
    }

    #[test]
    fn multiple_toggle_adds_and_removes() {
        let initial = vec!["a".to_string()];
        let added = next_multi_values(&initial, "b");
        assert_eq!(added, vec!["a".to_string(), "b".to_string()]);
        let removed = next_multi_values(&added, "a");
        assert_eq!(removed, vec!["b".to_string()]);
    }

    #[test]
    fn keyboard_navigation_wraps_and_respects_axis_and_rtl() {
        assert_eq!(
            accordion_key_target(0, 3, "ArrowDown", AccordionOrientation::Vertical, false),
            Some(1)
        );
        assert_eq!(
            accordion_key_target(2, 3, "ArrowDown", AccordionOrientation::Vertical, false),
            Some(0)
        );
        assert_eq!(
            accordion_key_target(0, 3, "ArrowUp", AccordionOrientation::Vertical, false),
            Some(2)
        );
        assert_eq!(
            accordion_key_target(0, 3, "ArrowRight", AccordionOrientation::Vertical, false),
            None
        );
        assert_eq!(
            accordion_key_target(0, 3, "ArrowRight", AccordionOrientation::Horizontal, false),
            Some(1)
        );
        assert_eq!(
            accordion_key_target(0, 3, "ArrowRight", AccordionOrientation::Horizontal, true),
            Some(2)
        );
        assert_eq!(
            accordion_key_target(0, 3, "ArrowLeft", AccordionOrientation::Horizontal, true),
            Some(1)
        );
        assert_eq!(
            accordion_key_target(1, 3, "Home", AccordionOrientation::Vertical, false),
            Some(0)
        );
        assert_eq!(
            accordion_key_target(1, 3, "End", AccordionOrientation::Vertical, false),
            Some(2)
        );
        assert_eq!(
            accordion_key_target(0, 0, "Home", AccordionOrientation::Vertical, false),
            None
        );
    }
}
