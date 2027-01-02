//! Non-generic, dual-axis virtualized editable data grid with sticky pinned columns,
//! keyboard and pointer range selection, deterministic sorting, and async-safe inline editing.

use crate::model::{
    DEFAULT_GRID_COL_OVERSCAN, DEFAULT_GRID_COMPACT_ROW_HEIGHT_PX, DEFAULT_GRID_ROW_HEIGHT_PX,
    DEFAULT_GRID_ROW_OVERSCAN, DEFAULT_GRID_VIEWPORT_HEIGHT_PX, GridCellId, GridColumn,
    GridColumnLayout, GridColumnPlacement, GridCommitDecision, GridCommitFeedback,
    GridContextualAction, GridContextualActionEvent, GridEditCommitRequest, GridPin, GridRow,
    GridSelectionRange, GridSelectionRect, GridSort, GridSortDirection, GridViewportMetrics,
    compute_column_layout, compute_column_window, compute_row_window, next_grid_sort,
    scroll_left_for_column,
};
#[cfg(target_arch = "wasm32")]
use ariadyne_foundation::motion::{browser::frame, focus_no_scroll};
use ariadyne_foundation::{
    Controlled,
    attributes::{attributes, merge},
    controlled::use_controlled_state,
    event_helpers::is_key_default_prevented,
    hooks::set_if_changed,
    id::use_instance_id,
    motion::{browser::dom, use_behaviour},
    theme::{Density, use_theme},
};
use ariadyne_primitives::{
    blocks::{density_row_height_px, scroll_top_for_row},
    ui::{AnimatedIcon, Button, ButtonSize, ButtonType, ButtonVariant, IconSize, icons},
};
use dioxus::prelude::*;
use std::{cmp::Ordering, collections::HashMap, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const STANDARD_HEADER_HEIGHT_PX: u32 = 44;
const COMPACT_HEADER_HEIGHT_PX: u32 = 36;
const DEFAULT_MEASURED_WIDTH_PX: f64 = 960.0;
const DRAG_THRESHOLD_PX_SQ: f64 = 9.0;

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

#[derive(Clone, PartialEq, Eq)]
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

#[derive(Clone, PartialEq, Eq)]
struct RowEditState {
    col_id: String,
    draft: String,
    invalid: bool,
    pending: bool,
}

#[derive(Clone)]
struct SharedColumns(Rc<Vec<ColumnSlot>>);

impl PartialEq for SharedColumns {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || *self.0 == *other.0
    }
}

