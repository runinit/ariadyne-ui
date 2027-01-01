//! Combined catalog metadata: generated upstream entries from `docs/inventory.json`
//! plus original ARIADYNE components and reusable `ariadyne_ui::blocks`.

use std::sync::LazyLock;

/// Lifecycle status of a catalog entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ComponentStatus {
    /// Available and verified with a live documentation guide.
    Done,
    /// Work in progress.
    #[allow(dead_code)]
    Wip,
    /// Scheduled in an upcoming phase.
    #[allow(dead_code)]
    Todo,
    /// Intentionally not ported.
    #[allow(dead_code)]
    Dropped,
}

/// Origin of a documented component or block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntryOrigin {
    /// Ported from the pinned Cojeev baseline (`docs/inventory.json`).
    Ported,
    /// Original ARIADYNE component or reusable block built natively in Rust/Dioxus.
    Ariadyne,
}

/// Static catalog record emitted by `build.rs` or declared in [`ARIADYNE_EXTENSIONS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InventoryEntry {
    /// URL slug, e.g. `"button"`, `"meter"`, or `"records-workspace"`.
    pub(crate) name: &'static str,
    /// Documentation category shown in the sidebar and catalog.
    pub(crate) category: &'static str,
    /// Whether the entry came from the Cojeev baseline or ARIADYNE's native expansion.
    pub(crate) origin: EntryOrigin,
    /// Rust import module path (`"ariadyne_ui::ui"` or `"ariadyne_ui::blocks"`).
    pub(crate) module_path: &'static str,
    /// Primary source path displayed on the component's Rust API panel.
    pub(crate) source_file: &'static str,
    /// Port phase (`1..=7` for ported entries, `0` for native ARIADYNE additions).
    pub(crate) phase: u8,
    /// Dependency wave inside the phase.
    pub(crate) wave: u8,
    /// Current availability status.
    pub(crate) status: ComponentStatus,
    /// Exported symbol names shown in search and API summaries.
    pub(crate) exports: &'static [&'static str],
    /// Direct component dependencies.
    pub(crate) deps: &'static [&'static str],
    /// Matching `dioxus-primitives` module, if any.
    pub(crate) primitive: Option<&'static str>,
}

include!(concat!(env!("OUT_DIR"), "/inventory_gen.rs"));

