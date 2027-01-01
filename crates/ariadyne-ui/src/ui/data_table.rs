//! Client-side records table with predicate filtering, sortable columns, pagination, and empty
//! recovery.
//!
//! Exports match the upstream family: [`DataTable`], [`DataTableViewport`], [`DataTableFilters`],
//! [`DataTableFilterButton`], [`DataTablePagination`], and [`DataTableEmpty`], along with
//! [`DataTableColumn`], [`DataTableFilter`], [`DataTableSort`], [`DataTableSortDirection`], and
//! [`DataTableSortValue`].
//!
//! Because Rust has no dynamic `keyof T` field lookup, columns render cells via a required `cell`
//! callback instead of upstream's optional `accessorKey`.

use super::{
    Button, ButtonSize, ButtonType, ButtonVariant, Icon, IconSize, Pagination,
    PaginationAppearance, Table, TableAppearance, TableBody, TableCell, TableContainer, TableHead,
    TableHeader, TableRow, icons,
};
use crate::{
    attributes::merge,
    motion::{FlowOptions, use_flow_group},
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cmp::Ordering,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering as AtomicOrdering},
    },
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[cfg(target_arch = "wasm32")]
const INTERACTIVE_ROW_TARGET: &str = "button,a,input,select,textarea,summary,[role='button'],[role='link'],[role='checkbox'],[role='switch'],[role='radio'],[contenteditable='true'],[data-row-action]";

const ALL_FILTER_ID: &str = "all";

/// Sort direction for a [`DataTable`] column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataTableSortDirection {
    /// Lowest to highest value.
    Asc,
    /// Highest to lowest value.
    Desc,
}

impl DataTableSortDirection {
    /// Returns the `aria-sort` value for this direction.
    pub const fn aria_sort(self) -> &'static str {
        match self {
            Self::Asc => "ascending",
            Self::Desc => "descending",
        }
    }
}

/// Active sort column and direction inside a [`DataTable`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTableSort {
    /// Identifier of the sorted [`DataTableColumn`].
    pub id: String,
    /// Current sort direction.
    pub direction: DataTableSortDirection,
}

/// Scalar key used to sort a [`DataTable`] column.
#[derive(Clone, Debug, PartialEq)]
pub enum DataTableSortValue {
    /// Numeric key compared arithmetically (non-finite values sort last).
    Number(f64),
    /// Text key compared case-insensitively with deterministic tie-breaking.
    Text(String),
}

impl From<f64> for DataTableSortValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for DataTableSortValue {
    fn from(value: i32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<usize> for DataTableSortValue {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

impl From<String> for DataTableSortValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for DataTableSortValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

/// Column definition for [`DataTable`].
#[derive(Clone, PartialEq)]
pub struct DataTableColumn<T: Clone + PartialEq + 'static> {
    /// Stable column identifier used for sorting and keys.
    pub id: String,
    /// Column heading text (also used for the sort button's accessible label).
    pub header: String,
    /// Optional custom header content rendered instead of `header`.
    pub header_node: Option<Callback<(), Element>>,
    /// Right-aligns cells and header with tabular numerals.
    pub numeric: bool,
    /// Extra class added to both the header and body cells in this column.
    pub class: Option<String>,
    /// Optional sort key accessor. Only columns with a value here are sortable.
    pub sort_value: Option<Callback<T, DataTableSortValue>>,
    /// Renders a body cell for a row.
    pub cell: Callback<T, Element>,
}

impl<T: Clone + PartialEq + 'static> DataTableColumn<T> {
    /// Creates a new column with an identifier, text heading, and cell renderer.
    pub fn new(
        id: impl Into<String>,
        header: impl Into<String>,
        cell: Callback<T, Element>,
    ) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            header_node: None,
            numeric: false,
            class: None,
            sort_value: None,
            cell,
        }
    }

    /// Supplies custom markup for the column header while keeping `header` as the accessible label.
    pub fn header_node(mut self, header_node: Callback<(), Element>) -> Self {
        self.header_node = Some(header_node);
        self
    }

    /// Enables numeric alignment and tabular numerals on header and body cells.
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    /// Adds a CSS class to header and body cells in this column.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    /// Makes the column sortable using the provided key extractor.
    pub fn sort_value(mut self, sort_value: Callback<T, DataTableSortValue>) -> Self {
        self.sort_value = Some(sort_value);
        self
    }
}

