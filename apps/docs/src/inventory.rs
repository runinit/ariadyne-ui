//! Inventory metadata generated at build time from `docs/inventory.json`.

/// Lifecycle status of a component port in `docs/inventory.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ComponentStatus {
    /// Ported and parity-checked. Guide availability is tracked separately.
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

/// Static inventory record emitted by `build.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InventoryEntry {
    /// Upstream slug, e.g. `"button"` or `"multi-select"`.
    pub(crate) name: &'static str,
    /// Upstream documentation category.
    pub(crate) category: &'static str,
    /// Target port phase (`1..=7`).
    pub(crate) phase: u8,
    /// Dependency wave inside the phase.
    pub(crate) wave: u8,
    /// Current port status.
    pub(crate) status: ComponentStatus,
    /// Exported symbol names recorded in inventory.
    pub(crate) exports: &'static [&'static str],
    /// Direct component dependencies.
    pub(crate) deps: &'static [&'static str],
    /// Matching `dioxus-primitives` module, if any.
    pub(crate) primitive: Option<&'static str>,
}

include!(concat!(env!("OUT_DIR"), "/inventory_gen.rs"));

/// Upstream category display order matching `upstream/lib/docs-navigation.ts`.
const CATEGORY_ORDER: &[&str] = &[
    "Foundations",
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

/// Every inventory entry, sorted alphabetically by slug.
pub(crate) fn all_entries() -> &'static [InventoryEntry] {
    INVENTORY
}

/// Total number of catalog entries (172).
pub(crate) fn total_count() -> usize {
    INVENTORY.len()
}

/// Number of completed components ready for live docs.
pub(crate) fn done_count() -> usize {
    INVENTORY
        .iter()
        .filter(|entry| entry.status == ComponentStatus::Done)
        .count()
}

/// Look up an entry by slug.
pub(crate) fn find_entry(name: &str) -> Option<&'static InventoryEntry> {
    INVENTORY.iter().find(|entry| entry.name == name)
}

/// Navigation group name matching upstream grouping rules.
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

/// Entries grouped by display category, ordered like upstream.
pub(crate) fn grouped_entries() -> Vec<(&'static str, Vec<&'static InventoryEntry>)> {
    let mut groups: Vec<(&'static str, Vec<&'static InventoryEntry>)> = Vec::new();
    for entry in INVENTORY {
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

/// Human-readable title for a component slug.
pub(crate) fn display_title(slug: &str) -> String {
    match slug {
        "input-otp" => "Input OTP".to_string(),
        "buy-me-coffee" => "Buy Me Coffee".to_string(),
        "living-link" => "Living Link".to_string(),
        "item-adornment" => "Item Adornment".to_string(),
        "kbd" => "Kbd".to_string(),
        "swapy" => "Swapy".to_string(),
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

/// Short badge label for a port phase.
pub(crate) fn phase_label(phase: u8) -> String {
    format!("Phase {phase}")
}

/// Count of live components in a phase.
pub(crate) fn phase_counts(phase: u8) -> (usize, usize) {
    let mut done = 0;
    let mut total = 0;
    for entry in INVENTORY {
        if entry.phase == phase {
            total += 1;
            if entry.status == ComponentStatus::Done {
                done += 1;
            }
        }
    }
    (done, total)
}
