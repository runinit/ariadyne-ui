//! Browser driver for overlay positioning and top-layer popover presentation.

use super::{
    dom::{self, ElementExt, Listener, Resizes, StyleExt},
    frame::{self, Ticker},
    overlay::call_popover_method,
};
use crate::position::{PositionOptions, Rect, compute_position};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use web_sys::{Event, HtmlElement};

/// Anchor target for overlay positioning: either a DOM element or a viewport coordinate.
#[derive(Clone, Debug, PartialEq)]
pub enum OverlayAnchor {
    /// Anchor to a DOM element's bounding rect.
    Element(HtmlElement),
    /// Anchor to a virtual 0×0 point in viewport coordinates (e.g. a context-menu click).
    Point(f64, f64),
}

/// Configuration for positioning a `[data-radix-popper-content-wrapper]` around an anchor.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PositionConfig {
    /// Placement, offsets, collision and arrow options.
    pub options: PositionOptions,
    /// Prefix used for Radix content variables, e.g. `"popover"` writes
    /// `--radix-popover-content-transform-origin`, `--radix-popover-content-available-width`, etc.
    pub prefix: &'static str,
    /// Whether to present the wrapper in the browser top layer via `showPopover()`.
    pub portal: bool,
    /// Whether to hide the wrapper when its anchor is completely clipped by the viewport.
    pub hide_when_detached: bool,
    /// Whether to mirror `data-radix-popper-side` and `data-radix-popper-align` onto the anchor.
    pub write_anchor_attrs: bool,
}

/// Keeps an overlay positioned and (when `portal` is true) open in the browser top layer until
/// dropped.
pub(crate) struct PositionGuard {
    anchor: OverlayAnchor,
    write_anchor_attrs: bool,
    wrapper: HtmlElement,
    portal: bool,
    _resizes: Option<Resizes>,
    _window_resize: Option<Listener>,
    _scroll: Option<Listener>,
    _pending: Rc<RefCell<Option<Ticker>>>,
}

impl Drop for PositionGuard {
    fn drop(&mut self) {
        if self.write_anchor_attrs
            && let OverlayAnchor::Element(anchor) = &self.anchor
        {
            let _ = anchor.remove_attribute("data-radix-popper-side");
            let _ = anchor.remove_attribute("data-radix-popper-align");
        }
        self.wrapper.style_to("visibility", "");
        self.wrapper.style_to("pointer-events", "");
        if self.portal {
            call_popover_method(&self.wrapper, "hidePopover");
        }
    }
}

fn viewport_rect() -> Rect {
    let doc_el = dom::document().and_then(|d| d.document_element());
    let window = dom::window();
    let width = doc_el
        .as_ref()
        .map(|el| el.client_width() as f64)
        .filter(|&w| w > 0.0)
        .or_else(|| window.as_ref()?.inner_width().ok()?.as_f64())
        .unwrap_or(0.0);
    let height = doc_el
        .as_ref()
        .map(|el| el.client_height() as f64)
        .filter(|&h| h > 0.0)
        .or_else(|| window.as_ref()?.inner_height().ok()?.as_f64())
        .unwrap_or(0.0);
    Rect::new(0.0, 0.0, width, height)
}

fn dpr() -> f64 {
    dom::window()
        .map(|w| w.device_pixel_ratio())
        .filter(|&r| r.is_finite() && r > 0.0)
        .unwrap_or(1.0)
}