/// Predicate filter pill definition for [`DataTable`].
#[derive(Clone, PartialEq)]
pub struct DataTableFilter<T: Clone + PartialEq + 'static> {
    /// Stable filter identifier (`"all"` is reserved for the built-in All filter; conflicting entries are ignored).
    pub id: String,
    /// Visible filter button text.
    pub label: String,
    /// Optional custom label markup rendered inside the filter button.
    pub label_node: Option<Callback<(), Element>>,
    /// Returns `true` for rows included by this filter.
    pub predicate: Callback<T, bool>,
}

impl<T: Clone + PartialEq + 'static> DataTableFilter<T> {
    /// Creates a new filter pill definition.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        predicate: Callback<T, bool>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            label_node: None,
            predicate,
        }
    }

    /// Supplies custom markup for the filter button label.
    pub fn label_node(mut self, label_node: Callback<(), Element>) -> Self {
        self.label_node = Some(label_node);
        self
    }
}

/// Clamps page size to at least one row per page.
pub(crate) fn clamp_page_size(page_size: usize) -> usize {
    page_size.max(1)
}

/// Returns the total number of pages for `total_rows` and `page_size`, always at least `1`.
pub(crate) fn total_pages_for(total_rows: usize, page_size: usize) -> usize {
    let size = clamp_page_size(page_size);
    total_rows.div_ceil(size).max(1)
}

/// Clamps a requested 1-indexed page into `1..=total_pages`.
pub(crate) fn clamp_page(page: usize, total_pages: usize) -> usize {
    page.clamp(1, total_pages.max(1))
}

/// Toggles the active sort state for a column click, matching upstream's `asc` -> `desc` cycle.
pub(crate) fn next_sort_state(current: Option<&DataTableSort>, column_id: &str) -> DataTableSort {
    let direction = if current
        .is_some_and(|s| s.id == column_id && s.direction == DataTableSortDirection::Asc)
    {
        DataTableSortDirection::Desc
    } else {
        DataTableSortDirection::Asc
    };
    DataTableSort {
        id: column_id.to_string(),
        direction,
    }
}

/// Orders finite numbers before text ascending, keeping non-finite keys last in either direction.
pub(crate) fn compare_sort_values(
    a: &DataTableSortValue,
    b: &DataTableSortValue,
    direction: DataTableSortDirection,
) -> Ordering {
    use DataTableSortValue::{Number, Text};

    let non_finite = |key: &DataTableSortValue| matches!(key, Number(x) if !x.is_finite());
    match (non_finite(a), non_finite(b)) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    let order = match (a, b) {
        (Number(x), Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Number(_), Text(_)) => Ordering::Less,
        (Text(_), Number(_)) => Ordering::Greater,
        (Text(sa), Text(sb)) => compare_text_locale(sa, sb),
    };
    match direction {
        DataTableSortDirection::Asc => order,
        DataTableSortDirection::Desc => order.reverse(),
    }
}

fn compare_text_locale(a: &str, b: &str) -> Ordering {
    let mut ca = a.chars();
    let mut cb = b.chars();
    let primary = loop {
        match (ca.next(), cb.next()) {
            (None, None) => break Ordering::Equal,
            (None, Some(_)) => break Ordering::Less,
            (Some(_), None) => break Ordering::Greater,
            (Some(xa), Some(xb)) => {
                let ord = xa.to_lowercase().cmp(xb.to_lowercase());
                if ord != Ordering::Equal {
                    break ord;
                }
            }
        }
    };
    primary.then_with(|| compare_case_tiebreak(a, b))
}

fn compare_case_tiebreak(a: &str, b: &str) -> Ordering {
    for (xa, xb) in a.chars().zip(b.chars()) {
        if xa != xb {
            // `en-US` localeCompare orders lowercase before uppercase for equal letters.
            return match (xa.is_lowercase(), xb.is_lowercase()) {
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                _ => xa.cmp(&xb),
            };
        }
    }
    a.len().cmp(&b.len())
}

/// Returns the indices of rows in `items` sorted by `key_fn` and `direction`.
pub(crate) fn sort_indices<T>(
    indices: &[usize],
    items: &[T],
    direction: DataTableSortDirection,
    key_fn: impl Fn(&T) -> DataTableSortValue,
) -> Vec<usize> {
    let mut keyed: Vec<(usize, DataTableSortValue)> = indices
        .iter()
        .copied()
        .map(|idx| {
            let key = key_fn(&items[idx]);
            (idx, key)
        })
        .collect();
    keyed.sort_by(|(_, a), (_, b)| compare_sort_values(a, b, direction));
    keyed.into_iter().map(|(idx, _)| idx).collect()
}

/// Computes the inclusive-start and exclusive-end slice bounds for the visible page.
pub(crate) fn page_bounds(total_rows: usize, page: usize, page_size: usize) -> (usize, usize) {
    let size = clamp_page_size(page_size);
    let total_pages = total_pages_for(total_rows, size);
    let current = clamp_page(page, total_pages);
    let start = (current - 1) * size;
    let end = (start + size).min(total_rows);
    (start, end)
}

