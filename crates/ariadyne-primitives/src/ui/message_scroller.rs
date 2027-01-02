//! Keeps a conversation near its latest content while allowing readers to scroll back without
//! being pulled down.
//!
//! Renders through [`ScrollArea`] and [`Button`] with surface morphing on the viewport.

use super::{
    Button, ButtonShape, ButtonSize, ButtonType, ButtonVariant, ControlRadius, ScrollArea,
    ScrollAreaType,
};
use crate::attributes::attributes;
use crate::{
    attributes::{AsChild, merge},
    motion::{BROWSER, MorphCategory, use_morph},
};
use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc};
use web_sys::HtmlElement;

const DEFAULT_FOLLOW_THRESHOLD: f64 = 24.0;

#[derive(Clone, Copy)]
struct ScrollerContext {
    detached: ReadSignal<bool>,
    jump: Callback<()>,
}

/// Clamps `follow_threshold` to at least `1.0`, falling back to `24.0` for non-finite values.
#[cfg(any(target_arch = "wasm32", test))]
fn clamp_follow_threshold(threshold: f64) -> f64 {
    let base = if threshold.is_finite() {
        threshold
    } else {
        DEFAULT_FOLLOW_THRESHOLD
    };
    base.max(1.0)
}

/// Returns `true` when the viewport is within `follow_threshold` pixels of its bottom edge.
#[cfg(any(target_arch = "wasm32", test))]
fn is_at_bottom(
    scroll_height: f64,
    scroll_top: f64,
    client_height: f64,
    follow_threshold: f64,
) -> bool {
    scroll_height - scroll_top - client_height <= clamp_follow_threshold(follow_threshold)
}

/// Splits caller attributes so inline `style` rules apply to the outer [`ScrollArea`] root while
/// everything else (`class`, `id`, `aria-*`, `data-*`, etc.) lands on the scrolling viewport.
fn partition_attributes(attrs: Vec<Attribute>) -> (Vec<Attribute>, Vec<Attribute>) {
    let mut root_styles = Vec::new();
    let mut viewport = Vec::new();
    for attr in attrs {
        if attr.name == "style" || attr.namespace == Some("style") {
            root_styles.push(attr);
        } else {
            viewport.push(attr);
        }
    }
    (root_styles, viewport)
}

fn is_default_prevented(event: &MouseEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::MouseEvent>()
            .is_some_and(|e| e.default_prevented())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::HtmlElement;
    use crate::motion::browser::dom::Resizes;
    use js_sys::Array;
    use std::{cell::RefCell, rc::Rc};
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use web_sys::{
        Element, MutationObserver, MutationObserverInit, ScrollBehavior, ScrollToOptions,
    };

    pub(super) fn read_f64_prop(el: &Element, name: &str, fallback: i32) -> f64 {
        js_sys::Reflect::get(el, &JsValue::from_str(name))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or_else(|| f64::from(fallback))
    }

    pub(super) fn scroll_to_bottom(el: &HtmlElement) {
        let options = ScrollToOptions::new();
        options.set_top(read_f64_prop(el, "scrollHeight", el.scroll_height()));
        options.set_behavior(ScrollBehavior::Instant);
        el.scroll_to_with_scroll_to_options(&options);
    }

    pub(super) struct ObserveGuard {
        _resize: Rc<Option<Resizes>>,
        mutation: Option<MutationObserver>,
        _mutation_closure: Option<Closure<dyn FnMut(Array)>>,
    }

    impl Drop for ObserveGuard {
        fn drop(&mut self) {
            if let Some(observer) = &self.mutation {
                observer.disconnect();
            }
        }
    }

    pub(super) fn observe_content(el: &HtmlElement, follow: Rc<dyn Fn()>) -> Option<ObserveGuard> {
        let resize_follow = Rc::clone(&follow);
        let resize = Resizes::new(move |_| {
            resize_follow();
        });
        let resize = Rc::new(resize);
        let tracked = Rc::new(RefCell::new(Vec::<Element>::new()));

        let target = el.clone();
        let resize_slot = Rc::downgrade(&resize);
        let tracked_slot = Rc::clone(&tracked);
        let observe_follow = Rc::clone(&follow);
        let observe = Rc::new(move || {
            if let Some(holder) = resize_slot.upgrade()
                && let Some(observer) = holder.as_ref()
            {
                let mut desired: Vec<Element> = Vec::new();
                desired.push(target.clone().into());
                let children = target.children();
                for i in 0..children.length() {
                    if let Some(child) = children.item(i) {
                        desired.push(child);
                    }
                }
                let mut prev = tracked_slot.borrow_mut();
                prev.retain(|known| {
                    if desired.contains(known) {
                        true
                    } else {
                        observer.unobserve(known);
                        false
                    }
                });
                for node in desired {
                    if !prev.contains(&node) {
                        observer.observe(&node);
                        prev.push(node);
                    }
                }
            }
            observe_follow();
        });

        let mo_observe = Rc::clone(&observe);
        let mo_follow = Rc::clone(&follow);
        let mo_target = el.clone();
        let mutation_closure = Closure::<dyn FnMut(Array)>::new(move |records: Array| {
            let direct_child_list = records.iter().any(|item| {
                item.dyn_into::<web_sys::MutationRecord>()
                    .is_ok_and(|record| {
                        record.type_() == "childList"
                            && record
                                .target()
                                .is_some_and(|t| t.is_same_node(Some(mo_target.as_ref())))
                    })
            });
            if direct_child_list {
                mo_observe();
            } else {
                mo_follow();
            }
        });
        let mutation = MutationObserver::new(mutation_closure.as_ref().unchecked_ref()).ok();
        if let Some(observer) = &mutation {
            let options = MutationObserverInit::new();
            options.set_child_list(true);
            options.set_subtree(true);
            options.set_character_data(true);
            let _ = observer.observe_with_options(el, &options);
        }

        observe();

        Some(ObserveGuard {
            _resize: resize,
            mutation,
            _mutation_closure: Some(mutation_closure),
        })
    }
}

