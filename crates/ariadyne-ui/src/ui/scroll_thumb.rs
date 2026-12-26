//! Scroll thumb contour geometry, velocity impulse, and Radix thumb math.

use super::scroll_area::ScrollDirection;
use std::fmt::Write;
use std::{cell::RefCell, rc::Rc};

/// Formats `n` like JavaScript's `String(Number(n.toFixed(3)))` without `-0` or trailing zeros.
pub(crate) fn js_fixed_3(n: f64) -> String {
    if !n.is_finite() {
        return "0".to_string();
    }
    let scaled = n * 1000.0;
    // JS Number.prototype.toFixed rounds halfway away from zero for finite numbers.
    let rounded = (scaled + 0.5_f64.copysign(scaled)).trunc() / 1000.0;
    if rounded == 0.0 {
        return "0".to_string();
    }
    let mut s = format!("{rounded:.3}");
    let end = s.trim_end_matches('0').trim_end_matches('.').len();
    s.truncate(end);
    if s == "-0" || s.is_empty() {
        "0".to_string()
    } else {
        s
    }
}

fn push_f(out: &mut String, n: f64) {
    out.push_str(&js_fixed_3(n));
}

fn clamp_finite(value: f64, min: f64, max: f64, fallback: f64) -> f64 {
    let safe = if value.is_finite() { value } else { fallback };
    safe.clamp(min, max)
}

/// A fixed-topology contour in a `20 × 100` viewBox. Only its edges deform.
pub(crate) fn scroll_thumb_path(
    engagement: f64,
    bias: f64,
    velocity: f64,
    pressure: f64,
) -> String {
    let active = clamp_finite(engagement, 0.0, 1.0, 0.0);
    let speed = clamp_finite(velocity, -1.0, 1.0, 0.0);
    let pressed = clamp_finite(pressure, 0.0, 1.0, 0.0);
    let bend = clamp_finite(bias, -1.0, 1.0, 0.0) * active;
    let half = 5.4 + active * 1.6 + pressed * 0.8;
    let upper = half - speed * 1.15;
    let lower = half + speed * 1.15;
    let waist = half - pressed * 2.2;
    let lean = bend * 0.8;

    let mut out = String::with_capacity(256);
    out.push_str("M 10 1 C ");
    push_f(&mut out, 10.0 + upper * 0.7);
    out.push_str(" 1 ");
    push_f(&mut out, 10.0 + upper);
    out.push_str(" 5 ");
    push_f(&mut out, 10.0 + upper);
    out.push_str(" 14 C ");
    push_f(&mut out, 10.0 + upper);
    out.push_str(" 28 ");
    push_f(&mut out, 10.0 + waist + lean);
    out.push_str(" 36 ");
    push_f(&mut out, 10.0 + waist + lean);
    out.push_str(" 50 C ");
    push_f(&mut out, 10.0 + waist + lean);
    out.push_str(" 66 ");
    push_f(&mut out, 10.0 + lower);
    out.push_str(" 75 ");
    push_f(&mut out, 10.0 + lower);
    out.push_str(" 87 C ");
    push_f(&mut out, 10.0 + lower);
    out.push_str(" 95 ");
    push_f(&mut out, 10.0 + lower * 0.65);
    out.push_str(" 99 10 99 C ");
    push_f(&mut out, 10.0 - lower * 0.7);
    out.push_str(" 99 ");
    push_f(&mut out, 10.0 - lower);
    out.push_str(" 95 ");
    push_f(&mut out, 10.0 - lower);
    out.push_str(" 86 C ");
    push_f(&mut out, 10.0 - lower);
    out.push_str(" 72 ");
    push_f(&mut out, 10.0 - waist + lean);
    out.push_str(" 64 ");
    push_f(&mut out, 10.0 - waist + lean);
    out.push_str(" 50 C ");
    push_f(&mut out, 10.0 - waist + lean);
    out.push_str(" 34 ");
    push_f(&mut out, 10.0 - upper);
    out.push_str(" 25 ");
    push_f(&mut out, 10.0 - upper);
    out.push_str(" 13 C ");
    push_f(&mut out, 10.0 - upper);
    out.push_str(" 5 ");
    push_f(&mut out, 10.0 - upper * 0.65);
    let _ = write!(out, " 1 10 1 Z");
    out
}

