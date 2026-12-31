//! High-frequency 10,000-row streaming trading watchlist workflow hosted under `/workflows`.

use std::{collections::BTreeSet, ops::Range};

use ariadyne_ui::blocks::order::{
    DraftMoneyInput, MoneyCents, MoneyParseError, QuantityParseError, format_money_cents,
    parse_quantity_in_range,
};
use ariadyne_ui::blocks::virtual_table::{
    DEFAULT_COMPACT_ROW_HEIGHT_PX, DEFAULT_OVERSCAN_ROWS, DEFAULT_STANDARD_ROW_HEIGHT_PX,
    DEFAULT_VIEWPORT_HEIGHT_PX, QuoteDirection, VirtualListViewport, VirtualTableCell,
    VirtualTableHeaderCell, VirtualTableRow, VirtualTableShell, WatchlistInstrument,
    apply_watchlist_tick, compute_virtual_window, density_row_height_px, generate_batch_ticks,
    generate_watchlist_instruments, use_stream_interval,
};
use ariadyne_ui::theme::{Density, ExecutionTone, MotionPolicy, use_theme};
use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

const WATCHLIST_INSTRUMENT_COUNT: usize = 10_000;
const STREAM_INTERVAL_MS: u32 = 120;
const TICK_BATCH_SIZE: usize = 32;
const MIN_ORDER_QTY: i64 = 1;
const MAX_ORDER_QTY: i64 = 100_000;

/// Order direction for the quick order ticket.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum OrderSide {
    #[default]
    Buy,
    Sell,
}

impl OrderSide {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Buy => "buy",
            Self::Sell => "sell",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Buy => "Buy",
            Self::Sell => "Sell",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "buy" => Some(Self::Buy),
            "sell" => Some(Self::Sell),
            _ => None,
        }
    }
}

/// Shared signal handles passed into each materialized row without inflating prop count.
#[derive(Clone, Copy, PartialEq)]
struct TicketSignals {
    selected_id: Signal<String>,
    selected_source_index: Signal<Option<usize>>,
    active_row_index: Signal<Option<usize>>,
    order_side: Signal<OrderSide>,
    qty_draft: Signal<String>,
    committed_qty: Signal<i64>,
    qty_error: Signal<Option<QuantityParseError>>,
    order_price: Signal<DraftMoneyInput>,
    order_status: Signal<String>,
}

/// Filters `instruments` case-insensitively across symbol, name, sector, and ID.
///
/// Returns `None` when `query` is empty after trimming so callers can use O(1) direct indexing.
fn filter_instrument_indices(
    instruments: &[WatchlistInstrument],
    query: &str,
) -> Option<Vec<usize>> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let needle = trimmed.to_ascii_lowercase();
    let matches = instruments
        .iter()
        .enumerate()
        .filter(|(_, inst)| {
            inst.symbol.to_ascii_lowercase().contains(&needle)
                || inst.name.to_ascii_lowercase().contains(&needle)
                || inst.sector.to_ascii_lowercase().contains(&needle)
                || inst.id.to_ascii_lowercase().contains(&needle)
        })
        .map(|(index, _)| index)
        .collect();
    Some(matches)
}

/// Maps the visible virtual window back to a bounded source-index range for batch tick focus.
fn compute_focus_range(
    total_all: usize,
    window_range: Range<usize>,
    filtered: Option<&[usize]>,
) -> Range<usize> {
    if total_all == 0 {
        return 0..0;
    }
    match filtered {
        None => {
            let start = window_range.start.min(total_all);
            let end = window_range.end.min(total_all).max(start);
            start..end
        }
        Some(indices) => {
            let start_pos = window_range.start.min(indices.len());
            let end_pos = window_range.end.min(indices.len()).max(start_pos);
            let slice = &indices[start_pos..end_pos];
            match (slice.first(), slice.last()) {
                (Some(&first), Some(&last)) => {
                    let start = first.min(total_all);
                    let end = last.saturating_add(1).min(total_all).max(start);
                    start..end
                }
                _ => 0..0,
            }
        }
    }
}

/// Computes exact checked `i128` notional cents for `(qty, unit_price)`.
fn compute_notional(qty: i64, unit_price: MoneyCents) -> Option<MoneyCents> {
    let product = i128::from(qty).checked_mul(i128::from(unit_price.cents()))?;
    i64::try_from(product).ok().map(MoneyCents)
}

fn watchlist_qty_message(error: QuantityParseError) -> &'static str {
    match error {
        QuantityParseError::OutOfRange => "Quantity must be between 1 and 100,000",
        _ => error.message(),
    }
}

