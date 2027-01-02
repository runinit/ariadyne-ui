//! Browser driver for overlay positioning and top-layer popover presentation.

use super::{
    dom::{self, ElementExt, Listener, Resizes, StyleExt},
    frame::{self, Ticker},
    overlay::call_popover_method,
};
use crate::position::{
    ComputedPosition, PositionOptions, Rect, Side, compute_position, intersect_iframe_viewport,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    Document, Element, Event, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, Window,
};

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
#[doc(hidden)]
#[allow(missing_docs)]
pub struct PositionConfig {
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
#[doc(hidden)]
#[allow(missing_docs)]
pub struct PositionGuard {
    anchor: OverlayAnchor,
    write_anchor_attrs: bool,
    wrapper: HtmlElement,
    portal: bool,
    _resizes: Option<Resizes>,
    _movement: Rc<RefCell<Option<AnchorMovement>>>,
    _window_resize: Option<Listener>,
    _scroll: Option<Listener>,
    _ancestor_listeners: Vec<Listener>,
    _pending: Rc<RefCell<Option<Ticker>>>,
}

// Observe the anchor through a viewport cropped to its current bounds. A translation
// then crosses an intersection threshold even if neither element changed size.
struct AnchorMovement {
    state: Rc<RefCell<AnchorMovementState>>,
}

struct AnchorMovementState {
    target: Element,
    observer: Option<IntersectionObserver>,
    callback: Option<Closure<dyn FnMut(js_sys::Array)>>,
    rect: Rect,
    viewport: Rect,
    threshold: f64,
}

impl AnchorMovement {
    // shortcut: fully clipped anchors update on reappearance; upgrade if hidden-anchor tracking is required.
    fn new(target: Element, rect: Rect, viewport: Rect, update: Rc<dyn Fn()>) -> Option<Self> {
        let state = Rc::new(RefCell::new(AnchorMovementState {
            target,
            observer: None,
            callback: None,
            rect: Rect::default(),
            viewport: Rect::default(),
            threshold: 1.0,
        }));
        let weak = Rc::downgrade(&state);
        let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let Some(state) = weak.upgrade() else { return };
            let Some(entry) = entries
                .iter()
                .last()
                .and_then(|entry| entry.dyn_into::<IntersectionObserverEntry>().ok())
            else {
                return;
            };
            let bounds = entry.bounding_client_rect();
            let current = Rect::new(bounds.left(), bounds.top(), bounds.width(), bounds.height());
            let (previous, viewport, threshold) = {
                let state = state.borrow();
                (state.rect, state.viewport, state.threshold)
            };
            if current != previous {
                update();
            } else if (threshold - entry.intersection_ratio()).abs() > f64::EPSILON {
                // A clipped anchor needs its actual ratio as the movement threshold.
                Self::observe(&state, previous, viewport, entry.intersection_ratio());
            }
        });
        state.borrow_mut().callback = Some(callback);
        Self::observe(&state, rect, viewport, 1.0).then_some(Self { state })
    }

    fn observe(
        state: &Rc<RefCell<AnchorMovementState>>,
        rect: Rect,
        viewport: Rect,
        threshold: f64,
    ) -> bool {
        let mut state = state.borrow_mut();
        let options = IntersectionObserverInit::new();
        // Margins are in the anchor document's viewport, even inside an offset iframe.
        // web-sys types the root as Element only, but the browser also accepts Document.
        if let Some(doc) = state.target.owner_document() {
            let _ = js_sys::Reflect::set(&options, &"root".into(), &doc);
        }
        options.set_root_margin(&format!(
            "{}px {}px {}px {}px",
            -rect.y.floor(),
            (rect.x + rect.width).ceil() - viewport.width,
            (rect.y + rect.height).ceil() - viewport.height,
            -rect.x.floor(),
        ));
        let thresholds = js_sys::Array::new();
        for value in [
            (threshold - 0.00001).max(0.0),
            threshold,
            (threshold + 0.00001).min(1.0),
        ] {
            thresholds.push(&JsValue::from_f64(value));
        }
        options.set_threshold(&thresholds);
        let Some(callback) = &state.callback else {
            return false;
        };
        let Ok(observer) =
            IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
        else {
            return false;
        };
        if let Some(old) = state.observer.take() {
            let _ = old.take_records();
            old.disconnect();
        }
        observer.observe(&state.target);
        state.observer = Some(observer);
        state.rect = rect;
        state.viewport = viewport;
        state.threshold = threshold;
        true
    }
}