fn parse_finite_number(raw: &str) -> Option<f64> {
    let value = raw.trim().parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn cmp_case_insensitive(a: &str, b: &str) -> Ordering {
    let mut left = a.chars().flat_map(char::to_lowercase);
    let mut right = b.chars().flat_map(char::to_lowercase);
    loop {
        match (left.next(), right.next()) {
            (Some(l), Some(r)) => match l.cmp(&r) {
                Ordering::Equal => {}
                other => return other,
            },
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (None, None) => return a.cmp(b),
        }
    }
}

fn sort_row_indices(
    rows: &[GridRow],
    columns: &[GridColumn],
    sort: Option<&GridSort>,
) -> (Vec<usize>, HashMap<String, usize>) {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    if let Some(sort) = sort
        && let Some(column) = columns.iter().find(|col| col.id == sort.column_id)
    {
        let numeric = column.numeric;
        let desc = sort.direction == GridSortDirection::Desc;
        let col_id = column.id.as_str();
        order.sort_by(|&ai, &bi| {
            let a = &rows[ai];
            let b = &rows[bi];
            let av = a.cell(col_id);
            let bv = b.cell(col_id);
            let ordering = if numeric {
                match (parse_finite_number(av), parse_finite_number(bv)) {
                    (Some(la), Some(rb)) => {
                        let cmp = la.total_cmp(&rb);
                        if desc { cmp.reverse() } else { cmp }
                    }
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => Ordering::Equal,
                }
            } else {
                let cmp = cmp_case_insensitive(av, bv);
                if desc { cmp.reverse() } else { cmp }
            };
            ordering.then_with(|| a.id.cmp(&b.id))
        });
    }
    let mut pos_by_id = HashMap::with_capacity(order.len());
    for (pos, &src_idx) in order.iter().enumerate() {
        if let Some(row) = rows.get(src_idx) {
            pos_by_id.entry(row.id.clone()).or_insert(pos);
        }
    }
    (order, pos_by_id)
}

fn resolve_selection_rect_indexed(
    range: &GridSelectionRange,
    pos_by_id: &HashMap<String, usize>,
    layout: &GridColumnLayout,
) -> Option<GridSelectionRect> {
    let anchor_row = pos_by_id.get(&range.anchor.row_id).copied()?;
    let anchor_col = layout.col_index_by_id(&range.anchor.col_id)?;
    let focus_row = pos_by_id.get(&range.focus.row_id).copied()?;
    let focus_col = layout.col_index_by_id(&range.focus.col_id)?;
    Some(GridSelectionRect {
        row_start: anchor_row.min(focus_row),
        row_end: anchor_row.max(focus_row),
        col_start: anchor_col.min(focus_col),
        col_end: anchor_col.max(focus_col),
    })
}

fn selected_cells_in_rect_indexed(
    rect: GridSelectionRect,
    rows: &[GridRow],
    order: &[usize],
    layout: &GridColumnLayout,
) -> Vec<GridCellId> {
    if order.is_empty() || layout.total_cols() == 0 {
        return Vec::new();
    }
    let row_end = rect.row_end.min(order.len() - 1);
    let col_end = rect.col_end.min(layout.total_cols() - 1);
    if rect.row_start > row_end || rect.col_start > col_end {
        return Vec::new();
    }
    let visual_cols = layout.visual_columns();
    let count = (row_end - rect.row_start + 1).saturating_mul(col_end - rect.col_start + 1);
    let mut out = Vec::with_capacity(count);
    for &src_idx in &order[rect.row_start..=row_end] {
        let Some(row) = rows.get(src_idx) else {
            continue;
        };
        for placement in &visual_cols[rect.col_start..=col_end] {
            out.push(GridCellId::new(row.id.clone(), placement.column.id.clone()));
        }
    }
    out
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

fn initial_focus_cell(
    rows: &[GridRow],
    order: &[usize],
    layout: &GridColumnLayout,
) -> Option<GridCellId> {
    let row = rows.get(*order.first()?)?;
    let col_id = layout.col_id_at(0)?;
    Some(GridCellId::new(row.id.clone(), col_id.to_owned()))
}

fn resolve_active_coord(
    focused: Option<&GridCellId>,
    order_len: usize,
    pos_by_id: &HashMap<String, usize>,
    layout: &GridColumnLayout,
) -> Option<(usize, usize)> {
    if order_len == 0 || layout.total_cols() == 0 {
        return None;
    }
    if let Some(cell) = focused
        && let (Some(&r), Some(c)) = (
            pos_by_id.get(&cell.row_id),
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
    let cfg = use_signal(|| next_cfg);
    use_effect(use_reactive(&next_cfg, move |next| {
        set_if_changed(cfg, next);
    }));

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
    let sorted_indices =
        use_memo(move || sort_row_indices(&rows.read(), &columns.read(), active_sort().as_ref()));

    let mut scroll_top = use_signal(|| 0.0_f64);
    let mut scroll_left = use_signal(|| 0.0_f64);
    let mut measured_width = use_signal(|| DEFAULT_MEASURED_WIDTH_PX);
    let mut measured_height = use_signal(|| 0.0_f64);

    let row_window = use_memo(move || {
        let c = cfg();
        let total = sorted_indices.read().0.len();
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
    let column_slots = use_memo(move || {
        let lay_ref = layout.read();
        let cw = col_window();
        let current_sort = active_sort();
        let mut slots = Vec::with_capacity(
            lay_ref
                .left_pinned
                .len()
                .saturating_add(cw.rendered_count())
                .saturating_add(lay_ref.right_pinned.len())
                .saturating_add(2),
        );
        for placement in &lay_ref.left_pinned {
            slots.push(build_column_slot(
                placement,
                &lay_ref,
                current_sort.as_ref(),
            ));
        }
        if cw.leading_spacer_px > 0 {
            slots.push(ColumnSlot::Spacer {
                key: "__eg-spacer-left",
                width_px: cw.leading_spacer_px,
            });
        }
        for placement in &lay_ref.scrollable[cw.start..cw.end] {
            slots.push(build_column_slot(
                placement,
                &lay_ref,
                current_sort.as_ref(),
            ));
        }
        if cw.trailing_spacer_px > 0 {
            slots.push(ColumnSlot::Spacer {
                key: "__eg-spacer-right",
                width_px: cw.trailing_spacer_px,
            });
        }
        for placement in &lay_ref.right_pinned {
            slots.push(build_column_slot(
                placement,
                &lay_ref,
                current_sort.as_ref(),
            ));
        }
        SharedColumns(Rc::new(slots))
    });
    let metrics = use_memo(move || {
        let total_rows = sorted_indices.read().0.len();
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
    let mut drag_origin = use_hook(|| CopyValue::new(None::<(f64, f64)>));
    let mut drag_up_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    let mut drag_cancel_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    #[cfg(target_arch = "wasm32")]
    let mut drag_cleanup_frame = use_hook(|| CopyValue::new(None::<frame::OnceHandle>));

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
        drag_origin.set(None);
        set_if_changed(is_dragging, false);
        #[cfg(target_arch = "wasm32")]
        {
            // Drop window listeners on the next frame so a `pointerup` handler never drops its own
            // `Closure` while executing on the JS call stack.
            let handle = frame::once(move |_| {
                let _ = drag_cleanup_frame.try_write().map(|mut slot| *slot = None);
                if drag_origin.try_read().is_ok_and(|o| o.is_none()) {
                    let _ = drag_up_listener.try_write().map(|mut slot| *slot = None);
                    let _ = drag_cancel_listener
                        .try_write()
                        .map(|mut slot| *slot = None);
                }
            });
            drag_cleanup_frame.set(Some(handle));
        }
    });
    let attach_drag_listeners = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            drag_cleanup_frame.set(None);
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
        }
    });
    #[cfg(not(target_arch = "wasm32"))]
    let _ = attach_drag_listeners;
    use_drop(move || {
        #[cfg(target_arch = "wasm32")]
        let _ = drag_cleanup_frame.try_write().map(|mut slot| *slot = None);
        let _ = drag_up_listener.try_write().map(|mut slot| *slot = None);
        let _ = drag_cancel_listener
            .try_write()
            .map(|mut slot| *slot = None);
    });

    let ensure_cell_visible = use_callback(move |cell: GridCellId| {
        let idx_ref = sorted_indices.peek();
        let lay_ref = layout.peek();
        let Some(&row_idx) = idx_ref.1.get(&cell.row_id) else {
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
        let idx_ref = sorted_indices.peek();
        let Some(&row_idx) = idx_ref.1.get(&target_row_id) else {
            return;
        };
        drop(idx_ref);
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
            let idx_ref = sorted_indices.peek();
            let lay_ref = layout.peek();
            let Some(&row_idx) = idx_ref.1.get(&cell.row_id) else {
                return;
            };
            let Some(&src_idx) = idx_ref.0.get(row_idx) else {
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
            let previous_value = rows
                .peek()
                .get(src_idx)
                .map(|r| r.cell(&cell.col_id).to_owned())
                .unwrap_or_default();
            drop(idx_ref);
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
        let rows_ref = rows.peek();
        let idx_ref = sorted_indices.peek();
        let lay_ref = layout.peek();
        let rect = selection_range
            .peek()
            .as_ref()
            .and_then(|range| resolve_selection_rect_indexed(range, &idx_ref.1, &lay_ref));
        let selection = rect
            .map(|r| selected_cells_in_rect_indexed(r, &rows_ref, &idx_ref.0, &lay_ref))
            .unwrap_or_default();
        let mut selected_row_ids: Vec<String> = Vec::new();
        for cell in &selection {
            if !selected_row_ids.iter().any(|id| id == &cell.row_id) {
                selected_row_ids.push(cell.row_id.clone());
            }
        }
        let focused = focused_cell.peek().clone();
        drop(rows_ref);
        drop(idx_ref);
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
            let rows_ref = rows.peek();
            let idx_ref = sorted_indices.peek();
            let lay_ref = layout.peek();
            focused_cell
                .peek()
                .clone()
                .filter(|c| {
                    idx_ref.1.contains_key(&c.row_id)
                        && lay_ref.col_index_by_id(&c.col_id).is_some()
                })
                .or_else(|| initial_focus_cell(&rows_ref, &idx_ref.0, &lay_ref))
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

        let rows_ref = rows.peek();
        let idx_ref = sorted_indices.peek();
        let lay_ref = layout.peek();
        let total_rows = idx_ref.0.len();
        let total_cols = lay_ref.total_cols();
        let cur_focused = focused_cell.peek().clone();
        let Some((cur_row, cur_col)) =
            resolve_active_coord(cur_focused.as_ref(), total_rows, &idx_ref.1, &lay_ref)
        else {
            return;
        };

        if key_name == "F2" || key_name == "Enter" {
            if let Some(&src_idx) = idx_ref.0.get(cur_row)
                && let Some(row) = rows_ref.get(src_idx)
                && let Some(col_id) = lay_ref.col_id_at(cur_col)
            {
                let target = GridCellId::new(row.id.clone(), col_id.to_owned());
                drop(rows_ref);
                drop(idx_ref);
                drop(lay_ref);
                event.prevent_default();
                start_edit.call((target, None, true));
            }
            return;
        }

        if let Some(ch) = is_printable_edit_key(key) {
            if let Some(&src_idx) = idx_ref.0.get(cur_row)
                && let Some(row) = rows_ref.get(src_idx)
                && let Some(placement) = lay_ref.placement_at(cur_col)
                && placement.column.editable
                && !cfg.peek().readonly
            {
                let target = GridCellId::new(row.id.clone(), placement.column.id.clone());
                drop(rows_ref);
                drop(idx_ref);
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
        let Some(&next_src_idx) = idx_ref.0.get(next_row) else {
            return;
        };
        let Some(next_row_data) = rows_ref.get(next_src_idx) else {
            return;
        };
        let Some(next_col_id) = lay_ref.col_id_at(next_col) else {
            return;
        };
        let next_cell = GridCellId::new(next_row_data.id.clone(), next_col_id.to_owned());
        drop(rows_ref);
        drop(idx_ref);
        drop(lay_ref);
        event.prevent_default();
        let extend = key.shift_key() || *extend_mode.peek();
        select_cell.call((next_cell.clone(), extend));
        ensure_cell_visible.call(next_cell.clone());
        queue_focus.call(next_cell);
    });

    let on_extend_toggle = use_callback(move |()| {
        let next = !*extend_mode.peek();
        extend_mode.set(next);
        if next && let Some(cell) = focused_cell.peek().clone() {
            queue_focus.call(cell);
        }
    });
    let on_cell_pointer_down = use_callback(
        move |(cell, extend, origin): (GridCellId, bool, (f64, f64))| {
            select_cell.call((cell, extend));
            attach_drag_listeners.call(());
            drag_origin.set(Some(origin));
        },
    );
    let on_cell_pointer_enter =
        use_callback(move |(cell, buttons, pos): (GridCellId, u16, (f64, f64))| {
            let Some((ox, oy)) = *drag_origin.peek() else {
                return;
            };
            if active_edit.peek().is_some() {
                return;
            }
            if (buttons & 1) == 0 {
                finish_drag.call(());
                return;
            }
            if !*is_dragging.peek() {
                let dx = pos.0 - ox;
                let dy = pos.1 - oy;
                if dx * dx + dy * dy <= DRAG_THRESHOLD_PX_SQ {
                    return;
                }
                is_dragging.set(true);
            }
            extend_to_cell.call(cell);
        });
    let on_cell_double_click = use_callback(move |cell: GridCellId| {
        start_edit.call((cell, None, true));
    });
    let on_edit_input = use_callback(move |draft: String| {
        if let Some(edit) = active_edit.write().as_mut() {
            edit.draft = draft;
            edit.error = None;
        }
    });

    // Snapshot lightweight metadata and release signal read guards before rendering child views.
    let current_metrics = metrics();
    let current_focus = focused_cell();
    let current_edit = active_edit();
    let current_edit_error = current_edit.as_ref().and_then(|e| e.error.clone());
    let current_edit_pending = current_edit
        .as_ref()
        .is_some_and(|e| e.pending_request_id.is_some());
    let extend_active = extend_mode();
    let dragging_active = is_dragging();
    let rw = row_window();
    let slots = column_slots();

    let (total_rows, total_cols, total_width_px, selection_rect, can_edit_target) = {
        let idx_ref = sorted_indices.read();
        let lay_ref = layout.read();
        let total_rows = idx_ref.0.len();
        let total_cols = lay_ref.total_cols();
        let total_width_px = lay_ref.total_width_px();
        let selection_rect = selection_range
            .read()
            .as_ref()
            .and_then(|range| resolve_selection_rect_indexed(range, &idx_ref.1, &lay_ref));
        let can_edit_target = !readonly
            && resolve_active_coord(current_focus.as_ref(), total_rows, &idx_ref.1, &lay_ref)
                .and_then(|(_, col_idx)| lay_ref.placement_at(col_idx))
                .is_some_and(|p| p.column.editable);
        (
            total_rows,
            total_cols,
            total_width_px,
            selection_rect,
            can_edit_target,
        )
    };

    let selection_count = selection_rect.map_or(0, |r| r.cell_count());
    let selection_rows = selection_rect.map_or(0, |r| r.row_count());
    let selection_summary = format_selection_summary(selection_count, selection_rows);
    let aria_rowcount = total_rows.saturating_add(1);
    let focus_row_id = current_focus.as_ref().map(|c| c.row_id.clone());
    let focus_col_id = current_focus.as_ref().map(|c| c.col_id.clone());
    let viewport_style = format!(
        "height:{viewport_height_px}px;--eg-row-h:{effective_row_h}px;--eg-head-h:{header_height_px}px;--eg-total-w:{total_width_px}px;"
    );

    let base = attributes!(div {
        class: "v-eg",
        "data-slot": "editable-grid",
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            GridContextBar {
                selection_summary,
                extend_active,
                can_edit_target,
                contextual_actions,
                on_extend_toggle,
                on_edit_click: trigger_edit_button,
                on_action_click: trigger_contextual_action,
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
                    GridHeader {
                        column_slots: slots.clone(),
                        total_width_px,
                        toggle_sort,
                    }
                    GridBody {
                        rows,
                        sorted_indices,
                        column_slots: slots,
                        row_start: rw.start,
                        row_end: rw.end,
                        leading_spacer_px: rw.leading_spacer_px,
                        trailing_spacer_px: rw.trailing_spacer_px,
                        total_width_px,
                        readonly,
                        error_id,
                        selection_rect,
                        focused_cell: current_focus,
                        active_edit: current_edit,
                        edit_pending: current_edit_pending,
                        extend_mode,
                        select_all_on_mount,
                        on_cell_pointer_down,
                        on_cell_pointer_enter,
                        on_cell_double_click,
                        on_edit_input,
                        submit_edit,
                        cancel_edit,
                    }
                }
            }
        }
    }
}

#[component]
fn GridContextBar(
    selection_summary: String,
    extend_active: bool,
    can_edit_target: bool,
    contextual_actions: Vec<GridContextualAction>,
    on_extend_toggle: Callback<()>,
    on_edit_click: Callback<()>,
    on_action_click: Callback<String>,
) -> Element {
    rsx! {
        div {
            class: "v-eg-context-bar",
            "data-slot": "editable-grid-context-bar",
            span {
                class: "v-eg-summary",
                "data-slot": "editable-grid-selection-summary",
                "{selection_summary}"
            }
            div { class: "v-eg-controls",
                Button {
                    r#type: ButtonType::Button,
                    size: ButtonSize::Sm,
                    variant: if extend_active {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    class: "v-eg-btn",
                    "data-slot": "editable-grid-extend-toggle",
                    aria_pressed: bool_attr(extend_active),
                    onclick: move |_| on_extend_toggle.call(()),
                    AnimatedIcon {
                        icon: icons::EXPAND,
                        size: IconSize::Sm,
                        "aria-hidden": "true",
                    }
                    "Extend selection"
                }
                Button {
                    r#type: ButtonType::Button,
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    class: "v-eg-btn",
                    "data-slot": "editable-grid-edit-trigger",
                    disabled: !can_edit_target,
                    onclick: move |_| on_edit_click.call(()),
                    AnimatedIcon {
                        icon: icons::PENCIL,
                        size: IconSize::Sm,
                        "aria-hidden": "true",
                    }
                    "Edit cell"
                }
                {contextual_actions.iter().map(|action| {
                    let action_id = action.id.clone();
                    let action_id_attr = action.id.clone();
                    let label = action.label.clone();
                    rsx! {
                        Button {
                            key: "{action_id_attr}",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            class: "v-eg-btn",
                            "data-slot": "editable-grid-action",
                            "data-action-id": "{action_id_attr}",
                            onclick: move |_| on_action_click.call(action_id.clone()),
                            "{label}"
                        }
                    }
                })}
            }
        }
    }
}

#[component]
fn GridHeader(
    column_slots: SharedColumns,
    total_width_px: u64,
    toggle_sort: Callback<String>,
) -> Element {
    rsx! {
        div {
            class: "v-eg-header",
            "data-slot": "editable-grid-header",
            role: "row",
            aria_rowindex: "1",
            style: "width:{total_width_px}px;",
            for slot in column_slots.0.iter() {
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
                        let sort_icon = match *aria_sort {
                            Some("ascending") => icons::ARROW_UP,
                            Some("descending") => icons::ARROW_DOWN,
                            _ => icons::ARROW_UP_DOWN,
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
                                    // convention: raw-button-ok (virtualized columnheader sort trigger)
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
                                            AnimatedIcon {
                                                icon: sort_icon,
                                                size: IconSize::Sm,
                                                "aria-hidden": "true",
                                            }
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
    }
}

#[component]
fn GridBody(
    rows: ReadSignal<Vec<GridRow>>,
    sorted_indices: Memo<(Vec<usize>, HashMap<String, usize>)>,
    column_slots: SharedColumns,
    row_start: usize,
    row_end: usize,
    leading_spacer_px: u64,
    trailing_spacer_px: u64,
    total_width_px: u64,
    readonly: bool,
    error_id: String,
    selection_rect: Option<GridSelectionRect>,
    focused_cell: Option<GridCellId>,
    active_edit: Option<ActiveEdit>,
    edit_pending: bool,
    extend_mode: Signal<bool>,
    select_all_on_mount: CopyValue<bool>,
    on_cell_pointer_down: Callback<(GridCellId, bool, (f64, f64))>,
    on_cell_pointer_enter: Callback<(GridCellId, u16, (f64, f64))>,
    on_cell_double_click: Callback<GridCellId>,
    on_edit_input: Callback<String>,
    submit_edit: Callback<()>,
    cancel_edit: Callback<()>,
) -> Element {
    let visible_meta: Vec<(usize, usize, String)> = {
        let rows_ref = rows.read();
        let idx_ref = sorted_indices.read();
        let end = row_end.min(idx_ref.0.len());
        let start = row_start.min(end);
        idx_ref.0[start..end]
            .iter()
            .enumerate()
            .filter_map(|(offset, &src_idx)| {
                let row = rows_ref.get(src_idx)?;
                Some((start + offset, src_idx, row.id.clone()))
            })
            .collect()
    };

    rsx! {
        if leading_spacer_px > 0 {
            div {
                class: "v-eg-row-spacer",
                aria_hidden: "true",
                style: "height:{leading_spacer_px}px;width:{total_width_px}px;",
            }
        }
        {visible_meta.into_iter().map(|(row_idx, src_idx, row_id)| {
            let selected_cols = selection_rect
                .filter(|r| row_idx >= r.row_start && row_idx <= r.row_end)
                .map(|r| (r.col_start, r.col_end));
            let focused_col = focused_cell
                .as_ref()
                .filter(|f| f.row_id == row_id)
                .map(|f| f.col_id.clone());
            let row_edit = active_edit
                .as_ref()
                .filter(|e| e.cell.row_id == row_id)
                .map(|e| RowEditState {
                    col_id: e.cell.col_id.clone(),
                    draft: e.draft.clone(),
                    invalid: e.error.is_some(),
                    pending: edit_pending,
                });
            rsx! {
                GridRowView {
                    key: "{row_id}",
                    row_idx,
                    src_idx,
                    row_id,
                    rows,
                    column_slots: column_slots.clone(),
                    total_width_px,
                    readonly,
                    error_id: error_id.clone(),
                    selected_cols,
                    focused_col,
                    row_edit,
                    extend_mode,
                    select_all_on_mount,
                    on_cell_pointer_down,
                    on_cell_pointer_enter,
                    on_cell_double_click,
                    on_edit_input,
                    submit_edit,
                    cancel_edit,
                }
            }
        })}
        if trailing_spacer_px > 0 {
            div {
                class: "v-eg-row-spacer",
                aria_hidden: "true",
                style: "height:{trailing_spacer_px}px;width:{total_width_px}px;",
            }
        }
    }
}

#[component]
fn GridRowView(
    row_idx: usize,
    src_idx: usize,
    row_id: String,
    rows: ReadSignal<Vec<GridRow>>,
    column_slots: SharedColumns,
    total_width_px: u64,
    readonly: bool,
    error_id: String,
    selected_cols: Option<(usize, usize)>,
    focused_col: Option<String>,
    row_edit: Option<RowEditState>,
    extend_mode: Signal<bool>,
    select_all_on_mount: CopyValue<bool>,
    on_cell_pointer_down: Callback<(GridCellId, bool, (f64, f64))>,
    on_cell_pointer_enter: Callback<(GridCellId, u16, (f64, f64))>,
    on_cell_double_click: Callback<GridCellId>,
    on_edit_input: Callback<String>,
    submit_edit: Callback<()>,
    cancel_edit: Callback<()>,
) -> Element {
    let aria_rowindex = row_idx.saturating_add(2);
    let rows_ref = rows.read();
    let row = rows_ref.get(src_idx);
    rsx! {
        div {
            class: "v-eg-row",
            "data-slot": "editable-grid-row",
            role: "row",
            aria_rowindex: "{aria_rowindex}",
            "data-row-id": "{row_id}",
            style: "width:{total_width_px}px;",
            for slot in column_slots.0.iter() {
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
                        let cell_text = row.map_or("", |r| r.cell(col_id));
                        let is_selected = selected_cols
                            .is_some_and(|(start, end)| *visual_index >= start && *visual_index <= end);
                        let is_focused = focused_col.as_deref() == Some(col_id.as_str());
                        let active_for_cell = row_edit.as_ref().filter(|e| e.col_id == *col_id);
                        let is_editing = active_for_cell.is_some();
                        let is_invalid = active_for_cell.is_some_and(|e| e.invalid);
                        let edit_pending = active_for_cell.is_some_and(|e| e.pending);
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
                        let draft = active_for_cell
                            .map(|e| e.draft.as_str())
                            .unwrap_or_default();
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
                                    let origin = dom::position(pe);
                                    on_cell_pointer_down.call((cell, extend, origin));
                                },
                                onpointerenter: move |event: PointerEvent| {
                                    let data = event.data();
                                    let Some(pe) = data.downcast::<web_sys::PointerEvent>() else {
                                        return;
                                    };
                                    let cell = GridCellId::new(row_enter.clone(), col_enter.clone());
                                    on_cell_pointer_enter.call((cell, pe.buttons(), dom::position(pe)));
                                },
                                ondoubleclick: move |_| {
                                    let cell = GridCellId::new(row_dbl.clone(), col_dbl.clone());
                                    on_cell_double_click.call(cell);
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
                                        readonly: edit_pending,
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
                                            let _ = (event, select_all_on_mount);
                                        },
                                        oninput: move |event: FormEvent| {
                                            on_edit_input.call(event.value());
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
