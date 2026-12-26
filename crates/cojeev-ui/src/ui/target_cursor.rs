//! Local bracket cursor that tracks buttons, links, and `[data-cursor-target]` elements on hover
//! and focus.

use crate::{attributes::merge, motion::use_motion_visibility};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Properties for [`TargetCursor`].
#[derive(Clone, PartialEq, Props)]
pub struct TargetCursorProps {
    /// Stops animated travel between targets while keeping the brackets tracking immediately.
    #[props(default)]
    pub paused: bool,
    /// Optional content containing interactive targets.
    #[props(default)]
    pub children: Element,
    /// Additional attributes forwarded to the root element.
    #[props(extends = GlobalAttributes, extends = div)]
    pub attributes: Vec<Attribute>,
}

/// Axis-aligned rectangle in CSS pixels.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy)]
struct Rect {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

/// Computes the marker box `(x, y, width, height)` in host coordinates with a 6px margin.
#[cfg(any(target_arch = "wasm32", test))]
fn target_rect(
    host: Rect,
    client_width: f64,
    client_height: f64,
    item: Rect,
) -> (f64, f64, f64, f64) {
    let sx = client_width / host.width.max(1.0);
    let sy = client_height / host.height.max(1.0);
    (
        (item.left - host.left) * sx - 6.0,
        (item.top - host.top) * sy - 6.0,
        item.width * sx + 12.0,
        item.height * sy + 12.0,
    )
}

/// Local brackets track real buttons, links, and `[data-cursor-target]` elements on pointer hover
/// and keyboard focus.
#[component]
pub fn TargetCursor(props: TargetCursorProps) -> Element {
    let TargetCursorProps {
        paused,
        children,
        attributes: caller,
    } = props;

    let (watch_visibility, stage) = use_motion_visibility();

    #[cfg(target_arch = "wasm32")]
    let (on_host_mount, on_mark_mount) = driver::use_target_cursor(watch_visibility, stage, paused);

    #[cfg(not(target_arch = "wasm32"))]
    let (on_host_mount, on_mark_mount) = {
        let _ = (stage, paused);
        (watch_visibility, Callback::new(|_: MountedEvent| {}))
    };

    let root_attrs = merge(vec![
        attributes!(div {
            class: "v-target-cursor",
            "data-slot": "target-cursor",
            onmounted: move |event: MountedEvent| on_host_mount.call(event),
        }),
        caller,
    ]);

    rsx! {
        div {
            ..root_attrs,
            {children}
            div {
                aria_hidden: "true",
                class: "v-target-cursor__mark",
                onmounted: move |event| on_mark_mount.call(event),
                i {}
                i {}
                i {}
                i {}
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod driver {
    use super::{Rect, target_rect};
    use crate::motion::{
        Mount, Stage,
        animation::Transition,
        browser::{dom, lane::LiveLane},
    };
    use dioxus::prelude::*;
    use std::{cell::Cell, rc::Rc};
    use wasm_bindgen::JsCast;
    use web_sys::{Element as WebElement, Event, HtmlElement};

    const TARGET_SELECTOR: &str = "button,a[href],[data-cursor-target]";
    const TRACK_DURATION: f64 = 0.24;
    const TRACK_EASE: [f64; 4] = [0.22, 1.0, 0.36, 1.0];

    type TargetBox = (f64, f64, f64, f64);

    pub(super) struct CursorDriver {
        host: HtmlElement,
        marker: HtmlElement,
        x: Rc<LiveLane>,
        y: Rc<LiveLane>,
        width: Rc<LiveLane>,
        height: Rc<LiveLane>,
        active: Rc<Cell<bool>>,
        last_target: Rc<Cell<Option<TargetBox>>>,
        _listeners: [dom::Listener; 4],
        _resize: Option<dom::Resizes>,
    }

    impl CursorDriver {
        fn set_active(&self, active: bool) {
            self.active.set(active);
            if !active {
                self.x.stop();
                self.y.stop();
                self.width.stop();
                self.height.stop();
                if let Some((tx, ty, tw, th)) = self.last_target.get() {
                    let active_el = dom::document().and_then(|doc| doc.active_element());
                    let still_inside = active_el
                        .as_ref()
                        .is_some_and(|el| self.host.contains(Some(el)));
                    if still_inside {
                        self.x.jump(tx);
                        self.y.jump(ty);
                        self.width.jump(tw);
                        self.height.jump(th);
                    } else {
                        let _ = self.marker.style().set_property("opacity", "0");
                        self.last_target.set(None);
                    }
                }
            }
        }
    }

    impl Drop for CursorDriver {
        fn drop(&mut self) {
            self.x.stop();
            self.y.stop();
            self.width.stop();
            self.height.stop();
        }
    }

    fn apply_transform(marker: &HtmlElement, x: f64, y: f64) {
        let _ = marker
            .style()
            .set_property("transform", &format!("translateX({x}px) translateY({y}px)"));
    }

    pub(super) fn mount(
        host: HtmlElement,
        marker: HtmlElement,
        initial_active: bool,
    ) -> CursorDriver {
        let active = Rc::new(Cell::new(initial_active));
        let last_target = Rc::new(Cell::new(None::<TargetBox>));
        let pos = Rc::new(Cell::new((0.0_f64, 0.0_f64)));

        let x_mark = marker.clone();
        let x_pos = pos.clone();
        let x = Rc::new(LiveLane::new(0.0, move |value| {
            let (_, y) = x_pos.get();
            x_pos.set((value, y));
            apply_transform(&x_mark, value, y);
        }));

        let y_mark = marker.clone();
        let y_pos = pos.clone();
        let y = Rc::new(LiveLane::new(0.0, move |value| {
            let (x, _) = y_pos.get();
            y_pos.set((x, value));
            apply_transform(&y_mark, x, value);
        }));

        let w_mark = marker.clone();
        let width = Rc::new(LiveLane::new(0.0, move |value| {
            let _ = w_mark.style().set_property("width", &format!("{value}px"));
        }));

        let h_mark = marker.clone();
        let height = Rc::new(LiveLane::new(0.0, move |value| {
            let _ = h_mark.style().set_property("height", &format!("{value}px"));
        }));

        let make_target_handler = || {
            let host = host.clone();
            let marker = marker.clone();
            let active = active.clone();
            let last_target = last_target.clone();
            let x = x.clone();
            let y = y.clone();
            let width = width.clone();
            let height = height.clone();
            move |event: Event| {
                let Some(target) = event
                    .target()
                    .and_then(|node| node.dyn_into::<WebElement>().ok())
                else {
                    return;
                };
                let Ok(Some(item)) = target.closest(TARGET_SELECTOR) else {
                    return;
                };
                if !host.contains(Some(&item)) || item.matches(":disabled").unwrap_or(false) {
                    return;
                }
                let box_rect = host.get_bounding_client_rect();
                let item_rect = item.get_bounding_client_rect();
                let (tx, ty, tw, th) = target_rect(
                    Rect {
                        left: box_rect.left(),
                        top: box_rect.top(),
                        width: box_rect.width(),
                        height: box_rect.height(),
                    },
                    f64::from(host.client_width()),
                    f64::from(host.client_height()),
                    Rect {
                        left: item_rect.left(),
                        top: item_rect.top(),
                        width: item_rect.width(),
                        height: item_rect.height(),
                    },
                );
                last_target.set(Some((tx, ty, tw, th)));
                let _ = marker.style().set_property("opacity", "1");
                let transition = if active.get() {
                    Transition::tween(TRACK_DURATION, TRACK_EASE)
                } else {
                    Transition::INSTANT
                };
                x.stop();
                y.stop();
                width.stop();
                height.stop();
                x.to(tx, transition, || {});
                y.to(ty, transition, || {});
                width.to(tw, transition, || {});
                height.to(th, transition, || {});
            }
        };

        let make_hide_handler = || {
            let host = host.clone();
            let marker = marker.clone();
            let last_target = last_target.clone();
            move |_event: Event| {
                let active_el = dom::document().and_then(|doc| doc.active_element());
                let still_inside = active_el.as_ref().is_some_and(|el| host.contains(Some(el)));
                if !still_inside {
                    last_target.set(None);
                    let _ = marker.style().set_property("opacity", "0");
                }
            }
        };

        let listeners = [
            dom::listen(&host, "pointerover", make_target_handler()),
            dom::listen(&host, "focusin", make_target_handler()),
            dom::listen(&host, "pointerleave", make_hide_handler()),
            dom::listen(&host, "focusout", make_hide_handler()),
        ];

        let resize = dom::Resizes::new({
            let marker = marker.clone();
            let last_target = last_target.clone();
            let x = x.clone();
            let y = y.clone();
            let width = width.clone();
            let height = height.clone();
            move |_| {
                x.stop();
                y.stop();
                width.stop();
                height.stop();
                last_target.set(None);
                let _ = marker.style().set_property("opacity", "0");
            }
        });
        if let Some(observer) = &resize {
            observer.observe(&host);
        }

        CursorDriver {
            host,
            marker,
            x,
            y,
            width,
            height,
            active,
            last_target,
            _listeners: listeners,
            _resize: resize,
        }
    }

    pub(super) fn use_target_cursor(
        watch_visibility: Mount,
        stage: ReadSignal<Stage>,
        paused: bool,
    ) -> (Mount, Mount) {
        let mut host = use_signal(|| None::<HtmlElement>);
        let mut mark = use_signal(|| None::<HtmlElement>);
        let mut owner = use_hook(|| CopyValue::new(None::<CursorDriver>));
        let mut paused_sig = use_signal(|| paused);

        use_effect(use_reactive(&paused, move |value| {
            if *paused_sig.peek() != value {
                paused_sig.set(value);
            }
        }));

        use_effect(move || {
            let current = stage();
            let active = current.enabled && current.in_view && !paused_sig();
            if let Some(driver) = owner.peek().as_ref() {
                driver.set_active(active);
            }
        });

        use_effect(move || {
            owner.set(None);
            if let (Some(host_el), Some(mark_el)) = (host(), mark()) {
                let current = *stage.peek();
                let active = current.enabled && current.in_view && !*paused_sig.peek();
                owner.set(Some(mount(host_el, mark_el, active)));
            }
        });

        let on_host_mount = use_callback(move |event: MountedEvent| {
            watch_visibility.call(event.clone());
            let element = event.data().downcast::<WebElement>().cloned();
            host.set(element.map(|el| el.unchecked_into()));
        });

        let on_mark_mount = use_callback(move |event: MountedEvent| {
            let element = event.data().downcast::<WebElement>().cloned();
            mark.set(element.map(|el| el.unchecked_into()));
        });

        (on_host_mount, on_mark_mount)
    }
}

#[cfg(test)]
mod tests {
    use super::{Rect, target_rect};

    #[test]
    fn computes_local_rect_with_margin_and_scale() {
        let (x, y, w, h) = target_rect(
            Rect {
                left: 100.0,
                top: 200.0,
                width: 200.0,
                height: 100.0,
            },
            400.0,
            200.0,
            Rect {
                left: 120.0,
                top: 210.0,
                width: 50.0,
                height: 20.0,
            },
        );
        assert_eq!((x, y, w, h), (34.0, 14.0, 112.0, 52.0));
    }

    #[test]
    fn guards_zero_width_and_height_boxes() {
        let (x, y, w, h) = target_rect(
            Rect {
                left: 0.0,
                top: 0.0,
                width: 0.0,
                height: 0.0,
            },
            0.0,
            0.0,
            Rect {
                left: 10.0,
                top: 20.0,
                width: 30.0,
                height: 40.0,
            },
        );
        assert_eq!((x, y, w, h), (-6.0, -6.0, 12.0, 12.0));
    }
}
