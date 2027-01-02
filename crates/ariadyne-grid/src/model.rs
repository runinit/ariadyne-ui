//! Pure data model, layout geometry, dual-axis windowing, sorting, and selection math
//! for [`crate::ui::EditableDataGrid`].
//!
//! Every helper in this module is browser-free and panic-free so it can be exercised directly
//! by native unit tests and server-side rendering.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

/// Default body row height in CSS pixels under standard density.
pub const DEFAULT_GRID_ROW_HEIGHT_PX: u32 = 40;
/// Default body row height in CSS pixels under compact density.
pub const DEFAULT_GRID_COMPACT_ROW_HEIGHT_PX: u32 = 34;
/// Default viewport height in CSS pixels.
pub const DEFAULT_GRID_VIEWPORT_HEIGHT_PX: u32 = 420;
/// Default extra rows materialized above and below the visible slice.
pub const DEFAULT_GRID_ROW_OVERSCAN: usize = 3;
/// Default extra scrollable columns materialized before and after the visible slice.
pub const DEFAULT_GRID_COL_OVERSCAN: usize = 2;
/// Default column width in CSS pixels when constructing a [`GridColumn`].
pub const DEFAULT_GRID_COLUMN_WIDTH_PX: u32 = 140;

/// Horizontal pinning edge for a grid column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridPin {
    /// Column scrolls horizontally inside the central viewport track.
    #[default]
    None,
    /// Column sticks to the leading (left) edge of the viewport.
    Left,
    /// Column sticks to the trailing (right) edge of the viewport.
    Right,
}

impl GridPin {
    /// Lowercase attribute string (`"none"`, `"left"`, or `"right"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Column configuration describing identity, geometry, pinning, sorting, and inline editing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridColumn {
    /// Stable column identifier matching keys in [`GridRow::cells`].
    pub id: String,
    /// Visible column header label.
    pub label: String,
    /// Fixed column width in CSS pixels.
    pub width_px: u32,
    /// Whether cells in this column may be edited inline.
    pub editable: bool,
    /// Whether clicking the column header toggles sort order.
    pub sortable: bool,
    /// Whether values are right-aligned and sorted as finite numbers.
    pub numeric: bool,
    /// Horizontal pinning edge.
    pub pin: GridPin,
    /// Optional placeholder shown inside the inline editor when empty.
    pub placeholder: Option<String>,
}

impl GridColumn {
    /// Creates a scrollable, non-editable, non-sortable column with default width.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            width_px: DEFAULT_GRID_COLUMN_WIDTH_PX,
            editable: false,
            sortable: false,
            numeric: false,
            pin: GridPin::None,
            placeholder: None,
        }
    }

    /// Sets the column width in CSS pixels.
    #[must_use]
    pub const fn width_px(mut self, width_px: u32) -> Self {
        self.width_px = width_px;
        self
    }

    /// Enables or disables inline editing for this column.
    #[must_use]
    pub const fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Enables or disables header sorting for this column.
    #[must_use]
    pub const fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Marks this column as numeric for alignment and sorting.
    #[must_use]
    pub const fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    /// Pins this column to the left edge, right edge, or scrollable track.
    #[must_use]
    pub const fn pin(mut self, pin: GridPin) -> Self {
        self.pin = pin;
        self
    }

    /// Sets placeholder text displayed inside the inline editor.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
}

/// One row record stored in an editable data grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridRow {
    /// Stable unique row identifier preserved across sorting and edits.
    pub id: String,
    /// Mapping from column identifier to formatted string cell value.
    pub cells: BTreeMap<String, String>,
}

impl GridRow {
    /// Creates a row record from a stable identifier and cell map.
    #[must_use]
    pub fn new(id: impl Into<String>, cells: BTreeMap<String, String>) -> Self {
        Self {
            id: id.into(),
            cells,
        }
    }

    /// Returns the stored value for `col_id`, or `""` when missing.
    #[must_use]
    pub fn cell(&self, col_id: &str) -> &str {
        self.cells.get(col_id).map_or("", String::as_str)
    }
}

/// Stable identifier targeting a single cell independent of sort order.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridCellId {
    /// Stable row identifier.
    pub row_id: String,
    /// Stable column identifier.
    pub col_id: String,
}

impl GridCellId {
    /// Creates a cell identifier from row and column IDs.
    #[must_use]
    pub fn new(row_id: impl Into<String>, col_id: impl Into<String>) -> Self {
        Self {
            row_id: row_id.into(),
            col_id: col_id.into(),
        }
    }
}

/// Zero-based visual coordinates of a cell in the currently sorted row and column layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GridCellCoord {
    /// Zero-based index in the displayed row slice.
    pub row: usize,
    /// Zero-based index in the visual column layout order.
    pub col: usize,
}