/// Signed native pixels/ms become a bounded contour impulse, never scroll momentum.
pub(crate) fn scroll_velocity(delta: f64, elapsed: f64) -> f64 {
    if !delta.is_finite() || !elapsed.is_finite() || elapsed <= 0.0 {
        return 0.0;
    }
    (delta / elapsed.max(8.0) * 0.85).tanh()
}

/// Geometry of an overlay scrollbar mirroring a native scroll owner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PageScrollGeometry {
    pub max_scroll: f64,
    pub thumb_size: f64,
    pub thumb_offset: f64,
    pub travel: f64,
}

/// Computes thumb metrics for a document or native element scrollbar without creating a second scroll owner.
pub(crate) fn page_scroll_geometry(
    scroll_size: f64,
    viewport_size: f64,
    track_size: f64,
    scroll_top: f64,
) -> PageScrollGeometry {
    let safe = |value: f64| {
        if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        }
    };
    let content = safe(scroll_size);
    let viewport = safe(viewport_size);
    let track = safe(track_size);
    let max_scroll = (content - viewport).max(0.0);
    let thumb_size = if max_scroll == 0.0 {
        track
    } else {
        track.min((track * viewport / content.max(1.0)).max(36.0))
    };
    let travel = track - thumb_size;
    let thumb_offset = if max_scroll == 0.0 {
        0.0
    } else {
        max_scroll.min(safe(scroll_top)) / max_scroll * travel
    };
    PageScrollGeometry {
        max_scroll,
        thumb_size,
        thumb_offset,
        travel,
    }
}

/// Track size and inline paddings for a single axis of a Radix-style scrollbar.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ScrollbarSizes {
    pub size: f64,
    pub padding_start: f64,
    pub padding_end: f64,
}

/// Axis measurements needed to size and position a scrollbar thumb.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ThumbSizes {
    pub content: f64,
    pub viewport: f64,
    pub scrollbar: ScrollbarSizes,
}

/// Equivalent to Radix's `toInt(value)` helper (`parseInt(value, 10) || 0`).
pub(crate) fn parse_px_int(value: &str) -> f64 {
    let trimmed = value.trim_start();
    let mut chars = trimmed.chars().peekable();
    let sign = match chars.peek() {
        Some('-') => {
            chars.next();
            -1.0
        }
        Some('+') => {
            chars.next();
            1.0
        }
        _ => 1.0,
    };
    let digits: String = chars.take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<f64>().map_or(0.0, |v| sign * v)
}

/// Viewport-to-content ratio; returns `0` when division yields `NaN`.
pub(crate) fn get_thumb_ratio(viewport_size: f64, content_size: f64) -> f64 {
    let ratio = viewport_size / content_size;
    if ratio.is_nan() { 0.0 } else { ratio }
}

/// Visible thumb length with Radix's `18px` minimum floor.
pub(crate) fn get_thumb_size(sizes: &ThumbSizes) -> f64 {
    let ratio = get_thumb_ratio(sizes.viewport, sizes.content);
    let scrollbar_padding = sizes.scrollbar.padding_start + sizes.scrollbar.padding_end;
    let thumb_size = (sizes.scrollbar.size - scrollbar_padding) * ratio;
    thumb_size.max(18.0)
}

fn linear_scale(input: (f64, f64), output: (f64, f64), value: f64) -> f64 {
    if input.0 == input.1 || output.0 == output.1 {
        return output.0;
    }
    let ratio = (output.1 - output.0) / (input.1 - input.0);
    output.0 + ratio * (value - input.0)
}