/// Original ARIADYNE components and reusable workflow blocks kept separate from
/// the generated Cojeev parity file `docs/inventory.json`.
pub(crate) const ARIADYNE_EXTENSIONS: &[InventoryEntry] = &[
    InventoryEntry {
        name: "activity-calendar",
        category: "Data display",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/activity_calendar.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["ActivityCalendar"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "annotated-text",
        category: "Typography",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/annotated_text.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["AnnotatedText", "AnnotatedTextVariant"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "applied-filters",
        category: "Forms",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/applied_filters.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["AppliedFilters", "AppliedFilter"],
        deps: &["button"],
        primitive: None,
    },
    InventoryEntry {
        name: "border-beam",
        category: "Effects",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/border_beam.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["BorderBeam"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "capacity-inspector",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/resources.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["CapacityInspector", "ReviewRow"],
        deps: &["card", "meter"],
        primitive: None,
    },
    InventoryEntry {
        name: "change-indicator",
        category: "Typography",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/typography.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["ChangeIndicator", "ChangeDirection"],
        deps: &["typography"],
        primitive: None,
    },
    InventoryEntry {
        name: "circuit-board",
        category: "Data display",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/circuit_board.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["CircuitBoard"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "code-comparison",
        category: "Tools",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/code_comparison.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["CodeComparison"],
        deps: &["button"],
        primitive: None,
    },
    InventoryEntry {
        name: "color-contrast",
        category: "Tools",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/color_contrast.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["ColorContrast", "ColorContrastLevel"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "color-field",
        category: "Forms",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/color_field.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["ColorField"],
        deps: &["color-swatch", "input", "label"],
        primitive: None,
    },
    InventoryEntry {
        name: "color-swatch",
        category: "Forms",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/color_swatch.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["ColorSwatch"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "color-swatch-picker",
        category: "Forms",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/color_swatch_picker.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["ColorSwatchPicker", "SwatchOption"],
        deps: &["color-swatch", "radio-group"],
        primitive: Some("radio_group"),
    },
    InventoryEntry {
        name: "dashboard-block",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/dashboard.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &[
            "DashboardShell",
            "DashboardToolbar",
            "MetricCard",
            "SwitchableMetricsPanel",
            "MetricsViewMode",
            "IntervalMetric",
        ],
        deps: &["card", "input", "button"],
        primitive: None,
    },
    InventoryEntry {
        name: "form-wizard",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/form_wizard.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &[
            "FormWizardShell",
            "StepIndicator",
            "FormErrorSummary",
            "ReviewSummaryList",
            "WizardStep",
            "FormFieldError",
            "ReviewRow",
        ],
        deps: &["alert", "button", "progress"],
        primitive: None,
    },
    InventoryEntry {
        name: "login-block",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/login.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &[
            "LoginBlock",
            "PasswordField",
            "LoginAuthState",
            "LoginCredentials",
            "LoginValidation",
            "validate_login_credentials",
        ],
        deps: &["alert", "button", "card", "input", "label"],
        primitive: None,
    },
    InventoryEntry {
        name: "meter",
        category: "Feedback",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/meter.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["Meter"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "numeric-text",
        category: "Typography",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/typography.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["NumericText", "NumericAlign", "NumericTone"],
        deps: &["typography"],
        primitive: None,
    },
    InventoryEntry {
        name: "order-block",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/order.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &[
            "OrderLayoutShell",
            "OrderTotalsCard",
            "OrderReviewCard",
            "DraftMoneyInput",
            "MoneyCents",
            "OrderTotals",
            "SubmitGuard",
            "compute_order_totals",
        ],
        deps: &["button", "card", "input"],
        primitive: None,
    },
    InventoryEntry {
        name: "rating",
        category: "Forms",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/rating.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["Rating"],
        deps: &["radio-group"],
        primitive: Some("radio_group"),
    },
    InventoryEntry {
        name: "records-workspace",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/resources.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["RecordsWorkspace", "RecordSummary"],
        deps: &["button", "card", "search-highlight"],
        primitive: None,
    },
    InventoryEntry {
        name: "saved-view-picker",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/saved_view_picker.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["SavedViewPicker", "RecordSummary"],
        deps: &["label", "native-select"],
        primitive: None,
    },
    InventoryEntry {
        name: "search-highlight",
        category: "Typography",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::ui",
        source_file: "crates/ariadyne-primitives/src/ui/search_highlight.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &["SearchHighlight", "matches_search"],
        deps: &[],
        primitive: None,
    },
    InventoryEntry {
        name: "virtual-table",
        category: "Blocks",
        origin: EntryOrigin::Ariadyne,
        module_path: "ariadyne_ui::blocks",
        source_file: "crates/ariadyne-primitives/src/blocks/virtual_table.rs",
        phase: 0,
        wave: 0,
        status: ComponentStatus::Done,
        exports: &[
            "VirtualTableShell",
            "VirtualListViewport",
            "VirtualTableRow",
            "VirtualTableHeaderCell",
            "VirtualTableCell",
            "VirtualWindow",
            "compute_virtual_window",
        ],
        deps: &["numeric-text", "change-indicator"],
        primitive: None,
    },
];

static ALL_ENTRIES: LazyLock<Vec<&'static InventoryEntry>> = LazyLock::new(|| {
    let mut entries: Vec<&'static InventoryEntry> = PORTED_INVENTORY
        .iter()
        .chain(ARIADYNE_EXTENSIONS.iter())
        .collect();
    entries.sort_by_key(|entry| entry.name);
    entries
});

/// Category display order in the sidebar and catalog.
const CATEGORY_ORDER: &[&str] = &[
    "Foundations",
    "Blocks",
    "Actions",
    "Forms",
    "Navigation",
    "Feedback",
    "Charts",
    "Data display",
    "Layout",
    "Conversation",
    "Composition",
    "Typography",
    "Backgrounds",
    "3D",
    "Effects",
    "Visual effects",
    "Motion",
    "Creative",
    "Tools",
];

/// Every catalog entry (ported + native ARIADYNE), sorted alphabetically by slug.
pub(crate) fn all_entries() -> &'static [&'static InventoryEntry] {
    &ALL_ENTRIES
}

/// Number of ported baseline entries from `docs/inventory.json` (172).
#[cfg(test)]
pub(crate) fn ported_count() -> usize {
    PORTED_INVENTORY.len()
}

/// Number of original ARIADYNE components and reusable blocks.
pub(crate) fn extension_count() -> usize {
    ARIADYNE_EXTENSIONS.len()
}

/// Number of reusable `ariadyne_ui::blocks` entries.
pub(crate) fn block_count() -> usize {
    ARIADYNE_EXTENSIONS
        .iter()
        .filter(|entry| entry.category == "Blocks")
        .count()
}

/// Total number of catalog entries (ported + native ARIADYNE).
pub(crate) fn total_count() -> usize {
    all_entries().len()
}

/// Number of completed components ready for live docs.
pub(crate) fn done_count() -> usize {
    all_entries()
        .iter()
        .filter(|entry| entry.status == ComponentStatus::Done)
        .count()
}

/// Look up an entry by slug.
pub(crate) fn find_entry(name: &str) -> Option<&'static InventoryEntry> {
    all_entries()
        .binary_search_by_key(&name, |entry| entry.name)
        .ok()
        .map(|idx| all_entries()[idx])
}

/// Navigation group name for the sidebar and catalog.
pub(crate) fn group_name(entry: &InventoryEntry) -> &'static str {
    if matches!(entry.name, "icon" | "shape") {
        "Foundations"
    } else if entry.name.contains("chart") {
        "Charts"
    } else if entry.category == "Subtle backgrounds" {
        "Backgrounds"
    } else {
        entry.category
    }
}

/// Entries grouped by display category.
pub(crate) fn grouped_entries() -> Vec<(&'static str, Vec<&'static InventoryEntry>)> {
    let mut groups: Vec<(&'static str, Vec<&'static InventoryEntry>)> = Vec::new();
    for &entry in all_entries() {
        let group = group_name(entry);
        if let Some((_, list)) = groups.iter_mut().find(|(g, _)| *g == group) {
            list.push(entry);
        } else {
            groups.push((group, vec![entry]));
        }
    }
    for (_, list) in &mut groups {
        list.sort_by(
            |a, b| match (a.name == "bento-grid", b.name == "bento-grid") {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => display_title(a.name).cmp(&display_title(b.name)),
            },
        );
    }
    groups.sort_by_key(|(name, _)| {
        CATEGORY_ORDER
            .iter()
            .position(|known| known == name)
            .unwrap_or(999)
    });
    groups
}

/// Human-readable title for a component or block slug.
pub(crate) fn display_title(slug: &str) -> String {
    match slug {
        "input-otp" => "Input OTP".to_string(),
        "buy-me-coffee" => "Buy Me Coffee".to_string(),
        "living-link" => "Living Link".to_string(),
        "item-adornment" => "Item Adornment".to_string(),
        "kbd" => "Kbd".to_string(),
        "swapy" => "Swapy".to_string(),
        "dashboard-block" => "Dashboard Block".to_string(),
        "order-block" => "Order Block".to_string(),
        _ => slug
            .split('-')
            .filter(|part| !part.is_empty())
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => {
                        let mut out = first.to_uppercase().to_string();
                        out.push_str(chars.as_str());
                        out
                    }
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Short badge label for an entry's origin or port phase.
pub(crate) fn phase_label(entry: &InventoryEntry) -> String {
    match entry.origin {
        EntryOrigin::Ported => format!("Phase {}", entry.phase),
        EntryOrigin::Ariadyne if entry.category == "Blocks" => "Ariadyne Block".to_string(),
        EntryOrigin::Ariadyne => "Ariadyne".to_string(),
    }
}