fn latest_quote_for_row(
    instruments: Signal<Vec<WatchlistInstrument>>,
    source_idx: usize,
    id: &str,
    fallback: MoneyCents,
) -> MoneyCents {
    let list = instruments.peek();
    list.get(source_idx)
        .filter(|inst| inst.id == id)
        .or_else(|| list.iter().find(|inst| inst.id == id))
        .map_or(fallback, |inst| inst.last_cents)
}

struct RowRef<'a> {
    source_idx: usize,
    row_id: &'a str,
    row_symbol: &'a str,
    pos: usize,
    fallback_cents: MoneyCents,
}

fn apply_row_stage_order(
    instruments: Signal<Vec<WatchlistInstrument>>,
    target: RowRef<'_>,
    side: OrderSide,
    mut ticket: TicketSignals,
) {
    let quote = latest_quote_for_row(
        instruments,
        target.source_idx,
        target.row_id,
        target.fallback_cents,
    );
    ticket.selected_id.set(target.row_id.to_string());
    ticket.selected_source_index.set(Some(target.source_idx));
    ticket.active_row_index.set(Some(target.pos));
    ticket.order_side.set(side);
    ticket.qty_draft.set("100".to_string());
    ticket.committed_qty.set(100);
    ticket.qty_error.set(None);
    ticket.order_price.write().sync_to(quote);
    ticket.order_status.set(format!(
        "Staged {} 100 {} @ {}",
        side.label(),
        target.row_symbol,
        format_money_cents(quote)
    ));
}