/// Scrolling conversation viewport that stays pinned to the newest content until the reader
/// scrolls away.
#[component]
pub fn MessageScroller(
    /// Distance in pixels from the bottom edge still treated as attached.
    #[props(default = DEFAULT_FOLLOW_THRESHOLD)]
    follow_threshold: ReadSignal<f64>,
    /// Notified whenever the viewport transitions between attached and detached states.
    on_at_bottom_change: Option<EventHandler<bool>>,
    /// Visibility policy passed to the underlying [`ScrollArea`] rail.
    #[props(default = ScrollAreaType::Always)]
    scrollbar_type: ReadSignal<ScrollAreaType>,
    /// Called after the scroller updates its bottom-attached state on scroll.
    onscroll: Option<EventHandler<ScrollEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Surfaces);
    let attached = use_hook(|| Rc::new(Cell::new(true)));
    let mut detached = use_signal(|| false);
    let viewport_el = use_signal(|| None::<HtmlElement>);

    let mark = use_callback({
        let attached = Rc::clone(&attached);
        move |()| {
            #[cfg(target_arch = "wasm32")]
            {
                let Some(el) = viewport_el.peek().clone() else {
                    return;
                };
                let scroll_height = browser::read_f64_prop(&el, "scrollHeight", el.scroll_height());
                let scroll_top = browser::read_f64_prop(&el, "scrollTop", el.scroll_top());
                let client_height = browser::read_f64_prop(&el, "clientHeight", el.client_height());
                let bottom = is_at_bottom(
                    scroll_height,
                    scroll_top,
                    client_height,
                    *follow_threshold.peek(),
                );
                if attached.get() != bottom {
                    attached.set(bottom);
                    let _ = detached.try_write().map(|mut s| *s = !bottom);
                    if let Some(cb) = on_at_bottom_change {
                        cb.call(bottom);
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (
                    &attached,
                    &mut detached,
                    &viewport_el,
                    follow_threshold,
                    on_at_bottom_change,
                );
            }
        }
    });

    let jump = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(el) = viewport_el.peek().clone() {
                // Streaming follows instantly. Smooth scrolling fires intermediate scroll events,
                // which can incorrectly detach a reader already at the end.
                browser::scroll_to_bottom(&el);
                mark.call(());
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&viewport_el, &mark);
        }
    });

    #[cfg(target_arch = "wasm32")]
    let mut observe_guard = use_hook(|| CopyValue::new(None::<browser::ObserveGuard>));
    #[cfg(target_arch = "wasm32")]
    use_effect({
        let attached = Rc::clone(&attached);
        move || {
            observe_guard.set(None);
            let _ = follow_threshold();
            if !BROWSER {
                return;
            }
            let Some(el) = viewport_el() else { return };
            jump.call(());
            let attached_follow = Rc::clone(&attached);
            let follow: Rc<dyn Fn()> = Rc::new(move || {
                if attached_follow.get() {
                    jump.call(());
                }
            });
            observe_guard.set(browser::observe_content(&el, follow));
        }
    });

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (BROWSER, follow_threshold);

    use_context_provider(|| ScrollerContext {
        detached: detached.into(),
        jump,
    });

    let on_viewport_mount = use_callback({
        let mut viewport_el = viewport_el;
        move |event: MountedEvent| {
            morph.call(event.clone());
            #[cfg(target_arch = "wasm32")]
            {
                use wasm_bindgen::JsCast;
                let el = event
                    .data()
                    .downcast::<web_sys::Element>()
                    .map(|el| el.clone().unchecked_into::<HtmlElement>());
                viewport_el.set(el);
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = &mut viewport_el;
            }
        }
    });

    let handle_scroll = move |event: ScrollEvent| {
        mark.call(());
        if let Some(onscroll) = onscroll {
            onscroll.call(event);
        }
    };

    let (root_styles, caller_viewport) = partition_attributes(attributes);
    let mut root_attrs = attributes!(div {
        class: "v-message-scroll-root",
    });
    root_attrs.extend(root_styles);

    let is_detached = detached();
    let vp_class = if is_detached {
        "v-scroller -detached"
    } else {
        "v-scroller"
    };
    let vp_base = attributes!(div {
        "data-slot": "message-scroller",
        "data-part": "viewport",
        "data-scroller": "",
        "data-state": if is_detached { "detached" } else { "attached" },
        tabindex: "0",
        onmounted: move |event| on_viewport_mount.call(event),
        onscroll: handle_scroll,
    });

    rsx! {
        ScrollArea {
            r#type: scrollbar_type,
            viewport_class: vp_class.to_string(),
            viewport_attributes: merge(vec![vp_base, caller_viewport]),
            attributes: root_attrs,
            div { class: "v-scroller__content",
                {children}
            }
        }
    }
}