/// Rectangular selection anchored to stable cell identifiers across sorting.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GridSelectionRange {
    /// Cell where range selection started.
    pub anchor: GridCellId,
    /// Cell where range selection currently ends.
    pub focus: GridCellId,
}

/// Inclusive rectangular selection bounds in visual row and column indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GridSelectionRect {
    /// Inclusive first row index.
    pub row_start: usize,
    /// Inclusive last row index.
    pub row_end: usize,
    /// Inclusive first visual column index.
    pub col_start: usize,
    /// Inclusive last visual column index.
    pub col_end: usize,
}

impl GridSelectionRect {
    /// Returns `true` when `(row, col)` falls inside this inclusive rectangle.
    #[must_use]
    pub const fn contains(self, row: usize, col: usize) -> bool {
        row >= self.row_start && row <= self.row_end && col >= self.col_start && col <= self.col_end
    }

    /// Returns the number of cells covered by this rectangle.
    #[must_use]
    pub const fn cell_count(self) -> usize {
        if self.row_end < self.row_start || self.col_end < self.col_start {
            return 0;
        }
        let rows = self
            .row_end
            .saturating_sub(self.row_start)
            .saturating_add(1);
        let cols = self
            .col_end
            .saturating_sub(self.col_start)
            .saturating_add(1);
        rows.saturating_mul(cols)
    }

    /// Returns the number of rows covered by this rectangle.
    #[must_use]
    pub const fn row_count(self) -> usize {
        if self.row_end < self.row_start {
            return 0;
        }
        self.row_end
            .saturating_sub(self.row_start)
            .saturating_add(1)
    }
}

/// Sort direction applied to a sortable grid column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridSortDirection {
    /// Ascending order.
    #[default]
    Asc,
    /// Descending order.
    Desc,
}

impl GridSortDirection {
    /// Returns the matching ARIA `aria-sort` attribute string.
    #[must_use]
    pub const fn aria_sort(self) -> &'static str {
        match self {
            Self::Asc => "ascending",
            Self::Desc => "descending",
        }
    }
}

/// Active sort state identifying one column and its direction.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GridSort {
    /// Identifier of the sorted column.
    pub column_id: String,
    /// Direction of the sort.
    pub direction: GridSortDirection,
}

/// Payload emitted when a user submits an inline cell edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridEditCommitRequest {
    /// Monotonic client request identifier for correlating async feedback.
    pub request_id: u64,
    /// Stable row identifier of the edited cell.
    pub row_id: String,
    /// Stable column identifier of the edited cell.
    pub col_id: String,
    /// Value held by the cell when editing began.
    pub previous_value: String,
    /// Proposed replacement value entered by the user.
    pub next_value: String,
}

/// Synchronous response returned by an edit commit handler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridCommitDecision {
    /// Commit succeeded immediately; close the editor and restore cell focus.
    Accept,
    /// Commit failed immediately; keep the editor open with the draft and show the message.
    Reject(String),
    /// Validation is running asynchronously; keep the editor open until matching feedback arrives.
    Pending,
}

/// Asynchronous commit resolution correlated to a pending [`GridEditCommitRequest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridCommitFeedback {
    /// Identifier matching [`GridEditCommitRequest::request_id`].
    pub request_id: u64,
    /// Whether the commit was accepted by the application.
    pub accepted: bool,
    /// Optional rejection message displayed when `accepted` is `false`.
    pub error: Option<String>,
}

/// Contextual toolbar button descriptor operating on the current selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridContextualAction {
    /// Stable action identifier emitted in [`GridContextualActionEvent::action_id`].
    pub id: String,
    /// Visible button label.
    pub label: String,
}

impl GridContextualAction {
    /// Creates a contextual action button definition.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Event emitted when a user triggers a contextual action button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridContextualActionEvent {
    /// Identifier of the triggered action.
    pub action_id: String,
    /// Currently selected cells ordered row-major in visual layout order.
    pub selection: Vec<GridCellId>,
    /// Deduplicated selected row identifiers in displayed row order.
    pub selected_row_ids: Vec<String>,
    /// Currently focused cell, if any.
    pub focused_cell: Option<GridCellId>,
}

/// Runtime virtualization metrics reporting logical vs. materialized DOM counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridViewportMetrics {
    /// Total logical rows in the dataset.
    pub total_rows: usize,
    /// Body rows currently rendered in the DOM.
    pub rendered_rows: usize,
    /// Total logical columns in the layout.
    pub total_cols: usize,
    /// Columns currently rendered in the DOM (all pinned + visible scrollable slice).
    pub rendered_cols: usize,
    /// Total body cell elements rendered (`rendered_rows * rendered_cols`).
    pub rendered_cells: usize,
}

