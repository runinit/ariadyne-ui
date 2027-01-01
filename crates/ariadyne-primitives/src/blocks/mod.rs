//! Reusable, domain-agnostic workflow preset blocks built strictly on the `primitives` tier.
//!
//! Every block compiles under `--no-default-features --features primitives` without requiring
//! `overlays`, `charts`, or `webgl`. Callers compose optional menus, selects, date pickers, and
//! `ChartRole` charts through slots and callbacks.

pub mod dashboard;
pub mod form_wizard;
pub mod login;
pub mod order;
pub mod resources;
pub mod saved_view_picker;
pub mod virtual_table;

pub use dashboard::{
    DashboardLegendItem, DashboardShell, DashboardToolbar, IntervalMetric, MetricCard,
    MetricsViewMode, SwitchableMetricsPanel, build_interval_series,
};
pub use form_wizard::{
    FormErrorSummary, FormFieldError, FormWizardShell, ReviewRow, ReviewSummaryList, StepIndicator,
    WizardStep, field_error_for, wizard_step_progress,
};
pub use login::{
    DEFAULT_ERROR_SUMMARY_ID, DEFAULT_IDENTIFIER_FIELD_ID, DEFAULT_PASSWORD_FIELD_ID,
    LoginAuthState, LoginBlock, LoginCredentials, LoginValidation, PasswordField,
    validate_login_credentials,
};
pub use order::{
    DraftMoneyInput, MoneyCents, MoneyParseError, OrderLayoutShell, OrderReviewCard, OrderTotals,
    OrderTotalsCard, QuantityParseError, SubmitAttempt, SubmitGuard, SubmitOutcome,
    compute_bps_tax, compute_order_totals, format_money_cents, parse_money_cents,
    parse_quantity_in_range,
};
pub use resources::{CapacityInspector, RecordSummary, RecordsWorkspace};
pub use saved_view_picker::SavedViewPicker;
pub use virtual_table::{
    BasisPoints, DEFAULT_COMPACT_ROW_HEIGHT_PX, DEFAULT_OVERSCAN_ROWS,
    DEFAULT_STANDARD_ROW_HEIGHT_PX, DEFAULT_VIEWPORT_HEIGHT_PX, QuoteDirection, QuoteTick,
    VirtualListViewport, VirtualTableCell, VirtualTableHeaderCell, VirtualTableRow,
    VirtualTableShell, VirtualWindow, WatchlistInstrument, apply_watchlist_tick,
    compute_virtual_window, density_row_height_px, generate_batch_ticks,
    generate_watchlist_instruments, next_virtual_index, scroll_top_for_row, use_stream_interval,
};

/// Moves keyboard focus to the element matching `id` in browser builds.
pub(crate) fn focus_element_by_id(id: &str, prevent_scroll: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(id))
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
        {
            if prevent_scroll {
                let opts = web_sys::FocusOptions::new();
                opts.set_prevent_scroll(true);
                let _ = el.focus_with_options(&opts);
            } else {
                let _ = el.focus();
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, prevent_scroll);
    }
}
