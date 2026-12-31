//! Virtualized high-frequency table and streaming watchlist block built strictly on `primitives`.
//!
//! Provides panic-free windowing math, exact integer quote/tick helpers reusing [`MoneyCents`],
//! a drop-safe interval hook with zero idle `requestAnimationFrame`, and accessible grid
//! viewport components marked with `data-morph-isolate` so streaming row churn does not
//! invalidate resting morph hosts elsewhere in the document.

use crate::{
    attributes::merge,
    blocks::order::MoneyCents,
    motion::{browser::dom, use_behaviour},
    theme::{Density, use_theme},
    ui::event_helpers::{is_key_default_prevented, is_self_key_event},
};
#[cfg(target_arch = "wasm32")]
use crate::{motion::BROWSER, theme::MotionPolicy};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{fmt, ops::Range};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Default fixed row height in CSS pixels under [`Density::Standard`].
pub const DEFAULT_STANDARD_ROW_HEIGHT_PX: u32 = 44;
/// Default fixed row height in CSS pixels under [`Density::Compact`].
pub const DEFAULT_COMPACT_ROW_HEIGHT_PX: u32 = 36;
/// Default viewport height in CSS pixels for [`VirtualListViewport`].
pub const DEFAULT_VIEWPORT_HEIGHT_PX: u32 = 440;
/// Default overscan row count rendered above and below the visible slice.
pub const DEFAULT_OVERSCAN_ROWS: usize = 4;

/// Computed slice bounds and spacer geometry for a fixed-height virtualized list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtualWindow {
    /// Inclusive starting row index.
    pub start: usize,
    /// Exclusive ending row index.
    pub end: usize,
    /// Spacer height rendered above row `start`, in CSS pixels.
    pub top_spacer_px: u64,
    /// Spacer height rendered below row `end`, in CSS pixels.
    pub bottom_spacer_px: u64,
    /// Total scrollable content height across all logical rows, in CSS pixels.
    pub total_height_px: u64,
}

impl VirtualWindow {
    /// Number of logical rows currently materialized in this window.
    #[must_use]
    pub const fn visible_count(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns `true` when this window contains zero materialized rows.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.end <= self.start
    }

    /// Half-open index range `start..end` for slicing or iterating materialized rows.
    #[must_use]
    pub const fn range(self) -> Range<usize> {
        self.start..self.end
    }
}