/// Formats the leading range segment inside the footer live region (`"1–3 of 6"` or `"0"`).
pub(crate) fn format_range_text(
    filtered_len: usize,
    current_page: usize,
    page_size: usize,
) -> String {
    if filtered_len == 0 {
        "0".to_string()
    } else {
        let (start, end) = page_bounds(filtered_len, current_page, page_size);
        format!("{}\u{2013}{end} of {filtered_len}", start + 1)
    }
}

/// Formats the footer live-region summary matching upstream's exact punctuation.
#[cfg(test)]
pub(crate) fn format_status_text(
    filtered_len: usize,
    data_len: usize,
    current_page: usize,
    page_size: usize,
    is_filtered: bool,
) -> String {
    let range = format_range_text(filtered_len, current_page, page_size);
    let suffix = if is_filtered {
        format!(" \u{00b7} {data_len} total")
    } else {
        String::new()
    };
    format!("{range} records{suffix}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FilterPass {
    data_len: usize,
    /// `(source_index_in_filters, matching_count)` for each non-reserved custom filter.
    counts: Vec<(usize, usize)>,
    /// Custom filter ID whose matching indices were collected during this pass.
    cached_id: Option<String>,
    /// Matching row indices for `cached_id` (empty when `cached_id` is `None`).
    cached_indices: Vec<usize>,
}

fn evaluate_filter_pass<T: Clone + PartialEq + 'static>(
    data: &[T],
    filters: &[DataTableFilter<T>],
    active_filter: &str,
) -> FilterPass {
    let mut counts = Vec::with_capacity(filters.len());
    let mut cached_id = None;
    let mut cached_indices = Vec::new();
    for (idx, f) in filters.iter().enumerate() {
        if f.id == ALL_FILTER_ID {
            continue;
        }
        if cached_id.is_none() && active_filter != ALL_FILTER_ID && f.id == active_filter {
            let mut indices = Vec::new();
            for (row_idx, row) in data.iter().enumerate() {
                if f.predicate.call(row.clone()) {
                    indices.push(row_idx);
                }
            }
            counts.push((idx, indices.len()));
            cached_id = Some(f.id.clone());
            cached_indices = indices;
        } else {
            let count = data
                .iter()
                .filter(|row| f.predicate.call((*row).clone()))
                .count();
            counts.push((idx, count));
        }
    }
    FilterPass {
        data_len: data.len(),
        counts,
        cached_id,
        cached_indices,
    }
}

struct TableCache<T: Clone + PartialEq + 'static> {
    inputs_dirty: Arc<AtomicBool>,
    inputs_rc: dioxus::core::ReactiveContext,
    cols_dirty: Arc<AtomicBool>,
    cols_rc: dioxus::core::ReactiveContext,
    last_data: Option<ReadSignal<Vec<T>>>,
    last_filters: Option<ReadSignal<Vec<DataTableFilter<T>>>>,
    last_columns: Option<ReadSignal<Vec<DataTableColumn<T>>>>,
    pass: FilterPass,
    active_id: String,
    filtered_indices: Vec<usize>,
    cached_sort: Option<DataTableSort>,
    sorted_indices: Option<Vec<usize>>,
}