/// Computed row window bounds and spacer sizes along the vertical axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridAxisWindow {
    /// Inclusive starting row index.
    pub start: usize,
    /// Exclusive ending row index.
    pub end: usize,
    /// Spacer height above row `start` in CSS pixels.
    pub leading_spacer_px: u64,
    /// Spacer height below row `end` in CSS pixels.
    pub trailing_spacer_px: u64,
    /// Total vertical size of all rows in CSS pixels.
    pub total_size_px: u64,
}

impl GridAxisWindow {
    /// Returns the number of materialized items inside `start..end`.
    #[must_use]
    pub const fn rendered_count(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns `true` when zero items are materialized.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.end <= self.start
    }
}

/// Computed scrollable-column window bounds and horizontal spacer widths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridColumnWindow {
    /// Inclusive starting index inside [`GridColumnLayout::scrollable`].
    pub start: usize,
    /// Exclusive ending index inside [`GridColumnLayout::scrollable`].
    pub end: usize,
    /// Horizontal spacer width before scrollable column `start`, in CSS pixels.
    pub leading_spacer_px: u64,
    /// Horizontal spacer width after scrollable column `end`, in CSS pixels.
    pub trailing_spacer_px: u64,
    /// Total width across all scrollable columns in CSS pixels.
    pub total_scrollable_width_px: u64,
}

impl GridColumnWindow {
    /// Returns the number of materialized scrollable columns inside `start..end`.
    #[must_use]
    pub const fn rendered_count(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns `true` when zero scrollable columns are materialized.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.end <= self.start
    }
}

/// Placement metadata for one column in resolved visual order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridColumnPlacement {
    /// Column definition cloned from input configuration.
    pub column: GridColumn,
    /// Zero-based index across `[left_pinned..., scrollable..., right_pinned...]`.
    pub visual_index: usize,
    /// Sticky `left` offset in CSS pixels for left-pinned columns.
    pub left_offset_px: u64,
    /// Sticky `right` offset in CSS pixels for right-pinned columns.
    pub right_offset_px: u64,
    /// Whether this column forms the inner boundary of its pinned group.
    pub is_pin_edge: bool,
}

/// Resolved visual ordering and sticky offsets across left-pinned, scrollable, and right-pinned columns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridColumnLayout {
    /// Left-pinned columns ordered left-to-right.
    pub left_pinned: Vec<GridColumnPlacement>,
    /// Horizontally scrollable middle columns ordered left-to-right.
    pub scrollable: Vec<GridColumnPlacement>,
    /// Right-pinned columns ordered left-to-right.
    pub right_pinned: Vec<GridColumnPlacement>,
    /// Cumulative prefix sums of scrollable column widths (`len == scrollable.len() + 1`).
    pub scrollable_prefix_px: Vec<u64>,
    /// Combined width of all left-pinned columns in CSS pixels.
    pub left_pinned_width_px: u64,
    /// Combined width of all scrollable columns in CSS pixels.
    pub scrollable_width_px: u64,
    /// Combined width of all right-pinned columns in CSS pixels.
    pub right_pinned_width_px: u64,
    /// Column ID of the innermost (rightmost) left-pinned column, if any.
    pub left_edge_col_id: Option<String>,
    /// Column ID of the innermost (leftmost) right-pinned column, if any.
    pub right_edge_col_id: Option<String>,
}

impl GridColumnLayout {
    /// Total number of columns across all three regions.
    #[must_use]
    pub fn total_cols(&self) -> usize {
        self.left_pinned
            .len()
            .saturating_add(self.scrollable.len())
            .saturating_add(self.right_pinned.len())
    }

    /// Total width across left-pinned, scrollable, and right-pinned columns in CSS pixels.
    #[must_use]
    pub const fn total_width_px(&self) -> u64 {
        self.left_pinned_width_px
            .saturating_add(self.scrollable_width_px)
            .saturating_add(self.right_pinned_width_px)
    }

    /// Returns references to all placements in visual order `[left..., scrollable..., right...]`.
    #[must_use]
    pub fn visual_columns(&self) -> Vec<&GridColumnPlacement> {
        let mut out = Vec::with_capacity(self.total_cols());
        out.extend(self.left_pinned.iter());
        out.extend(self.scrollable.iter());
        out.extend(self.right_pinned.iter());
        out
    }

    /// Resolves a column identifier to its zero-based visual column index.
    #[must_use]
    pub fn col_index_by_id(&self, col_id: &str) -> Option<usize> {
        self.left_pinned
            .iter()
            .chain(self.scrollable.iter())
            .chain(self.right_pinned.iter())
            .find(|p| p.column.id == col_id)
            .map(|p| p.visual_index)
    }

    /// Returns the placement at `visual_index`, if in range.
    #[must_use]
    pub fn placement_at(&self, visual_index: usize) -> Option<&GridColumnPlacement> {
        let left_len = self.left_pinned.len();
        if visual_index < left_len {
            return self.left_pinned.get(visual_index);
        }
        let scroll_idx = visual_index - left_len;
        let scroll_len = self.scrollable.len();
        if scroll_idx < scroll_len {
            return self.scrollable.get(scroll_idx);
        }
        self.right_pinned.get(scroll_idx - scroll_len)
    }