/// Sticky button revealed while the surrounding [`MessageScroller`] is scrolled away from the end.
#[component]
pub fn MessageScrollerJump(
    /// Visual emphasis of the button.
    #[props(default = ButtonVariant::Secondary)]
    variant: ButtonVariant,
    /// Height and text size of the button.
    #[props(default = ButtonSize::Sm)]
    size: ButtonSize,
    /// Silhouette of the button.
    shape: Option<ButtonShape>,
    /// Corner radius override.
    radius: Option<ControlRadius>,
    /// Fills the width of the container.
    #[props(default)]
    full_width: bool,
    /// Shows a loading indicator and ignores clicks while busy.
    #[props(default)]
    loading: ReadSignal<bool>,
    /// Replaces the spinner shown while loading.
    loading_indicator: Option<Element>,
    /// Disables interaction.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Native button type attribute.
    /// The native button type. Use [`ButtonType::Submit`] inside a form.
    #[props(default)]
    r#type: ButtonType,
    /// Called before jumping to the latest message; `prevent_default()` cancels the jump.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let scroller = try_consume_context::<ScrollerContext>();
    let is_detached = scroller.is_some_and(|ctx| (ctx.detached)());
    let base = attributes!(button {
        class: "v-scroller__jump",
        "data-slot": "message-scroller-jump",
        "data-part": "trigger",
        hidden: !is_detached,
    });
    let handle_click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event.clone());
        }
        if !is_default_prevented(&event)
            && let Some(ctx) = scroller
        {
            ctx.jump.call(());
        }
    };

    rsx! {
        Button {
            variant,
            size,
            shape,
            radius,
            full_width,
            loading,
            loading_indicator,
            disabled,
            r#type,
            onclick: handle_click,
            r#as,
            attributes: merge(vec![base, attributes]),
            {children.unwrap_or_else(|| rsx! { "Jump to latest" })}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_follow_threshold_to_positive_minimum() {
        assert_eq!(clamp_follow_threshold(24.0), 24.0);
        assert_eq!(clamp_follow_threshold(0.0), 1.0);
        assert_eq!(clamp_follow_threshold(-10.0), 1.0);
        assert_eq!(clamp_follow_threshold(f64::NAN), 24.0);
        assert_eq!(clamp_follow_threshold(f64::INFINITY), 24.0);
        assert_eq!(clamp_follow_threshold(f64::NEG_INFINITY), 24.0);
    }

    #[test]
    fn detects_bottom_attachment_within_threshold() {
        assert!(is_at_bottom(600.0, 340.0, 260.0, 24.0));
        assert!(is_at_bottom(600.0, 316.0, 260.0, 24.0));
        assert!(!is_at_bottom(600.0, 315.5, 260.0, 24.0));
        assert!(is_at_bottom(200.0, 0.0, 260.0, 24.0));
        assert!(is_at_bottom(600.0, 339.0, 260.0, 0.0));
        assert!(!is_at_bottom(600.0, 338.5, 260.0, 0.0));
        assert!(is_at_bottom(600.0, 316.0, 260.0, f64::NAN));
        assert!(!is_at_bottom(600.0, 315.0, 260.0, f64::NAN));
    }

    #[test]
    fn partitions_style_attributes_for_scroll_area_root() {
        let attrs = vec![
            Attribute::new("style", "height:260px", None, false),
            crate::attributes::style("max-width", "480px"),
            Attribute::new("class", "custom-viewport", None, false),
            Attribute::new("aria-label", "Conversation", None, false),
            Attribute::new("id", "thread", None, false),
        ];
        let (root_styles, viewport) = partition_attributes(attrs);
        assert_eq!(root_styles.len(), 2);
        assert_eq!(root_styles[0].name, "style");
        assert_eq!(root_styles[1].namespace, Some("style"));
        assert_eq!(viewport.len(), 3);
        assert!(
            viewport
                .iter()
                .all(|a| a.name != "style" && a.namespace != Some("style"))
        );
    }
}