impl<T: Clone + PartialEq + 'static> TableCache<T> {
    fn new() -> Self {
        let scope = dioxus::core::current_scope_id();
        let inputs_dirty = Arc::new(AtomicBool::new(false));
        let inputs_flag = Arc::clone(&inputs_dirty);
        let inputs_rc = dioxus::core::ReactiveContext::new_with_callback(
            move || inputs_flag.store(true, AtomicOrdering::Relaxed),
            scope,
            std::panic::Location::caller(),
        );
        let cols_dirty = Arc::new(AtomicBool::new(false));
        let cols_flag = Arc::clone(&cols_dirty);
        let cols_rc = dioxus::core::ReactiveContext::new_with_callback(
            move || cols_flag.store(true, AtomicOrdering::Relaxed),
            scope,
            std::panic::Location::caller(),
        );
        Self {
            inputs_dirty,
            inputs_rc,
            cols_dirty,
            cols_rc,
            last_data: None,
            last_filters: None,
            last_columns: None,
            pass: FilterPass {
                data_len: 0,
                counts: Vec::new(),
                cached_id: None,
                cached_indices: Vec::new(),
            },
            active_id: String::new(),
            filtered_indices: Vec::new(),
            cached_sort: None,
            sorted_indices: None,
        }
    }

    fn sync(
        &mut self,
        data: ReadSignal<Vec<T>>,
        filters: ReadSignal<Vec<DataTableFilter<T>>>,
        columns: ReadSignal<Vec<DataTableColumn<T>>>,
        active_filter: &str,
        current_sort: Option<&DataTableSort>,
    ) {
        let inputs_dirty = self.inputs_dirty.swap(false, AtomicOrdering::Relaxed);
        let inputs_rebound =
            self.last_data != Some(data) || self.last_filters != Some(filters);
        let inputs_changed = inputs_dirty || inputs_rebound;
        let mut filtered_changed = false;

        if inputs_changed {
            self.last_data = Some(data);
            self.last_filters = Some(filters);
            self.inputs_rc.reset_and_run_in(|| {
                let _ = data.read();
                let _ = filters.read();
            });
            let data_vec = data.read();
            let filters_vec = filters.read();
            self.pass = evaluate_filter_pass(&data_vec, &filters_vec, active_filter);
            self.active_id.clear();
            self.active_id.push_str(active_filter);
            self.filtered_indices = if active_filter == ALL_FILTER_ID {
                (0..data_vec.len()).collect()
            } else if self.pass.cached_id.as_deref() == Some(active_filter) {
                self.pass.cached_indices.clone()
            } else {
                (0..data_vec.len()).collect()
            };
            filtered_changed = true;
        } else if self.active_id != active_filter {
            self.active_id.clear();
            self.active_id.push_str(active_filter);
            self.filtered_indices = if active_filter == ALL_FILTER_ID {
                (0..self.pass.data_len).collect()
            } else if self.pass.cached_id.as_deref() == Some(active_filter) {
                self.pass.cached_indices.clone()
            } else {
                let data_vec = data.read();
                let filters_vec = filters.read();
                match filters_vec
                    .iter()
                    .find(|f| f.id != ALL_FILTER_ID && f.id == active_filter)
                {
                    Some(f) => (0..data_vec.len())
                        .filter(|&idx| f.predicate.call(data_vec[idx].clone()))
                        .collect(),
                    None => (0..data_vec.len()).collect(),
                }
            };
            filtered_changed = true;
        }

        let cols_dirty = self.cols_dirty.swap(false, AtomicOrdering::Relaxed);
        let cols_rebound = self.last_columns != Some(columns);
        let cols_changed = cols_dirty || cols_rebound;
        if cols_changed {
            self.last_columns = Some(columns);
            self.cols_rc.reset_and_run_in(|| {
                let _ = columns.read();
            });
        }

        if filtered_changed || cols_changed || self.cached_sort.as_ref() != current_sort {
            self.cached_sort = current_sort.cloned();
            let cols_vec = columns.read();
            self.sorted_indices = current_sort
                .and_then(|s| {
                    cols_vec
                        .iter()
                        .find(|c| c.id == s.id)
                        .and_then(|c| c.sort_value.as_ref().map(|sv| (s.direction, *sv)))
                })
                .map(|(direction, key_cb)| {
                    let data_vec = data.read();
                    sort_indices(&self.filtered_indices, &data_vec, direction, |row| {
                        key_cb.call(row.clone())
                    })
                });
        }
    }

    fn display_indices(&self) -> &[usize] {
        self.sorted_indices
            .as_deref()
            .unwrap_or(&self.filtered_indices)
    }
}