/// Maps a pointer position along the scrollbar axis to the corresponding scroll offset.
pub(crate) fn get_scroll_position_from_pointer(
    pointer_pos: f64,
    pointer_offset: f64,
    sizes: &ThumbSizes,
    dir: ScrollDirection,
) -> f64 {
    let thumb_size_px = get_thumb_size(sizes);
    let thumb_center = thumb_size_px / 2.0;
    let offset = if pointer_offset != 0.0 {
        pointer_offset
    } else {
        thumb_center
    };
    let thumb_offset_from_end = thumb_size_px - offset;
    let min_pointer_pos = sizes.scrollbar.padding_start + offset;
    let max_pointer_pos =
        sizes.scrollbar.size - sizes.scrollbar.padding_end - thumb_offset_from_end;
    let max_scroll_pos = sizes.content - sizes.viewport;
    let scroll_range = match dir {
        ScrollDirection::Ltr => (0.0, max_scroll_pos),
        ScrollDirection::Rtl => (-max_scroll_pos, 0.0),
    };
    linear_scale(
        (min_pointer_pos, max_pointer_pos),
        scroll_range,
        pointer_pos,
    )
}

/// Maps a scroll position along the axis to the thumb's pixel offset (negative in RTL).
#[cfg_attr(
    not(test),
    allow(dead_code, reason = "used by ScrollBar geometry tests and RTL parity")
)]
pub(crate) fn get_thumb_offset_from_scroll(
    scroll_pos: f64,
    sizes: &ThumbSizes,
    dir: ScrollDirection,
) -> f64 {
    let thumb_size_px = get_thumb_size(sizes);
    let scrollbar_padding = sizes.scrollbar.padding_start + sizes.scrollbar.padding_end;
    let scrollbar = sizes.scrollbar.size - scrollbar_padding;
    let max_scroll_pos = sizes.content - sizes.viewport;
    let max_thumb_pos = scrollbar - thumb_size_px;
    let (min_clamp, max_clamp) = match dir {
        ScrollDirection::Ltr => (0.0, max_scroll_pos),
        ScrollDirection::Rtl => (-max_scroll_pos, 0.0),
    };
    let scroll_without_momentum =
        scroll_pos.clamp(min_clamp.min(max_clamp), min_clamp.max(max_clamp));
    linear_scale(
        (0.0, max_scroll_pos),
        (0.0, max_thumb_pos),
        scroll_without_momentum,
    )
}

/// True when wheel scrolling stays strictly inside the viewport's scroll range.
pub(crate) fn is_scrolling_within_scrollbar_bounds(scroll_pos: f64, max_scroll_pos: f64) -> bool {
    scroll_pos > 0.0 && scroll_pos < max_scroll_pos
}

/// Attribute set by the head bootstrap while waiting for a page scrollbar mount.
pub(crate) const PAGE_SCROLLBAR_PENDING_ATTR: &str = "data-page-scrollbar-pending";

struct RootEntry {
    element: web_sys::Element,
    users: usize,
    original: Option<String>,
}

thread_local! {
    static PAGE_SCROLL_ROOTS: RefCell<Vec<RootEntry>> = const { RefCell::new(Vec::new()) };
    static ELEMENT_SCROLL_ROOTS: RefCell<Vec<RootEntry>> = const { RefCell::new(Vec::new()) };
}

/// Ref-counted guard that restores a scrollbar override attribute when dropped.
pub(crate) struct ScrollbarOwnerGuard {
    release: Option<Box<dyn FnOnce()>>,
}

impl Drop for ScrollbarOwnerGuard {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            release();
        }
    }
}

