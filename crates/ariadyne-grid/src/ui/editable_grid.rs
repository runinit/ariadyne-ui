//! Non-generic, dual-axis virtualized editable data grid with sticky pinned columns,
//! keyboard and pointer range selection, deterministic sorting, and async-safe inline editing.

use crate::model::{
    DEFAULT_GRID_COL_OVERSCAN, DEFAULT_GRID_COMPACT_ROW_HEIGHT_PX, DEFAULT_GRID_ROW_HEIGHT_PX,
    DEFAULT_GRID_ROW_OVERSCAN, DEFAULT_GRID_VIEWPORT_HEIGHT_PX, GridCellId, GridColumn,
    GridColumnLayout, GridColumnPlacement, GridCommitDecision, GridCommitFeedback,
    GridContextualAction, GridContextualActionEvent, GridEditCommitRequest, GridPin, GridRow,
    GridSelectionRange, GridSort, GridSortDirection, GridViewportMetrics, compute_column_layout,
    compute_column_window, compute_row_window, next_grid_sort, resolve_selection_rect,
    row_index_by_id, scroll_left_for_column, selected_cells_in_rect, sort_grid_rows,
};
#[cfg(target_arch = "wasm32")]
use ariadyne_foundation::motion::focus_no_scroll;
use ariadyne_foundation::{
    Controlled,
    attributes::{attributes, merge},
    controlled::use_controlled_state,
    event_helpers::is_key_default_prevented,
    id::use_instance_id,
    motion::{browser::dom, use_behaviour},
    theme::{Density, use_theme},
};
use ariadyne_primitives::blocks::{density_row_height_px, scroll_top_for_row};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const STANDARD_HEADER_HEIGHT_PX: u32 = 44;
const COMPACT_HEADER_HEIGHT_PX: u32 = 36;
const DEFAULT_MEASURED_WIDTH_PX: f64 = 960.0;