/// Displays records with client-side filtering, sortable columns, and paginated rows.
#[component]
pub fn DataTable<T: Clone + PartialEq + 'static>(
    /// Row records to filter, sort, and paginate.
    data: ReadSignal<Vec<T>>,
    /// Column definitions controlling headings, sorting, and cell rendering.
    columns: ReadSignal<Vec<DataTableColumn<T>>>,
    /// Optional stable row ID extractor receiving `(row, source_index)`.
    #[props(default)]
    get_row_id: Option<Callback<(T, usize), String>>,
    /// Optional predicate filter pills shown above the table.
    #[props(default)]
    filters: ReadSignal<Vec<DataTableFilter<T>>>,
    /// Controlled active filter ID (`"all"` shows every row).
    #[props(default)]
    filter: ReadSignal<Option<String>>,
    /// Initial filter ID when uncontrolled.
    #[props(default = "all".to_string())]
    default_filter: String,
    /// Called when the user selects a filter or clears filters.
    #[props(default)]
    on_filter_change: Callback<String>,
    /// Controlled 1-indexed page number.
    #[props(default, into)]
    page: crate::Controlled<usize>,
    /// Initial 1-indexed page when uncontrolled.
    #[props(default = 1)]
    default_page: usize,
    /// Called when the active page changes or resets to `1` on filter change.
    #[props(default)]
    on_page_change: Callback<usize>,
    /// Maximum rows displayed per page. Values below `1` clamp to `1`.
    #[props(default = 10)]
    page_size: usize,
    /// Heading displayed inside the empty state when no records match.
    #[props(default = "No matching records".to_string())]
    empty_message: String,
    /// Visually hidden accessible table caption.
    #[props(default)]
    caption: Option<String>,
    /// Called when a row is clicked or activated with `Enter`/`Space` while focused.
    #[props(default)]
    on_row_click: Option<Callback<T>>,
    /// Optional visual composition preset passed to [`Table`].
    #[props(default)]
    appearance: Option<TableAppearance>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (active_filter_sig, set_raw_filter) =
        use_controlled(filter, default_filter, on_filter_change);
    let (raw_page_sig, set_raw_page) =
        crate::controlled::use_controlled_state(page, default_page, on_page_change);
    let mut sort_state = use_signal(|| None::<DataTableSort>);

    let set_page = use_callback(move |next: usize| {
        set_raw_page.call(next);
    });

    let set_filter = use_callback(move |next: String| {
        set_raw_filter.call(next);
        set_raw_page.call(1);
    });

    let mut table_cache = use_hook(|| CopyValue::new(TableCache::<T>::new()));

    let data_vec = data.read();
    let cols_vec = columns.read();
    let filters_vec = filters.read();
    let active_filter = active_filter_sig();
    let current_sort = sort_state();

    table_cache.write().sync(
        data,
        filters,
        columns,
        &active_filter,
        current_sort.as_ref(),
    );
    let cache = table_cache.read();
    let sorted_indices = cache.display_indices();

    let size = clamp_page_size(page_size);
    let total_pages = total_pages_for(sorted_indices.len(), size);
    let current_page = clamp_page(raw_page_sig(), total_pages);
    let (start, end) = page_bounds(sorted_indices.len(), current_page, size);
    let visible_indices = &sorted_indices[start..end];

    let data_len = data_vec.len();
    let filtered_len = sorted_indices.len();
    let col_count = cols_vec.len();
    let is_filtered = active_filter != ALL_FILTER_ID;

    let range_text = format_range_text(filtered_len, current_page, size);
    let total_suffix = is_filtered.then(|| format!(" \u{00b7} {data_len} total"));

    let root_base = attributes!(div {
        "data-slot": "data-table",
        "data-appearance": appearance.map(TableAppearance::as_str),
        "data-state": if filtered_len > 0 { "full" } else { "filtered-empty" },
    });

    rsx! {
        div { ..merge(vec![root_base, attributes]),
            if !cache.pass.counts.is_empty() {
                DataTableFilters { aria_label: "Filter records",
                    DataTableFilterButton {
                        pressed: active_filter == ALL_FILTER_ID,
                        onclick: move |_| set_filter.call(ALL_FILTER_ID.to_string()),
                        "All "
                        span { "{data_len}" }
                    }
                    for &(idx, count) in &cache.pass.counts {
                        {
                            let f = &filters_vec[idx];
                            let fid = f.id.clone();
                            let fid_click = f.id.clone();
                            let label = f.label.clone();
                            let label_node = f.label_node;
                            let is_pressed = active_filter == fid;
                            rsx! {
                                DataTableFilterButton {
                                    key: "{fid}",
                                    pressed: is_pressed,
                                    onclick: move |_| set_filter.call(fid_click.clone()),
                                    if let Some(render_label) = label_node {
                                        {render_label.call(())}
                                    } else {
                                        "{label}"
                                    }
                                    " "
                                    span { "{count}" }
                                }
                            }
                        }
                    }
                }
            }
            DataTableViewport {
                Table { appearance,
                    if let Some(cap) = caption.as_deref() {
                        caption { class: "v-sr", "{cap}" }
                    }
                    TableHeader {
                        TableRow {
                            for col in cols_vec.iter() {
                                {
                                    let col_id = col.id.clone();
                                    let col_id_click = col.id.clone();
                                    let header_text = col.header.clone();
                                    let header_node = col.header_node;
                                    let col_class = col.class.clone();
                                    let is_sortable = col.sort_value.is_some();
                                    let active_dir = current_sort
                                        .as_ref()
                                        .filter(|s| s.id == col_id)
                                        .map(|s| s.direction);
                                    let aria_sort = if let Some(dir) = active_dir {
                                        Some(dir.aria_sort())
                                    } else if is_sortable {
                                        Some("none")
                                    } else {
                                        None
                                    };
                                    let next_dir_label = if active_dir == Some(DataTableSortDirection::Asc) {
                                        "descending"
                                    } else {
                                        "ascending"
                                    };
                                    let accessible_name = if header_text.is_empty() {
                                        col_id.as_str()
                                    } else {
                                        header_text.as_str()
                                    };
                                    let sort_aria_label = format!("Sort {accessible_name} {next_dir_label}");
                                    let sort_icon = match active_dir {
                                        Some(DataTableSortDirection::Asc) => icons::CHEVRON_UP,
                                        Some(DataTableSortDirection::Desc) => icons::CHEVRON_DOWN,
                                        None => icons::ARROW_UP_DOWN,
                                    };
                                    let mut head_attrs = attributes!(th {
                                        aria_sort,
                                    });
                                    if let Some(class) = col_class.clone() {
                                        head_attrs.extend(attributes!(th { class }));
                                    }
                                    rsx! {
                                        TableHead {
                                            key: "{col_id}",
                                            numeric: col.numeric,
                                            attributes: head_attrs,
                                            if is_sortable {
                                                Button {
                                                    r#type: ButtonType::Button,
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::Sm,
                                                    onclick: move |_| {
                                                        let next = {
                                                            let cur = sort_state.peek();
                                                            next_sort_state(cur.as_ref(), &col_id_click)
                                                        };
                                                        sort_state.set(Some(next));
                                                    },
                                                    attributes: attributes!(button {
                                                        class: "v-data-table__sort",
                                                        "data-stable-hit": "",
                                                        aria_label: sort_aria_label,
                                                    }),
                                                    if let Some(render_header) = header_node {
                                                        {render_header.call(())}
                                                    } else {
                                                        "{header_text}"
                                                    }
                                                    Icon { icon: sort_icon, size: IconSize::Sm }
                                                }
                                            } else if let Some(render_header) = header_node {
                                                {render_header.call(())}
                                            } else {
                                                "{header_text}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    TableBody {
                        for &source_index in visible_indices {
                            {
                                let row_data = data_vec[source_index].clone();
                                let row_id = match get_row_id {
                                    Some(ref cb) => cb.call((row_data.clone(), source_index)),
                                    None => source_index.to_string(),
                                };
                                rsx! {
                                    DataTableRow {
                                        key: "{row_id}",
                                        row_id,
                                        row_data,
                                        columns,
                                        on_row_click,
                                    }
                                }
                            }
                        }
                        if filtered_len == 0 {
                            TableRow {
                                TableCell {
                                    attributes: attributes!(td { colspan: "{col_count}" }),
                                    DataTableEmpty {
                                        b { class: "v-state__word", "{empty_message}" }
                                        span { class: "v-state__why",
                                            if data_len > 0 {
                                                "Try another filter to see more records."
                                            } else {
                                                "Add a record to begin this collection."
                                            }
                                        }
                                        if is_filtered {
                                            Button {
                                                variant: ButtonVariant::Secondary,
                                                size: ButtonSize::Sm,
                                                onclick: move |_| set_filter.call(ALL_FILTER_ID.to_string()),
                                                "Clear filters"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div {
                span { class: "v-meta", role: "status",
                    "{range_text}"
                    " "
                    "records"
                    if let Some(suffix) = total_suffix {
                        "{suffix}"
                    }
                }
                if total_pages > 1 {
                    DataTablePagination {
                        page: current_page,
                        total_pages: Some(total_pages),
                        on_page_change: set_page,
                    }
                }
            }
        }
    }
}

#[component]
fn DataTableRow<T: Clone + PartialEq + 'static>(
    row_id: ReadSignal<String>,
    row_data: ReadSignal<T>,
    columns: ReadSignal<Vec<DataTableColumn<T>>>,
    on_row_click: Option<Callback<T>>,
) -> Element {
    let click_cb = use_callback(move |event: MouseEvent| {
        let Some(cb) = on_row_click else {
            return;
        };
        if !event.default_action_enabled() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        if is_interactive_row_event(&event) {
            return;
        }
        cb.call(row_data.peek().clone());
    });

    let keydown_cb = use_callback(move |event: KeyboardEvent| {
        let Some(cb) = on_row_click else {
            return;
        };
        if !event.default_action_enabled() {
            return;
        }
        let is_activate =
            matches!(event.key(), Key::Enter) || event.key() == Key::Character(" ".to_string());
        if !is_activate {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        if !is_row_self_key_event(&event, &row_id.peek()) {
            return;
        }
        event.prevent_default();
        cb.call(row_data.peek().clone());
    });

    let row_id_val = row_id();
    let row_data_val = row_data();
    let cols_vec = columns.read();
    let row_attrs = attributes!(tr {
        "data-row-id": row_id_val,
        tabindex: on_row_click.map(|_| "0"),
    });

    rsx! {
        TableRow {
            onclick: on_row_click.is_some().then_some(click_cb),
            onkeydown: on_row_click.is_some().then_some(keydown_cb),
            attributes: row_attrs,
            for col in cols_vec.iter() {
                {
                    let col_id = col.id.clone();
                    let mut cell_attrs = Vec::new();
                    if let Some(class) = col.class.clone() {
                        cell_attrs.extend(attributes!(td { class }));
                    }
                    let cell_content = col.cell.call(row_data_val.clone());
                    rsx! {
                        TableCell {
                            key: "{col_id}",
                            numeric: col.numeric,
                            attributes: cell_attrs,
                            {cell_content}
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn is_interactive_row_event(event: &MouseEvent) -> bool {
    let data = event.data();
    let Some(native) = data.downcast::<web_sys::MouseEvent>() else {
        return false;
    };
    if native.default_prevented() {
        return true;
    }
    native
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|el| el.closest(INTERACTIVE_ROW_TARGET).ok().flatten().is_some())
}

#[cfg(target_arch = "wasm32")]
fn is_row_self_key_event(event: &KeyboardEvent, row_id: &str) -> bool {
    let data = event.data();
    let Some(native) = data.downcast::<web_sys::KeyboardEvent>() else {
        return false;
    };
    if native.default_prevented() {
        return false;
    }
    native
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|el| {
            el.tag_name().eq_ignore_ascii_case("tr")
                && el.get_attribute("data-row-id").as_deref() == Some(row_id)
        })
}

/// Scrollable viewport around a [`DataTable`]'s inner [`Table`].
#[component]
pub fn DataTableViewport(
    /// Called after the viewport updates `data-scrollable` on scroll.
    #[props(default)]
    onscroll: Option<EventHandler<Event<ScrollData>>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        "data-part": "viewport",
    });
    rsx! {
        TableContainer {
            onscroll,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Filter pill bar with a travelling active indicator driven by `use_flow_group`.
#[component]
pub fn DataTableFilters(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = use_flow_group(FlowOptions::default());
    let base = attributes!(div {
        class: "v-tabs -pills",
        "data-slot": "data-table-filters",
        "data-part": "filters",
        "data-filters": "",
        role: "group",
        onmounted: move |event| flow.call(event),
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Toggle pill button rendered inside [`DataTableFilters`].
#[component]
pub fn DataTableFilterButton(
    /// Marks the filter as active with accent emphasis, `aria-pressed`, and `data-state="on"`.
    #[props(default)]
    pressed: Option<bool>,
    /// Disables the filter button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called when the filter button is clicked while enabled.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let is_pressed = pressed.unwrap_or(false);
    let base = attributes!(button {
        class: "v-tab",
        "data-slot": "data-table-filter-button",
        "data-stable-hit": "",
        aria_pressed: pressed.map(|p| if p { "true" } else { "false" }),
        "data-state": if is_pressed { "on" } else { "off" },
    });
    rsx! {
        Button {
            r#type: ButtonType::Button,
            variant: if is_pressed {
                ButtonVariant::Accent
            } else {
                ButtonVariant::Ghost
            },
            size: ButtonSize::Sm,
            disabled,
            onclick,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Pagination bar slot used beneath a [`DataTable`].
#[component]
pub fn DataTablePagination(
    /// Controlled current page (1-indexed).
    #[props(default, into)]
    page: crate::Controlled<usize>,
    /// Initial page when uncontrolled (1-indexed).
    #[props(default = 1)]
    default_page: usize,
    /// Total number of pages. Values below `1` clamp to `1`.
    #[props(default)]
    total_pages: ReadSignal<Option<usize>>,
    /// Called with the clamped 1-indexed page when navigation changes it.
    #[props(default)]
    on_page_change: Callback<usize>,
    /// Presentation of the pagination bar's center controls.
    #[props(default)]
    appearance: PaginationAppearance,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    /// Custom pagination parts. Omit to render the built-in navigation bar.
    children: Option<Element>,
) -> Element {
    let base = attributes!(nav {
        "data-part": "pagination",
    });
    rsx! {
        Pagination {
            page,
            default_page,
            total_pages,
            on_page_change,
            appearance,
            attributes: merge(vec![base, attributes]),
            children,
        }
    }
}

/// Empty-state container rendered when no records match the active filter or dataset is empty.
#[component]
pub fn DataTableEmpty(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-state -filtered",
        "data-slot": "data-table-empty",
        "data-part": "empty",
        role: "status",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_cycle_toggles_asc_desc_and_resets_for_new_column() {
        let first = next_sort_state(None, "words");
        assert_eq!(
            first,
            DataTableSort {
                id: "words".to_string(),
                direction: DataTableSortDirection::Asc,
            }
        );
        let second = next_sort_state(Some(&first), "words");
        assert_eq!(
            second,
            DataTableSort {
                id: "words".to_string(),
                direction: DataTableSortDirection::Desc,
            }
        );
        let third = next_sort_state(Some(&second), "words");
        assert_eq!(third.direction, DataTableSortDirection::Asc);
        let other = next_sort_state(Some(&first), "name");
        assert_eq!(
            other,
            DataTableSort {
                id: "name".to_string(),
                direction: DataTableSortDirection::Asc,
            }
        );
    }

    #[test]
    fn mixed_sort_keys_have_a_transitive_order_in_both_directions() {
        use DataTableSortDirection::{Asc, Desc};
        use DataTableSortValue::{Number, Text};

        let keys = [
            Number(-10.0),
            Number(-0.0),
            Number(0.0),
            Number(2.0),
            Number(10.0),
            Text("15".into()),
            Text("2".into()),
            Text("alpha".into()),
            Text("Alpha".into()),
            Number(f64::NAN),
            Number(f64::INFINITY),
            Number(f64::NEG_INFINITY),
        ];
        for direction in [Asc, Desc] {
            let cmp = |a, b| compare_sort_values(a, b, direction);
            for a in &keys {
                assert_eq!(cmp(a, a), Ordering::Equal);
                for b in &keys {
                    let ab = cmp(a, b);
                    assert_eq!(ab, cmp(b, a).reverse());
                    for c in &keys {
                        let bc = cmp(b, c);
                        if ab.is_le() && bc.is_le() {
                            assert_eq!(cmp(a, c), ab.then(bc), "{direction:?} {a:?} {b:?} {c:?}");
                        }
                    }
                }
            }
            for a in &keys[9..] {
                for b in &keys[9..] {
                    assert_eq!(cmp(a, b), Ordering::Equal);
                }
            }
            let sorted = sort_indices(
                &[9, 3, 5, 11, 4, 2, 7, 0, 10, 6, 1, 8],
                &keys,
                direction,
                Clone::clone,
            );
            let expected = match direction {
                Asc => [0, 2, 1, 3, 4, 5, 6, 7, 8, 9, 11, 10],
                Desc => [8, 7, 6, 5, 4, 3, 2, 1, 0, 9, 11, 10],
            };
            assert_eq!(sorted, expected);
        }
    }

    #[test]
    fn compare_sort_values_orders_numbers_and_text() {
        assert_eq!(
            compare_sort_values(
                &DataTableSortValue::Number(2.0),
                &DataTableSortValue::Number(10.0),
                DataTableSortDirection::Asc,
            ),
            Ordering::Less
        );
        assert_eq!(
            compare_sort_values(
                &DataTableSortValue::Text("alpha".into()),
                &DataTableSortValue::Text("Beta".into()),
                DataTableSortDirection::Asc,
            ),
            Ordering::Less
        );
        assert_eq!(
            compare_sort_values(
                &DataTableSortValue::Text("note".into()),
                &DataTableSortValue::Text("Note".into()),
                DataTableSortDirection::Asc,
            ),
            Ordering::Less
        );
        let rows = vec![("b", 30.0), ("a", 5.0), ("c", 12.0)];
        assert_eq!(
            sort_indices(&[0, 1, 2], &rows, DataTableSortDirection::Asc, |r| {
                DataTableSortValue::Number(r.1)
            }),
            vec![1, 2, 0]
        );
        assert_eq!(
            sort_indices(&[0, 1, 2], &rows, DataTableSortDirection::Desc, |r| {
                DataTableSortValue::Number(r.1)
            }),
            vec![0, 2, 1]
        );
    }

    #[test]
    fn pagination_math_clamps_bounds_and_formats_status() {
        assert_eq!(clamp_page_size(0), 1);
        assert_eq!(total_pages_for(0, 3), 1);
        assert_eq!(total_pages_for(7, 3), 3);
        assert_eq!(clamp_page(0, 3), 1);
        assert_eq!(clamp_page(9, 3), 3);
        assert_eq!(page_bounds(7, 3, 3), (6, 7));
        assert_eq!(
            format_status_text(6, 6, 1, 3, false),
            "1\u{2013}3 of 6 records"
        );
        assert_eq!(
            format_status_text(3, 6, 1, 3, true),
            "1\u{2013}3 of 3 records \u{00b7} 6 total"
        );
        assert_eq!(
            format_status_text(0, 6, 1, 3, true),
            "0 records \u{00b7} 6 total"
        );
        assert_eq!(format_status_text(0, 0, 1, 3, false), "0 records");
    }
}