fn measure_and_apply(
    anchor: &OverlayAnchor,
    wrapper: &HtmlElement,
    content: &HtmlElement,
    config: PositionConfig,
) {
    let anchor_rect = match anchor {
        OverlayAnchor::Element(el) => {
            let a = el.get_bounding_client_rect();
            Rect::new(a.left(), a.top(), a.width(), a.height())
        }
        OverlayAnchor::Point(x, y) => Rect::new(*x, *y, 0.0, 0.0),
    };
    let viewport = viewport_rect();
    let ratio = dpr();
    let rtl = content.computed("direction") == "rtl";
    let z_index = content.computed("z-index");
    let mut options = config.options;
    options.rtl = rtl;

    // Re-measure up to 3 passes so content constrained by `--radix-popper-available-height`
    // settles just like Floating UI's `size` reset loop.
    let mut prev_size = (0.0_f64, 0.0_f64);
    let mut prev_vars = (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    let mut pos = None;
    let mut measured = wrapper.get_bounding_client_rect();
    for pass in 0..3 {
        let floating_rect = Rect::new(0.0, 0.0, measured.width(), measured.height());
        let computed = compute_position(anchor_rect, floating_rect, viewport, ratio, &options);
        let next_vars = (
            computed.available_width,
            computed.available_height,
            computed.anchor_width,
            computed.anchor_height,
        );
        let vars_changed = next_vars != prev_vars;
        if vars_changed {
            wrapper.style_to(
                "--radix-popper-available-width",
                &format!("{}px", computed.available_width),
            );
            wrapper.style_to(
                "--radix-popper-available-height",
                &format!("{}px", computed.available_height),
            );
            wrapper.style_to(
                "--radix-popper-anchor-width",
                &format!("{}px", computed.anchor_width),
            );
            wrapper.style_to(
                "--radix-popper-anchor-height",
                &format!("{}px", computed.anchor_height),
            );
            prev_vars = next_vars;
        }
        let size = (floating_rect.width, floating_rect.height);
        pos = Some(computed);
        if !vars_changed
            || (pass > 0
                && (size.0 - prev_size.0).abs() < 0.01
                && (size.1 - prev_size.1).abs() < 0.01)
        {
            break;
        }
        prev_size = size;
        measured = wrapper.get_bounding_client_rect();
        if (measured.width() - size.0).abs() < 0.01 && (measured.height() - size.1).abs() < 0.01 {
            break;
        }
    }

    let Some(pos) = pos else { return };

    wrapper.style_to("transform", &format!("translate({}px, {}px)", pos.x, pos.y));
    if ratio >= 1.5 {
        wrapper.style_to("will-change", "transform");
    } else {
        wrapper.style_to("will-change", "");
    }
    wrapper.style_to("z-index", &z_index);
    wrapper.style_to(
        "--radix-popper-transform-origin",
        &format!("{} {}", pos.transform_origin_x, pos.transform_origin_y),
    );
    if config.hide_when_detached && pos.reference_hidden {
        wrapper.style_to("visibility", "hidden");
        wrapper.style_to("pointer-events", "none");
    } else {
        wrapper.style_to("visibility", "");
        wrapper.style_to("pointer-events", "");
    }

    if config.write_anchor_attrs
        && let OverlayAnchor::Element(el) = anchor
    {
        el.attr("data-radix-popper-side", pos.side.as_str());
        el.attr("data-radix-popper-align", pos.align.as_str());
    }
    content.attr("data-side", pos.side.as_str());
    content.attr("data-align", pos.align.as_str());
}

/// Mounts positioning and optional top-layer presentation on `wrapper` for `content` anchored to
/// `anchor`.
pub(crate) fn mount(
    anchor: OverlayAnchor,
    wrapper: HtmlElement,
    content: HtmlElement,
    config: PositionConfig,
) -> PositionGuard {
    if config.portal {
        call_popover_method(&wrapper, "showPopover");
    }

    // Write static wrapper/content properties once on mount rather than on every scroll event.
    wrapper.style_to("position", "fixed");
    wrapper.style_to("left", "0px");
    wrapper.style_to("top", "0px");
    wrapper.style_to("min-width", "max-content");
    let prefix = config.prefix;
    content.style_to(
        &format!("--radix-{prefix}-content-transform-origin"),
        "var(--radix-popper-transform-origin)",
    );
    content.style_to(
        &format!("--radix-{prefix}-content-available-width"),
        "var(--radix-popper-available-width)",
    );
    content.style_to(
        &format!("--radix-{prefix}-content-available-height"),
        "var(--radix-popper-available-height)",
    );
    content.style_to(
        &format!("--radix-{prefix}-trigger-width"),
        "var(--radix-popper-anchor-width)",
    );
    content.style_to(
        &format!("--radix-{prefix}-trigger-height"),
        "var(--radix-popper-anchor-height)",
    );

    let updating = Rc::new(Cell::new(false));
    let update = {
        let (anchor, wrapper, content, updating) = (
            anchor.clone(),
            wrapper.clone(),
            content.clone(),
            updating.clone(),
        );
        Rc::new(move || {
            if updating.get() {
                return;
            }
            updating.set(true);
            measure_and_apply(&anchor, &wrapper, &content, config);
            updating.set(false);
        })
    };

    update();

    let pending: Rc<RefCell<Option<Ticker>>> = Rc::new(RefCell::new(None));
    let schedule = {
        let pending = pending.clone();
        let update = update.clone();
        Rc::new(move || {
            if pending.borrow().is_some() {
                return;
            }
            let pending_cb = pending.clone();
            let update_cb = update.clone();
            let ticker = frame::repeat(move |_| {
                pending_cb.borrow_mut().take();
                update_cb();
            });
            *pending.borrow_mut() = Some(ticker);
        })
    };

    let resizes = {
        let update = update.clone();
        Resizes::new(move |_| update()).inspect(|observer| {
            if let OverlayAnchor::Element(el) = &anchor {
                observer.observe(el);
            }
            observer.observe(&wrapper);
            observer.observe(&content);
        })
    };

    let (window_resize, scroll) = match dom::window() {
        Some(window) => {
            let on_resize = {
                let schedule = schedule.clone();
                dom::listen(&window, "resize", move |_: Event| schedule())
            };
            let on_scroll = {
                let schedule = schedule.clone();
                dom::capture(&window, "scroll", move |_: Event| schedule())
            };
            (Some(on_resize), Some(on_scroll))
        }
        None => (None, None),
    };

    PositionGuard {
        anchor,
        write_anchor_attrs: config.write_anchor_attrs,
        wrapper,
        portal: config.portal,
        _resizes: resizes,
        _window_resize: window_resize,
        _scroll: scroll,
        _pending: pending,
    }
}