/// Renders the virtualized 10k-row trading watchlist and quick order ticket.
#[component]
pub(crate) fn WatchlistWorkflow(
    cut_primary: ReadSignal<bool>,
    active: ReadSignal<bool>,
) -> Element {
    let mut instruments = use_signal(|| generate_watchlist_instruments(WATCHLIST_INSTRUMENT_COUNT));
    let search_query = use_signal(String::new);
    let mut search_query_writer = search_query;
    let mut reset_scroll_nonce = use_signal(|| 0u64);
    let mut scroll_top = use_signal(|| 0.0_f64);
    let mut viewport_height = use_signal(|| f64::from(DEFAULT_VIEWPORT_HEIGHT_PX));

    let selected_id = use_signal(|| {
        instruments
            .peek()
            .first()
            .map(|inst| inst.id.clone())
            .unwrap_or_default()
    });
    let selected_source_index = use_signal(|| (!instruments.peek().is_empty()).then_some(0usize));
    let mut active_row_index = use_signal(|| (!instruments.peek().is_empty()).then_some(0usize));
    let pinned = use_signal(BTreeSet::<String>::new);

    let mut order_side = use_signal(|| OrderSide::Buy);
    let mut qty_draft = use_signal(|| "100".to_string());
    let mut committed_qty = use_signal(|| 100i64);
    let mut qty_error = use_signal(|| None::<QuantityParseError>);
    let mut order_price = use_signal(|| {
        DraftMoneyInput::from_committed(
            instruments
                .peek()
                .first()
                .map_or(MoneyCents::ZERO, |inst| inst.last_cents),
        )
    });
    let mut order_status = use_signal(String::new);

    let mut tick_seq = use_signal(|| 0u64);
    let mut streaming = use_signal(|| false);
    let mut viewport_visible = use_signal(|| true);

    let theme_ctx = use_theme();
    let active_density = use_memo(move || {
        theme_ctx
            .map(|ctx| (ctx.density)())
            .unwrap_or(Density::Standard)
    });
    let is_reduced =
        use_memo(move || theme_ctx.is_some_and(|ctx| (ctx.motion)() == MotionPolicy::Reduced));

    // Peek `instruments` so live price ticks never rescan 10,000 rows in this memo.
    let filtered_indices = use_memo(move || {
        let query = search_query();
        let list = instruments.peek();
        filter_instrument_indices(&list, &query)
    });

    let stream_active =
        use_memo(move || active() && streaming() && viewport_visible() && !is_reduced());

    let apply_tick_batch = use_callback(move |()| {
        let next_seq = tick_seq.peek().wrapping_add(1);
        tick_seq.set(next_seq);

        let (total_all, focus_range) = {
            let all = instruments.peek();
            let total_all = all.len();
            let filtered = filtered_indices.peek();
            let total_filtered = filtered.as_ref().map_or(total_all, Vec::len);
            let row_h = density_row_height_px(
                *active_density.peek(),
                DEFAULT_STANDARD_ROW_HEIGHT_PX,
                DEFAULT_COMPACT_ROW_HEIGHT_PX,
            );
            let cur_window = compute_virtual_window(
                total_filtered,
                row_h,
                *scroll_top.peek(),
                *viewport_height.peek(),
                DEFAULT_OVERSCAN_ROWS,
            );
            let focus = compute_focus_range(
                total_all,
                cur_window.range(),
                filtered.as_ref().map(Vec::as_slice),
            );
            (total_all, focus)
        };

        let updates = generate_batch_ticks(total_all, next_seq, TICK_BATCH_SIZE, Some(focus_range));
        let selected_last_cents = {
            let mut guard = instruments.write();
            let _updated = apply_watchlist_tick(&mut guard, next_seq, &updates);
            let sel_id = selected_id.peek();
            let sel_idx = *selected_source_index.peek();
            sel_idx
                .and_then(|idx| guard.get(idx))
                .filter(|inst| inst.id == *sel_id)
                .or_else(|| guard.iter().find(|inst| inst.id == *sel_id))
                .map(|inst| inst.last_cents)
        };

        if let Some(last_cents) = selected_last_cents {
            order_price.write().apply_external_quote(last_cents);
        }
    });

    use_stream_interval(stream_active.into(), STREAM_INTERVAL_MS, apply_tick_batch);

    let row_height_px = density_row_height_px(
        active_density(),
        DEFAULT_STANDARD_ROW_HEIGHT_PX,
        DEFAULT_COMPACT_ROW_HEIGHT_PX,
    );

    let cur_scroll_top = scroll_top();
    let cur_viewport_height = viewport_height();
    let cur_selected_id = selected_id();
    let cur_selected_idx = selected_source_index();
    let cur_active_row = active_row_index();
    let pinned_snapshot = pinned.read().clone();

    let (total_filtered, window, visible_rows, selected_inst) = {
        let all = instruments.read();
        let filtered = filtered_indices.read();
        let total_all = all.len();
        let total_filtered = filtered.as_ref().map_or(total_all, Vec::len);
        let window = compute_virtual_window(
            total_filtered,
            row_height_px,
            cur_scroll_top,
            cur_viewport_height,
            DEFAULT_OVERSCAN_ROWS,
        );
        let visible_rows = window
            .range()
            .filter_map(|pos| {
                let source_idx = match filtered.as_ref() {
                    Some(indices) => *indices.get(pos)?,
                    None => pos,
                };
                all.get(source_idx)
                    .cloned()
                    .map(|inst| (pos, source_idx, inst))
            })
            .collect::<Vec<_>>();
        let selected_inst = cur_selected_idx
            .and_then(|idx| all.get(idx))
            .filter(|inst| inst.id == cur_selected_id)
            .or_else(|| all.iter().find(|inst| inst.id == cur_selected_id))
            .cloned();
        (total_filtered, window, visible_rows, selected_inst)
    };

    let rendered_count = visible_rows.len();
    let is_streaming = streaming();
    let is_stream_active = stream_active();
    let stream_state_label = if is_stream_active {
        "Streaming"
    } else if is_streaming && is_reduced() {
        "Paused (reduced motion)"
    } else if is_streaming && !viewport_visible() {
        "Paused (offscreen)"
    } else {
        "Stopped"
    };
    let stream_state_variant = if is_stream_active {
        BadgeVariant::OliveSoft
    } else if is_streaming {
        BadgeVariant::YellowSoft
    } else {
        BadgeVariant::Default
    };
    let stream_toggle_label = if is_streaming {
        "Stop stream"
    } else {
        "Start stream"
    };
    let stream_toggle_pressed = if is_streaming { "true" } else { "false" };
    let tick_count_label = format!("Tick {}", tick_seq());
    let row_summary_label = format!("{total_filtered} rows · {rendered_count} rendered");
    let current_search = search_query();
    let empty_label = format!("No instruments match \"{current_search}\".");

    let ticket_signals = TicketSignals {
        selected_id,
        selected_source_index,
        active_row_index,
        order_side,
        qty_draft,
        committed_qty,
        qty_error,
        order_price,
        order_status,
    };

    let selected_symbol = selected_inst
        .as_ref()
        .map_or_else(|| "—".to_string(), |inst| inst.symbol.clone());
    let selected_name = selected_inst.as_ref().map_or_else(
        || "Select an instrument".to_string(),
        |inst| format!("{} · {}", inst.name, inst.sector),
    );
    let selected_last_cents = selected_inst
        .as_ref()
        .map_or(MoneyCents::ZERO, |inst| inst.last_cents);
    let selected_last_display = format_money_cents(selected_last_cents);
    let selected_direction_str = selected_inst
        .as_ref()
        .map_or("flat", |inst| inst.last_direction.as_str());
    let selected_last_tone = match selected_inst.as_ref().map(|inst| inst.last_direction) {
        Some(QuoteDirection::Up) => NumericTone::Up,
        Some(QuoteDirection::Down) => NumericTone::Down,
        _ => NumericTone::Flat,
    };
    let selected_change_bps = selected_inst
        .as_ref()
        .map_or(0, |inst| inst.change_bps.as_i32());
    let selected_change_display = selected_inst.as_ref().map_or_else(
        || "0.00%".to_string(),
        |inst| inst.change_bps.format_percent(),
    );

    let price_state = order_price.read().clone();
    let price_error_text = price_state.error.map(MoneyParseError::message);
    let qty_error_text = qty_error().map(watchlist_qty_message);
    let cur_committed_qty = committed_qty();
    let notional_display = compute_notional(cur_committed_qty, price_state.committed)
        .map_or_else(|| "Overflow".to_string(), format_money_cents);
    let cur_side = order_side();
    let primary_surface = cut_primary().then(|| SurfaceStyle::cut_diagonal(8.0));
    let cur_status = order_status();
    let exec_tone = if cur_status.starts_with("Staged") || cur_status.starts_with("Synced") {
        ExecutionTone::Filled
    } else {
        ExecutionTone::Working
    };
    let exec_tone_label = match exec_tone {
        ExecutionTone::Filled => "Filled",
        ExecutionTone::Working => "Working",
        ExecutionTone::Partial => "Partial",
        ExecutionTone::Stale => "Stale",
        ExecutionTone::Rejected => "Rejected",
    };
    let exec_tone_style = format!(
        "color:{};background:{};",
        exec_tone.css_var(),
        exec_tone.bg_css_var()
    );

    rsx! {
        div { class: "v-block-vtable-layout", "data-testid": "watchlist-workflow",
            VirtualTableShell {
                toolbar: rsx! {
                    div { class: "v-block-toolbar",
                        div { class: "v-block-row",
                            Input {
                                id: "wf-watchlist-search",
                                "data-testid": "watchlist-search",
                                class: "v-block-search",
                                aria_label: "Filter instruments",
                                placeholder: "Search symbol, name, sector, or ID...",
                                value: current_search,
                                oninput: move |ev: FormEvent| {
                                    let next = ev.value();
                                    if *search_query.peek() != next {
                                        search_query_writer.set(next);
                                        let next_nonce = reset_scroll_nonce.peek().wrapping_add(1);
                                        reset_scroll_nonce.set(next_nonce);
                                        scroll_top.set(0.0);
                                        active_row_index.set(None);
                                    }
                                },
                            }
                        }
                        div { class: "v-block-row",
                            Button {
                                "data-testid": "watchlist-batch-tick",
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                onclick: move |_| apply_tick_batch.call(()),
                                "Batch tick"
                            }
                            Button {
                                "data-testid": "watchlist-stream-toggle",
                                variant: if is_streaming { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                size: ButtonSize::Sm,
                                aria_pressed: stream_toggle_pressed,
                                onclick: move |_| streaming.toggle(),
                                "{stream_toggle_label}"
                            }
                        }
                    }
                },
                status: rsx! {
                    div { class: "v-block-row",
                        Badge {
                            "data-testid": "watchlist-tick-count",
                            variant: BadgeVariant::Cream,
                            size: BadgeSize::Sm,
                            "{tick_count_label}"
                        }
                        Badge {
                            "data-testid": "watchlist-stream-state",
                            variant: stream_state_variant,
                            size: BadgeSize::Sm,
                            "{stream_state_label}"
                        }
                        Badge {
                            "data-testid": "watchlist-row-summary",
                            variant: BadgeVariant::Default,
                            size: BadgeSize::Sm,
                            "{row_summary_label}"
                        }
                    }
                },
                VirtualListViewport {
                    "data-testid": "watchlist-viewport",
                    aria_label: "10,000-instrument trading watchlist",
                    aria_activedescendant: cur_active_row
                        .filter(|index| window.range().contains(index))
                        .map(|index| format!("wf-watchlist-row-{index}")),
                    total_rows: total_filtered,
                    window,
                    row_height_px: Some(row_height_px),
                    viewport_height_px: DEFAULT_VIEWPORT_HEIGHT_PX,
                    active_index: cur_active_row,
                    on_active_index_change: move |idx: usize| active_row_index.set(Some(idx)),
                    on_scroll_top_change: move |top: f64| scroll_top.set(top),
                    on_viewport_height_change: move |height: f64| viewport_height.set(height),
                    on_visible_change: move |visible: bool| viewport_visible.set(visible),
                    reset_scroll_nonce,
                    header: rsx! {
                        div { class: "v-block-vtable-header", role: "row",
                            VirtualTableHeaderCell { "Instrument" }
                            VirtualTableHeaderCell { "Sector" }
                            VirtualTableHeaderCell { numeric: true, "Last" }
                            VirtualTableHeaderCell { numeric: true, "Bid / Ask" }
                            VirtualTableHeaderCell { numeric: true, "Change" }
                            VirtualTableHeaderCell { numeric: true, "Volume" }
                            VirtualTableHeaderCell { "Actions" }
                        }
                    },
                    empty: rsx! {
                        div { class: "v-block-status-line", "data-testid": "watchlist-empty",
                            "{empty_label}"
                        }
                    },
                    for (pos, source_idx, inst) in visible_rows {
                        WatchlistRow {
                            key: "{inst.id}",
                            pos,
                            source_idx,
                            is_selected: inst.id == cur_selected_id,
                            is_active: cur_active_row == Some(pos),
                            is_pinned: pinned_snapshot.contains(&inst.id),
                            inst,
                            instruments,
                            pinned,
                            ticket: ticket_signals,
                        }
                    }
                }
            }

            Card { class: "v-block-card", "data-testid": "watchlist-order-ticket",
                CardHeader {
                    div { class: "v-block-row-between",
                        div { class: "wf-stack",
                            CardTitle {
                                "Quick order · "
                                span { "data-testid": "watchlist-selected-symbol", "{selected_symbol}" }
                            }
                            CardDescription { "{selected_name}" }
                        }
                        div { class: "v-block-row",
                            Badge {
                                "data-testid": "watchlist-selected-last",
                                variant: BadgeVariant::Cream,
                                size: BadgeSize::Sm,
                                NumericText {
                                    align: NumericAlign::End,
                                    tone: selected_last_tone,
                                    "data-dir": selected_direction_str,
                                    "{selected_last_display}"
                                }
                            }
                            ChangeIndicator {
                                "data-testid": "watchlist-selected-change",
                                direction: ChangeDirection::from_i32(selected_change_bps),
                                value: selected_change_display,
                                soft: true,
                            }
                        }
                    }
                }
                CardContent { class: "v-block-stack",
                    div { class: "wf-stack",
                        span { class: "wf-status-line", "Side" }
                        ButtonGroup {
                            aria_label: "Order side",
                            value: Some(cur_side.as_str().to_string()),
                            on_value_change: move |next: Option<String>| {
                                if let Some(side) = next.as_deref().and_then(OrderSide::parse) {
                                    order_side.set(side);
                                }
                            },
                            ButtonGroupItem {
                                "data-testid": "watchlist-side-buy",
                                value: "buy",
                                "Buy"
                            }
                            ButtonGroupItem {
                                "data-testid": "watchlist-side-sell",
                                value: "sell",
                                "Sell"
                            }
                        }
                    }

                    div { class: "wf-stack",
                        label { r#for: "wf-watchlist-order-qty", class: "wf-status-line", "Quantity" }
                        Input {
                            id: "wf-watchlist-order-qty",
                            "data-testid": "watchlist-order-qty",
                            value: qty_draft,
                            inputmode: "numeric",
                            aria_invalid: qty_error_text.is_some().then_some("true"),
                            oninput: move |ev: FormEvent| {
                                let raw = ev.value();
                                qty_draft.set(raw.clone());
                                match parse_quantity_in_range(&raw, MIN_ORDER_QTY, MAX_ORDER_QTY) {
                                    Ok(qty) => {
                                        committed_qty.set(qty);
                                        qty_error.set(None);
                                    }
                                    Err(err) => {
                                        qty_error.set(Some(err));
                                    }
                                }
                            },
                        }
                        if let Some(message) = qty_error_text {
                            p {
                                class: "v-block-inline-error",
                                "data-testid": "watchlist-order-qty-error",
                                "{message}"
                            }
                        }
                    }

                    div { class: "wf-stack",
                        label { r#for: "wf-watchlist-order-price", class: "wf-status-line", "Limit price" }
                        Input {
                            id: "wf-watchlist-order-price",
                            "data-testid": "watchlist-order-price",
                            value: price_state.draft,
                            inputmode: "decimal",
                            aria_invalid: price_error_text.is_some().then_some("true"),
                            oninput: move |ev: FormEvent| {
                                let raw = ev.value();
                                order_price.write().edit(&raw);
                            },
                        }
                        if let Some(message) = price_error_text {
                            p {
                                class: "v-block-inline-error",
                                "data-testid": "watchlist-order-price-error",
                                "{message}"
                            }
                        }
                    }

                    div { class: "v-block-row-between",
                        span { class: "wf-status-line", "Estimated notional" }
                        NumericText {
                            align: NumericAlign::End,
                            "data-testid": "watchlist-order-notional",
                            strong { "{notional_display}" }
                        }
                    }

                    div { class: "v-block-row",
                        Button {
                            "data-testid": "watchlist-order-sync",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                let sel_id = selected_id.peek().clone();
                                let sel_idx = selected_source_index.peek().unwrap_or(0);
                                let quote = latest_quote_for_row(
                                    instruments,
                                    sel_idx,
                                    &sel_id,
                                    MoneyCents::ZERO,
                                );
                                order_price.write().sync_to(quote);
                                order_status.set(format!(
                                    "Synced limit price to {}",
                                    format_money_cents(quote)
                                ));
                            },
                            "Sync quote"
                        }
                        Button {
                            "data-testid": "watchlist-order-submit",
                            variant: ButtonVariant::Accent,
                            size: ButtonSize::Sm,
                            surface: primary_surface,
                            onclick: move |_| {
                                if let Some(err) = *qty_error.peek() {
                                    order_status.set(format!(
                                        "Fix quantity: {}",
                                        watchlist_qty_message(err)
                                    ));
                                    return;
                                }
                                let price_snapshot = order_price.peek().clone();
                                if let Some(err) = price_snapshot.error {
                                    order_status.set(format!(
                                        "Fix limit price: {}",
                                        err.message()
                                    ));
                                    return;
                                }
                                let qty = *committed_qty.peek();
                                let Some(notional) = compute_notional(qty, price_snapshot.committed) else {
                                    order_status.set("Order notional exceeds supported range".to_string());
                                    return;
                                };
                                let sel_id = selected_id.peek().clone();
                                let sel_idx = selected_source_index.peek().unwrap_or(0);
                                let symbol = {
                                    let all = instruments.peek();
                                    all.get(sel_idx)
                                        .filter(|inst| inst.id == sel_id)
                                        .or_else(|| all.iter().find(|inst| inst.id == sel_id))
                                        .map_or_else(|| sel_id.clone(), |inst| inst.symbol.clone())
                                };
                                let side = *order_side.peek();
                                order_status.set(format!(
                                    "Staged {} {} {} @ {} ({})",
                                    side.label(),
                                    qty,
                                    symbol,
                                    format_money_cents(price_snapshot.committed),
                                    format_money_cents(notional)
                                ));
                            },
                            "Stage order"
                        }
                    }

                    div { class: "v-block-row",
                        Badge {
                            "data-testid": "watchlist-exec-tone",
                            "data-exec-tone": exec_tone.as_str(),
                            size: BadgeSize::Sm,
                            style: exec_tone_style,
                            "{exec_tone_label}"
                        }
                        p {
                            class: "v-block-status-line",
                            role: "status",
                            aria_live: "polite",
                            "data-testid": "watchlist-order-status",
                            "{cur_status}"
                        }
                    }
                }
            }
        }
    }
}

/// One materialized virtualized row in the 10k-instrument watchlist.
#[component]
fn WatchlistRow(
    pos: usize,
    source_idx: usize,
    is_selected: bool,
    is_active: bool,
    is_pinned: bool,
    inst: WatchlistInstrument,
    instruments: Signal<Vec<WatchlistInstrument>>,
    mut pinned: Signal<BTreeSet<String>>,
    mut ticket: TicketSignals,
) -> Element {
    let row_id = inst.id.clone();
    let row_symbol = inst.symbol.clone();
    let row_name = inst.name.clone();
    let row_sector = inst.sector.clone();
    let inst_last_cents = inst.last_cents;
    let last_display = format_money_cents(inst.last_cents);
    let bid_display = format_money_cents(inst.bid_cents);
    let ask_display = format_money_cents(inst.ask_cents);
    let change_display = inst.change_bps.format_percent();
    let change_direction = ChangeDirection::from_i32(inst.change_bps.as_i32());
    let last_tone = match inst.last_direction {
        QuoteDirection::Up => NumericTone::Up,
        QuoteDirection::Down => NumericTone::Down,
        QuoteDirection::Flat => NumericTone::Flat,
    };
    let last_dir = inst.last_direction.as_str();
    let volume_display = inst.volume.to_string();

    let row_test_id = format!("watchlist-row-{row_id}");
    let menu_trigger_test_id = format!("watchlist-row-menu-{row_id}");
    let menu_content_test_id = format!("watchlist-row-menu-content-{row_id}");
    let menu_aria_label = format!("Actions for {row_symbol}");
    let pin_label = if is_pinned { "Unpin" } else { "Pin" };

    let click_id = row_id.clone();
    let click_symbol = row_symbol.clone();
    let buy_id = row_id.clone();
    let buy_symbol = row_symbol.clone();
    let sell_id = row_id.clone();
    let sell_symbol = row_symbol.clone();
    let pin_id = row_id.clone();
    let pin_symbol = row_symbol.clone();
    let sync_id = row_id.clone();
    let sync_symbol = row_symbol.clone();

    rsx! {
        VirtualTableRow {
            row_index: pos,
            selected: is_selected,
            active: is_active,
            id: "wf-watchlist-row-{pos}",
            "data-row-id": "{row_id}",
            "data-row-index": "{pos}",
            "data-testid": row_test_id,
            onclick: move |_| {
                // Only sync ticket quote when switching to a different instrument so clicking
                // the currently selected row preserves manual/partial drafts.
                if ticket.selected_id.peek().as_str() != click_id {
                    let quote = latest_quote_for_row(
                        instruments,
                        source_idx,
                        &click_id,
                        inst_last_cents,
                    );
                    ticket.selected_id.set(click_id.clone());
                    ticket.selected_source_index.set(Some(source_idx));
                    ticket.active_row_index.set(Some(pos));
                    ticket.order_price.write().sync_to(quote);
                    ticket.order_status.set(format!(
                        "Selected {click_symbol} at {}",
                        format_money_cents(quote)
                    ));
                }
            },
            VirtualTableCell {
                div { class: "v-block-row",
                    strong { "{row_symbol}" }
                    if is_pinned {
                        Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Pinned" }
                    }
                }
                div { class: "v-block-metric-label", "{row_name} · {row_id}" }
            }
            VirtualTableCell { "{row_sector}" }
            VirtualTableCell { numeric: true,
                NumericText {
                    align: NumericAlign::End,
                    tone: last_tone,
                    min_chars: Some(8),
                    "data-dir": last_dir,
                    "{last_display}"
                }
            }
            VirtualTableCell { numeric: true,
                span { class: "v-block-row", style: "justify-content:flex-end;gap:0.35rem",
                    NumericText {
                        align: NumericAlign::End,
                        tone: NumericTone::Bid,
                        "{bid_display}"
                    }
                    span { class: "v-block-metric-label", "/" }
                    NumericText {
                        align: NumericAlign::End,
                        tone: NumericTone::Ask,
                        "{ask_display}"
                    }
                }
            }
            VirtualTableCell { numeric: true,
                ChangeIndicator {
                    direction: change_direction,
                    value: change_display,
                    soft: false,
                }
            }
            VirtualTableCell { numeric: true,
                NumericText {
                    align: NumericAlign::End,
                    tone: NumericTone::Muted,
                    "{volume_display}"
                }
            }
            VirtualTableCell {
                div {
                    onclick: move |ev: MouseEvent| ev.stop_propagation(),
                    DropdownMenu { modal: false,
                        DropdownMenuTrigger {
                            "data-testid": menu_trigger_test_id,
                            aria_label: menu_aria_label,
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            chevron: true,
                            "Actions"
                        }
                        DropdownMenuContent {
                            "data-testid": menu_content_test_id,
                            align: Align::End,
                            DropdownMenuLabel { "{row_symbol}" }
                            DropdownMenuItem {
                                text_value: "Stage Buy 100",
                                adornment_id: "buy",
                                on_select: move |_| {
                                    apply_row_stage_order(
                                        instruments,
                                        RowRef {
                                            source_idx,
                                            row_id: &buy_id,
                                            row_symbol: &buy_symbol,
                                            pos,
                                            fallback_cents: inst_last_cents,
                                        },
                                        OrderSide::Buy,
                                        ticket,
                                    );
                                },
                                "Stage Buy 100"
                            }
                            DropdownMenuItem {
                                text_value: "Stage Sell 100",
                                adornment_id: "sell",
                                on_select: move |_| {
                                    apply_row_stage_order(
                                        instruments,
                                        RowRef {
                                            source_idx,
                                            row_id: &sell_id,
                                            row_symbol: &sell_symbol,
                                            pos,
                                            fallback_cents: inst_last_cents,
                                        },
                                        OrderSide::Sell,
                                        ticket,
                                    );
                                },
                                "Stage Sell 100"
                            }
                            DropdownMenuItem {
                                text_value: pin_label,
                                adornment_id: "pin",
                                on_select: move |_| {
                                    let now_pinned = {
                                        let mut set = pinned.write();
                                        if !set.insert(pin_id.clone()) {
                                            set.remove(&pin_id);
                                            false
                                        } else {
                                            true
                                        }
                                    };
                                    let verb = if now_pinned { "Pinned" } else { "Unpinned" };
                                    ticket.order_status.set(format!("{verb} {pin_symbol}"));
                                },
                                "{pin_label}"
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuItem {
                                text_value: "Sync ticket quote",
                                adornment_id: "sync",
                                on_select: move |_| {
                                    let quote = latest_quote_for_row(
                                        instruments,
                                        source_idx,
                                        &sync_id,
                                        inst_last_cents,
                                    );
                                    ticket.selected_id.set(sync_id.clone());
                                    ticket.selected_source_index.set(Some(source_idx));
                                    ticket.active_row_index.set(Some(pos));
                                    ticket.order_price.write().sync_to(quote);
                                    ticket.order_status.set(format!(
                                        "Synced {sync_symbol} quote to {}",
                                        format_money_cents(quote)
                                    ));
                                },
                                "Sync ticket quote"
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
    use ariadyne_ui::blocks::virtual_table::QuoteTick;

    #[test]
    fn generates_ten_thousand_deterministic_instruments() {
        let first = generate_watchlist_instruments(WATCHLIST_INSTRUMENT_COUNT);
        let second = generate_watchlist_instruments(WATCHLIST_INSTRUMENT_COUNT);
        assert_eq!(first.len(), WATCHLIST_INSTRUMENT_COUNT);
        assert_eq!(first, second);
        let unique_ids = first
            .iter()
            .map(|inst| inst.id.as_str())
            .collect::<BTreeSet<_>>();
        assert_eq!(unique_ids.len(), WATCHLIST_INSTRUMENT_COUNT);
    }

    #[test]
    fn search_filter_matches_case_insensitively_across_fields() {
        let rows = generate_watchlist_instruments(WATCHLIST_INSTRUMENT_COUNT);
        assert_eq!(filter_instrument_indices(&rows, ""), None);
        assert_eq!(filter_instrument_indices(&rows, "   "), None);

        let by_symbol = filter_instrument_indices(&rows, &rows[0].symbol.to_ascii_lowercase())
            .expect("non-empty symbol query should return Some");
        assert!(by_symbol.contains(&0));

        let by_sector = filter_instrument_indices(&rows, &rows[1].sector.to_ascii_uppercase())
            .expect("non-empty sector query should return Some");
        assert!(by_sector.contains(&1));

        let by_name = filter_instrument_indices(&rows, &rows[2].name.to_ascii_lowercase())
            .expect("non-empty name query should return Some");
        assert!(by_name.contains(&2));

        let by_id = filter_instrument_indices(&rows, &rows[3].id)
            .expect("non-empty id query should return Some");
        assert_eq!(by_id, vec![3]);

        let empty = filter_instrument_indices(&rows, "__no_such_watchlist_instrument__");
        assert_eq!(empty, Some(Vec::new()));
    }

    #[test]
    fn partial_draft_survives_apply_watchlist_tick() {
        let mut rows = generate_watchlist_instruments(16);
        let initial_quote = rows[0].last_cents;

        let mut unedited = DraftMoneyInput::from_committed(initial_quote);
        let mut manual = DraftMoneyInput::from_committed(initial_quote);
        manual.edit("123.");
        assert_eq!(manual.draft, "123.");
        assert_eq!(manual.committed, initial_quote);
        assert!(manual.error.is_some());

        let updates = vec![QuoteTick {
            index: 0,
            delta_cents: 150,
            volume_delta: 250,
        }];
        let updated = apply_watchlist_tick(&mut rows, 1, &updates);
        assert_eq!(updated, 1);
        assert_eq!(
            rows[0].last_cents,
            MoneyCents::from_cents(initial_quote.cents() + 150)
        );

        unedited.apply_external_quote(rows[0].last_cents);
        manual.apply_external_quote(rows[0].last_cents);

        assert_eq!(unedited.committed, rows[0].last_cents);
        assert_eq!(unedited.draft, format_money_cents(rows[0].last_cents));
        assert_eq!(manual.draft, "123.");
        assert_eq!(manual.committed, initial_quote);
        assert!(manual.error.is_some());
    }
}