fn positive_pixels(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// Computes a bounded, panic-free [`VirtualWindow`] for a fixed-height virtual list.
#[must_use]
pub fn compute_virtual_window(
    total_rows: usize,
    row_height_px: u32,
    scroll_top: f64,
    viewport_height: f64,
    overscan: usize,
) -> VirtualWindow {
    if total_rows == 0 || row_height_px == 0 {
        return VirtualWindow::default();
    }
    let row = u64::from(row_height_px);
    let total_height_px = (total_rows as u64).saturating_mul(row);
    let height = positive_pixels(viewport_height);
    let max_scroll = total_height_px.saturating_sub(height.ceil() as u64);
    let scroll = positive_pixels(scroll_top);
    let top = (scroll as u64).min(max_scroll);
    // Add only the fractional offset to the viewport. At large integer offsets,
    // adding the full scroll position as a float can lose the last few rows.
    let fraction = if top < max_scroll {
        scroll.fract()
    } else {
        0.0
    };
    let bottom = top.saturating_add((height + fraction).ceil() as u64);
    let first = top / row;
    let after = bottom.min(total_height_px).div_ceil(row);
    let start = (first as usize).saturating_sub(overscan);
    let end = (after as usize).saturating_add(overscan).min(total_rows);
    VirtualWindow {
        start,
        end,
        top_spacer_px: (start as u64).saturating_mul(row),
        bottom_spacer_px: ((total_rows - end) as u64).saturating_mul(row),
        total_height_px,
    }
}

/// Selects the fixed row height matching `density`.
#[must_use]
pub const fn density_row_height_px(density: Density, standard_px: u32, compact_px: u32) -> u32 {
    match density {
        Density::Standard => standard_px,
        Density::Compact => compact_px,
    }
}

/// Computes the next active row index for vertical keyboard navigation keys.
#[must_use]
pub fn next_virtual_index(
    current: Option<usize>,
    total_rows: usize,
    page_size: usize,
    key: &str,
) -> Option<usize> {
    let last = total_rows.checked_sub(1)?;
    let index = current.unwrap_or(0).min(last);
    let page = page_size.max(1);
    Some(match key {
        "Home" => 0,
        "End" => last,
        "ArrowUp" => index.saturating_sub(1),
        "ArrowDown" if current.is_none() => 0,
        "ArrowDown" => index.saturating_add(1).min(last),
        "PageUp" => index.saturating_sub(page),
        "PageDown" => index.saturating_add(page).min(last),
        _ => return None,
    })
}

/// Computes the adjusted viewport `scroll_top` needed to keep `row_index` visible.
#[must_use]
pub fn scroll_top_for_row(
    row_index: usize,
    row_height_px: u32,
    current_scroll_top: f64,
    viewport_height: f64,
) -> f64 {
    let current = positive_pixels(current_scroll_top);
    let height = positive_pixels(viewport_height);
    let row = f64::from(row_height_px);
    let top = row_index as f64 * row;
    if top < current {
        top
    } else if top + row > current + height {
        // A viewport shorter than a single row can still show its leading edge.
        (top + row - height).min(top)
    } else {
        current
    }
}

/// Signed percentage change stored in integer basis points (`100` bps = `1.00%`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BasisPoints(pub i32);

impl BasisPoints {
    /// Zero basis points (`0.00%`).
    pub const ZERO: Self = Self(0);

    /// Wraps a raw integer basis-point count.
    #[must_use]
    pub const fn new(bps: i32) -> Self {
        Self(bps)
    }

    /// Returns the raw integer basis-point count.
    #[must_use]
    pub const fn as_i32(self) -> i32 {
        self.0
    }

    /// Computes basis-point change from `previous` to `current` using checked integer math.
    #[must_use]
    pub fn from_money_change(previous: MoneyCents, current: MoneyCents) -> Option<Self> {
        let base = i128::from(previous.cents());
        let change = i128::from(current.cents()).checked_sub(base)?;
        let scaled = change.checked_mul(10_000)?;
        // Bias the magnitude by half the denominator before truncating toward zero.
        let half = base.checked_abs()? / 2;
        let rounded = scaled
            .checked_add(scaled.signum() * half)?
            .checked_div(base)?;
        i32::try_from(rounded).ok().map(Self)
    }

    /// Formats this value as a signed percentage string (e.g. `"+1.25%"`, `"0.00%"`).
    #[must_use]
    pub fn format_percent(self) -> String {
        let magnitude = self.0.unsigned_abs();
        let sign = match self.0.cmp(&0) {
            std::cmp::Ordering::Less => "-",
            std::cmp::Ordering::Equal => "",
            std::cmp::Ordering::Greater => "+",
        };
        format!("{sign}{}.{:02}%", magnitude / 100, magnitude % 100)
    }
}

impl fmt::Display for BasisPoints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_percent())
    }
}

/// Direction of the most recent price update for a streaming instrument.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum QuoteDirection {
    /// No price change on the last tick.
    #[default]
    Flat,
    /// Last price moved higher.
    Up,
    /// Last price moved lower.
    Down,
}

impl QuoteDirection {
    /// Stable lowercase attribute string (`"flat"`, `"up"`, or `"down"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// One instrument row stored in a high-frequency watchlist using exact integer money values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchlistInstrument {
    /// Stable unique identifier used as the keyed-list key.
    pub id: String,
    /// Short ticker symbol.
    pub symbol: String,
    /// Descriptive instrument name.
    pub name: String,
    /// Sector grouping label.
    pub sector: String,
    /// Session opening price in exact cents.
    pub open_cents: MoneyCents,
    /// Most recent trade price in exact cents.
    pub last_cents: MoneyCents,
    /// Current best bid price in exact cents.
    pub bid_cents: MoneyCents,
    /// Current best ask price in exact cents.
    pub ask_cents: MoneyCents,
    /// Intraday change from `open_cents` to `last_cents` in exact basis points.
    pub change_bps: BasisPoints,
    /// Cumulative session volume.
    pub volume: u64,
    /// Direction of the most recent tick applied to this instrument.
    pub last_direction: QuoteDirection,
    /// Sequence number of the last tick that updated this instrument.
    pub last_tick: u64,
}

/// Deterministic integer delta applied to one instrument in a streaming batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuoteTick {
    /// Logical index in the instrument slice.
    pub index: usize,
    /// Signed price delta in exact cents.
    pub delta_cents: i64,
    /// Additional traded volume to accumulate.
    pub volume_delta: u64,
}