    /// Returns the column identifier at `visual_index`, if in range.
    #[must_use]
    pub fn col_id_at(&self, visual_index: usize) -> Option<&str> {
        self.placement_at(visual_index)
            .map(|p| p.column.id.as_str())
    }

    /// Returns `"left"`, `"right"`, or `"none"` for a placement's `data-pin-edge` attribute.
    #[must_use]
    pub fn pin_edge_attr(&self, placement: &GridColumnPlacement) -> &'static str {
        if placement.is_pin_edge {
            placement.column.pin.as_str()
        } else {
            "none"
        }
    }
}

fn positive_pixels(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// Computes a bounded, panic-free vertical row window and spacer heights.
#[must_use]
pub fn compute_row_window(
    total_rows: usize,
    row_height_px: u32,
    scroll_top: f64,
    viewport_height: f64,
    overscan: usize,
) -> GridAxisWindow {
    if total_rows == 0 || row_height_px == 0 {
        return GridAxisWindow::default();
    }
    let row = u64::from(row_height_px);
    let total_size_px = (total_rows as u64).saturating_mul(row);
    let height = positive_pixels(viewport_height);
    let max_scroll = total_size_px.saturating_sub(height.ceil() as u64);
    let scroll = positive_pixels(scroll_top);
    let top = (scroll as u64).min(max_scroll);
    let fraction = if top < max_scroll {
        scroll.fract()
    } else {
        0.0
    };
    let bottom = top.saturating_add((height + fraction).ceil() as u64);
    let first = top / row;
    let after = bottom
        .min(total_size_px)
        .div_ceil(row)
        .max(first.saturating_add(1).min(total_rows as u64));
    let start = (first as usize).saturating_sub(overscan);
    let end = (after as usize).saturating_add(overscan).min(total_rows);
    GridAxisWindow {
        start,
        end,
        leading_spacer_px: (start as u64).saturating_mul(row),
        trailing_spacer_px: (total_rows.saturating_sub(end) as u64).saturating_mul(row),
        total_size_px,
    }
}

/// Groups columns into `[left_pinned..., scrollable..., right_pinned...]` with exact sticky offsets.
#[must_use]
pub fn compute_column_layout(columns: &[GridColumn]) -> GridColumnLayout {
    let mut left_raw: Vec<&GridColumn> = Vec::new();
    let mut scroll_raw: Vec<&GridColumn> = Vec::new();
    let mut right_raw: Vec<&GridColumn> = Vec::new();
    for column in columns {
        match column.pin {
            GridPin::Left => left_raw.push(column),
            GridPin::None => scroll_raw.push(column),
            GridPin::Right => right_raw.push(column),
        }
    }

    let mut visual_index = 0_usize;
    let mut left_offset = 0_u64;
    let left_len = left_raw.len();
    let mut left_pinned = Vec::with_capacity(left_len);
    for (idx, col) in left_raw.into_iter().enumerate() {
        let is_pin_edge = idx.saturating_add(1) == left_len;
        left_pinned.push(GridColumnPlacement {
            column: col.clone(),
            visual_index,
            left_offset_px: left_offset,
            right_offset_px: 0,
            is_pin_edge,
        });
        left_offset = left_offset.saturating_add(u64::from(col.width_px));
        visual_index = visual_index.saturating_add(1);
    }
    let left_edge_col_id = left_pinned.last().map(|p| p.column.id.clone());

    let mut scrollable = Vec::with_capacity(scroll_raw.len());
    let mut scrollable_prefix_px = Vec::with_capacity(scroll_raw.len().saturating_add(1));
    scrollable_prefix_px.push(0);
    let mut scrollable_width_px = 0_u64;
    for col in scroll_raw {
        scrollable.push(GridColumnPlacement {
            column: col.clone(),
            visual_index,
            left_offset_px: 0,
            right_offset_px: 0,
            is_pin_edge: false,
        });
        scrollable_width_px = scrollable_width_px.saturating_add(u64::from(col.width_px));
        scrollable_prefix_px.push(scrollable_width_px);
        visual_index = visual_index.saturating_add(1);
    }

    let right_len = right_raw.len();
    let mut right_offsets = vec![0_u64; right_len];
    let mut right_width = 0_u64;
    for idx in (0..right_len).rev() {
        right_offsets[idx] = right_width;
        right_width = right_width.saturating_add(u64::from(right_raw[idx].width_px));
    }
    let mut right_pinned = Vec::with_capacity(right_len);
    for (idx, col) in right_raw.into_iter().enumerate() {
        let is_pin_edge = idx == 0;
        right_pinned.push(GridColumnPlacement {
            column: col.clone(),
            visual_index,
            left_offset_px: 0,
            right_offset_px: right_offsets[idx],
            is_pin_edge,
        });
        visual_index = visual_index.saturating_add(1);
    }
    let right_edge_col_id = right_pinned.first().map(|p| p.column.id.clone());

    GridColumnLayout {
        left_pinned,
        scrollable,
        right_pinned,
        scrollable_prefix_px,
        left_pinned_width_px: left_offset,
        scrollable_width_px,
        right_pinned_width_px: right_width,
        left_edge_col_id,
        right_edge_col_id,
    }
}

/// Computes the visible slice of [`GridColumnLayout::scrollable`] columns and horizontal spacers.
#[must_use]
pub fn compute_column_window(
    layout: &GridColumnLayout,
    scroll_left: f64,
    viewport_width: f64,
    overscan: usize,
) -> GridColumnWindow {
    let count = layout.scrollable.len();
    if count == 0 {
        return GridColumnWindow::default();
    }
    let total = layout.scrollable_width_px;
    if total == 0 {
        return GridColumnWindow {
            start: 0,
            end: count,
            leading_spacer_px: 0,
            trailing_spacer_px: 0,
            total_scrollable_width_px: 0,
        };
    }
    let pinned = layout
        .left_pinned_width_px
        .saturating_add(layout.right_pinned_width_px);
    let available = (positive_pixels(viewport_width) - pinned as f64).max(0.0);
    let max_scroll = total.saturating_sub(available.ceil() as u64);
    let scroll = positive_pixels(scroll_left);
    let left = (scroll as u64).min(max_scroll);
    let fraction = if left < max_scroll {
        scroll.fract()
    } else {
        0.0
    };
    let right = left
        .saturating_add((available + fraction).ceil() as u64)
        .min(total);
    let prefix = &layout.scrollable_prefix_px;
    let first = prefix[1..]
        .partition_point(|&edge| edge <= left)
        .min(count.saturating_sub(1));
    let after = if right <= left {
        first.saturating_add(1).min(count)
    } else {
        prefix
            .partition_point(|&edge| edge < right)
            .max(first.saturating_add(1))
            .min(count)
    };
    let start = first.saturating_sub(overscan);
    let end = after.saturating_add(overscan).min(count);
    let leading_spacer_px = prefix.get(start).copied().unwrap_or(0);
    let end_px = prefix.get(end).copied().unwrap_or(total);
    let trailing_spacer_px = total.saturating_sub(end_px);
    GridColumnWindow {
        start,
        end,
        leading_spacer_px,
        trailing_spacer_px,
        total_scrollable_width_px: total,
    }
}

/// Computes the minimal horizontal `scroll_left` needed to reveal `visual_index`, or `None`
/// when that column is pinned.
#[must_use]
pub fn scroll_left_for_column(
    layout: &GridColumnLayout,
    visual_index: usize,
    current_scroll_left: f64,
    viewport_width: f64,
) -> Option<f64> {
    let placement = layout.placement_at(visual_index)?;
    if placement.column.pin != GridPin::None {
        return None;
    }
    let scroll_idx = visual_index.checked_sub(layout.left_pinned.len())?;
    let start = *layout.scrollable_prefix_px.get(scroll_idx)?;
    let width = u64::from(placement.column.width_px);
    let pinned = layout
        .left_pinned_width_px
        .saturating_add(layout.right_pinned_width_px);
    let available = (positive_pixels(viewport_width) - pinned as f64).max(0.0);
    let current = positive_pixels(current_scroll_left);
    let start_f = start as f64;
    let end_f = start.saturating_add(width) as f64;
    if start_f < current {
        Some(start_f)
    } else if end_f > current + available {
        Some((end_f - available).min(start_f).max(0.0))
    } else {
        Some(current)
    }
}

/// Advances the header sort state cleanly through `None -> Asc -> Desc -> None`.
#[must_use]
pub fn next_grid_sort(current: Option<&GridSort>, column_id: &str) -> Option<GridSort> {
    match current {
        Some(sort) if sort.column_id == column_id && sort.direction == GridSortDirection::Asc => {
            Some(GridSort {
                column_id: column_id.to_owned(),
                direction: GridSortDirection::Desc,
            })
        }
        Some(sort) if sort.column_id == column_id && sort.direction == GridSortDirection::Desc => {
            None
        }
        _ => Some(GridSort {
            column_id: column_id.to_owned(),
            direction: GridSortDirection::Asc,
        }),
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

pub(crate) fn sort_row_indices(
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
                    // Always sink empty or non-finite values to the end regardless of direction.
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

/// Sorts `rows` deterministically by `sort`, placing non-finite numeric values last and
/// breaking ties by ascending [`GridRow::id`].
#[must_use]
pub fn sort_grid_rows(
    rows: &[GridRow],
    columns: &[GridColumn],
    sort: Option<&GridSort>,
) -> Vec<GridRow> {
    if sort.is_none_or(|s| !columns.iter().any(|col| col.id == s.column_id)) {
        return rows.to_vec();
    }
    let (order, _) = sort_row_indices(rows, columns, sort);
    order
        .into_iter()
        .filter_map(|i| rows.get(i).cloned())
        .collect()
}

/// Finds the current zero-based display index of `row_id` within `rows`.
#[must_use]
pub fn row_index_by_id(rows: &[GridRow], row_id: &str) -> Option<usize> {
    rows.iter().position(|row| row.id == row_id)
}

pub(crate) fn resolve_selection_rect_indexed(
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

pub(crate) fn selected_cells_in_rect_indexed(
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

/// Resolves a stable [`GridSelectionRange`] into inclusive visual coordinates in the current order.
#[must_use]
pub fn resolve_selection_rect(
    range: &GridSelectionRange,
    rows: &[GridRow],
    layout: &GridColumnLayout,
) -> Option<GridSelectionRect> {
    let anchor_row = row_index_by_id(rows, &range.anchor.row_id)?;
    let anchor_col = layout.col_index_by_id(&range.anchor.col_id)?;
    let focus_row = row_index_by_id(rows, &range.focus.row_id)?;
    let focus_col = layout.col_index_by_id(&range.focus.col_id)?;
    Some(GridSelectionRect {
        row_start: anchor_row.min(focus_row),
        row_end: anchor_row.max(focus_row),
        col_start: anchor_col.min(focus_col),
        col_end: anchor_col.max(focus_col),
    })
}

/// Expands `rect` into row-major [`GridCellId`] entries using visual column ordering.
#[must_use]
pub fn selected_cells_in_rect(
    rect: GridSelectionRect,
    rows: &[GridRow],
    layout: &GridColumnLayout,
) -> Vec<GridCellId> {
    if rows.is_empty() || layout.total_cols() == 0 {
        return Vec::new();
    }
    let row_end = rect.row_end.min(rows.len() - 1);
    let col_end = rect.col_end.min(layout.total_cols() - 1);
    if rect.row_start > row_end || rect.col_start > col_end {
        return Vec::new();
    }
    let visual_cols = layout.visual_columns();
    let count = (row_end - rect.row_start + 1).saturating_mul(col_end - rect.col_start + 1);
    let mut out = Vec::with_capacity(count);
    for row in &rows[rect.row_start..=row_end] {
        for placement in &visual_cols[rect.col_start..=col_end] {
            out.push(GridCellId::new(row.id.clone(), placement.column.id.clone()));
        }
    }
    out
}

fn sanitize_tsv_cell(raw: &str) -> Cow<'_, str> {
    if raw.contains(['\t', '\n', '\r']) {
        Cow::Owned(raw.replace(['\t', '\n', '\r'], " "))
    } else {
        Cow::Borrowed(raw)
    }
}

/// Serializes the rectangular selection as tab-separated lines with embedded line breaks/tabs flattened.
#[must_use]
pub fn format_selection_tsv(
    rect: GridSelectionRect,
    rows: &[GridRow],
    layout: &GridColumnLayout,
) -> String {
    if rows.is_empty() || layout.total_cols() == 0 {
        return String::new();
    }
    let row_end = rect.row_end.min(rows.len() - 1);
    let col_end = rect.col_end.min(layout.total_cols() - 1);
    if rect.row_start > row_end || rect.col_start > col_end {
        return String::new();
    }
    let visual_cols = layout.visual_columns();
    let mut lines = Vec::with_capacity(row_end - rect.row_start + 1);
    for row in &rows[rect.row_start..=row_end] {
        let mut fields = Vec::with_capacity(col_end - rect.col_start + 1);
        for placement in &visual_cols[rect.col_start..=col_end] {
            fields.push(sanitize_tsv_cell(row.cell(&placement.column.id)));
        }
        lines.push(fields.join("\t"));
    }
    lines.join("\n")
}

/// Copies the top row's values down through `rect` for every editable column.
///
/// Returns the number of target cells whose value actually changed.
pub fn apply_fill_down(
    rows: &mut [GridRow],
    rect: GridSelectionRect,
    layout: &GridColumnLayout,
) -> usize {
    if rows.is_empty() || layout.total_cols() == 0 || rect.row_start >= rect.row_end {
        return 0;
    }
    let row_end = rect.row_end.min(rows.len() - 1);
    let col_end = rect.col_end.min(layout.total_cols() - 1);
    if rect.row_start >= row_end || rect.col_start > col_end {
        return 0;
    }
    let visual_cols = layout.visual_columns();
    let mut changed = 0_usize;
    for placement in &visual_cols[rect.col_start..=col_end] {
        if !placement.column.editable {
            continue;
        }
        let col_id = placement.column.id.as_str();
        let source = rows[rect.row_start].cell(col_id).to_owned();
        for row in &mut rows[(rect.row_start + 1)..=row_end] {
            if row.cell(col_id) != source {
                row.cells.insert(col_id.to_owned(), source.clone());
                changed = changed.saturating_add(1);
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, entries: &[(&str, &str)]) -> GridRow {
        let cells = entries
            .iter()
            .map(|&(k, v)| (k.to_string(), v.to_string()))
            .collect();
        GridRow::new(id, cells)
    }

    #[test]
    fn row_window_handles_empty_zero_height_and_large_offsets() {
        assert_eq!(
            compute_row_window(0, 40, 0.0, 400.0, 3),
            GridAxisWindow::default()
        );
        assert_eq!(
            compute_row_window(10, 0, 0.0, 400.0, 3),
            GridAxisWindow::default()
        );
        let top = compute_row_window(1_000, 40, 0.0, 400.0, 3);
        assert_eq!(top.start, 0);
        assert_eq!(top.end, 13);
        assert_eq!(top.leading_spacer_px, 0);
        assert_eq!(top.trailing_spacer_px, (1_000 - 13) * 40);
        assert_eq!(top.total_size_px, 40_000);

        let clamped = compute_row_window(1_000, 40, 999_999.0, 400.0, 2);
        assert_eq!(clamped.end, 1_000);
        assert_eq!(clamped.trailing_spacer_px, 0);
        assert!(clamped.start <= 990);
    }

    #[test]
    fn column_layout_orders_pins_and_computes_exact_sticky_offsets() {
        let cols = vec![
            GridColumn::new("c1", "Scroll 1").width_px(100),
            GridColumn::new("r1", "Right 1")
                .width_px(120)
                .pin(GridPin::Right),
            GridColumn::new("l1", "Left 1")
                .width_px(90)
                .pin(GridPin::Left),
            GridColumn::new("c2", "Scroll 2").width_px(110),
            GridColumn::new("l2", "Left 2")
                .width_px(130)
                .pin(GridPin::Left),
            GridColumn::new("r2", "Right 2")
                .width_px(140)
                .pin(GridPin::Right),
        ];
        let layout = compute_column_layout(&cols);
        let order: Vec<&str> = layout
            .visual_columns()
            .into_iter()
            .map(|p| p.column.id.as_str())
            .collect();
        assert_eq!(order, vec!["l1", "l2", "c1", "c2", "r1", "r2"]);
        assert_eq!(layout.left_pinned[0].left_offset_px, 0);
        assert!(!layout.left_pinned[0].is_pin_edge);
        assert_eq!(layout.left_pinned[1].left_offset_px, 90);
        assert!(layout.left_pinned[1].is_pin_edge);
        assert_eq!(layout.left_edge_col_id.as_deref(), Some("l2"));
        assert_eq!(layout.right_pinned[0].right_offset_px, 140);
        assert!(layout.right_pinned[0].is_pin_edge);
        assert_eq!(layout.right_pinned[1].right_offset_px, 0);
        assert!(!layout.right_pinned[1].is_pin_edge);
        assert_eq!(layout.right_edge_col_id.as_deref(), Some("r1"));
        assert_eq!(layout.scrollable_prefix_px, vec![0, 100, 210]);
        assert_eq!(layout.total_width_px(), 690);
        assert_eq!(layout.pin_edge_attr(&layout.left_pinned[1]), "left");
        assert_eq!(layout.pin_edge_attr(&layout.left_pinned[0]), "none");
        assert_eq!(layout.pin_edge_attr(&layout.right_pinned[0]), "right");
    }

    #[test]
    fn column_window_slices_scrollable_cols_with_exact_spacers() {
        let mut cols = vec![
            GridColumn::new("sku", "SKU")
                .width_px(100)
                .pin(GridPin::Left),
        ];
        for i in 0..10 {
            cols.push(GridColumn::new(format!("c{i}"), format!("C{i}")).width_px(100));
        }
        cols.push(
            GridColumn::new("total", "Total")
                .width_px(100)
                .pin(GridPin::Right),
        );
        let layout = compute_column_layout(&cols);

        let w0 = compute_column_window(&layout, 0.0, 500.0, 1);
        assert_eq!((w0.start, w0.end), (0, 4));
        assert_eq!(w0.leading_spacer_px, 0);
        assert_eq!(w0.trailing_spacer_px, 600);

        let wm = compute_column_window(&layout, 300.0, 500.0, 1);
        assert_eq!((wm.start, wm.end), (2, 7));
        assert_eq!(wm.leading_spacer_px, 200);
        assert_eq!(wm.trailing_spacer_px, 300);

        let we = compute_column_window(&layout, 9_999.0, 500.0, 0);
        assert_eq!((we.start, we.end), (7, 10));
        assert_eq!(we.leading_spacer_px, 700);
        assert_eq!(we.trailing_spacer_px, 0);

        assert_eq!(scroll_left_for_column(&layout, 0, 200.0, 500.0), None);
        assert_eq!(scroll_left_for_column(&layout, 11, 200.0, 500.0), None);
        assert_eq!(scroll_left_for_column(&layout, 1, 200.0, 500.0), Some(0.0));
        assert_eq!(scroll_left_for_column(&layout, 8, 0.0, 500.0), Some(500.0));
    }

    #[test]
    fn sorting_sinks_non_finite_numeric_values_and_ties_by_id() {
        let cols = vec![
            GridColumn::new("name", "Name").sortable(true),
            GridColumn::new("qty", "Qty").numeric(true).sortable(true),
        ];
        let rows = vec![
            row("r3", &[("name", "beta"), ("qty", "NaN")]),
            row("r1", &[("name", "Alpha"), ("qty", "20")]),
            row("r4", &[("name", "alpha"), ("qty", "5")]),
            row("r2", &[("name", "gamma"), ("qty", "")]),
        ];

        let asc = sort_grid_rows(
            &rows,
            &cols,
            Some(&GridSort {
                column_id: "qty".into(),
                direction: GridSortDirection::Asc,
            }),
        );
        let ids: Vec<&str> = asc.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, vec!["r4", "r1", "r2", "r3"]);

        let desc = sort_grid_rows(
            &rows,
            &cols,
            Some(&GridSort {
                column_id: "qty".into(),
                direction: GridSortDirection::Desc,
            }),
        );
        let ids_desc: Vec<&str> = desc.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids_desc, vec!["r1", "r4", "r2", "r3"]);

        let by_name = sort_grid_rows(
            &rows,
            &cols,
            Some(&GridSort {
                column_id: "name".into(),
                direction: GridSortDirection::Asc,
            }),
        );
        let ids_name: Vec<&str> = by_name.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids_name, vec!["r1", "r4", "r3", "r2"]);
    }

    #[test]
    fn selection_rect_tsv_and_fill_down_follow_stable_ids_and_editability() {
        let cols = vec![
            GridColumn::new("sku", "SKU").pin(GridPin::Left),
            GridColumn::new("qty", "Qty").numeric(true).editable(true),
            GridColumn::new("note", "Note").editable(true),
        ];
        let layout = compute_column_layout(&cols);
        let mut rows = vec![
            row("r1", &[("sku", "A-1"), ("qty", "10"), ("note", "ok\tfast")]),
            row("r2", &[("sku", "A-2"), ("qty", "20"), ("note", "hold")]),
            row("r3", &[("sku", "A-3"), ("qty", "30"), ("note", "ship")]),
        ];

        let range = GridSelectionRange {
            anchor: GridCellId::new("r3", "note"),
            focus: GridCellId::new("r1", "sku"),
        };
        let rect = resolve_selection_rect(&range, &rows, &layout);
        assert_eq!(
            rect,
            Some(GridSelectionRect {
                row_start: 0,
                row_end: 2,
                col_start: 0,
                col_end: 2,
            })
        );
        let Some(rect) = rect else {
            return;
        };
        assert_eq!(selected_cells_in_rect(rect, &rows, &layout).len(), 9);
        assert_eq!(
            format_selection_tsv(rect, &rows, &layout),
            "A-1\t10\tok fast\nA-2\t20\thold\nA-3\t30\tship"
        );

        let changed = apply_fill_down(&mut rows, rect, &layout);
        assert_eq!(changed, 4);
        assert_eq!(rows[1].cell("sku"), "A-2");
        assert_eq!(rows[1].cell("qty"), "10");
        assert_eq!(rows[2].cell("note"), "ok\tfast");

        // Re-resolve after reversing row order: anchor and focus keep pointing to r3 and r1.
        rows.reverse();
        assert_eq!(row_index_by_id(&rows, "r1"), Some(2));
        let resorted_rect = resolve_selection_rect(&range, &rows, &layout);
        assert_eq!(resorted_rect, Some(rect));
    }

    #[test]
    fn sort_cycle_transitions_none_asc_desc_none() {
        let s1 = next_grid_sort(None, "qty");
        assert_eq!(
            s1,
            Some(GridSort {
                column_id: "qty".into(),
                direction: GridSortDirection::Asc,
            })
        );
        let s2 = next_grid_sort(s1.as_ref(), "qty");
        assert_eq!(
            s2,
            Some(GridSort {
                column_id: "qty".into(),
                direction: GridSortDirection::Desc,
            })
        );
        assert_eq!(next_grid_sort(s2.as_ref(), "qty"), None);
        assert_eq!(
            next_grid_sort(s2.as_ref(), "name"),
            Some(GridSort {
                column_id: "name".into(),
                direction: GridSortDirection::Asc,
            })
        );
    }
}