#[derive(Clone, Copy, PartialEq, Eq)]
struct GridConfig {
    row_height_px: u32,
    header_height_px: u32,
    viewport_height_px: u32,
    row_overscan: usize,
    col_overscan: usize,
    readonly: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ActiveEdit {
    cell: GridCellId,
    previous_value: String,
    draft: String,
    error: Option<String>,
    pending_request_id: Option<u64>,
}

#[derive(Clone)]
enum ColumnSlot {
    Spacer {
        key: &'static str,
        width_px: u64,
    },
    Cell {
        key: String,
        col_id: String,
        label: String,
        visual_index: usize,
        width_px: u32,
        editable: bool,
        sortable: bool,
        numeric: bool,
        pin: GridPin,
        pin_edge: &'static str,
        left_offset_px: u64,
        right_offset_px: u64,
        placeholder: Option<String>,
        aria_sort: Option<&'static str>,
        sort_label: String,
    },
}

const fn bool_attr(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn sticky_style(width_px: u32, pin: GridPin, left_offset_px: u64, right_offset_px: u64) -> String {
    match pin {
        GridPin::Left => {
            format!("flex:0 0 {width_px}px;width:{width_px}px;left:{left_offset_px}px;")
        }
        GridPin::Right => {
            format!("flex:0 0 {width_px}px;width:{width_px}px;right:{right_offset_px}px;")
        }
        GridPin::None => format!("flex:0 0 {width_px}px;width:{width_px}px;"),
    }
}

fn format_selection_summary(cell_count: usize, row_count: usize) -> String {
    if cell_count == 0 {
        "0 selected".to_string()
    } else if cell_count == 1 {
        "1 cell selected".to_string()
    } else if row_count == 1 {
        format!("{cell_count} cells \u{00b7} 1 row selected")
    } else {
        format!("{cell_count} cells \u{00b7} {row_count} rows selected")
    }
}

fn build_column_slot(
    placement: &GridColumnPlacement,
    layout: &GridColumnLayout,
    active_sort: Option<&GridSort>,
) -> ColumnSlot {
    let col = &placement.column;
    let current_dir = active_sort
        .filter(|s| s.column_id == col.id)
        .map(|s| s.direction);
    let aria_sort = col
        .sortable
        .then(|| current_dir.map_or("none", GridSortDirection::aria_sort));
    let sort_label = match current_dir {
        Some(GridSortDirection::Asc) => format!("Sort {} descending", col.label),
        Some(GridSortDirection::Desc) => format!("Clear sort on {}", col.label),
        None => format!("Sort {} ascending", col.label),
    };
    ColumnSlot::Cell {
        key: col.id.clone(),
        col_id: col.id.clone(),
        label: col.label.clone(),
        visual_index: placement.visual_index,
        width_px: col.width_px,
        editable: col.editable,
        sortable: col.sortable,
        numeric: col.numeric,
        pin: col.pin,
        pin_edge: layout.pin_edge_attr(placement),
        left_offset_px: placement.left_offset_px,
        right_offset_px: placement.right_offset_px,
        placeholder: col.placeholder.clone(),
        aria_sort,
        sort_label,
    }
}

fn measure_header_height(viewport: &HtmlElement, fallback: u32) -> u32 {
    viewport
        .first_element_child()
        .and_then(|node| node.first_element_child())
        .and_then(|node| node.dyn_into::<HtmlElement>().ok())
        .map_or(fallback, |el| el.offset_height().max(0) as u32)
}

#[cfg(target_arch = "wasm32")]
fn is_grid_body_key_target(event: &web_sys::KeyboardEvent, host: Option<&HtmlElement>) -> bool {
    let Some(target) = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return true;
    };
    if let Some(host) = host
        && target.is_same_node(Some(host.as_ref()))
    {
        return true;
    }
    target
        .closest(r#"[data-slot="editable-grid-cell"]"#)
        .ok()
        .flatten()
        .is_some()
}

#[cfg(not(target_arch = "wasm32"))]
fn is_grid_body_key_target(_event: &web_sys::KeyboardEvent, _host: Option<&HtmlElement>) -> bool {
    true
}

#[cfg(target_arch = "wasm32")]
fn escape_css_attr_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch == '\\' || ch == '"' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[cfg(target_arch = "wasm32")]
fn focus_grid_cell(host: &HtmlElement, cell: &GridCellId) {
    let row = escape_css_attr_value(&cell.row_id);
    let col = escape_css_attr_value(&cell.col_id);
    let selector =
        format!(r#"[data-slot="editable-grid-cell"][data-row-id="{row}"][data-col-id="{col}"]"#);
    if let Ok(Some(target)) = host.query_selector(&selector)
        && let Ok(html) = target.dyn_into::<HtmlElement>()
    {
        focus_no_scroll(&html);
    } else {
        focus_no_scroll(host);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_grid_cell(_host: &HtmlElement, _cell: &GridCellId) {}

fn initial_focus_cell(rows: &[GridRow], layout: &GridColumnLayout) -> Option<GridCellId> {
    let row = rows.first()?;
    let col_id = layout.col_id_at(0)?;
    Some(GridCellId::new(row.id.clone(), col_id.to_owned()))
}

fn resolve_active_coord(
    focused: Option<&GridCellId>,
    rows: &[GridRow],
    layout: &GridColumnLayout,
) -> Option<(usize, usize)> {
    if rows.is_empty() || layout.total_cols() == 0 {
        return None;
    }
    if let Some(cell) = focused
        && let (Some(r), Some(c)) = (
            row_index_by_id(rows, &cell.row_id),
            layout.col_index_by_id(&cell.col_id),
        )
    {
        return Some((r, c));
    }
    Some((0, 0))
}

fn is_printable_edit_key(key: &web_sys::KeyboardEvent) -> Option<String> {
    if key.ctrl_key() || key.meta_key() || key.alt_key() || key.is_composing() {
        return None;
    }
    let text = key.key();
    if text == " " {
        return None;
    }
    let mut chars = text.chars();
    let ch = chars.next()?;
    if chars.next().is_some() || ch.is_control() {
        return None;
    }
    Some(text)
}

/// Non-generic editable data grid supporting dual-axis virtualization, sticky left/right
/// column pinning, keyboard and drag range selection, non-drag extend mode, deterministic
/// sorting, contextual actions, and synchronous or asynchronous edit commit validation.
#[component]
pub fn EditableDataGrid(
    /// Column definitions describing width, pinning, sorting, numeric alignment, and editability.
    columns: ReadSignal<Vec<GridColumn>>,
    /// Application-owned row records keyed by stable row ID.
    rows: ReadSignal<Vec<GridRow>>,
    /// Optional controlled or uncontrolled sort state.
    #[props(default, into)]
    sort: Controlled<Option<GridSort>>,
    /// Invoked whenever the user cycles sorting on a sortable column.
    #[props(default)]
    on_sort_change: Option<EventHandler<Option<GridSort>>>,
    /// Optional commit handler invoked when submitting an inline edit.
    #[props(default)]
    on_commit: Option<Callback<GridEditCommitRequest, GridCommitDecision>>,
    /// Optional asynchronous commit resolution correlated by `request_id`.
    #[props(default)]
    commit_feedback: ReadSignal<Option<GridCommitFeedback>>,
    /// Contextual action buttons rendered in the grid context bar.
    #[props(default)]
    contextual_actions: Vec<GridContextualAction>,
    /// Invoked when a contextual action button is clicked.
    #[props(default)]
    on_contextual_action: Option<EventHandler<GridContextualActionEvent>>,
    /// Invoked whenever rendered window counts change.
    #[props(default)]
    on_metrics_change: Option<EventHandler<GridViewportMetrics>>,
    /// Optional fixed row height override; defaults to the active theme density.
    #[props(default)]
    row_height_px: Option<u32>,
    /// Fixed viewport height in CSS pixels.
    #[props(default = DEFAULT_GRID_VIEWPORT_HEIGHT_PX)]
    viewport_height_px: u32,
    /// Extra rows materialized above and below the visible slice.
    #[props(default = DEFAULT_GRID_ROW_OVERSCAN)]
    row_overscan: usize,
    /// Extra scrollable columns materialized left and right of the visible slice.
    #[props(default = DEFAULT_GRID_COL_OVERSCAN)]
    col_overscan: usize,
    /// Disables inline editing across all columns when `true`.
    #[props(default)]
    readonly: bool,
    /// Accessible label applied to the grid viewport.
    #[props(default, into)]
    aria_label: Option<String>,
    /// Optional `(nonce, row_id)` pair to scroll an arbitrary row into view programmatically.
    #[props(default)]
    scroll_to_row_id: ReadSignal<Option<(u64, String)>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let theme = use_theme();
    let density = theme.map_or(Density::Standard, |ctx| (ctx.density)());
    let effective_row_h = row_height_px.unwrap_or_else(|| {
        density_row_height_px(
            density,
            DEFAULT_GRID_ROW_HEIGHT_PX,
            DEFAULT_GRID_COMPACT_ROW_HEIGHT_PX,
        )
    });
    let header_height_px = match density {
        Density::Standard => STANDARD_HEADER_HEIGHT_PX,
        Density::Compact => COMPACT_HEADER_HEIGHT_PX,
    };

    let next_cfg = GridConfig {
        row_height_px: effective_row_h,
        header_height_px,
        viewport_height_px,
        row_overscan,
        col_overscan,
        readonly,
    };
    let mut cfg = use_signal(|| next_cfg);
    if *cfg.peek() != next_cfg {
        cfg.set(next_cfg);
    }

    let mut cfg_on_commit = use_hook(|| CopyValue::new(on_commit));
    cfg_on_commit.set(on_commit);
    let mut cfg_on_sort_change = use_hook(|| CopyValue::new(on_sort_change));
    cfg_on_sort_change.set(on_sort_change);
    let mut cfg_on_action = use_hook(|| CopyValue::new(on_contextual_action));
    cfg_on_action.set(on_contextual_action);
    let mut cfg_on_metrics = use_hook(|| CopyValue::new(on_metrics_change));
    cfg_on_metrics.set(on_metrics_change);

    let error_id = use_instance_id("editable-grid-err");

    let sort_handler = use_callback(move |next: Option<GridSort>| {
        if let Some(handler) = cfg_on_sort_change() {
            handler.call(next);
        }
    });
    let (active_sort, set_sort) = use_controlled_state(sort, None, sort_handler);

    let layout = use_memo(move || compute_column_layout(&columns.read()));
    let sorted_rows =
        use_memo(move || sort_grid_rows(&rows.read(), &columns.read(), active_sort().as_ref()));

    let mut scroll_top = use_signal(|| 0.0_f64);
    let mut scroll_left = use_signal(|| 0.0_f64);
    let mut measured_width = use_signal(|| DEFAULT_MEASURED_WIDTH_PX);
    let mut measured_height = use_signal(|| 0.0_f64);

    let row_window = use_memo(move || {
        let c = cfg();
        let total = sorted_rows.read().len();
        let mh = measured_height();
        let vp_h = if mh > 0.0 {
            mh
        } else {
            f64::from(c.viewport_height_px)
        };
        let body_h = (vp_h - f64::from(c.header_height_px)).max(0.0);
        compute_row_window(total, c.row_height_px, scroll_top(), body_h, c.row_overscan)
    });
    let col_window = use_memo(move || {
        let c = cfg();
        let lay = layout.read();
        compute_column_window(&lay, scroll_left(), measured_width(), c.col_overscan)
    });
    let metrics = use_memo(move || {
        let total_rows = sorted_rows.read().len();
        let rw = row_window();
        let lay = layout.read();
        let cw = col_window();
        let rendered_rows = rw.rendered_count();
        let total_cols = lay.total_cols();
        let rendered_cols = lay
            .left_pinned
            .len()
            .saturating_add(cw.rendered_count())
            .saturating_add(lay.right_pinned.len());
        GridViewportMetrics {
            total_rows,
            rendered_rows,
            total_cols,
            rendered_cols,
            rendered_cells: rendered_rows.saturating_mul(rendered_cols),
        }
    });

    let mut last_metrics = use_hook(|| CopyValue::new(None::<GridViewportMetrics>));
    use_effect(move || {
        let current = metrics();
        if last_metrics() != Some(current) {
            last_metrics.set(Some(current));
            if let Some(handler) = cfg_on_metrics() {
                handler.call(current);
            }
        }
    });

    let mut host = use_hook(|| CopyValue::new(None::<HtmlElement>));
    let mut focused_cell = use_signal(|| None::<GridCellId>);
    let mut selection_range = use_signal(|| None::<GridSelectionRange>);
    let mut extend_mode = use_signal(|| false);
    let mut is_dragging = use_signal(|| false);
    let mut drag_up_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    let mut drag_cancel_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));

    let mut active_edit = use_signal(|| None::<ActiveEdit>);
    let mut next_request_id = use_hook(|| CopyValue::new(1_u64));
    let mut last_feedback_id = use_hook(|| CopyValue::new(0_u64));
    let mut select_all_on_mount = use_hook(|| CopyValue::new(true));
    let mut pending_focus_cell = use_hook(|| CopyValue::new(None::<GridCellId>));
    let mut pending_focus_nonce = use_signal(|| 0_u64);
    let mut last_scroll_nonce = use_hook(|| CopyValue::new(None::<u64>));

    let queue_focus = use_callback(move |cell: GridCellId| {
        pending_focus_cell.set(Some(cell));
        let next = pending_focus_nonce.peek().wrapping_add(1);
        pending_focus_nonce.set(next);
    });

    use_effect(move || {
        let _nonce = pending_focus_nonce();
        let Some(target_cell) = pending_focus_cell.peek().clone() else {
            return;
        };
        pending_focus_cell.set(None);
        if let Some(el) = host.peek().as_ref() {
            focus_grid_cell(el, &target_cell);
        }
    });

    let report_size = use_callback(move |(w, h): (f64, f64)| {
        if w.is_finite() && w > 0.0 && (*measured_width.peek() - w).abs() >= 1.0 {
            measured_width.set(w);
        }
        if h.is_finite() && h > 0.0 && (*measured_height.peek() - h).abs() >= 1.0 {
            measured_height.set(h);
        }
    });
    let report_scroll = use_callback(move |(top, left): (f64, f64)| {
        if (*scroll_top.peek() - top).abs() >= 0.5 {
            scroll_top.set(top);
        }
        if (*scroll_left.peek() - left).abs() >= 0.5 {
            scroll_left.set(left);
        }
    });
    let mount = use_behaviour(move |el: HtmlElement| {
        host.set(Some(el.clone()));
        let w = f64::from(el.client_width().max(0));
        let h = f64::from(el.client_height().max(0));
        if w > 0.0 || h > 0.0 {
            report_size.call((w, h));
        }
        let scroller = el.clone();
        let scroll = dom::listen(&el, "scroll", move |_: web_sys::Event| {
            report_scroll.call((
                f64::from(scroller.scroll_top()),
                f64::from(scroller.scroll_left()),
            ));
        });
        let resizes = dom::Resizes::new(move |sizes| {
            if let Some(&(width, height)) = sizes.last() {
                report_size.call((width, height));
            }
        });
        if let Some(observer) = &resizes {
            observer.observe(&el);
        }
        (scroll, resizes)
    });

    let finish_drag = use_callback(move |()| {
        if *is_dragging.peek() {
            is_dragging.set(false);
        }
    });
    let attach_drag_listeners = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        if drag_up_listener.peek().is_none()
            && let Some(win) = dom::window()
        {
            drag_up_listener.set(Some(dom::listen(
                &win,
                "pointerup",
                move |_: web_sys::Event| finish_drag.call(()),
            )));
            drag_cancel_listener.set(Some(dom::listen(
                &win,
                "pointercancel",
                move |_: web_sys::Event| finish_drag.call(()),
            )));
        }
    });
    use_effect(move || {
        if !is_dragging() {
            drag_up_listener.set(None);
            drag_cancel_listener.set(None);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (finish_drag, attach_drag_listeners);
    });
    use_drop(move || {
        let _ = drag_up_listener.try_write().map(|mut slot| *slot = None);
        let _ = drag_cancel_listener
            .try_write()
            .map(|mut slot| *slot = None);
    });

    let ensure_cell_visible = use_callback(move |cell: GridCellId| {
        let rows_ref = sorted_rows.peek();
        let lay_ref = layout.peek();
        let Some(row_idx) = row_index_by_id(&rows_ref, &cell.row_id) else {
            return;
        };
        let Some(col_idx) = lay_ref.col_index_by_id(&cell.col_id) else {
            return;
        };
        let c = *cfg.peek();
        if let Some(el) = host.peek().as_ref() {
            let actual_header_h = measure_header_height(el, c.header_height_px);
            let body_h =
                f64::from((el.client_height().max(0) as u32).saturating_sub(actual_header_h))
                    .max(f64::from(c.row_height_px));
            let cur_top = f64::from(el.scroll_top());
            let next_top =
                scroll_top_for_row(row_idx, c.row_height_px, cur_top, body_h).round() as i32;
            if next_top != el.scroll_top() {
                el.set_scroll_top(next_top);
                scroll_top.set(f64::from(el.scroll_top()));
            }
            let vp_w = f64::from(el.client_width().max(0));
            let cur_left = f64::from(el.scroll_left());
            if let Some(next_left) = scroll_left_for_column(&lay_ref, col_idx, cur_left, vp_w) {
                let target_left = next_left.round() as i32;
                if target_left != el.scroll_left() {
                    el.set_scroll_left(target_left);
                    scroll_left.set(f64::from(el.scroll_left()));
                }
            }
        } else {
            let body_h = (f64::from(c.viewport_height_px) - f64::from(c.header_height_px))
                .max(f64::from(c.row_height_px));
            let cur_top = *scroll_top.peek();
            let next_top = scroll_top_for_row(row_idx, c.row_height_px, cur_top, body_h);
            scroll_top.set(next_top);
            let cur_left = *scroll_left.peek();
            let cur_w = *measured_width.peek();
            if let Some(next_left) = scroll_left_for_column(&lay_ref, col_idx, cur_left, cur_w) {
                scroll_left.set(next_left);
            }
        }
    });

    use_effect(move || {
        let Some((nonce, target_row_id)) = scroll_to_row_id.read().clone() else {
            return;
        };
        if last_scroll_nonce() == Some(nonce) {
            return;
        }
        last_scroll_nonce.set(Some(nonce));
        let rows_ref = sorted_rows.peek();
        let Some(row_idx) = row_index_by_id(&rows_ref, &target_row_id) else {
            return;
        };
        drop(rows_ref);
        let c = *cfg.peek();
        if let Some(el) = host.peek().as_ref() {
            let actual_header_h = measure_header_height(el, c.header_height_px);
            let body_h =
                f64::from((el.client_height().max(0) as u32).saturating_sub(actual_header_h))
                    .max(f64::from(c.row_height_px));
            let target =
                scroll_top_for_row(row_idx, c.row_height_px, f64::from(el.scroll_top()), body_h)
                    .round() as i32;
            el.set_scroll_top(target);
            scroll_top.set(f64::from(el.scroll_top()));
        } else {
            let body_h = (f64::from(c.viewport_height_px) - f64::from(c.header_height_px))
                .max(f64::from(c.row_height_px));
            let target = scroll_top_for_row(row_idx, c.row_height_px, *scroll_top.peek(), body_h);
            scroll_top.set(target);
        }
    });

    use_effect(move || {
        let Some(feedback) = commit_feedback.read().clone() else {
            return;
        };
        if feedback.request_id == last_feedback_id() {
            return;
        }
        last_feedback_id.set(feedback.request_id);
        let Some(mut edit) = active_edit.peek().clone() else {
            return;
        };
        if edit.pending_request_id != Some(feedback.request_id) {
            return;
        }
        if feedback.accepted {
            let cell = edit.cell;
            active_edit.set(None);
            queue_focus.call(cell);
        } else {
            edit.pending_request_id = None;
            edit.error = Some(
                feedback
                    .error
                    .unwrap_or_else(|| "Edit was rejected.".to_string()),
            );
            active_edit.set(Some(edit));
        }
    });

    let start_edit = use_callback(
        move |(cell, initial_draft, select_all): (GridCellId, Option<String>, bool)| {
            if cfg.peek().readonly {
                return;
            }
            let rows_ref = sorted_rows.peek();
            let lay_ref = layout.peek();
            let Some(row_idx) = row_index_by_id(&rows_ref, &cell.row_id) else {
                return;
            };
            let Some(col_idx) = lay_ref.col_index_by_id(&cell.col_id) else {
                return;
            };
            let Some(placement) = lay_ref.placement_at(col_idx) else {
                return;
            };
            if !placement.column.editable {
                return;
            }
            let previous_value = rows_ref[row_idx].cell(&cell.col_id).to_owned();
            drop(rows_ref);
            drop(lay_ref);
            let draft = initial_draft.unwrap_or_else(|| previous_value.clone());
            select_all_on_mount.set(select_all);
            focused_cell.set(Some(cell.clone()));
            if selection_range.peek().is_none() {
                selection_range.set(Some(GridSelectionRange {
                    anchor: cell.clone(),
                    focus: cell.clone(),
                }));
            }
            ensure_cell_visible.call(cell.clone());
            active_edit.set(Some(ActiveEdit {
                cell,
                previous_value,
                draft,
                error: None,
                pending_request_id: None,
            }));
        },
    );

    let cancel_edit = use_callback(move |()| {
        let Some(edit) = active_edit.peek().clone() else {
            return;
        };
        active_edit.set(None);
        queue_focus.call(edit.cell);
    });

    let submit_edit = use_callback(move |()| {
        let Some(mut edit) = active_edit.peek().clone() else {
            return;
        };
        if edit.pending_request_id.is_some() {
            return;
        }
        let req_id = next_request_id();
        next_request_id.set(req_id.saturating_add(1));
        let request = GridEditCommitRequest {
            request_id: req_id,
            row_id: edit.cell.row_id.clone(),
            col_id: edit.cell.col_id.clone(),
            previous_value: edit.previous_value.clone(),
            next_value: edit.draft.clone(),
        };
        let decision = cfg_on_commit().map_or(GridCommitDecision::Accept, |cb| cb.call(request));
        match decision {
            GridCommitDecision::Accept => {
                let cell = edit.cell;
                active_edit.set(None);
                queue_focus.call(cell);
            }
            GridCommitDecision::Reject(message) => {
                edit.pending_request_id = None;
                edit.error = Some(message);
                active_edit.set(Some(edit));
            }
            GridCommitDecision::Pending => {
                edit.pending_request_id = Some(req_id);
                edit.error = None;
                active_edit.set(Some(edit));
            }
        }
    });

    let select_cell = use_callback(move |(cell, extend): (GridCellId, bool)| {
        let next_range = if extend {
            let anchor = selection_range
                .peek()
                .as_ref()
                .map(|r| r.anchor.clone())
                .or_else(|| focused_cell.peek().clone())
                .unwrap_or_else(|| cell.clone());
            GridSelectionRange {
                anchor,
                focus: cell.clone(),
            }
        } else {
            GridSelectionRange {
                anchor: cell.clone(),
                focus: cell.clone(),
            }
        };
        focused_cell.set(Some(cell));
        selection_range.set(Some(next_range));
    });

    let extend_to_cell = use_callback(move |cell: GridCellId| {
        let anchor = selection_range
            .peek()
            .as_ref()
            .map(|r| r.anchor.clone())
            .or_else(|| focused_cell.peek().clone())
            .unwrap_or_else(|| cell.clone());
        focused_cell.set(Some(cell.clone()));
        selection_range.set(Some(GridSelectionRange {
            anchor,
            focus: cell,
        }));
    });

    let toggle_sort = use_callback(move |col_id: String| {
        let next = next_grid_sort(active_sort.peek().as_ref(), &col_id);
        set_sort.call(next);
    });

    let trigger_contextual_action = use_callback(move |action_id: String| {
        let Some(handler) = cfg_on_action() else {
            return;
        };
        let rows_ref = sorted_rows.peek();
        let lay_ref = layout.peek();
        let rect = selection_range
            .peek()
            .as_ref()
            .and_then(|range| resolve_selection_rect(range, &rows_ref, &lay_ref));
        let selection = rect
            .map(|r| selected_cells_in_rect(r, &rows_ref, &lay_ref))
            .unwrap_or_default();
        let mut selected_row_ids: Vec<String> = Vec::new();
        for cell in &selection {
            if !selected_row_ids.iter().any(|id| id == &cell.row_id) {
                selected_row_ids.push(cell.row_id.clone());
            }
        }
        let focused = focused_cell.peek().clone();
        drop(rows_ref);
        drop(lay_ref);
        handler.call(GridContextualActionEvent {
            action_id,
            selection,
            selected_row_ids,
            focused_cell: focused,
        });
    });

    let trigger_edit_button = use_callback(move |()| {
        let target = {
            let rows_ref = sorted_rows.peek();
            let lay_ref = layout.peek();
            focused_cell
                .peek()
                .clone()
                .filter(|c| {
                    row_index_by_id(&rows_ref, &c.row_id).is_some()
                        && lay_ref.col_index_by_id(&c.col_id).is_some()
                })
                .or_else(|| initial_focus_cell(&rows_ref, &lay_ref))
        };
        if let Some(cell) = target {
            start_edit.call((cell, None, true));
        }
    });

    let on_viewport_keydown = use_callback(move |event: KeyboardEvent| {
        if is_key_default_prevented(&event) || active_edit.peek().is_some() {
            return;
        }
        let data = event.data();
        let Some(key) = data.downcast::<web_sys::KeyboardEvent>() else {
            return;
        };
        if key.is_composing() || !is_grid_body_key_target(key, host.peek().as_ref()) {
            return;
        }
        let key_name = key.key();
        if key_name == "Escape" {
            if *extend_mode.peek() {
                event.prevent_default();
                extend_mode.set(false);
            }
            return;
        }

        let rows_ref = sorted_rows.peek();
        let lay_ref = layout.peek();
        let total_rows = rows_ref.len();
        let total_cols = lay_ref.total_cols();
        let cur_focused = focused_cell.peek().clone();
        let Some((cur_row, cur_col)) =
            resolve_active_coord(cur_focused.as_ref(), &rows_ref, &lay_ref)
        else {
            return;
        };

        if key_name == "F2" || key_name == "Enter" {
            if let Some(col_id) = lay_ref.col_id_at(cur_col) {
                let target = GridCellId::new(rows_ref[cur_row].id.clone(), col_id.to_owned());
                drop(rows_ref);
                drop(lay_ref);
                event.prevent_default();
                start_edit.call((target, None, true));
            }
            return;
        }

        if let Some(ch) = is_printable_edit_key(key) {
            if let Some(placement) = lay_ref.placement_at(cur_col)
                && placement.column.editable
                && !cfg.peek().readonly
            {
                let target =
                    GridCellId::new(rows_ref[cur_row].id.clone(), placement.column.id.clone());
                drop(rows_ref);
                drop(lay_ref);
                event.prevent_default();
                start_edit.call((target, Some(ch), false));
            }
            return;
        }

        let c = *cfg.peek();
        let body_h = (f64::from(c.viewport_height_px) - f64::from(c.header_height_px))
            .max(f64::from(c.row_height_px));
        let page_size = (body_h / f64::from(c.row_height_px.max(1)))
            .floor()
            .max(1.0) as usize;
        let last_row = total_rows.saturating_sub(1);
        let last_col = total_cols.saturating_sub(1);
        let jump_doc = key.ctrl_key() || key.meta_key();
        let next_coord = match key_name.as_str() {
            "ArrowUp" => Some((cur_row.saturating_sub(1), cur_col)),
            "ArrowDown" => Some((cur_row.saturating_add(1).min(last_row), cur_col)),
            "ArrowLeft" => Some((cur_row, cur_col.saturating_sub(1))),
            "ArrowRight" => Some((cur_row, cur_col.saturating_add(1).min(last_col))),
            "Home" if jump_doc => Some((0, 0)),
            "End" if jump_doc => Some((last_row, last_col)),
            "Home" => Some((cur_row, 0)),
            "End" => Some((cur_row, last_col)),
            "PageUp" => Some((cur_row.saturating_sub(page_size), cur_col)),
            "PageDown" => Some((cur_row.saturating_add(page_size).min(last_row), cur_col)),
            _ => None,
        };
        let Some((next_row, next_col)) = next_coord else {
            return;
        };
        let Some(next_col_id) = lay_ref.col_id_at(next_col) else {
            return;
        };
        let next_cell = GridCellId::new(rows_ref[next_row].id.clone(), next_col_id.to_owned());
        drop(rows_ref);
        drop(lay_ref);
        event.prevent_default();
        let extend = key.shift_key() || *extend_mode.peek();
        select_cell.call((next_cell.clone(), extend));
        ensure_cell_visible.call(next_cell.clone());
        queue_focus.call(next_cell);
    });

    // Snapshot materialized view data and release signal read guards before rendering RSX.
    let current_metrics = metrics();
    let current_sort = active_sort();
    let current_focus = focused_cell();
    let current_edit = active_edit();
    let current_edit_error = current_edit.as_ref().and_then(|e| e.error.clone());
    let current_edit_pending = current_edit
        .as_ref()
        .is_some_and(|e| e.pending_request_id.is_some());
    let extend_active = extend_mode();
    let dragging_active = is_dragging();
    let rw = row_window();
    let cw = col_window();

    let (
        total_rows,
        total_cols,
        total_width_px,
        selection_rect,
        column_slots,
        visible_rows,
        can_edit_target,
    ) = {
        let rows_ref = sorted_rows.read();
        let lay_ref = layout.read();
        let total_rows = rows_ref.len();
        let total_cols = lay_ref.total_cols();
        let total_width_px = lay_ref.total_width_px();
        let selection_rect = selection_range
            .read()
            .as_ref()
            .and_then(|range| resolve_selection_rect(range, &rows_ref, &lay_ref));
        let mut column_slots = Vec::with_capacity(
            lay_ref
                .left_pinned
                .len()
                .saturating_add(cw.rendered_count())
                .saturating_add(lay_ref.right_pinned.len())
                .saturating_add(2),
        );
        for placement in &lay_ref.left_pinned {
            column_slots.push(build_column_slot(
                placement,
                &lay_ref,
                current_sort.as_ref(),
            ));
        }
        if cw.leading_spacer_px > 0 {
            column_slots.push(ColumnSlot::Spacer {
                key: "__eg-spacer-left",
                width_px: cw.leading_spacer_px,
            });
        }
        for placement in &lay_ref.scrollable[cw.start..cw.end] {
            column_slots.push(build_column_slot(
                placement,
                &lay_ref,
                current_sort.as_ref(),
            ));
        }
        if cw.trailing_spacer_px > 0 {
            column_slots.push(ColumnSlot::Spacer {
                key: "__eg-spacer-right",
                width_px: cw.trailing_spacer_px,
            });
        }
        for placement in &lay_ref.right_pinned {
            column_slots.push(build_column_slot(
                placement,
                &lay_ref,
                current_sort.as_ref(),
            ));
        }

        let mut visible_rows = Vec::with_capacity(rw.rendered_count());
        for (offset, row) in rows_ref[rw.start..rw.end].iter().enumerate() {
            let row_idx = rw.start + offset;
            let mut values = Vec::with_capacity(column_slots.len());
            for slot in &column_slots {
                match slot {
                    ColumnSlot::Spacer { .. } => values.push(String::new()),
                    ColumnSlot::Cell { col_id, .. } => {
                        values.push(row.cell(col_id).to_owned());
                    }
                }
            }
            visible_rows.push((row_idx, row.id.clone(), values));
        }

        let can_edit_target = !readonly
            && resolve_active_coord(current_focus.as_ref(), &rows_ref, &lay_ref)
                .and_then(|(_, col_idx)| lay_ref.placement_at(col_idx))
                .is_some_and(|p| p.column.editable);

        (
            total_rows,
            total_cols,
            total_width_px,
            selection_rect,
            column_slots,
            visible_rows,
            can_edit_target,
        )
    };

    let selection_count = selection_rect.map_or(0, |r| r.cell_count());
    let selection_rows = selection_rect.map_or(0, |r| r.row_count());
    let selection_summary = format_selection_summary(selection_count, selection_rows);
    let aria_rowcount = total_rows.saturating_add(1);
    let focus_row_id = current_focus.as_ref().map(|c| c.row_id.as_str());
    let focus_col_id = current_focus.as_ref().map(|c| c.col_id.as_str());
    let viewport_style = format!(
        "height:{viewport_height_px}px;--eg-row-h:{effective_row_h}px;--eg-head-h:{header_height_px}px;--eg-total-w:{total_width_px}px;"
    );

    let base = attributes!(div {
        class: "v-eg",
        "data-slot": "editable-grid",
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            div {
                class: "v-eg-context-bar",
                "data-slot": "editable-grid-context-bar",
                span {
                    class: "v-eg-summary",
                    "data-slot": "editable-grid-selection-summary",
                    "{selection_summary}"
                }
                div { class: "v-eg-controls",
                    button {
                        r#type: "button",
                        class: "v-eg-btn",
                        "data-slot": "editable-grid-extend-toggle",
                        aria_pressed: bool_attr(extend_active),
                        onclick: move |_| {
                            let next = !*extend_mode.peek();
                            extend_mode.set(next);
                            if next
                                && let Some(cell) = focused_cell.peek().clone()
                            {
                                queue_focus.call(cell);
                            }
                        },
                        "Extend selection"
                    }
                    button {
                        r#type: "button",
                        class: "v-eg-btn",
                        "data-slot": "editable-grid-edit-trigger",
                        disabled: !can_edit_target,
                        onclick: move |_| trigger_edit_button.call(()),
                        "Edit cell"
                    }
                    for action in &contextual_actions {
                        {
                            let action_id = action.id.clone();
                            let action_id_attr = action.id.clone();
                            let label = action.label.clone();
                            rsx! {
                                button {
                                    key: "{action_id_attr}",
                                    r#type: "button",
                                    class: "v-eg-btn",
                                    "data-slot": "editable-grid-action",
                                    "data-action-id": "{action_id_attr}",
                                    onclick: move |_| trigger_contextual_action.call(action_id.clone()),
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
            if let Some(error_msg) = current_edit_error {
                div {
                    id: "{error_id}",
                    class: "v-eg-error",
                    "data-slot": "editable-grid-error",
                    role: "alert",
                    "{error_msg}"
                }
            }
            div {
                class: "v-eg-viewport",
                "data-slot": "editable-grid-viewport",
                "data-morph-isolate": "",
                role: "grid",
                aria_label: aria_label,
                aria_rowcount: "{aria_rowcount}",
                aria_colcount: "{total_cols}",
                aria_multiselectable: "true",
                "data-rendered-rows": "{current_metrics.rendered_rows}",
                "data-rendered-cols": "{current_metrics.rendered_cols}",
                "data-rendered-cells": "{current_metrics.rendered_cells}",
                "data-focus-row-id": focus_row_id,
                "data-focus-col-id": focus_col_id,
                "data-selection-count": "{selection_count}",
                "data-dragging": bool_attr(dragging_active),
                tabindex: "0",
                style: "{viewport_style}",
                onmounted: mount,
                onkeydown: move |event| on_viewport_keydown.call(event),
                onpointerup: move |_| finish_drag.call(()),
                onpointercancel: move |_| finish_drag.call(()),
                div {
                    class: "v-eg-canvas",
                    style: "width:{total_width_px}px;",
                    div {
                        class: "v-eg-header",
                        "data-slot": "editable-grid-header",
                        role: "row",
                        aria_rowindex: "1",
                        style: "width:{total_width_px}px;",
                        for slot in &column_slots {
                            match slot {
                                ColumnSlot::Spacer { key, width_px } => rsx! {
                                    div {
                                        key: "{key}",
                                        class: "v-eg-col-spacer",
                                        aria_hidden: "true",
                                        style: "flex:0 0 {width_px}px;width:{width_px}px;",
                                    }
                                },
                                ColumnSlot::Cell {
                                    key,
                                    col_id,
                                    label,
                                    visual_index,
                                    width_px,
                                    numeric,
                                    pin,
                                    pin_edge,
                                    left_offset_px,
                                    right_offset_px,
                                    aria_sort,
                                    sort_label,
                                    sortable,
                                    ..
                                } => {
                                    let head_class = if *numeric {
                                        "v-eg-head -num"
                                    } else {
                                        "v-eg-head"
                                    };
                                    let cell_style = sticky_style(
                                        *width_px,
                                        *pin,
                                        *left_offset_px,
                                        *right_offset_px,
                                    );
                                    let col_index = visual_index.saturating_add(1);
                                    let col_id_sort = col_id.clone();
                                    let sort_glyph = match *aria_sort {
                                        Some("ascending") => "\u{25b2}",
                                        Some("descending") => "\u{25bc}",
                                        _ => "\u{2195}",
                                    };
                                    rsx! {
                                        div {
                                            key: "{key}",
                                            class: "{head_class}",
                                            "data-slot": "editable-grid-head",
                                            role: "columnheader",
                                            aria_colindex: "{col_index}",
                                            aria_sort: *aria_sort,
                                            "data-col-id": "{col_id}",
                                            "data-pinned": pin.as_str(),
                                            "data-pin-edge": *pin_edge,
                                            style: "{cell_style}",
                                            if *sortable {
                                                button {
                                                    r#type: "button",
                                                    class: "v-eg-sort-btn",
                                                    "data-slot": "editable-grid-sort-btn",
                                                    "data-col-id": "{col_id}",
                                                    aria_label: "{sort_label}",
                                                    onclick: move |_| toggle_sort.call(col_id_sort.clone()),
                                                    span { class: "v-eg-head-label", "{label}" }
                                                    span {
                                                        class: "v-eg-sort-glyph",
                                                        aria_hidden: "true",
                                                        "{sort_glyph}"
                                                    }
                                                }
                                            } else {
                                                span { class: "v-eg-head-label", "{label}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if rw.leading_spacer_px > 0 {
                        div {
                            class: "v-eg-row-spacer",
                            aria_hidden: "true",
                            style: "height:{rw.leading_spacer_px}px;width:{total_width_px}px;",
                        }
                    }
                    for (row_idx, row_id, values) in visible_rows {
                        {
                            let aria_rowindex = row_idx.saturating_add(2);
                            rsx! {
                                div {
                                    key: "{row_id}",
                                    class: "v-eg-row",
                                    "data-slot": "editable-grid-row",
                                    role: "row",
                                    aria_rowindex: "{aria_rowindex}",
                                    "data-row-id": "{row_id}",
                                    style: "width:{total_width_px}px;",
                                    for (slot_idx, slot) in column_slots.iter().enumerate() {
                                        match slot {
                                            ColumnSlot::Spacer { key, width_px } => rsx! {
                                                div {
                                                    key: "{key}",
                                                    class: "v-eg-col-spacer",
                                                    aria_hidden: "true",
                                                    style: "flex:0 0 {width_px}px;width:{width_px}px;",
                                                }
                                            },
                                            ColumnSlot::Cell {
                                                key,
                                                col_id,
                                                label,
                                                visual_index,
                                                width_px,
                                                editable,
                                                numeric,
                                                pin,
                                                pin_edge,
                                                left_offset_px,
                                                right_offset_px,
                                                placeholder,
                                                ..
                                            } => {
                                                let cell_text = values.get(slot_idx).map_or("", String::as_str);
                                                let is_selected = selection_rect.is_some_and(|r| r.contains(row_idx, *visual_index));
                                                let is_focused = current_focus.as_ref().is_some_and(|f| f.row_id == row_id && f.col_id == *col_id);
                                                let is_editing = current_edit.as_ref().is_some_and(|e| e.cell.row_id == row_id && e.cell.col_id == *col_id);
                                                let is_invalid = is_editing && current_edit.as_ref().is_some_and(|e| e.error.is_some());
                                                let is_readonly = readonly || !*editable;
                                                let cell_class = if *numeric {
                                                    "v-eg-cell -num"
                                                } else {
                                                    "v-eg-cell"
                                                };
                                                let cell_style = sticky_style(
                                                    *width_px,
                                                    *pin,
                                                    *left_offset_px,
                                                    *right_offset_px,
                                                );
                                                let col_index = visual_index.saturating_add(1);
                                                let row_down = row_id.clone();
                                                let col_down = col_id.clone();
                                                let row_enter = row_id.clone();
                                                let col_enter = col_id.clone();
                                                let row_dbl = row_id.clone();
                                                let col_dbl = col_id.clone();
                                                let draft = if is_editing {
                                                    current_edit.as_ref().map(|e| e.draft.clone()).unwrap_or_default()
                                                } else {
                                                    String::new()
                                                };
                                                let editor_aria_label = format!("Edit {label} in row {row_id}");
                                                let editor_describedby = is_invalid.then_some(error_id.as_str());
                                                rsx! {
                                                    div {
                                                        key: "{key}",
                                                        class: "{cell_class}",
                                                        "data-slot": "editable-grid-cell",
                                                        role: "gridcell",
                                                        aria_colindex: "{col_index}",
                                                        aria_selected: bool_attr(is_selected),
                                                        aria_readonly: bool_attr(is_readonly),
                                                        "data-row-id": "{row_id}",
                                                        "data-col-id": "{col_id}",
                                                        "data-pinned": pin.as_str(),
                                                        "data-pin-edge": *pin_edge,
                                                        "data-selected": bool_attr(is_selected),
                                                        "data-focused": bool_attr(is_focused),
                                                        "data-editing": bool_attr(is_editing),
                                                        "data-invalid": bool_attr(is_invalid),
                                                        tabindex: if is_focused { "0" } else { "-1" },
                                                        style: "{cell_style}",
                                                        onpointerdown: move |event: PointerEvent| {
                                                            if is_editing {
                                                                return;
                                                            }
                                                            let data = event.data();
                                                            let Some(pe) = data.downcast::<web_sys::PointerEvent>() else {
                                                                return;
                                                            };
                                                            if pe.button() != 0 {
                                                                return;
                                                            }
                                                            let extend = pe.shift_key() || *extend_mode.peek();
                                                            let cell = GridCellId::new(row_down.clone(), col_down.clone());
                                                            select_cell.call((cell, extend));
                                                            attach_drag_listeners.call(());
                                                            is_dragging.set(true);
                                                        },
                                                        onpointerenter: move |event: PointerEvent| {
                                                            if *is_dragging.peek() && active_edit.peek().is_none() {
                                                                let data = event.data();
                                                                let Some(pe) = data.downcast::<web_sys::PointerEvent>() else {
                                                                    return;
                                                                };
                                                                if (pe.buttons() & 1) == 0 {
                                                                    finish_drag.call(());
                                                                    return;
                                                                }
                                                                let cell = GridCellId::new(row_enter.clone(), col_enter.clone());
                                                                extend_to_cell.call(cell);
                                                            }
                                                        },
                                                        ondoubleclick: move |_| {
                                                            let cell = GridCellId::new(row_dbl.clone(), col_dbl.clone());
                                                            start_edit.call((cell, None, true));
                                                        },
                                                        if is_editing {
                                                            input {
                                                                class: "v-eg-editor",
                                                                "data-slot": "editable-grid-editor",
                                                                r#type: "text",
                                                                value: "{draft}",
                                                                placeholder: placeholder.as_deref(),
                                                                aria_label: "{editor_aria_label}",
                                                                aria_invalid: bool_attr(is_invalid),
                                                                aria_describedby: editor_describedby,
                                                                readonly: current_edit_pending,
                                                                onmounted: move |event: MountedEvent| {
                                                                    #[cfg(target_arch = "wasm32")]
                                                                    {
                                                                        if let Some(el) = event.data().downcast::<web_sys::Element>()
                                                                            && let Ok(input) = el.clone().dyn_into::<web_sys::HtmlInputElement>()
                                                                        {
                                                                            focus_no_scroll(&input);
                                                                            if select_all_on_mount() {
                                                                                input.select();
                                                                            } else {
                                                                                let len = input.value().encode_utf16().count() as u32;
                                                                                let _ = input.set_selection_range(len, len);
                                                                            }
                                                                        }
                                                                    }
                                                                    #[cfg(not(target_arch = "wasm32"))]
                                                                    let _ = event;
                                                                },
                                                                oninput: move |event: FormEvent| {
                                                                    if let Some(edit) = active_edit.write().as_mut() {
                                                                        edit.draft = event.value();
                                                                        edit.error = None;
                                                                    }
                                                                },
                                                                onkeydown: move |event: KeyboardEvent| {
                                                                    let data = event.data();
                                                                    let Some(key) = data.downcast::<web_sys::KeyboardEvent>() else {
                                                                        return;
                                                                    };
                                                                    event.stop_propagation();
                                                                    if key.is_composing() {
                                                                        return;
                                                                    }
                                                                    match key.key().as_str() {
                                                                        "Enter" => {
                                                                            event.prevent_default();
                                                                            submit_edit.call(());
                                                                        }
                                                                        "Escape" => {
                                                                            event.prevent_default();
                                                                            cancel_edit.call(());
                                                                        }
                                                                        _ => {}
                                                                    }
                                                                },
                                                            }
                                                        } else {
                                                            span { class: "v-eg-cell-text", "{cell_text}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if rw.trailing_spacer_px > 0 {
                        div {
                            class: "v-eg-row-spacer",
                            aria_hidden: "true",
                            style: "height:{rw.trailing_spacer_px}px;width:{total_width_px}px;",
                        }
                    }
                }
            }
        }
    }
}