fn acquire_root(
    registry: &'static std::thread::LocalKey<RefCell<Vec<RootEntry>>>,
    root: &web_sys::Element,
    attr: &'static str,
    clear_pending: bool,
) -> ScrollbarOwnerGuard {
    let should_mount = registry.with_borrow_mut(|entries| {
        if let Some(entry) = entries.iter_mut().find(|e| e.element == *root) {
            entry.users += 1;
            false
        } else {
            entries.push(RootEntry {
                element: root.clone(),
                users: 1,
                original: root.get_attribute(attr),
            });
            true
        }
    });
    if should_mount {
        if clear_pending {
            let _ = root.remove_attribute(PAGE_SCROLLBAR_PENDING_ATTR);
        }
        let _ = root.set_attribute(attr, "mounted");
    }
    let released = Rc::new(RefCell::new(false));
    let root_clone = root.clone();
    ScrollbarOwnerGuard {
        release: Some(Box::new(move || {
            let mut flag = released.borrow_mut();
            if *flag {
                return;
            }
            *flag = true;
            let restore = registry.with_borrow_mut(|entries| {
                let idx = entries.iter().position(|e| e.element == root_clone)?;
                entries[idx].users = entries[idx].users.saturating_sub(1);
                if entries[idx].users == 0 {
                    Some(entries.remove(idx).original)
                } else {
                    None
                }
            });
            if let Some(original) = restore {
                match original {
                    None => {
                        let _ = root_clone.remove_attribute(attr);
                    }
                    Some(value) => {
                        let _ = root_clone.set_attribute(attr, &value);
                    }
                }
            }
        })),
    }
}

/// Ref-counted ownership of `data-page-scrollbar="mounted"` on `document.documentElement`.
pub(crate) fn acquire_page_scrollbar(root: &web_sys::Element) -> ScrollbarOwnerGuard {
    acquire_root(&PAGE_SCROLL_ROOTS, root, "data-page-scrollbar", true)
}