impl Drop for AnchorMovement {
    fn drop(&mut self) {
        if let Some(observer) = self.state.borrow_mut().observer.take() {
            let _ = observer.take_records();
            observer.disconnect();
        }
    }
}

impl PositionGuard {
    /// Repositioning the same open popover must not dismiss it or move focus.
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn release_for_update(mut self, wrapper: &HtmlElement, portal: bool) {
        if portal && self.wrapper == *wrapper {
            self.portal = false;
        }
    }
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

const MAX_IFRAME_DEPTH: usize = 8;

fn local_viewport_rect(window: &Window) -> Rect {
    let doc_el = js_sys::Reflect::get(window, &JsValue::from_str("document"))
        .ok()
        .and_then(|doc| doc.dyn_into::<Document>().ok())
        .and_then(|doc| doc.document_element());
    let width = doc_el
        .as_ref()
        .map(|el| el.client_width() as f64)
        .filter(|&w| w > 0.0)
        .or_else(|| window.inner_width().ok()?.as_f64())
        .unwrap_or(0.0);
    let height = doc_el
        .as_ref()
        .map(|el| el.client_height() as f64)
        .filter(|&h| h > 0.0)
        .or_else(|| window.inner_height().ok()?.as_f64())
        .unwrap_or(0.0);
    Rect::new(0.0, 0.0, width, height)
}

fn frame_content_rect(frame: &Element) -> Rect {
    let rect = frame.get_bounding_client_rect();
    let border_left = frame.client_left() as f64;
    let border_top = frame.client_top() as f64;
    if border_left == 0.0 && border_top == 0.0 {
        return Rect::new(rect.left(), rect.top(), rect.width(), rect.height());
    }
    let cw = frame.client_width() as f64;
    let ch = frame.client_height() as f64;
    let width = if cw > 0.0 {
        cw.min((rect.width() - border_left).max(0.0))
    } else {
        (rect.width() - 2.0 * border_left).max(0.0)
    };
    let height = if ch > 0.0 {
        ch.min((rect.height() - border_top).max(0.0))
    } else {
        (rect.height() - 2.0 * border_top).max(0.0)
    };
    Rect::new(
        rect.left() + border_left,
        rect.top() + border_top,
        width,
        height,
    )
}

/// Collects `(parent_window, frame_element)` pairs for same-origin ancestor iframes, ordered
/// from innermost parent to outermost ancestor (up to `MAX_IFRAME_DEPTH`).
fn same_origin_ancestors(start: &Window) -> Vec<(Window, Element)> {
    let mut ancestors = Vec::new();
    let mut current = start.clone();
    for _ in 0..MAX_IFRAME_DEPTH {
        let Ok(Some(parent)) = current.parent() else {
            break;
        };
        if parent == current {
            break;
        }
        // `frameElement` is null (or throws) across cross-origin boundaries. Check
        // `parent.document` via `Reflect::get` so unusual sandboxes or `document.domain`
        // mismatches degrade cleanly without throwing.
        let Ok(Some(frame_el)) = current.frame_element() else {
            break;
        };
        let accessible = js_sys::Reflect::get(&parent, &JsValue::from_str("document"))
            .ok()
            .and_then(|doc| doc.dyn_into::<Document>().ok())
            .is_some();
        if !accessible {
            break;
        }
        ancestors.push((parent.clone(), frame_el));
        current = parent;
    }
    ancestors
}

fn viewport_rect(ancestors: &[(Window, Element)], local: Rect) -> Rect {
    let Some((top_parent, _)) = ancestors.last() else {
        return local;
    };
    // Fold outermost -> innermost so each nested iframe is clipped against its parent's visible
    // intersection rather than assuming the full iframe rectangle is on screen.
    let mut visible = local_viewport_rect(top_parent);
    for (idx, (_, frame_el)) in ancestors.iter().enumerate().rev() {
        let child_vp = idx
            .checked_sub(1)
            .and_then(|prev| ancestors.get(prev))
            .map_or(local, |(parent, _)| local_viewport_rect(parent));
        let frame_rect = frame_content_rect(frame_el);
        visible = intersect_iframe_viewport(child_vp, frame_rect, visible);
    }
    visible
}

fn dpr() -> f64 {
    dom::window()
        .map(|w| w.device_pixel_ratio())
        .filter(|&r| r.is_finite() && r > 0.0)
        .unwrap_or(1.0)
}

fn parse_transform_scale(text: &str, name: &str) -> (f64, f64) {
    let Some(start) = text.find(name) else {
        return (1.0, 1.0);
    };
    let rest = &text[start + name.len()..];
    let end = rest.find(')').unwrap_or(rest.len());
    let values: Vec<f64> = rest[..end]
        .split([',', ' '])
        .filter_map(|value| value.trim().parse().ok())
        .collect();
    let Some(x) = values
        .first()
        .copied()
        .filter(|x| x.is_finite() && *x > 0.0)
    else {
        return (1.0, 1.0);
    };
    let y = values
        .get(1)
        .copied()
        .filter(|y| y.is_finite() && *y > 0.0)
        .unwrap_or(x);
    (x, y)
}

/// Border-box size in layout pixels, ignoring inline scale/transform animations.
fn unscaled_size(el: &HtmlElement, width: f64, height: f64) -> (f64, f64) {
    let (mut sx, mut sy) = (1.0, 1.0);
    let scale = el.inline("scale");
    if !scale.is_empty() {
        let values: Vec<f64> = scale
            .split_whitespace()
            .filter_map(|value| value.parse().ok())
            .collect();
        if let Some(x) = values
            .first()
            .copied()
            .filter(|x| x.is_finite() && *x > 0.0)
        {
            let y = values
                .get(1)
                .copied()
                .filter(|y| y.is_finite() && *y > 0.0)
                .unwrap_or(x);
            sx *= x;
            sy *= y;
        }
    }
    let transform = el.inline("transform");
    if !transform.is_empty() {
        let (x, y) = parse_transform_scale(&transform, "scale(");
        sx *= x;
        sy *= y;
    }
    (width / sx, height / sy)
}

type MeasuredSizes = ((f64, f64), (f64, f64), (f64, f64));

#[allow(clippy::too_many_arguments)]
fn needs_remeasure_pass(
    prefix: &str,
    vars_changed: bool,
    previously_constrained: bool,
    floating_width: f64,
    floating_height: f64,
    available_width: f64,
    available_height: f64,
    anchor_width: f64,
    popover_uses_anchor_width: bool,
) -> bool {
    if !vars_changed {
        return false;
    }
    let constrained_now =
        floating_height > available_height - 1.0 || floating_width > available_width - 1.0;
    let anchor_width_dep = (prefix == "select" && floating_width < anchor_width - 0.5)
        || (prefix == "popover"
            && popover_uses_anchor_width
            && (floating_width - anchor_width).abs() >= 0.5);
    constrained_now || previously_constrained || anchor_width_dep
}

fn popper_vars(computed: &ComputedPosition) -> [(&'static str, String); 4] {
    [
        (
            "--radix-popper-available-width",
            format!("{}px", computed.available_width),
        ),
        (
            "--radix-popper-available-height",
            format!("{}px", computed.available_height),
        ),
        (
            "--radix-popper-anchor-width",
            format!("{}px", computed.anchor_width),
        ),
        (
            "--radix-popper-anchor-height",
            format!("{}px", computed.anchor_height),
        ),
    ]
}

fn write_prefix_aliases(content: &HtmlElement, prefix: &str) {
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
}

fn write_origin(
    style: &web_sys::CssStyleDeclaration,
    cache: &mut dom::CachedStyle,
    pos: &ComputedPosition,
) {
    cache.set(
        style,
        "--radix-popper-transform-origin",
        &format!("{} {}", pos.transform_origin_x, pos.transform_origin_y),
    );
}

fn write_popper_vars(
    style: &web_sys::CssStyleDeclaration,
    cache: &mut dom::CachedStyle,
    vars: &[(&'static str, String)],
) {
    for (name, value) in vars {
        cache.set(style, name, value);
    }
}

fn portal_seed(
    anchor: Rect,
    viewport: Rect,
    options: &PositionOptions,
) -> Option<ComputedPosition> {
    let padding = options.collision_padding;
    let top = anchor.y - viewport.y - padding.top;
    let bottom = viewport.y + viewport.height - padding.bottom - anchor.y - anchor.height;
    let left = anchor.x - viewport.x - padding.left;
    let right = viewport.x + viewport.width - padding.right - anchor.x - anchor.width;
    let (preferred, opposite) = match options.side {
        Side::Top => (top, bottom),
        Side::Bottom => (bottom, top),
        Side::Left => (left, right),
        Side::Right => (right, left),
    };
    // Avoid seeding a constraint when the opposite side has more natural room.
    if preferred < 0.0 || preferred < opposite {
        return None;
    }
    let pos = compute_position(anchor, Rect::default(), viewport, 1.0, options);
    (pos.side == options.side && pos.align == options.align && !pos.reference_hidden).then_some(pos)
}

#[allow(clippy::too_many_arguments)]
fn measure_and_apply(
    anchor: &OverlayAnchor,
    wrapper: &HtmlElement,
    content: &HtmlElement,
    wrapper_cache: &RefCell<dom::CachedStyle>,
    config: PositionConfig,
    rtl: bool,
    z_index: &str,
    wrote_prefix_aliases: &Cell<bool>,
    prev_constrained: &Cell<bool>,
    ancestors: &[(Window, Element)],
) -> Option<(MeasuredSizes, Rect, Rect)> {
    let (anchor_rect, anchor_size) = match anchor {
        OverlayAnchor::Element(el) => {
            let a = el.get_bounding_client_rect();
            (
                Rect::new(a.left(), a.top(), a.width(), a.height()),
                unscaled_size(el, a.width(), a.height()),
            )
        }
        OverlayAnchor::Point(x, y) => (Rect::new(*x, *y, 0.0, 0.0), (0.0, 0.0)),
    };
    let local_viewport = local_viewport_rect(&dom::window()?);
    let viewport = viewport_rect(ancestors, local_viewport);
    let ratio = dpr();
    let mut options = config.options;
    options.rtl = rtl;

    // Read phase: measure before writing any inherited custom properties or transform.
    let mut measured = wrapper.get_bounding_client_rect();
    let mut content_rect = content.get_bounding_client_rect();

    let floating_rect = Rect::new(0.0, 0.0, measured.width(), measured.height());
    let mut pos = compute_position(anchor_rect, floating_rect, viewport, ratio, &options);
    let next_vars = popper_vars(&pos);
    let wrapper_style = wrapper.style();
    let mut cache = wrapper_cache.borrow_mut();
    let vars_changed = !next_vars
        .iter()
        .all(|(name, value)| cache.matches(name, value));

    // Write phase: batch alias and popper variable writes.
    if !wrote_prefix_aliases.replace(true) {
        write_prefix_aliases(content, config.prefix);
    }
    if vars_changed {
        write_popper_vars(&wrapper_style, &mut cache, &next_vars);
    }

    let popover_uses_anchor_width = config.prefix == "popover"
        && content.is(r#".v-multi-select__popover,[data-slot="combobox-content"]"#);
    let need_remeasure = needs_remeasure_pass(
        config.prefix,
        vars_changed,
        prev_constrained.get(),
        floating_rect.width,
        floating_rect.height,
        pos.available_width,
        pos.available_height,
        pos.anchor_width,
        popover_uses_anchor_width,
    );
    prev_constrained.set(
        measured.height() > pos.available_height - 1.0
            || measured.width() > pos.available_width - 1.0,
    );

    // Re-measure up to 2 extra passes (matching the prior 3-pass max) only when content is
    // constrained by the available size or depends on the anchor width.
    if need_remeasure {
        let mut last_vars = next_vars;
        let mut prev_size = (floating_rect.width, floating_rect.height);
        for _ in 0..2 {
            measured = wrapper.get_bounding_client_rect();
            let size = (measured.width(), measured.height());
            let size_changed =
                (size.0 - prev_size.0).abs() >= 0.01 || (size.1 - prev_size.1).abs() >= 0.01;
            if !size_changed {
                break;
            }
            let rect = Rect::new(0.0, 0.0, size.0, size.1);
            pos = compute_position(anchor_rect, rect, viewport, ratio, &options);
            let vars = popper_vars(&pos);
            if vars != last_vars {
                write_popper_vars(&wrapper_style, &mut cache, &vars);
                last_vars = vars;
            }
            prev_constrained.set(
                measured.height() > pos.available_height - 1.0
                    || measured.width() > pos.available_width - 1.0,
            );
            content_rect = content.get_bounding_client_rect();
            prev_size = size;
        }
    }

    cache.set(
        &wrapper_style,
        "transform",
        &format!("translate({}px, {}px)", pos.x, pos.y),
    );
    if ratio >= 1.5 {
        cache.set(&wrapper_style, "will-change", "transform");
    } else {
        cache.set(&wrapper_style, "will-change", "");
    }
    cache.set(&wrapper_style, "z-index", z_index);
    write_origin(&wrapper_style, &mut cache, &pos);
    if config.hide_when_detached && pos.reference_hidden {
        cache.set(&wrapper_style, "visibility", "hidden");
        cache.set(&wrapper_style, "pointer-events", "none");
    } else {
        cache.set(&wrapper_style, "visibility", "");
        cache.set(&wrapper_style, "pointer-events", "");
    }
    drop(cache);

    if config.write_anchor_attrs
        && let OverlayAnchor::Element(el) = anchor
    {
        el.attr("data-radix-popper-side", pos.side.as_str());
        el.attr("data-radix-popper-align", pos.align.as_str());
    }
    content.attr("data-side", pos.side.as_str());
    content.attr("data-align", pos.align.as_str());
    let wrapper_size = unscaled_size(wrapper, measured.width(), measured.height());
    let content_size = unscaled_size(content, content_rect.width(), content_rect.height());
    Some((
        (anchor_size, wrapper_size, content_size),
        anchor_rect,
        local_viewport,
    ))
}

/// Mounts positioning and optional top-layer presentation on `wrapper` for `content` anchored to
/// `anchor`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount(
    anchor: OverlayAnchor,
    wrapper: HtmlElement,
    content: HtmlElement,
    config: PositionConfig,
) -> PositionGuard {
    // Write static wrapper box properties while the wrapper is still display: none.
    let wrapper_cache = Rc::new(RefCell::new(dom::CachedStyle::new()));
    {
        let wrapper_style = wrapper.style();
        let mut cache = wrapper_cache.borrow_mut();
        cache.set(&wrapper_style, "position", "fixed");
        cache.set(&wrapper_style, "left", "0px");
        cache.set(&wrapper_style, "top", "0px");
        cache.set(&wrapper_style, "min-width", "max-content");
    }
    let ancestors = Rc::new(
        dom::window()
            .map(|window| same_origin_ancestors(&window))
            .unwrap_or_default(),
    );
    let wrote_prefix_aliases = Rc::new(Cell::new(false));
    // Avoid a second subtree restyle. Always remeasure both boxes after showPopover.
    if config.portal
        && config.options.avoid_collisions
        && !wrapper.is(":popover-open")
        && let OverlayAnchor::Element(el) = &anchor
        && let Some(window) = dom::window()
    {
        let rect = el.get_bounding_client_rect();
        let anchor = Rect::new(rect.left(), rect.top(), rect.width(), rect.height());
        let viewport = viewport_rect(&ancestors, local_viewport_rect(&window));
        if let Some(pos) = portal_seed(anchor, viewport, &config.options) {
            write_prefix_aliases(&content, config.prefix);
            wrote_prefix_aliases.set(true);
            let wrapper_style = wrapper.style();
            let mut cache = wrapper_cache.borrow_mut();
            write_popper_vars(&wrapper_style, &mut cache, &popper_vars(&pos));
            // Top and left origins need the live panel height or width.
            if matches!(pos.side, Side::Bottom | Side::Right) {
                write_origin(&wrapper_style, &mut cache, &pos);
            }
        }
    }
    if config.portal {
        call_popover_method(&wrapper, "showPopover");
    }
    let computed =
        dom::window().and_then(|window| window.get_computed_style(&content).ok().flatten());
    let rtl = computed
        .as_ref()
        .and_then(|style| style.get_property_value("direction").ok())
        .unwrap_or_default()
        == "rtl";
    let z_index = computed
        .as_ref()
        .and_then(|style| style.get_property_value("z-index").ok())
        .unwrap_or_default();

    let prev_constrained = Rc::new(Cell::new(false));
    let updating = Rc::new(Cell::new(false));
    let sizes: Rc<RefCell<MeasuredSizes>> = Rc::new(RefCell::new((
        (0.0_f64, 0.0_f64),
        (0.0_f64, 0.0_f64),
        (0.0_f64, 0.0_f64),
    )));
    let measured_anchor = Rc::new(Cell::new(None::<(Rect, Rect)>));
    let movement = Rc::new(RefCell::new(None::<AnchorMovement>));
    let update = {
        let (anchor, wrapper, content, updating, sizes) = (
            anchor.clone(),
            wrapper.clone(),
            content.clone(),
            updating.clone(),
            sizes.clone(),
        );
        let (wrote_prefix_aliases, prev_constrained, ancestors) = (
            wrote_prefix_aliases.clone(),
            prev_constrained.clone(),
            ancestors.clone(),
        );
        let measured_anchor = measured_anchor.clone();
        let movement = Rc::downgrade(&movement);
        Rc::new(move || {
            if updating.get() {
                return;
            }
            updating.set(true);
            if let Some((measured, rect, viewport)) = measure_and_apply(
                &anchor,
                &wrapper,
                &content,
                &wrapper_cache,
                config,
                rtl,
                &z_index,
                &wrote_prefix_aliases,
                &prev_constrained,
                &ancestors,
            ) {
                *sizes.borrow_mut() = measured;
                measured_anchor.set(Some((rect, viewport)));
                if let Some(movement) = movement.upgrade()
                    && let Some(movement) = movement.borrow().as_ref()
                {
                    let changed = {
                        let state = movement.state.borrow();
                        state.rect != rect || state.viewport != viewport
                    };
                    if changed {
                        AnchorMovement::observe(&movement.state, rect, viewport, 1.0);
                    }
                }
            }
            updating.set(false);
        })
    };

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

    let anchor_target: Option<Element> = match &anchor {
        OverlayAnchor::Element(el) => Some(el.clone().unchecked_into()),
        OverlayAnchor::Point(_, _) => None,
    };
    update();
    if let (Some(target), Some((rect, viewport))) = (&anchor_target, measured_anchor.get()) {
        *movement.borrow_mut() =
            AnchorMovement::new(target.clone(), rect, viewport, schedule.clone());
    }
    let wrapper_target: Element = wrapper.clone().unchecked_into();
    let content_target: Element = content.clone().unchecked_into();
    let resizes = {
        let update = update.clone();
        let sizes = sizes.clone();
        let observe_anchor = anchor.clone();
        Resizes::tracked(move |entries| {
            let expected = *sizes.borrow();
            let differs = entries.iter().any(|(target, width, height)| {
                let expected = if anchor_target.as_ref().is_some_and(|el| el == target) {
                    Some(expected.0)
                } else if target == &wrapper_target {
                    Some(expected.1)
                } else if target == &content_target {
                    Some(expected.2)
                } else {
                    None
                };
                expected.is_some_and(|(measured_width, measured_height)| {
                    (width - measured_width).abs() >= 0.5 || (height - measured_height).abs() >= 0.5
                })
            });
            if differs {
                update();
            }
        })
        .inspect(|observer| {
            if let OverlayAnchor::Element(el) = &observe_anchor {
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

    let mut ancestor_listeners = Vec::with_capacity(ancestors.len() * 2);
    for (parent, _) in ancestors.iter() {
        let on_resize = {
            let schedule = schedule.clone();
            dom::listen(parent, "resize", move |_: Event| schedule())
        };
        let on_scroll = {
            let schedule = schedule.clone();
            dom::capture(parent, "scroll", move |_: Event| schedule())
        };
        ancestor_listeners.push(on_resize);
        ancestor_listeners.push(on_scroll);
    }

    PositionGuard {
        anchor,
        write_anchor_attrs: config.write_anchor_attrs,
        wrapper,
        portal: config.portal,
        _resizes: resizes,
        _movement: movement,
        _window_resize: window_resize,
        _scroll: scroll,
        _ancestor_listeners: ancestor_listeners,
        _pending: pending,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_seed_matches_live_variables_and_leaves_room_to_flip() {
        let viewport = Rect::new(10.0, 30.0, 400.0, 600.0);
        let options = PositionOptions {
            side_offset: 6.0,
            collision_padding: crate::position::Padding::new(4.0, 12.0, 16.0, 8.0),
            ..Default::default()
        };
        let anchor = Rect::new(15.0, 72.25, 123.5, 38.75);
        let menu = Rect::new(0.0, 0.0, 260.0, 310.0);
        let Some(seed) = portal_seed(anchor, viewport, &options) else {
            panic!("expected space below the anchor")
        };
        let live = compute_position(anchor, menu, viewport, 2.0, &options);
        assert_eq!(popper_vars(&seed), popper_vars(&live));
        assert_eq!(seed.transform_origin_x, live.transform_origin_x);
        assert_eq!(seed.transform_origin_y, live.transform_origin_y);

        let lower = Rect { y: 455.0, ..anchor };
        assert!(portal_seed(lower, viewport, &options).is_none());
        assert_eq!(
            compute_position(lower, menu, viewport, 2.0, &options).side,
            Side::Top
        );
    }

    #[test]
    fn portal_seed_respects_sides_alignment_and_opposite_room() {
        use crate::position::Align;
        let viewport = Rect::new(10.0, 30.0, 600.0, 600.0);
        let cases = [
            (Side::Top, Rect::new(270.0, 480.0, 60.0, 40.0)),
            (Side::Bottom, Rect::new(270.0, 120.0, 60.0, 40.0)),
            (Side::Left, Rect::new(480.0, 280.0, 60.0, 40.0)),
            (Side::Right, Rect::new(120.0, 280.0, 60.0, 40.0)),
        ];
        let menu = Rect::new(0.0, 0.0, 110.0, 110.0);
        for (side, anchor) in cases {
            for align in [Align::Start, Align::Center, Align::End] {
                for rtl in [false, true] {
                    let options = PositionOptions {
                        side,
                        align,
                        rtl,
                        side_offset: 6.0,
                        align_offset: 3.0,
                        collision_padding: crate::position::Padding::new(4.0, 12.0, 16.0, 8.0),
                        ..Default::default()
                    };
                    let seed =
                        portal_seed(anchor, viewport, &options).expect("room on preferred side");
                    let live = compute_position(anchor, menu, viewport, 2.0, &options);
                    assert_eq!((seed.side, seed.align), (live.side, live.align));
                    assert_eq!(
                        popper_vars(&seed),
                        popper_vars(&live),
                        "{side:?} {align:?} rtl={rtl}"
                    );
                    if matches!(side, Side::Bottom | Side::Right) {
                        assert_eq!(
                            (seed.transform_origin_x, seed.transform_origin_y),
                            (live.transform_origin_x, live.transform_origin_y)
                        );
                    }
                    let opposite = match side {
                        Side::Top => Side::Bottom,
                        Side::Bottom => Side::Top,
                        Side::Left => Side::Right,
                        Side::Right => Side::Left,
                    };
                    assert!(
                        portal_seed(
                            anchor,
                            viewport,
                            &PositionOptions {
                                side: opposite,
                                ..options
                            }
                        )
                        .is_none()
                    );
                }
            }
        }
    }

    #[test]
    fn remeasure_pass_only_runs_when_constrained_or_width_dependent() {
        // Unconstrained desktop menus skip the extra pass.
        assert!(!needs_remeasure_pass(
            "select", true, false, 220.0, 240.0, 800.0, 600.0, 220.0, false
        ));
        assert!(!needs_remeasure_pass(
            "dropdown", true, false, 200.0, 240.0, 800.0, 600.0, 220.0, false
        ));
        // Height or width collision triggers a re-measure pass.
        assert!(needs_remeasure_pass(
            "select", true, false, 200.0, 600.0, 800.0, 300.0, 220.0, false
        ));
        assert!(needs_remeasure_pass(
            "select", true, false, 800.0, 240.0, 400.0, 600.0, 220.0, false
        ));
        // Select narrower than its trigger is width dependent; at or above the trigger it is not.
        assert!(needs_remeasure_pass(
            "select", true, false, 180.0, 240.0, 800.0, 600.0, 220.0, false
        ));
        assert!(!needs_remeasure_pass(
            "select", true, false, 220.0, 240.0, 800.0, 600.0, 220.0, false
        ));
        // Popover width-dependent combobox/multi-select re-measures; an ordinary popover does not.
        assert!(needs_remeasure_pass(
            "popover", true, false, 180.0, 240.0, 800.0, 600.0, 220.0, true
        ));
        assert!(!needs_remeasure_pass(
            "popover", true, false, 180.0, 240.0, 800.0, 600.0, 220.0, false
        ));
        // Un-constraining after a previous constrained pass still re-measures once.
        assert!(needs_remeasure_pass(
            "select", true, true, 200.0, 240.0, 800.0, 600.0, 220.0, false
        ));
        // No variable change means no re-measure.
        assert!(!needs_remeasure_pass(
            "select", false, true, 600.0, 600.0, 400.0, 300.0, 220.0, false
        ));
    }
}
