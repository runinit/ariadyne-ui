//! Local pointer distance changes the variable font's real `wght` and `wdth` axes.
//!
//! Exports [`VariableProximity`] and [`VariableProximityVariant`]; shared sizing uses
//! [`ReferenceTextSize`] from [`super::reference_text`].

use super::reference_text::{ReferenceTextSize, bounded, graphemes, use_reference_text};
use crate::attributes::{merge, style};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

#[cfg(target_arch = "wasm32")]
use super::reference_text::proximity_weight;
#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{
    dom::{self, StyleExt},
    frame,
};
#[cfg(target_arch = "wasm32")]
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlElement, PointerEvent as WebPointerEvent};

/// Axis modulation mode for [`VariableProximity`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VariableProximityVariant {
    /// Modulate only the variable-font weight axis (`wght`) by pointer distance.
    #[default]
    Weight,
    /// Modulate both weight (`wght`) and width (`wdth`) axes by pointer distance.
    Pressure,
}

impl VariableProximityVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Weight => "weight",
            Self::Pressure => "pressure",
        }
    }

    fn rest_width(self) -> f64 {
        match self {
            Self::Weight => 100.0,
            Self::Pressure => 75.0,
        }
    }
}

/// Formats variable font axes matching upstream `"wght" <w>, "wdth" <d>`.
fn format_axes(weight: f64, width: f64) -> String {
    format!(r#""wght" {weight}, "wdth" {width}"#)
}

/// Splits `text` into contiguous whitespace runs and word runs matching `text.split(/(\s+)/)`.
fn split_text_runs(text: &str) -> Vec<(&str, bool)> {
    let mut runs = Vec::new();
    let mut chars = text.char_indices();
    let Some((mut start, first)) = chars.next() else {
        return runs;
    };
    let mut is_space = first.is_whitespace();
    for (idx, ch) in chars {
        let next_space = ch.is_whitespace();
        if next_space != is_space {
            runs.push((&text[start..idx], is_space));
            start = idx;
            is_space = next_space;
        }
    }
    runs.push((&text[start..], is_space));
    runs
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
struct PaintParams {
    running: bool,
    radius: f64,
    from: f64,
    to: f64,
    variant: VariableProximityVariant,
}

#[cfg(target_arch = "wasm32")]
fn paint_letters(host: &HtmlElement, params: PaintParams, point: Option<(f64, f64)>) {
    let Ok(letters) = host.query_selector_all("[data-proximity-letter]") else {
        return;
    };
    let len = letters.length() as usize;
    let width_from = params.variant.rest_width();
    // Batch all geometry reads before any `font-variation-settings` writes to prevent N forced
    // synchronous reflows per animation frame.
    let mut batch: Vec<(HtmlElement, f64)> = Vec::with_capacity(len);
    for index in 0..letters.length() {
        let Some(node) = letters.item(index) else {
            continue;
        };
        let Ok(letter) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let distance = match (point, params.running) {
            (Some((px, py)), true) => {
                let rect = letter.get_bounding_client_rect();
                (px - rect.x() - rect.width() / 2.0).hypot(py - rect.y() - rect.height() / 2.0)
            }
            _ => f64::INFINITY,
        };
        batch.push((letter, distance));
    }
    for (letter, distance) in batch {
        let weight = proximity_weight(distance, params.radius, params.from, params.to);
        let width = match params.variant {
            VariableProximityVariant::Pressure => {
                proximity_weight(distance, params.radius, width_from, 100.0)
            }
            VariableProximityVariant::Weight => 100.0,
        };
        letter.style_to("font-variation-settings", &format_axes(weight, width));
    }
}

/// Renders text whose individual graphemes shift variable-font axes as the pointer moves near.
///
/// An accessible copy of the full text stays in the DOM for assistive technology and survives
/// stillness, reduced motion, hidden tabs, and offscreen suspension.
#[component]
pub fn VariableProximity(
    /// Text phrase rendered both accessibly and as individual grapheme spans.
    text: ReadSignal<String>,
    /// Whether pointer distance adjusts weight only or both weight and width.
    #[props(default)]
    variant: ReadSignal<VariableProximityVariant>,
    /// Typographic stage size.
    #[props(default)]
    size: ReadSignal<ReferenceTextSize>,
    /// Suspends proximity updates when `true`.
    #[props(default)]
    paused: ReadSignal<bool>,
    /// Proximity radius in CSS pixels (clamped to `[1, 1000]` inside the weighting curve).
    #[props(default = 150.0)]
    radius: ReadSignal<f64>,
    /// Resting `wght` axis value, clamped to `[200, 800]` (defaults to `350`).
    #[props(default = 350.0)]
    from_weight: ReadSignal<f64>,
    /// Closest `wght` axis value, clamped to `[200, 800]` (defaults to `800`).
    #[props(default = 800.0)]
    to_weight: ReadSignal<f64>,
    /// Optional pointer-move handler called before proximity updates.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional pointer-leave handler called before axes reset to rest.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let ref_text = use_reference_text(paused());
    let text_val = text();
    let variant_val = variant();
    let size_val = size();
    #[cfg(target_arch = "wasm32")]
    let radius_val = radius();
    let from = bounded(from_weight(), 200.0, 800.0, 350.0);
    #[cfg(target_arch = "wasm32")]
    let to = bounded(to_weight(), 200.0, 800.0, 800.0);
    let is_running = (ref_text.running)();

    #[cfg(target_arch = "wasm32")]
    let host_ref: Rc<RefCell<Option<HtmlElement>>> = use_hook(|| Rc::new(RefCell::new(None)));
    #[cfg(target_arch = "wasm32")]
    let point: Rc<Cell<Option<(f64, f64)>>> = use_hook(|| Rc::new(Cell::new(None)));
    #[cfg(target_arch = "wasm32")]
    let pending: Rc<RefCell<Option<frame::Ticker>>> = use_hook(|| Rc::new(RefCell::new(None)));
    #[cfg(target_arch = "wasm32")]
    let params_cell: Rc<Cell<PaintParams>> = use_hook(|| {
        Rc::new(Cell::new(PaintParams {
            running: is_running,
            radius: radius_val,
            from,
            to,
            variant: variant_val,
        }))
    });
    #[cfg(target_arch = "wasm32")]
    {
        params_cell.set(PaintParams {
            running: is_running,
            radius: radius_val,
            from,
            to,
            variant: variant_val,
        });
        let pending_drop = pending.clone();
        use_drop(move || {
            let _ = pending_drop.borrow_mut().take();
        });
        let host_eff = host_ref.clone();
        let point_eff = point.clone();
        let params_eff = params_cell.clone();
        let pending_eff = pending.clone();
        use_effect(move || {
            let _ = text();
            let current = PaintParams {
                running: (ref_text.running)(),
                radius: radius(),
                from: bounded(from_weight(), 200.0, 800.0, 350.0),
                to: bounded(to_weight(), 200.0, 800.0, 800.0),
                variant: variant(),
            };
            params_eff.set(current);
            let _ = pending_eff.borrow_mut().take();
            if let Some(el) = host_eff.borrow().as_ref() {
                paint_letters(el, current, point_eff.get());
            }
        });
    }

    let vis_mount = ref_text.onmounted;
    #[cfg(target_arch = "wasm32")]
    let host_mount = host_ref.clone();
    #[cfg(target_arch = "wasm32")]
    let point_mount = point.clone();
    #[cfg(target_arch = "wasm32")]
    let params_mount = params_cell.clone();
    let on_mounted = use_callback(move |event: MountedEvent| {
        vis_mount.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<DomElement>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            if let Some(ref html_el) = el {
                paint_letters(html_el, params_mount.get(), point_mount.get());
            }
            *host_mount.borrow_mut() = el;
        }
    });

    #[cfg(target_arch = "wasm32")]
    let host_move = host_ref.clone();
    #[cfg(target_arch = "wasm32")]
    let point_move = point.clone();
    #[cfg(target_arch = "wasm32")]
    let pending_move = pending.clone();
    #[cfg(target_arch = "wasm32")]
    let params_move = params_cell.clone();
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointermove {
            caller.call(event.clone());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let data = event.data();
            let pe = data.downcast::<WebPointerEvent>();
            let current = params_move.get();
            if pe.is_some_and(|e| e.default_prevented())
                || data.pointer_type() == "touch"
                || !current.running
            {
                return;
            }
            let coords = pe.map_or_else(
                || {
                    let c = data.client_coordinates();
                    (c.x, c.y)
                },
                dom::position,
            );
            point_move.set(Some(coords));
            if pending_move.borrow().is_none() {
                let pending_cb = pending_move.clone();
                let host_cb = host_move.clone();
                let point_cb = point_move.clone();
                let params_cb = params_move.clone();
                let ticker = frame::repeat(move |_| {
                    // Dropping this handle ends the ticker after the single scheduled paint.
                    let _ = pending_cb.borrow_mut().take();
                    if let Some(el) = host_cb.borrow().as_ref() {
                        paint_letters(el, params_cb.get(), point_cb.get());
                    }
                });
                *pending_move.borrow_mut() = Some(ticker);
            }
        }
    });

    #[cfg(target_arch = "wasm32")]
    let host_leave = host_ref;
    #[cfg(target_arch = "wasm32")]
    let point_leave = point;
    #[cfg(target_arch = "wasm32")]
    let pending_leave = pending;
    #[cfg(target_arch = "wasm32")]
    let params_leave = params_cell;
    let on_pointer_leave = use_callback(move |event: PointerEvent| {
        if let Some(caller) = onpointerleave {
            caller.call(event);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = pending_leave.borrow_mut().take();
            point_leave.set(None);
            if let Some(el) = host_leave.borrow().as_ref() {
                paint_letters(el, params_leave.get(), None);
            }
        }
    });

    let base = attributes!(div {
        class: "v-variable-proximity",
        "data-slot": "variable-proximity",
        "data-variant": variant_val.as_str(),
        "data-size": size_val.as_str(),
        "data-running": if is_running { "true" } else { "false" },
        onmounted: on_mounted,
        onpointermove: on_pointer_move,
        onpointerleave: on_pointer_leave,
    });
    let merged = merge(vec![base, attributes]);

    let rest_axes = format_axes(from, variant_val.rest_width());
    let runs = split_text_runs(&text_val);

    rsx! {
        div {
            ..merged,
            span { class: "v-variable-proximity__accessible", "{text_val}" }
            span {
                "aria-hidden": "true",
                class: "v-variable-proximity__line",
                for (run_idx, (run, is_space)) in runs.into_iter().enumerate() {
                    if is_space {
                        "{run}"
                    } else {
                        span {
                            key: "{run_idx}",
                            class: "v-variable-proximity__word",
                            for (char_idx, cluster) in graphemes(run).into_iter().enumerate() {
                                span {
                                    key: "{char_idx}",
                                    "data-proximity-letter": "",
                                    ..vec![style("font-variation-settings", rest_axes.clone())],
                                    "{cluster}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_text_runs_preserves_words_and_whitespace() {
        assert_eq!(
            split_text_runs("Closer  feels\tdifferent"),
            vec![
                ("Closer", false),
                ("  ", true),
                ("feels", false),
                ("\t", true),
                ("different", false),
            ]
        );
        assert!(split_text_runs("").is_empty());
        assert_eq!(split_text_runs("single"), vec![("single", false)]);
        assert_eq!(split_text_runs("   "), vec![("   ", true)]);
    }

    #[test]
    fn format_axes_matches_upstream_css_syntax() {
        assert_eq!(format_axes(350.0, 100.0), r#""wght" 350, "wdth" 100"#);
        assert_eq!(format_axes(200.0, 75.0), r#""wght" 200, "wdth" 75"#);
    }
}