/// Ref-counted ownership of `data-element-scrollbar="mounted"` on a native scrollable element.
pub(crate) fn acquire_element_scrollbar(root: &web_sys::Element) -> ScrollbarOwnerGuard {
    acquire_root(&ELEMENT_SCROLL_ROOTS, root, "data-element-scrollbar", false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(path: &str) -> Vec<f64> {
        let mut out = Vec::new();
        let bytes = path.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_digit() || bytes[i] == b'-' || bytes[i] == b'.' {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                if let Ok(n) = path[start..i].parse::<f64>() {
                    out.push(n);
                }
            } else {
                i += 1;
            }
        }
        out
    }

    #[test]
    fn js_fixed_3_matches_js_number_to_fixed_formatting() {
        assert_eq!(js_fixed_3(0.0), "0");
        assert_eq!(js_fixed_3(-0.0), "0");
        assert_eq!(js_fixed_3(-0.0001), "0");
        assert_eq!(js_fixed_3(0.0004), "0");
        assert_eq!(js_fixed_3(10.0), "10");
        assert_eq!(js_fixed_3(15.400), "15.4");
        assert_eq!(js_fixed_3(13.78), "13.78");
        assert_eq!(js_fixed_3(1.2345), "1.235");
        assert_eq!(js_fixed_3(-1.2345), "-1.235");
        assert_eq!(js_fixed_3(f64::NAN), "0");
        assert_eq!(js_fixed_3(f64::INFINITY), "0");
    }

    /// Ported from `upstream/tests/refinement-theme-scroll.test.ts`.
    #[test]
    fn scroll_contour_responds_to_direction_and_held_pressure_within_hit_area() {
        assert_ne!(
            scroll_thumb_path(0.7, 0.0, 1.0, 0.0),
            scroll_thumb_path(0.7, 0.0, -1.0, 0.0)
        );
        assert_ne!(
            scroll_thumb_path(1.0, 0.0, 0.0, 0.0),
            scroll_thumb_path(1.0, 0.0, 0.0, 1.0)
        );
        for active in [0.0, 0.7, 1.0, f64::NAN] {
            for bend in [-1.0, 0.0, 1.0] {
                for speed in [-10.0, -1.0, 0.0, 1.0, 10.0, f64::NAN] {
                    for pressure in [0.0, 0.5, 1.0, f64::INFINITY] {
                        let path = scroll_thumb_path(active, bend, speed, pressure);
                        assert_eq!(path.matches('C').count(), 8);
                        for (index, value) in numbers(&path).into_iter().enumerate() {
                            let max = if index % 2 == 1 { 100.0 } else { 20.0 };
                            assert!(
                                (0.0..=max).contains(&value),
                                "active={active} bend={bend} speed={speed} pressure={pressure}: {value} at {index}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Ported from `upstream/tests/refinement-theme-scroll.test.ts`.
    #[test]
    fn native_velocity_feedback_is_signed_and_bounded_without_momentum() {
        assert!(scroll_velocity(80.0, 16.0) > 0.0);
        assert!(scroll_velocity(-80.0, 16.0) < 0.0);
        assert_eq!(scroll_velocity(0.0, 16.0), 0.0);
        assert!(scroll_velocity(100_000.0, 1.0).abs() <= 1.0);
        assert_eq!(scroll_velocity(f64::NAN, 16.0), 0.0);
        assert_eq!(scroll_velocity(5.0, 0.0), 0.0);
    }

    #[test]
    fn page_scroll_geometry_clamps_and_enforces_min_thumb() {
        let idle = page_scroll_geometry(200.0, 400.0, 300.0, 50.0);
        assert_eq!(idle.max_scroll, 0.0);
        assert_eq!(idle.thumb_size, 300.0);
        assert_eq!(idle.travel, 0.0);
        assert_eq!(idle.thumb_offset, 0.0);

        let mid = page_scroll_geometry(1000.0, 200.0, 200.0, 400.0);
        assert_eq!(mid.max_scroll, 800.0);
        assert_eq!(mid.thumb_size, 40.0);
        assert_eq!(mid.travel, 160.0);
        assert_eq!(mid.thumb_offset, 80.0);

        let tiny = page_scroll_geometry(10_000.0, 100.0, 200.0, 99_999.0);
        assert_eq!(tiny.thumb_size, 36.0);
        assert_eq!(tiny.travel, 164.0);
        assert_eq!(tiny.thumb_offset, 164.0);

        let invalid = page_scroll_geometry(f64::NAN, -10.0, f64::INFINITY, -5.0);
        assert_eq!(invalid.max_scroll, 0.0);
        assert_eq!(invalid.thumb_offset, 0.0);
    }

    #[test]
    fn radix_thumb_sizing_offset_and_rtl_math() {
        let sizes = ThumbSizes {
            content: 1000.0,
            viewport: 200.0,
            scrollbar: ScrollbarSizes {
                size: 200.0,
                padding_start: 0.0,
                padding_end: 0.0,
            },
        };
        assert!((get_thumb_ratio(200.0, 1000.0) - 0.2).abs() < 1e-12);
        assert_eq!(get_thumb_ratio(0.0, 0.0), 0.0);
        assert!((get_thumb_size(&sizes) - 40.0).abs() < 1e-12);

        let tiny = ThumbSizes {
            content: 10_000.0,
            viewport: 100.0,
            scrollbar: ScrollbarSizes {
                size: 200.0,
                padding_start: 10.0,
                padding_end: 10.0,
            },
        };
        assert_eq!(get_thumb_size(&tiny), 18.0);

        let ltr_offset = get_thumb_offset_from_scroll(400.0, &sizes, ScrollDirection::Ltr);
        assert!((ltr_offset - 80.0).abs() < 1e-12);
        let rtl_offset = get_thumb_offset_from_scroll(-400.0, &sizes, ScrollDirection::Rtl);
        assert!((rtl_offset + 80.0).abs() < 1e-12);

        let scroll_ltr =
            get_scroll_position_from_pointer(100.0, 20.0, &sizes, ScrollDirection::Ltr);
        assert!((scroll_ltr - 400.0).abs() < 1e-12);
        let scroll_rtl =
            get_scroll_position_from_pointer(100.0, 20.0, &sizes, ScrollDirection::Rtl);
        assert!((scroll_rtl + 400.0).abs() < 1e-12);

        assert!(is_scrolling_within_scrollbar_bounds(1.0, 100.0));
        assert!(!is_scrolling_within_scrollbar_bounds(0.0, 100.0));
        assert!(!is_scrolling_within_scrollbar_bounds(100.0, 100.0));
        assert_eq!(parse_px_int("12px"), 12.0);
        assert_eq!(parse_px_int(""), 0.0);
        assert_eq!(parse_px_int("auto"), 0.0);
    }
}