// SplitMix64 provides a repeatable stream, including when the sequence number wraps.
fn sample(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

fn direction(previous: MoneyCents, current: MoneyCents) -> QuoteDirection {
    match current.cmp(&previous) {
        std::cmp::Ordering::Greater => QuoteDirection::Up,
        std::cmp::Ordering::Less => QuoteDirection::Down,
        std::cmp::Ordering::Equal => QuoteDirection::Flat,
    }
}

fn bid_ask(last: MoneyCents) -> (MoneyCents, MoneyCents) {
    let price = last.cents();
    let spread = (price / 10_000).max(1);
    (
        MoneyCents(price.saturating_sub(spread).max(1)),
        MoneyCents(price.saturating_add(spread)),
    )
}

/// Generates `count` deterministic instruments for streaming table workloads.
#[must_use]
pub fn generate_watchlist_instruments(count: usize) -> Vec<WatchlistInstrument> {
    const ISSUERS: [(&str, &str, &str); 12] = [
        ("NVA", "Nova Microdevices", "Semis"),
        ("STR", "Stratus Networks", "Cloud"),
        ("SOL", "Solar Ridge", "Energy"),
        ("VTA", "Vita Sciences", "Health"),
        ("LDG", "Ledger Payments", "FinTech"),
        ("FRG", "Forge Robotics", "Industrial"),
        ("QRT", "Quartz Silicon", "Semis"),
        ("ALT", "Alto Systems", "Cloud"),
        ("WND", "Windward Power", "Energy"),
        ("CRS", "Crescent Medical", "Health"),
        ("PCT", "Pact Capital", "FinTech"),
        ("AXL", "Axle Engineering", "Industrial"),
    ];
    let mut state = 0;
    (0..count)
        .map(|i| {
            let (prefix, issuer, sector) = ISSUERS[i % ISSUERS.len()];
            let series = i / ISSUERS.len() + 1;
            let open_cents = MoneyCents(500 + (sample(&mut state) % 49_500) as i64);
            let movement = (sample(&mut state) % 1001) as i64 - 500;
            let last_cents =
                MoneyCents(open_cents.cents() + open_cents.cents() * movement / 10_000);
            let (bid_cents, ask_cents) = bid_ask(last_cents);
            WatchlistInstrument {
                id: format!("inst-{i:05}"),
                symbol: format!("{prefix}{series:03}"),
                name: format!("{issuer} {series}"),
                sector: sector.to_owned(),
                open_cents,
                last_cents,
                bid_cents,
                ask_cents,
                change_bps: BasisPoints::from_money_change(open_cents, last_cents)
                    .unwrap_or(BasisPoints::ZERO),
                volume: 1_000 + sample(&mut state) % 9_999_000,
                last_direction: direction(open_cents, last_cents),
                last_tick: 0,
            }
        })
        .collect()
}

/// Generates a deterministic batch of integer [`QuoteTick`] updates for `tick_seq`.
#[must_use]
pub fn generate_batch_ticks(
    total_rows: usize,
    tick_seq: u64,
    batch_size: usize,
    focus_window: Option<Range<usize>>,
) -> Vec<QuoteTick> {
    if total_rows == 0 || batch_size == 0 {
        return Vec::new();
    }
    let focus = focus_window
        .map(|range| range.start..range.end.min(total_rows))
        .filter(|range| !range.is_empty() && range.len() < total_rows);
    let mut state = tick_seq;
    (0..batch_size)
        .map(|i| {
            let draw = sample(&mut state);
            // Reserve every third draw for the visible slice. Skip over that slice on
            // the other draws so even a two-tick batch reaches an offscreen row.
            let index = match &focus {
                Some(range) if i.is_multiple_of(3) => {
                    range.start + (draw % range.len() as u64) as usize
                }
                Some(range) => {
                    let outside = (draw % (total_rows - range.len()) as u64) as usize;
                    if outside < range.start {
                        outside
                    } else {
                        outside + range.len()
                    }
                }
                None => (draw % total_rows as u64) as usize,
            };
            QuoteTick {
                index,
                delta_cents: (sample(&mut state) % 17) as i64 - 8,
                volume_delta: 1 + sample(&mut state) % 1_000,
            }
        })
        .collect()
}

/// Applies `updates` in place using exact integer arithmetic, returning the count updated.
pub fn apply_watchlist_tick(
    instruments: &mut [WatchlistInstrument],
    tick_seq: u64,
    updates: &[QuoteTick],
) -> usize {
    let mut applied = 0;
    for update in updates {
        let Some(instrument) = instruments.get_mut(update.index) else {
            continue;
        };
        let previous = instrument.last_cents;
        let last = MoneyCents(previous.cents().saturating_add(update.delta_cents).max(1));
        instrument.last_cents = last;
        (instrument.bid_cents, instrument.ask_cents) = bid_ask(last);
        instrument.change_bps = BasisPoints::from_money_change(instrument.open_cents, last)
            .unwrap_or(BasisPoints::ZERO);
        instrument.volume = instrument.volume.saturating_add(update.volume_delta);
        instrument.last_direction = direction(previous, last);
        instrument.last_tick = tick_seq;
        applied += 1;
    }
    applied
}

#[cfg(target_arch = "wasm32")]
struct IntervalGuard {
    window: web_sys::Window,
    handle: i32,
    _callback: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
impl IntervalGuard {
    fn start(interval_ms: u32, on_tick: Callback<()>) -> Option<Self> {
        let window = dom::window()?;
        let callback = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || on_tick.call(()));
        let handle = window
            .set_interval_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                interval_ms.clamp(1, i32::MAX as u32) as i32,
            )
            .ok()?;
        Some(Self {
            window,
            handle,
            _callback: callback,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for IntervalGuard {
    fn drop(&mut self) {
        self.window.clear_interval_with_handle(self.handle);
    }
}

/// Runs `on_tick` on a drop-safe timer interval while `active()` is `true` and motion is allowed.
pub fn use_stream_interval(active: ReadSignal<bool>, interval_ms: u32, on_tick: Callback<()>) {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (active, interval_ms, on_tick);

    #[cfg(target_arch = "wasm32")]
    {
        let theme = use_theme();
        let allowed = || BROWSER && !dom::hidden() && !dom::reduced();
        let mut available = use_signal(allowed);
        let refresh = use_callback(move |()| available.set(allowed()));
        use_hook(|| {
            CopyValue::new(BROWSER.then(|| {
                let reduced = dom::on_reduced(move |_| refresh.call(()));
                let visibility = dom::document().map(|document| {
                    dom::listen(&document, "visibilitychange", move |_: web_sys::Event| {
                        refresh.call(())
                    })
                });
                (reduced, visibility)
            }))
        });
        let mut guard = use_hook(|| CopyValue::new(None::<IntervalGuard>));
        let enabled = use_memo(move || {
            active()
                && available()
                && theme.is_none_or(|ctx| (ctx.motion)() != MotionPolicy::Reduced)
        });
        // A visibility change can arrive just before an already queued timer fires.
        let tick = use_callback(move |()| {
            if *enabled.peek() {
                on_tick.call(());
            }
        });
        use_effect(use_reactive(&interval_ms, move |delay| {
            guard.set(None);
            if enabled() {
                guard.set(IntervalGuard::start(delay, tick));
            }
        }));
        use_drop(move || guard.set(None));
    }
}

/// Outer layout shell framing a virtualized table's toolbar, viewport, status, and footer slots.
#[component]
pub fn VirtualTableShell(
    /// Optional toolbar rendered above the viewport.
    #[props(default)]
    toolbar: Option<Element>,
    /// Optional status summary line rendered between toolbar and viewport.
    #[props(default)]
    status: Option<Element>,
    /// Optional footer rendered below the viewport.
    #[props(default)]
    footer: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-block-vtable-shell",
        "data-slot": "virtual-table-shell",
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {toolbar}
            {status}
            {children}
            {footer}
        }
    }
}

/// Scrollable, morph-isolated virtualized grid viewport rendering only the materialized window.
#[component]
pub fn VirtualListViewport(
    /// Total number of logical rows represented by `aria-rowcount`.
    total_rows: usize,
    /// Active virtual slice bounds and spacer heights.
    window: VirtualWindow,
    /// Optional fixed row height override; defaults to theme density when omitted.
    #[props(default)]
    row_height_px: Option<u32>,
    /// Fixed viewport height in CSS pixels.
    #[props(default = DEFAULT_VIEWPORT_HEIGHT_PX)]
    viewport_height_px: u32,
    /// Currently focused/active logical row index.
    #[props(default)]
    active_index: Option<usize>,
    /// Invoked when keyboard navigation selects a new active row index.
    #[props(default)]
    on_active_index_change: Option<EventHandler<usize>>,
    /// Invoked when the viewport's scroll offset changes.
    #[props(default)]
    on_scroll_top_change: Option<EventHandler<f64>>,
    /// Invoked when the viewport's measured height changes.
    #[props(default)]
    on_viewport_height_change: Option<EventHandler<f64>>,
    /// Invoked when the viewport enters or leaves intersection visibility.
    #[props(default)]
    on_visible_change: Option<EventHandler<bool>>,
    /// Incremented by callers to explicitly reset `scrollTop` back to `0`.
    #[props(default)]
    reset_scroll_nonce: ReadSignal<u64>,
    /// Optional sticky header row rendered inside the viewport.
    #[props(default)]
    header: Option<Element>,
    /// Optional empty-state content rendered when `total_rows == 0`.
    #[props(default)]
    empty: Option<Element>,
    /// Accessible label describing the grid.
    #[props(default, into)]
    aria_label: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let theme = use_theme();
    let effective_row_h = row_height_px.unwrap_or_else(|| {
        density_row_height_px(
            theme.map_or(Density::Standard, |ctx| (ctx.density)()),
            DEFAULT_STANDARD_ROW_HEIGHT_PX,
            DEFAULT_COMPACT_ROW_HEIGHT_PX,
        )
    });
    let mut host = use_hook(|| CopyValue::new(None::<HtmlElement>));
    let mut last_nonce = use_hook(|| CopyValue::new(*reset_scroll_nonce.peek()));
    let mut last_scroll = use_hook(|| CopyValue::new(0));
    let report_scroll = use_callback(move |(top, reset): (i32, bool)| {
        if reset || last_scroll() != top {
            last_scroll.set(top);
            if let Some(handler) = on_scroll_top_change {
                handler.call(f64::from(top));
            }
        }
    });
    let report_height = use_callback(move |height| {
        if let Some(handler) = on_viewport_height_change {
            handler.call(height);
        }
    });
    let report_visible = use_callback(move |visible| {
        if let Some(handler) = on_visible_change {
            handler.call(visible);
        }
    });
    let mount = use_behaviour(move |el| {
        host.set(Some(el.clone()));
        let scroller = el.clone();
        let scroll = dom::listen(&el, "scroll", move |_: web_sys::Event| {
            report_scroll.call((scroller.scroll_top(), false));
        });
        let mut last_height = None;
        let resizes = dom::Resizes::new(move |sizes| {
            if let Some(&(_, height)) = sizes.last()
                && last_height != Some(height)
            {
                last_height = Some(height);
                report_height.call(height);
            }
        });
        if let Some(observer) = &resizes {
            observer.observe(&el);
        }
        let visibility =
            dom::Visibility::new(&el, 0.0, move |visible| report_visible.call(visible));
        (scroll, resizes, visibility)
    });
    use_effect(move || {
        let nonce = reset_scroll_nonce();
        if nonce != last_nonce() {
            last_nonce.set(nonce);
            if let Some(el) = host.peek().as_ref() {
                el.set_scroll_top(0);
            }
            report_scroll.call((0, true));
        }
    });
    let has_header = header.is_some();
    let navigate = use_callback(move |event: KeyboardEvent| {
        let data = event.data();
        let Some(key) = data.downcast::<web_sys::KeyboardEvent>() else {
            return;
        };
        if is_key_default_prevented(&event)
            || key.ctrl_key()
            || key.meta_key()
            || key.alt_key()
            || key.is_composing()
        {
            return;
        }
        let page_size = (viewport_height_px / effective_row_h.max(1)).max(1) as usize;
        let Some(next) = next_virtual_index(active_index, total_rows, page_size, &key.key()) else {
            return;
        };
        if !is_self_key_event(&event, host.peek().as_ref()) {
            // Native page scrolling would virtualize the focused row button away.
            // Leave text editing and other child widgets' key handling intact.
            if key
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|target| target.tag_name() == "BUTTON")
            {
                event.prevent_default();
            }
            return;
        }
        event.prevent_default();
        if let Some(handler) = on_active_index_change {
            handler.call(next);
        }
        if let Some(el) = host.peek().as_ref() {
            // The sticky header consumes part of the scrollport even at the last row.
            let header_height = if has_header {
                el.first_element_child()
                    .and_then(|node| node.dyn_into::<HtmlElement>().ok())
                    .map_or(0, |node| node.offset_height())
            } else {
                0
            };
            let height = f64::from(el.client_height().saturating_sub(header_height));
            let current = el.scroll_top();
            let target =
                scroll_top_for_row(next, effective_row_h, f64::from(current), height) as i32;
            if target != current {
                el.set_scroll_top(target);
                report_scroll.call((el.scroll_top(), false));
            }
        }
    });
    let base = attributes!(div {
        class: "v-block-vtable-viewport",
        "data-slot": "virtual-table-viewport",
        "data-morph-isolate": "",
        role: "grid",
        aria_rowcount: "{total_rows}",
        aria_label: aria_label,
        tabindex: "0",
        style: "height:{viewport_height_px}px;--vtable-row-h:{effective_row_h}px;",
        onmounted: mount,
        onkeydown: navigate,
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {header}
            if total_rows == 0 {
                {empty}
            } else {
                div {
                    class: "v-block-vtable-spacer",
                    aria_hidden: "true",
                    style: "height:{window.top_spacer_px}px;",
                }
                {children}
                div {
                    class: "v-block-vtable-spacer",
                    aria_hidden: "true",
                    style: "height:{window.bottom_spacer_px}px;",
                }
            }
        }
    }
}

/// One materialized virtualized grid row carrying its 1-based `aria-rowindex`.
#[component]
pub fn VirtualTableRow(
    /// Zero-based logical index of this row.
    row_index: usize,
    /// Whether this row is currently selected.
    #[props(default)]
    selected: bool,
    /// Whether this row is the active keyboard navigation target.
    #[props(default)]
    active: bool,
    /// Called when the row is clicked.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let aria_rowindex = row_index.saturating_add(1);
    let mut base = attributes!(div {
        class: "v-block-vtable-row",
        "data-slot": "virtual-table-row",
        "data-selected": if selected { "true" } else { "false" },
        "data-active": if active { "true" } else { "false" },
        role: "row",
        aria_rowindex: "{aria_rowindex}",
        aria_selected: selected.then_some("true"),
    });
    if let Some(onclick) = onclick {
        base.extend(attributes!(div {
            onclick: move |event: MouseEvent| onclick.call(event),
        }));
    }
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Sticky column header cell inside a [`VirtualListViewport`].
#[component]
pub fn VirtualTableHeaderCell(
    /// Right-aligns numeric column headers with tabular numerals.
    #[props(default)]
    numeric: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: if numeric { "v-block-vtable-head -num" } else { "v-block-vtable-head" },
        "data-slot": "virtual-table-head",
        role: "columnheader",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Data cell inside a [`VirtualTableRow`].
#[component]
pub fn VirtualTableCell(
    /// Right-aligns numeric values with tabular numerals.
    #[props(default)]
    numeric: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: if numeric { "v-block-vtable-cell -num" } else { "v-block-vtable-cell" },
        "data-slot": "virtual-table-cell",
        role: "gridcell",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn empty_and_invalid_geometry_is_bounded() {
        for (count, row) in [(0, 44), (100, 0)] {
            assert_eq!(
                compute_virtual_window(count, row, 100.0, 440.0, 4),
                VirtualWindow::default()
            );
        }
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0] {
            assert_eq!(
                compute_virtual_window(100, 44, invalid, 88.0, 0).range(),
                0..2
            );
            let window = compute_virtual_window(100, 44, 88.0, invalid, 0);
            assert!(window.is_empty());
            assert_eq!(window.range(), 2..2);
            assert_eq!(window.total_height_px, 4400);
        }
    }

    #[test]
    fn windows_cover_partial_rows_and_keep_exact_spacer_heights() {
        for (top, height, overscan, expected) in [
            (0.0, 440.0, 4, 0..14),
            (220_000.0, 440.0, 4, 4996..5014),
            (220_000.5, 440.0, 4, 4996..5015),
            (43.5, 0.5, 0, 0..1),
            (439_560.0, 440.0, 4, 9986..10_000),
            (f64::MAX, 440.0, 4, 9986..10_000),
            (f64::MAX, f64::MAX, 0, 0..10_000),
            (50.0, 88.0, usize::MAX, 0..10_000),
        ] {
            let window = compute_virtual_window(10_000, 44, top, height, overscan);
            assert_eq!(window.range(), expected);
            assert_eq!(window.top_spacer_px, window.start as u64 * 44);
            assert_eq!(window.bottom_spacer_px, (10_000 - window.end) as u64 * 44);
            assert_eq!(window.total_height_px, 440_000);
            assert_eq!(
                window.top_spacer_px + window.visible_count() as u64 * 44 + window.bottom_spacer_px,
                window.total_height_px
            );
        }
    }

    #[test]
    fn huge_tables_saturate_without_wrapping() {
        let end = compute_virtual_window(usize::MAX, 1, f64::MAX, 10.0, 0);
        assert_eq!(end.range(), usize::MAX - 10..usize::MAX);
        for top in [0.0, 123_456.25, f64::MAX] {
            for overscan in [0, 4, usize::MAX] {
                let window = compute_virtual_window(usize::MAX, u32::MAX, top, 440.0, overscan);
                assert!(window.start <= window.end);
                assert_eq!(
                    window.total_height_px,
                    (usize::MAX as u64).saturating_mul(u64::from(u32::MAX))
                );
                if overscan == usize::MAX {
                    assert_eq!(window.range(), 0..usize::MAX);
                }
            }
        }
    }

    #[test]
    fn navigation_clamps_pages_and_handles_missing_or_stale_selection() {
        for (key, expected) in [
            ("Home", 0),
            ("End", 99),
            ("ArrowUp", 49),
            ("ArrowDown", 51),
            ("PageUp", 40),
            ("PageDown", 60),
        ] {
            assert_eq!(next_virtual_index(Some(50), 100, 10, key), Some(expected));
            assert_eq!(next_virtual_index(Some(0), 0, 10, key), None);
        }
        assert_eq!(next_virtual_index(None, 10, 2, "ArrowDown"), Some(0));
        assert_eq!(next_virtual_index(Some(0), 10, 2, "ArrowUp"), Some(0));
        assert_eq!(next_virtual_index(Some(9), 10, 2, "ArrowDown"), Some(9));
        assert_eq!(next_virtual_index(Some(12), 10, 0, "PageUp"), Some(8));
        assert_eq!(
            next_virtual_index(Some(1), 10, usize::MAX, "PageUp"),
            Some(0)
        );
        assert_eq!(
            next_virtual_index(Some(1), 10, usize::MAX, "PageDown"),
            Some(9)
        );
        assert_eq!(next_virtual_index(Some(0), 10, 2, "Enter"), None);
    }

    #[test]
    fn density_and_keyboard_scrolling_use_css_pixels() {
        assert_eq!(density_row_height_px(Density::Standard, 48, 32), 48);
        assert_eq!(density_row_height_px(Density::Compact, 48, 32), 32);
        assert_eq!(scroll_top_for_row(1, 44, 132.0, 88.0), 44.0);
        assert_eq!(scroll_top_for_row(4, 44, 132.0, 88.0), 132.0);
        assert_eq!(scroll_top_for_row(5, 44, 132.0, 88.0), 176.0);
        assert_eq!(scroll_top_for_row(1, 44, 0.5, 88.0), 0.5);
        assert_eq!(scroll_top_for_row(1, 44, f64::NAN, f64::INFINITY), 44.0);
        assert!(scroll_top_for_row(usize::MAX, u32::MAX, 0.0, 440.0).is_finite());
    }

    #[test]
    fn basis_points_round_half_away_from_zero_without_floats() {
        let change = |previous, current| {
            BasisPoints::from_money_change(MoneyCents(previous), MoneyCents(current))
                .map(BasisPoints::as_i32)
        };
        assert_eq!(change(0, 1), None);
        assert_eq!(change(10_000, 10_125), Some(125));
        assert_eq!(change(10_000, 9950), Some(-50));
        assert_eq!(change(20_000, 20_001), Some(1));
        assert_eq!(change(20_000, 19_997), Some(-2));
        assert_eq!(change(-20_000, -19_999), Some(-1));
        assert_eq!(change(20_001, 20_002), Some(0));
        assert_eq!(change(i64::MIN, i64::MAX), Some(-20_000));
        assert_eq!(change(1, i64::MAX), None);
        assert_eq!(change(1, i64::MIN), None);
        assert_eq!(BasisPoints(125).format_percent(), "+1.25%");
        assert_eq!(BasisPoints(-50).format_percent(), "-0.50%");
        assert_eq!(BasisPoints::ZERO.format_percent(), "0.00%");
        assert_eq!(BasisPoints(i32::MIN).to_string(), "-21474836.48%");
    }

    #[test]
    fn ten_thousand_instruments_are_unique_searchable_and_consistent() {
        let rows = generate_watchlist_instruments(10_000);
        assert_eq!(rows.len(), 10_000);
        assert_eq!(rows, generate_watchlist_instruments(10_000));
        let mut symbols = HashSet::new();
        let mut sectors = HashSet::new();
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.id, format!("inst-{i:05}"));
            assert!(!row.symbol.is_empty() && symbols.insert(&row.symbol));
            assert!(!row.name.is_empty() && !row.sector.is_empty());
            sectors.insert(&row.sector);
            assert!(row.open_cents >= MoneyCents(100));
            assert!(row.bid_cents >= MoneyCents(1));
            assert!(row.bid_cents < row.last_cents && row.last_cents < row.ask_cents);
            assert_eq!(
                Some(row.change_bps),
                BasisPoints::from_money_change(row.open_cents, row.last_cents)
            );
            assert_eq!(row.last_tick, 0);
        }
        assert_eq!(sectors.len(), 6);
    }

    #[test]
    fn batches_reach_both_visible_and_offscreen_rows() {
        assert!(generate_batch_ticks(0, 1, 5, None).is_empty());
        assert!(generate_batch_ticks(100, 1, 0, Some(0..100)).is_empty());
        for range in [0..1, 50..60, 99..usize::MAX] {
            let batch = generate_batch_ticks(100, u64::MAX, 2, Some(range.clone()));
            assert_eq!(batch.len(), 2);
            assert_eq!(
                batch,
                generate_batch_ticks(100, u64::MAX, 2, Some(range.clone()))
            );
            assert!(batch.iter().all(|tick| tick.index < 100));
            assert!(batch.iter().any(|tick| range.contains(&tick.index)));
            assert!(batch.iter().any(|tick| !range.contains(&tick.index)));
        }
        for range in [0..0, 100..105, 0..100] {
            assert_eq!(
                generate_batch_ticks(100, 2, 20, Some(range)),
                generate_batch_ticks(100, 2, 20, None)
            );
        }
    }

    #[test]
    fn updates_clamp_prices_and_volume_and_preserve_identity() {
        let mut rows = generate_watchlist_instruments(2);
        let original = rows.clone();
        let update = QuoteTick {
            index: 0,
            delta_cents: i64::MIN,
            volume_delta: u64::MAX,
        };
        let invalid = QuoteTick {
            index: usize::MAX,
            ..update
        };
        assert_eq!(apply_watchlist_tick(&mut rows, 4, &[invalid, update]), 1);
        assert_eq!(rows[1], original[1]);
        assert_eq!(rows[0].last_cents, MoneyCents(1));
        assert_eq!(rows[0].bid_cents, MoneyCents(1));
        assert!(rows[0].ask_cents > rows[0].last_cents);
        assert_eq!(rows[0].last_direction, QuoteDirection::Down);
        assert_eq!(rows[0].last_tick, 4);
        assert_eq!(rows[0].volume, u64::MAX);
        assert_eq!(
            Some(rows[0].change_bps),
            BasisPoints::from_money_change(rows[0].open_cents, MoneyCents(1))
        );
        assert_eq!(apply_watchlist_tick(&mut rows, 5, &[update]), 1);
        assert_eq!(rows[0].last_direction, QuoteDirection::Flat);
        let up = QuoteTick {
            delta_cents: i64::MAX,
            ..update
        };
        assert_eq!(apply_watchlist_tick(&mut rows, 6, &[up]), 1);
        let row = &rows[0];
        assert_eq!(row.last_direction, QuoteDirection::Up);
        assert_eq!(row.last_cents, MoneyCents(i64::MAX));
        assert!(row.bid_cents <= row.last_cents && row.last_cents <= row.ask_cents);
        assert_eq!(row.id, original[0].id);
        assert_eq!(row.name, original[0].name);
        assert_eq!(row.symbol, original[0].symbol);
        assert_eq!(row.sector, original[0].sector);
        assert_eq!(row.open_cents, original[0].open_cents);
    }

    #[test]
    fn ssr_preserves_logical_grid_geometry_and_caller_attributes() {
        let mut dom = VirtualDom::new(|| {
            let window = compute_virtual_window(10_000, 44, 440.0, 44.0, 0);
            rsx! {
                VirtualTableShell {
                    toolbar: rsx! { "Quotes" },
                    VirtualListViewport {
                        total_rows: 10_000,
                        window,
                        aria_label: "Market",
                        class: "caller-grid",
                        "data-feed": "demo",
                        header: rsx! {
                            div { role: "row", VirtualTableHeaderCell { numeric: true, "Last" } }
                        },
                        VirtualTableRow {
                            row_index: window.start,
                            selected: true,
                            active: true,
                            class: "caller-row",
                            "data-symbol": "NVA001",
                            VirtualTableCell { numeric: true, "$42.00" }
                        }
                    }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for part in [
            "Quotes",
            "v-block-vtable-shell",
            "v-block-vtable-viewport",
            "caller-grid",
            r#"data-morph-isolate="""#,
            r#"data-feed="demo""#,
            r#"role="grid""#,
            r#"aria-rowcount="10000""#,
            r#"aria-label="Market""#,
            r#"tabindex="0""#,
            "--vtable-row-h:44px",
            "height:440px",
            "height:439516px",
            r#"role="columnheader""#,
            r#"role="row""#,
            r#"aria-rowindex="11""#,
            r#"aria-selected="true""#,
            r#"data-selected="true""#,
            r#"data-active="true""#,
            "v-block-vtable-row",
            "caller-row",
            r#"data-symbol="NVA001""#,
            r#"role="gridcell""#,
            "v-block-vtable-cell -num",
            "$42.00",
        ] {
            assert!(html.contains(part), "missing {part} in {html}");
        }
    }
}
