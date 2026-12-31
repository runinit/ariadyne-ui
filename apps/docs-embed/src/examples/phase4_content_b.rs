use super::EmbedConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        Meta, Title,
        icons::{
            ARROW_LEFT, ARROW_RIGHT, ARROW_UP_RIGHT, BOOKMARK, CHECK, ELLIPSIS, NOTEBOOK, POINTER,
        },
        *,
    },
};
use dioxus::prelude::*;

fn span_slot(slot: Slot) -> Element {
    rsx! { span { ..slot.attributes, {slot.children} } }
}

fn article_slot(slot: Slot) -> Element {
    rsx! { article { ..slot.attributes, {slot.children} } }
}

#[cfg(target_arch = "wasm32")]
struct RetryTimer(
    web_sys::Window,
    i32,
    #[allow(dead_code)] wasm_bindgen::closure::Closure<dyn FnMut()>,
);

#[cfg(target_arch = "wasm32")]
impl Drop for RetryTimer {
    fn drop(&mut self) {
        self.0.clear_timeout_with_handle(self.1);
    }
}

#[cfg(target_arch = "wasm32")]
fn schedule_retry(
    mut retry_state: Signal<RetryState>,
    mut announcement: Signal<String>,
) -> Option<RetryTimer> {
    use wasm_bindgen::{JsCast, closure::Closure};
    let window = web_sys::window()?;
    let callback = Closure::wrap(Box::new(move || {
        if let Ok(mut s) = retry_state.try_write() {
            *s = RetryState::Ready;
        }
        if let Ok(mut a) = announcement.try_write() {
            *a = "The local example supplied one reference.".to_string();
        }
    }) as Box<dyn FnMut()>);
    let handle = window
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            900,
        )
        .ok()?;
    Some(RetryTimer(window, handle, callback))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NoteRecord {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    status: &'static str,
    words: u32,
    updated: &'static str,
}

const TABLE_RECORDS: [NoteRecord; 6] = [
    NoteRecord {
        id: "01",
        name: "Morning notes",
        description: "A quiet start, before the day begins.",
        status: "Draft",
        words: 230,
        updated: "Today",
    },
    NoteRecord {
        id: "02",
        name: "Reading list",
        description: "Books and essays to return to.",
        status: "Ready",
        words: 125,
        updated: "Today",
    },
    NoteRecord {
        id: "03",
        name: "Project ideas",
        description: "Small possibilities, still taking shape.",
        status: "Draft",
        words: 450,
        updated: "Yesterday",
    },
    NoteRecord {
        id: "04",
        name: "Weekend plan",
        description: "A little room for something different.",
        status: "Ready",
        words: 80,
        updated: "Yesterday",
    },
    NoteRecord {
        id: "05",
        name: "Small discoveries",
        description: "Useful things noticed along the way.",
        status: "Ready",
        words: 312,
        updated: "Monday",
    },
    NoteRecord {
        id: "06",
        name: "A blank page",
        description: "Your next thought starts here.",
        status: "Draft",
        words: 0,
        updated: "Monday",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RetryState {
    Error,
    Loading,
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BranchStateKind {
    Loading,
    Empty,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ItemNote {
    title: &'static str,
    description: &'static str,
    kind: &'static str,
    count: &'static str,
    colour: &'static str,
}

const ITEM_NOTES: [ItemNote; 3] = [
    ItemNote {
        title: "Morning plan",
        description: "A little room for the work that matters.",
        kind: "Daily note",
        count: "3 intentions",
        colour: "pink",
    },
    ItemNote {
        title: "Small discoveries",
        description: "Details worth noticing, and ideas worth returning to.",
        kind: "Field notes",
        count: "8 observations",
        colour: "blue",
    },
    ItemNote {
        title: "Weekend ideas",
        description: "Good places, quiet walks and things to make.",
        kind: "Collection",
        count: "5 possibilities",
        colour: "olive",
    },
];

#[derive(Clone, Copy)]
struct MilestoneDef {
    title: &'static str,
    description: &'static str,
    details: Option<&'static str>,
    steps: &'static [&'static str],
}

const MILESTONE_DEFS: [MilestoneDef; 4] = [
    MilestoneDef {
        title: "Find the right question",
        description: "Gather the notes, constraints, and small details that give this work its shape.",
        details: Some("Three notes and one constraint shaped the brief."),
        steps: &[],
    },
    MilestoneDef {
        title: "Make a first version",
        description: "A working draft makes the open questions easier to see.",
        details: None,
        steps: &["Sketch the outline", "Write the draft", "Tidy the wording"],
    },
    MilestoneDef {
        title: "Invite a fresh perspective",
        description: "Make room for feedback while the work is still easy to change.",
        details: Some("Two people read it; one question changed the ending."),
        steps: &[],
    },
    MilestoneDef {
        title: "Bring it into the day",
        description: "Keep what is useful and carry the learning into the next piece of work.",
        details: None,
        steps: &[],
    },
];

#[component]
fn NoteCover(index: usize) -> Element {
    let colour = ITEM_NOTES[index].colour;
    rsx! {
        svg {
            class: "v-item-example__cover",
            view_box: "0 0 160 110",
            fill: "none",
            "aria-hidden": "true",
            rect { width: "160", height: "110", rx: "12", fill: "var(--v-{colour}-soft)" }
            if index == 0 {
                circle { cx: "47", cy: "39", r: "23", fill: "var(--v-pink)" }
                path { d: "M20 94Q65 28 143 70", stroke: "var(--v-text)", stroke_width: "2" }
                path { d: "M105 16L119 39L91 39Z", fill: "var(--v-yellow)" }
            } else if index == 1 {
                path {
                    d: "M30 72C-4 22 58-10 83 38C128-3 167 60 111 76C95 127 45 118 30 72Z",
                    fill: "var(--v-blue)",
                }
                path { d: "M14 95L143 25", stroke: "var(--v-text)", stroke_width: "2" }
                circle { cx: "118", cy: "85", r: "9", fill: "var(--v-yellow)" }
            } else {
                path {
                    d: "M17 94C27 42 100 13 143 18C130 66 69 108 17 94Z",
                    fill: "var(--v-olive)",
                }
                path { d: "M14 100Q72 67 142 18", stroke: "var(--v-text)", stroke_width: "2" }
                circle { cx: "36", cy: "23", r: "12", fill: "var(--v-yellow)" }
            }
        }
    }
}

#[component]
fn ItemDemo(
    variant: ItemVariant,
    appearance: ItemAppearance,
    radius: Option<ControlRadius>,
) -> Element {
    let mut selected = use_signal(|| "Morning plan".to_string());
    let mut kept = use_signal(Vec::<String>::new);
    let kept_list = kept();
    let active_selected = selected();

    rsx! {
        section {
            class: "v-item-example",
            "data-appearance": match appearance {
                ItemAppearance::Ledger => "ledger",
                ItemAppearance::Cover => "cover",
                ItemAppearance::Detail => "detail",
            },
            aria_label: "A small notebook collection",
            header {
                span { "FROM THE NOTEBOOK" }
                h3 { "Good things, kept together." }
                p { "Choose a note. Its selection stays with you when you change the layout." }
            }
            ItemGroup {
                class: "v-item-example__list",
                "data-morph": "none",
                "data-flow": "off",
                for (index, note) in ITEM_NOTES.iter().enumerate() {
                    {
                        let active = active_selected == note.title;
                        let is_kept = kept_list.iter().any(|n| n == note.title);
                        let row_variant = match variant {
                            ItemVariant::Selected => ItemVariant::Selected,
                            ItemVariant::Flat if !active => ItemVariant::Flat,
                            _ if active => ItemVariant::Selected,
                            _ => ItemVariant::Default,
                        };
                        let idx_label = format!("{:02}", index + 1);
                        let title_select = note.title;
                        let title_keep = note.title;
                        let body = rsx! {
                            span { class: "v-item-example__index", aria_hidden: "true", "{idx_label}" }
                            if appearance == ItemAppearance::Cover {
                                NoteCover { index }
                            }
                            ItemContent { r#as: span_slot,
                                span { class: "v-item-example__kind", "{note.kind}" }
                                ItemTitle { r#as: span_slot, "{note.title}" }
                                ItemDescription { r#as: span_slot, "{note.description}" }
                                span { class: "v-item-example__count", "{note.count}" }
                            }
                        };
                        if appearance == ItemAppearance::Detail {
                            rsx! {
                                Item {
                                    key: "{note.title}",
                                    r#as: article_slot,
                                    appearance,
                                    radius,
                                    variant: row_variant,
                                    div { class: "v-item-example__detail-content", {body} }
                                    div { class: "v-item-example__actions",
                                        Button {
                                            variant: if active { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                            aria_label: "Select {note.title}",
                                            aria_pressed: if active { "true" } else { "false" },
                                            onclick: move |_| selected.set(title_select.to_string()),
                                            Icon { icon: if active { CHECK } else { ARROW_RIGHT } }
                                            if active { "Selected" } else { "Select note" }
                                        }
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            aria_label: "Keep {note.title}",
                                            aria_pressed: if is_kept { "true" } else { "false" },
                                            onclick: move |_| {
                                                let mut next = kept.write();
                                                if let Some(pos) = next.iter().position(|n| n == title_keep) {
                                                    next.remove(pos);
                                                } else {
                                                    next.push(title_keep.to_string());
                                                }
                                            },
                                            Icon { icon: if is_kept { CHECK } else { BOOKMARK } }
                                            if is_kept { "Kept" } else { "Keep" }
                                        }
                                    }
                                }
                            }
                        } else {
                            rsx! {
                                Item {
                                    key: "{note.title}",
                                    appearance,
                                    radius,
                                    variant: row_variant,
                                    aria_label: "Select {note.title}",
                                    aria_pressed: if active { "true" } else { "false" },
                                    onclick: move |_| selected.set(title_select.to_string()),
                                    {body}
                                    ItemTrailing {
                                        class: "v-item-example__mark",
                                        "data-morph": "none",
                                        aria_hidden: "true",
                                        Icon { icon: if active { CHECK } else { ARROW_RIGHT } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { role: "status",
                "Selected: {active_selected}"
                if !kept_list.is_empty() {
                    " · {kept_list.len()} kept locally"
                }
            }
            details { class: "v-item-example__legacy",
                summary { "Original row and grouped treatments" }
                ItemGroup { variant: ItemGroupVariant::Grouped, "data-morph": "none",
                    Item {
                        variant: ItemVariant::Flat,
                        onclick: move |_| selected.set("Morning plan".to_string()),
                        ItemContent { r#as: span_slot,
                            ItemTitle { r#as: span_slot, "A flat row" }
                            ItemDescription { r#as: span_slot,
                                "The original compact treatment stays available."
                            }
                        }
                    }
                    Item {
                        variant: ItemVariant::Selected,
                        onclick: move |_| selected.set("Small discoveries".to_string()),
                        ItemContent { r#as: span_slot,
                            ItemTitle { r#as: span_slot, "A selected row" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TableDemo(appearance: TableAppearance) -> Element {
    let mut selected = use_signal(String::new);
    let mut pinned = use_signal(Vec::<String>::new);
    let mut page = use_signal(|| 1usize);
    let mut filter = use_signal(|| "all".to_string());
    let mut comparison_page = use_signal(|| 0usize);

    let selected_name = selected();
    let pinned_snapshot = pinned();
    let cmp_page = comparison_page();
    let cmp_start = cmp_page * 3;
    let compared = &TABLE_RECORDS[cmp_start..cmp_start + 3];

    let mut columns = vec![
        DataTableColumn::new(
            "name",
            "Note",
            Callback::new(move |row: NoteRecord| {
                rsx! {
                    div { class: "v-table__record",
                        span { class: "v-table__record-number", "{row.id}" }
                        span {
                            b { "{row.name}" }
                            if appearance == TableAppearance::Rich {
                                small { "{row.description}" }
                            }
                        }
                    }
                }
            }),
        )
        .sort_value(Callback::new(|row: NoteRecord| {
            DataTableSortValue::Text(row.name.to_string())
        })),
        DataTableColumn::new(
            "status",
            "Status",
            Callback::new(move |row: NoteRecord| {
                let ready = if row.status == "Ready" {
                    "true"
                } else {
                    "false"
                };
                rsx! {
                    span { class: "v-table__status", "data-ready": ready, "{row.status}" }
                    if appearance == TableAppearance::Rich {
                        small { class: "v-table__updated", "{row.updated}" }
                    }
                }
            }),
        )
        .sort_value(Callback::new(|row: NoteRecord| {
            DataTableSortValue::Text(row.status.to_string())
        })),
        DataTableColumn::new(
            "words",
            "Words",
            Callback::new(|row: NoteRecord| rsx! { "{row.words}" }),
        )
        .numeric(true)
        .sort_value(Callback::new(|row: NoteRecord| {
            DataTableSortValue::Number(f64::from(row.words))
        })),
    ];

    if appearance == TableAppearance::Rich {
        let pinned_for_cell = pinned_snapshot.clone();
        columns.push(DataTableColumn::new(
            "actions",
            "Actions",
            Callback::new(move |row: NoteRecord| {
                let is_pinned = pinned_for_cell.iter().any(|id| id == row.id);
                let pin_label = if is_pinned {
                    format!("Unpin {}", row.name)
                } else {
                    format!("Pin {}", row.name)
                };
                rsx! {
                    div { class: "v-table__actions",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            "data-stable-hit": "",
                            aria_label: "Open {row.name}",
                            onclick: move |_| selected.set(row.name.to_string()),
                            "Open"
                            Icon { icon: ARROW_UP_RIGHT, size: IconSize::Sm }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            "data-stable-hit": "",
                            aria_label: "{pin_label}",
                            aria_pressed: if is_pinned { "true" } else { "false" },
                            onclick: move |_| {
                                let mut next = pinned.write();
                                if let Some(pos) = next.iter().position(|id| id == row.id) {
                                    next.remove(pos);
                                } else {
                                    next.push(row.id.to_string());
                                }
                            },
                            Icon { icon: BOOKMARK, size: IconSize::Sm }
                        }
                    }
                }
            }),
        ));
    }

    let filters = vec![
        DataTableFilter::new(
            "ready",
            "Ready",
            Callback::new(|row: NoteRecord| row.status == "Ready"),
        ),
        DataTableFilter::new(
            "draft",
            "Draft",
            Callback::new(|row: NoteRecord| row.status == "Draft"),
        ),
    ];

    rsx! {
        section { class: "v-table-demo", aria_label: "Notebook records",
            header { class: "v-table-demo__heading",
                span { class: "v-table-demo__emblem", aria_hidden: "true",
                    Icon { icon: NOTEBOOK }
                }
                div {
                    small { "FIELD NOTEBOOK / 06 RECORDS" }
                    h3 {
                        if appearance == TableAppearance::Comparison {
                            "Look a little closer"
                        } else {
                            "A collection of small things"
                        }
                    }
                }
                span { class: "v-table-demo__count", "{pinned_snapshot.len()} pinned" }
            }
            p { class: "v-table-demo__cue",
                if appearance == TableAppearance::Comparison {
                    "Compare three records side by side. Open one to inspect it."
                } else if appearance == TableAppearance::Rich {
                    "A little context for each record. Open it or pin it for later."
                } else {
                    "A compact register. Sort a column, filter the collection or select a row."
                }
            }
            div { hidden: appearance == TableAppearance::Comparison,
                DataTable {
                    appearance: Some(if appearance == TableAppearance::Rich {
                        TableAppearance::Rich
                    } else {
                        TableAppearance::Ledger
                    }),
                    data: TABLE_RECORDS.to_vec(),
                    get_row_id: Callback::new(|(row, _): (NoteRecord, usize)| row.id.to_string()),
                    columns,
                    filters,
                    page_size: 3,
                    page,
                    on_page_change: move |next| page.set(next),
                    filter: Some(filter()),
                    on_filter_change: move |next: String| {
                        filter.set(next);
                        page.set(1);
                    },
                    on_row_click: Callback::new(move |row: NoteRecord| {
                        selected.set(row.name.to_string());
                    }),
                    caption: Some("Notebook records — sort, filter or select a note".to_string()),
                }
            }
            if appearance == TableAppearance::Comparison {
                div { class: "v-table-demo__comparison",
                    TableContainer { aria_label: "Compare notebook records",
                        Table { appearance: TableAppearance::Comparison,
                            TableCaption {
                                "Three records, side by side. Word counts include empty notes."
                            }
                            TableHeader {
                                TableRow {
                                    TableHead { scope: "col", "Record" }
                                    for row in compared {
                                        TableHead { key: "{row.id}", scope: "col",
                                            span { class: "v-table__record-number", "{row.id}" }
                                            b { "{row.name}" }
                                        }
                                    }
                                }
                            }
                            TableBody {
                                TableRow {
                                    TableHead { scope: "row", "Purpose" }
                                    for row in compared {
                                        TableCell { key: "{row.id}", "{row.description}" }
                                    }
                                }
                                TableRow {
                                    TableHead { scope: "row", "Status" }
                                    for row in compared {
                                        TableCell { key: "{row.id}",
                                            span {
                                                class: "v-table__status",
                                                "data-ready": if row.status == "Ready" { "true" } else { "false" },
                                                "{row.status}"
                                            }
                                        }
                                    }
                                }
                                TableRow {
                                    TableHead { scope: "row", "Words" }
                                    for row in compared {
                                        TableCell { key: "{row.id}", numeric: true, "{row.words}" }
                                    }
                                }
                                TableRow {
                                    TableHead { scope: "row", "Updated" }
                                    for row in compared {
                                        TableCell { key: "{row.id}", "{row.updated}" }
                                    }
                                }
                                TableRow {
                                    TableHead { scope: "row", "Inspect" }
                                    for row in compared {
                                        TableCell { key: "{row.id}",
                                            Button {
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                "data-stable-hit": "",
                                                aria_label: "Open {row.name}",
                                                onclick: move |_| selected.set(row.name.to_string()),
                                                "Open"
                                                Icon { icon: ARROW_UP_RIGHT, size: IconSize::Sm }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "v-table-demo__compare-nav",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            "data-stable-hit": "",
                            disabled: cmp_page == 0,
                            onclick: move |_| comparison_page.set(0),
                            Icon { icon: ARROW_LEFT, size: IconSize::Sm }
                            "First three"
                        }
                        span { "Records {cmp_start + 1}\u{2013}{cmp_start + 3} of 6" }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            "data-stable-hit": "",
                            disabled: cmp_page == 1,
                            onclick: move |_| comparison_page.set(1),
                            "Next three"
                            Icon { icon: ARROW_RIGHT, size: IconSize::Sm }
                        }
                    }
                }
            }
            div { class: "v-table-demo__receipt", role: "status", aria_label: "Table feedback",
                Icon {
                    icon: if selected_name.is_empty() { POINTER } else { NOTEBOOK },
                    size: IconSize::Sm,
                }
                span {
                    if !selected_name.is_empty() {
                        b { "{selected_name}" }
                        small { "Local demonstration · record opened" }
                    } else {
                        "Select a record to inspect it here."
                    }
                }
            }
        }
    }
}

#[component]
fn TreeLedgerCard(
    compact: bool,
    kicker: &'static str,
    title: &'static str,
    description: &'static str,
    status: String,
    children: Element,
) -> Element {
    rsx! {
        section {
            class: "v-tree-example",
            "data-compact": compact.then_some("true"),
            if !compact {
                header {
                    span { "{kicker}" }
                    h3 { "{title}" }
                    p { "{description}" }
                }
            }
            div { class: "v-tree-example__card", {children} }
            p { class: "v-tree-example__status", role: "status", "{status}" }
        }
    }
}

#[component]
fn ProjectTreeLedger(compact: bool) -> Element {
    let mut expanded = use_signal(|| {
        vec![
            "field-notes".to_string(),
            "drafts".to_string(),
            "references".to_string(),
        ]
    });
    let mut selected = use_signal(|| Some("branch-ledger".to_string()));
    let mut announcement =
        use_signal(|| "Branch state is supplied by this local example.".to_string());

    let nodes = vec![
        TreeNode {
            children: Some(vec![
                TreeNode {
                    children: Some(vec![
                        TreeNode::file("morning", "morning-walk.md"),
                        TreeNode {
                            trailing: Some(rsx! {
                                IconButton {
                                    size: IconButtonSize::Sm,
                                    aria_label: "More actions for the branch ledger note",
                                    onclick: move |_| {
                                        announcement.set(
                                            "The note action stayed separate from selection."
                                                .to_string(),
                                        );
                                    },
                                    Icon { icon: ELLIPSIS, size: IconSize::Sm, feedback: false }
                                }
                            }),
                            ..TreeNode::file(
                                "branch-ledger",
                                "the-branch-ledger-keeps-its-full-accessible-name.md",
                            )
                        },
                        TreeNode::file("evening", "evening-light.md"),
                    ]),
                    ..TreeNode::folder("drafts", "drafts")
                },
                TreeNode {
                    children: Some(vec![
                        TreeNode::file("chapter-one", "01-small-beginnings.md"),
                        TreeNode::file("chapter-two", "02-good-possibilities.md"),
                    ]),
                    ..TreeNode::folder("chapters", "chapters")
                },
                TreeNode::file("published", "published-note.md"),
            ]),
            ..TreeNode::folder("field-notes", "Field notes")
        },
        TreeNode {
            children: Some(vec![
                TreeNode::file("reading-list", "reading-list.md"),
                TreeNode::file("cover", "cover-sketch.png"),
            ]),
            ..TreeNode::folder("references", "References")
        },
        TreeNode {
            disabled: true,
            ..TreeNode::file("locked", "Locked record")
        },
    ];

    rsx! {
        TreeLedgerCard {
            compact,
            kicker: "Controlled disclosure list",
            title: "Project branch ledger",
            description: "Expansion, selection and supplied branch data stay independent. This specimen does not read a filesystem or fetch remote data.",
            status: announcement(),
            Tree {
                aria_label: "Example project files",
                nodes,
                expanded_ids: expanded,
                selected_id: selected,
                on_expanded_change: move |(id, open): (String, bool)| {
                    let mut ids = expanded.write();
                    if open {
                        if !ids.contains(&id) {
                            ids.push(id.clone());
                        }
                    } else {
                        ids.retain(|v| v != &id);
                    }
                    announcement.set(format!("{} {id}.", if open { "Expanded" } else { "Collapsed" }));
                },
                on_selection_change: move |id: String| {
                    selected.set(Some(id.clone()));
                    announcement.set(format!("Selected {id}."));
                },
            }
        }
    }
}

#[component]
fn BranchStateTree(compact: bool, state: BranchStateKind) -> Element {
    let mut expanded = use_signal(|| vec!["inbox".to_string(), "notes".to_string()]);
    let mut selected = use_signal(|| Some("welcome".to_string()));
    let mut retry_state = use_signal(|| RetryState::Error);
    let mut announcement = use_signal(|| match state {
        BranchStateKind::Loading => {
            "The loading branch waits for the consumer to supply notes.".to_string()
        }
        BranchStateKind::Empty => {
            "An empty array means a loaded branch with nothing inside.".to_string()
        }
        BranchStateKind::Error => {
            "The consumer decides what a retry does; this example resolves it locally.".to_string()
        }
    });
    #[cfg(target_arch = "wasm32")]
    let mut retry_timer = use_hook(|| CopyValue::new(None::<RetryTimer>));
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        retry_timer.set(None);
    });

    let current_retry = retry_state();
    let branch = match state {
        BranchStateKind::Loading => TreeNode {
            status: TreeNodeStatus::Loading,
            message: Some("Waiting for this example to supply notes…".to_string()),
            ..TreeNode::folder("inbox", "Incoming notes")
        },
        BranchStateKind::Empty => TreeNode {
            children: Some(Vec::new()),
            ..TreeNode::folder("inbox", "Empty archive")
        },
        BranchStateKind::Error => TreeNode {
            status: match current_retry {
                RetryState::Error => TreeNodeStatus::Error,
                RetryState::Loading => TreeNodeStatus::Loading,
                RetryState::Ready => TreeNodeStatus::Idle,
            },
            message: match current_retry {
                RetryState::Error => {
                    Some("This example has not supplied its references.".to_string())
                }
                RetryState::Loading => Some("Retrying the local example…".to_string()),
                RetryState::Ready => None,
            },
            children: (current_retry == RetryState::Ready)
                .then(|| vec![TreeNode::file("source", "source-note.md")]),
            ..TreeNode::folder("inbox", "Remote references")
        },
    };
    let nodes = vec![
        TreeNode {
            children: Some(vec![
                TreeNode::file("welcome", "welcome.md"),
                TreeNode::file("ideas", "ideas.md"),
            ]),
            ..TreeNode::folder("notes", "Notes")
        },
        branch,
    ];
    let (kicker, title, description) = match state {
        BranchStateKind::Loading => (
            "Loading branch",
            "A branch still on its way",
            "status=\"loading\" keeps the folder open and busy while the consumer fetches its children.",
        ),
        BranchStateKind::Empty => (
            "Empty branch",
            "A branch with nothing inside",
            "An empty children array is a loaded, empty branch; undefined children mean nothing was supplied yet.",
        ),
        BranchStateKind::Error => (
            "Failed branch",
            "A branch that could not load",
            "status=\"error\" pairs a readable message with Retry, which routes back to the consumer through onRetry.",
        ),
    };

    rsx! {
        TreeLedgerCard {
            compact,
            kicker,
            title,
            description,
            status: announcement(),
            Tree {
                aria_label: "{kicker} example",
                nodes,
                expanded_ids: expanded,
                selected_id: selected,
                on_expanded_change: move |(id, open): (String, bool)| {
                    let mut ids = expanded.write();
                    if open {
                        if !ids.contains(&id) {
                            ids.push(id.clone());
                        }
                    } else {
                        ids.retain(|v| v != &id);
                    }
                    announcement.set(format!("{} {id}.", if open { "Expanded" } else { "Collapsed" }));
                },
                on_selection_change: move |id: String| {
                    selected.set(Some(id.clone()));
                    announcement.set(format!("Selected {id}."));
                },
                on_retry: move |id: String| {
                    if id != "inbox" || *retry_state.peek() == RetryState::Loading {
                        return;
                    }
                    retry_state.set(RetryState::Loading);
                    announcement.set("Retrying the local references branch.".to_string());
                    #[cfg(target_arch = "wasm32")]
                    {
                        retry_timer.set(schedule_retry(retry_state, announcement));
                    }
                },
            }
        }
    }
}

#[component]
fn TreeDemo(variant: String, compact: bool) -> Element {
    match variant.as_str() {
        "loading-branch" => {
            rsx! { BranchStateTree { key: "{variant}", compact, state: BranchStateKind::Loading } }
        }
        "empty-branch" => {
            rsx! { BranchStateTree { key: "{variant}", compact, state: BranchStateKind::Empty } }
        }
        "failed-branch" => {
            rsx! { BranchStateTree { key: "{variant}", compact, state: BranchStateKind::Error } }
        }
        _ => rsx! { ProjectTreeLedger { compact } },
    }
}

#[component]
fn MilestonePathDemo(presentation: MilestonePresentation) -> Element {
    let now = || {
        #[cfg(target_arch = "wasm32")]
        {
            web_sys::js_sys::Date::now()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::time::UNIX_EPOCH
                .elapsed()
                .unwrap_or_default()
                .as_secs_f64()
                * 1000.0
        }
    };
    let seeded_progress = || vec![252_000.0];
    let seeded_timer = move || (83_000.0, Some(now()));
    let mut completed = use_signal(seeded_progress);
    let mut timer = use_signal(seeded_timer);
    let mut travel = use_signal(|| MilestoneTravel::Seed);
    let mut selected = use_signal(|| None::<(String, usize)>);
    let mut run = use_signal(|| 0usize);
    #[cfg(target_arch = "wasm32")]
    let mut root = use_signal(|| None::<web_sys::Element>);

    let sample_elapsed = move || {
        let (elapsed, started_at) = *timer.peek();
        elapsed + started_at.map_or(0.0, |start| (now() - start).max(0.0))
    };
    let retry = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;

            let index = completed.peek().len();
            let selector = format!(
                "[data-milestone-id='milestone-{index}'] [data-slot='milestone-path-title'] button"
            );
            // Move focus within the row before its retry button is removed.
            if let Some(title) = root
                .peek()
                .as_ref()
                .and_then(|el| el.query_selector(&selector).ok().flatten())
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = title.focus();
            }
        }
        timer.write().1 = Some(now());
    });

    let progress = completed.read();
    let cur = progress.len();
    let finished = cur == MILESTONE_DEFS.len();
    let (elapsed_ms, started_at) = timer();
    let is_failed = !finished && started_at.is_none();
    let travel_value = travel();

    let items: Vec<Milestone> = MILESTONE_DEFS
        .iter()
        .enumerate()
        .map(|(index, def)| {
            let steps: Vec<Milestone> = def
                .steps
                .iter()
                .enumerate()
                .map(|(step, title)| {
                    let id = format!("milestone-{index}-{step}");
                    if index < cur || (index == cur && step == 0) {
                        Milestone::complete(id, rsx! { "{title}" })
                    } else if index == cur && step == 1 && !is_failed {
                        Milestone::current(id, rsx! { "{title}" })
                    } else {
                        Milestone::upcoming(id, rsx! { "{title}" })
                    }
                })
                .collect();

            let id = format!("milestone-{index}");
            let mut item = if let Some(&elapsed_ms) = progress.get(index) {
                let mut m = Milestone::complete(id, rsx! { "{def.title}" });
                m.duration = Some(MilestoneDuration::Frozen { elapsed_ms });
                m
            } else if index > cur {
                Milestone::upcoming(id, rsx! { "{def.title}" })
            } else if is_failed {
                let mut m = Milestone::needs(
                    id,
                    rsx! { "{def.title}" },
                    MilestoneAction {
                        label: "Try again".to_string(),
                        on_action: retry,
                    },
                );
                m.meta = Some(rsx! { "The draft could not be saved." });
                m.duration = Some(MilestoneDuration::Frozen { elapsed_ms });
                m
            } else {
                let mut m = Milestone::current(id, rsx! { "{def.title}" });
                m.duration = started_at.map(|started_at| MilestoneDuration::Running {
                    started_at,
                    elapsed_ms: Some(elapsed_ms),
                });
                m
            };
            item.description = Some(rsx! { "{def.description}" });
            item.details = def.details.map(|text| rsx! { "{text}" });
            item.steps = steps;
            item
        })
        .collect();

    let selection = selected();
    let selected_detail = selection.as_ref().and_then(|(id, revision)| {
        items
            .iter()
            .flat_map(|item| std::iter::once(item).chain(&item.steps))
            .find(|item| item.id == *id)
            .map(|item| (item.title.clone(), item.description.clone(), *revision))
    });
    debug_assert_eq!(selection.is_some(), selected_detail.is_some());
    let selected_title = selected_detail.as_ref().map(|(title, _, _)| title.clone());
    let travel_str = match travel_value {
        MilestoneTravel::Seed => "seed",
        MilestoneTravel::Droplet => "droplet",
        MilestoneTravel::Division => "division",
    };

    rsx! {
        div { class: "v-milestone-example",
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                root.set(event.data().downcast::<web_sys::Element>().cloned());
                #[cfg(not(target_arch = "wasm32"))]
                let _ = event;
            },
            ToggleGroup {
                mode: ToggleGroupMode::Single,
                value: Some(travel_str.to_string()),
                aria_label: "Travel",
                on_value_change: move |next: Option<String>| {
                    if let Some(val) = next {
                        travel.set(match val.as_str() {
                            "droplet" => MilestoneTravel::Droplet,
                            "division" => MilestoneTravel::Division,
                            _ => MilestoneTravel::Seed,
                        });
                    }
                },
                ToggleGroupItem { value: "seed", "Seed" }
                ToggleGroupItem { value: "droplet", "Droplet" }
                ToggleGroupItem { value: "division", "Division" }
            }
            for (run_id, items) in [(run(), items)] {
                MilestonePath {
                    key: "{run_id}",
                    title: Some(rsx! { "From a thought to a useful thing" }),
                    description: Some(rsx! { "Four moments in a small creative project." }),
                    presentation: Some(presentation),
                    travel: travel_value,
                    items,
                    on_milestone_select: move |id: String| {
                        let revision = selected.peek().as_ref().map_or(0, |(_, revision)| revision + 1);
                        selected.set(Some((id, revision)));
                    },
                }
            }
            for (title, description, revision) in selected_detail.into_iter() {
                div {
                    key: "{revision}",
                    class: "v-milestone-example__detail",
                    tabindex: "-1",
                    role: "region",
                    aria_label: "Selected milestone",
                    onmounted: move |event: MountedEvent| async move {
                        let _ = event.data().set_focus(true).await;
                    },
                    strong { {title} }
                    if let Some(description) = description {
                        p { {description} }
                    }
                    ariadyne_ui::ui::Meta { "Selection opens this local detail; it does not change progress." }
                }
            }
            div { class: "v-milestone-example__actions",
                Button {
                    size: ButtonSize::Sm,
                    disabled: is_failed,
                    onclick: move |_| {
                        let index = completed.peek().len();
                        if index == MILESTONE_DEFS.len() {
                            completed.set(Vec::new());
                            timer.set((0.0, Some(now())));
                            selected.set(None);
                            run += 1;
                        } else {
                            completed.write().push(sample_elapsed());
                            timer.set((0.0, (index + 1 < MILESTONE_DEFS.len()).then(now)));
                        }
                    },
                    if finished {
                        "Start again"
                    } else {
                        "Complete this milestone"
                    }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    disabled: finished || is_failed,
                    onclick: move |_| timer.set((sample_elapsed(), None)),
                    "Fail this step"
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        completed.set(seeded_progress());
                        timer.set(seeded_timer());
                        selected.set(None);
                        travel.set(MilestoneTravel::Seed);
                        run += 1;
                    },
                    "Reset"
                }
                ariadyne_ui::ui::Meta { role: "status",
                    "{cur} of {MILESTONE_DEFS.len()} completed"
                    if let Some(title) = selected_title {
                        " · Selected: "
                        {title}
                    }
                }
            }
        }
    }
}

#[component]
fn TooltipDemo(appearance: TooltipAppearance) -> Element {
    let mut saved = use_signal(|| 0usize);
    let count = saved();
    let appearance_label = match appearance {
        TooltipAppearance::Shortcut => "shortcut",
        TooltipAppearance::Annotation => "annotation",
        TooltipAppearance::Callout => "callout",
    };

    rsx! {
        section {
            class: "v-tooltip-example",
            aria_label: "Tooltip example",
            onkeydown: move |event: KeyboardEvent| {
                let mods = event.modifiers();
                if (mods.meta() || mods.ctrl())
                    && matches!(event.key(), Key::Character(ref ch) if ch.eq_ignore_ascii_case("s"))
                {
                    event.prevent_default();
                    saved += 1;
                }
            },
            span { class: "v-tooltip-example__label", "A note in the margin" }
            h3 { "A small hint. Right on time." }
            p {
                "The note stays in this example. Hover or focus Save note to see a {appearance_label} hint; Escape dismisses it."
            }
            div { class: "v-tooltip-example__actions",
                TooltipProvider {
                    Tooltip {
                        TooltipTrigger {
                            onclick: move |_| saved += 1,
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            Icon { icon: CHECK, aria_hidden: "true" }
                            "Save note"
                        }
                        TooltipContent {
                            appearance,
                            side: Side::Top,
                            side_offset: 12.0,
                            match appearance {
                                TooltipAppearance::Shortcut => rsx! {
                                    span { "Save this note" }
                                    kbd { "⌘ / Ctrl S" }
                                },
                                TooltipAppearance::Annotation => rsx! {
                                    strong { "One small detail" }
                                    "Only this local example is updated. Nothing is sent."
                                },
                                TooltipAppearance::Callout => rsx! {
                                    "Keep this note in the local preview."
                                },
                            }
                        }
                    }
                }
                span { role: "status",
                    if count > 0 {
                        "Saved locally {count} "
                        if count == 1 { "time" } else { "times" }
                    } else {
                        "Not saved yet"
                    }
                }
            }
        }
    }
}

fn item_variant(value: &str) -> ItemVariant {
    match value {
        "selected" => ItemVariant::Selected,
        "flat" => ItemVariant::Flat,
        _ => ItemVariant::Default,
    }
}

fn item_appearance(value: &str) -> ItemAppearance {
    match value {
        "cover" => ItemAppearance::Cover,
        "detail" => ItemAppearance::Detail,
        _ => ItemAppearance::Ledger,
    }
}

fn marker_variant(value: &str) -> MarkerVariant {
    match value {
        "ok" => MarkerVariant::Ok,
        "danger" => MarkerVariant::Danger,
        _ => MarkerVariant::Default,
    }
}

fn message_variant(value: &str) -> MessageVariant {
    match value {
        "me" => MessageVariant::Me,
        _ => MessageVariant::Default,
    }
}

fn milestone_presentation(value: &str) -> MilestonePresentation {
    match value {
        "sequence" => MilestonePresentation::Sequence,
        "review" => MilestonePresentation::Review,
        _ => MilestonePresentation::Journey,
    }
}

fn organism_kind(value: &str) -> OrganismKind {
    match value {
        "side-panel" => OrganismKind::SidePanel,
        "dock" => OrganismKind::Dock,
        "chat" => OrganismKind::Chat,
        "focus" => OrganismKind::Focus,
        "invite" => OrganismKind::Invite,
        "dashboard" => OrganismKind::Dashboard,
        _ => OrganismKind::Profile,
    }
}

fn resizable_orientation(value: &str) -> ResizableOrientation {
    match value {
        "vertical" => ResizableOrientation::Vertical,
        _ => ResizableOrientation::Horizontal,
    }
}

fn swapy_variant(value: &str) -> SwapyVariant {
    match value {
        "grid" => SwapyVariant::Grid,
        _ => SwapyVariant::List,
    }
}

fn table_appearance(value: &str) -> TableAppearance {
    match value {
        "rich" => TableAppearance::Rich,
        "comparison" => TableAppearance::Comparison,
        _ => TableAppearance::Ledger,
    }
}

fn tooltip_appearance(value: &str) -> TooltipAppearance {
    match value {
        "shortcut" => TooltipAppearance::Shortcut,
        "annotation" => TooltipAppearance::Annotation,
        _ => TooltipAppearance::Callout,
    }
}

pub(super) fn render(name: &str, config: &EmbedConfig, _compact: bool) -> Element {
    let wide = matches!(
        name,
        "item"
            | "message"
            | "message-scroller"
            | "milestone-path"
            | "organism-assembly"
            | "organism-composition"
            | "resizable"
            | "swapy"
            | "table"
            | "tooltip"
            | "tree"
            | "typography"
            | "work-side-panel"
    );
    let max_width = match name {
        "marker" | "message" | "message-scroller" | "milestone-path" | "resizable" | "swapy" => {
            "100%"
        }
        "table" | "tree" | "item" | "tooltip" => "48rem",
        "typography" => "46rem",
        "organism-composition" | "profile-card" => "680px",
        "work-side-panel" => "696px",
        _ => "640px",
    };
    let class = if wide {
        "embed-demo embed-demo--wide"
    } else {
        "embed-demo"
    };
    rsx! {
        div {
            class: "{class}",
            style: "max-width:{max_width}",
            Demo { key: "{name}-{config.revision}", name: name.to_owned(), config: config.clone() }
        }
    }
}

// The parent keys each demo by slug so its hooks stay in a fixed order.
#[component]
fn Demo(name: String, config: EmbedConfig) -> Element {
    match name.as_str() {
        "item" => {
            let variant = item_variant(&config.variant);
            let appearance = item_appearance(&config.appearance);
            rsx! {
                ItemDemo { variant, appearance, radius: config.radius }
            }
        }
        "kbd" => {
            let mac = config.appearance != "windows";

            rsx! {
                p { "Open search with " Kbd { if mac { "Command" } else { "Ctrl" } } " + " Kbd { "K" } "." }
            }
        }
        "marker" => {
            let variant = marker_variant(&config.variant);
            let label = match variant {
                MarkerVariant::Ok => "All changes saved",
                MarkerVariant::Danger => "Connection needs attention",
                MarkerVariant::Default => "Updated a moment ago",
            };

            rsx! {
                Marker { variant, style: "width:100%;text-align:center", Icon { icon: CHECK, aria_hidden: "true" } span { "{label}" } }
            }
        }
        "message" => {
            let variant = message_variant(&config.variant);
            let sender = if variant == MessageVariant::Me {
                "You"
            } else {
                "Ariadyne"
            };

            rsx! {
                Message { variant,
                    Avatar { variant: AvatarVariant::Pink, aria_hidden: "true", AvatarFallback { if variant == MessageVariant::Me { "You" } else { "AR" } } }
                    MessageContent {
                        div { class: "v-bubble", "Let’s start with the reading list." }
                        MessageDescription { "{sender} · 09:41" }
                    }
                }
            }
        }
        "message-scroller" => {
            let initial = [
                "I made a place for the notes from our walk.",
                "Let’s put the river sketches there, too.",
                "The rough sketches are worth keeping.",
                "I’ll add the first one after lunch.",
            ];
            let mut count = use_signal(|| initial.len());

            rsx! {
                div { style: "display:grid;justify-items:start;gap:16px;width:100%;min-width:0;",
                    MessageScroller { aria_label: "Field notes conversation", style: "height:240px;width:100%;",
                        for index in 0..count() {
                            {
                                let note = index + 1;
                                let me = index % 2 == 1;
                                let sender = if me { "You" } else { "Sam" };
                                let text = initial.get(index).map(|text| (*text).to_owned())
                                    .unwrap_or_else(|| format!("New thought {note}: keep what matters."));
                                rsx! {
                                    Message {
                                        key: "{note}",
                                        variant: if me { MessageVariant::Me } else { MessageVariant::Default },
                                        style: "min-height:64px;",
                                        MessageContent {
                                            Body { style: "margin:0;", "{text}" }
                                            MessageDescription { "{sender} · note {note}" }
                                        }
                                    }
                                }
                            }
                        }
                        MessageScrollerJump {}
                    }
                    Button { onclick: move |_| count += 1, "Add a message" }
                    Meta { role: "status", "{count()} messages" }
                    Meta { "Scroll up before adding a message to try Jump to latest." }
                }
            }
        }
        "milestone-path" => {
            let presentation = milestone_presentation(&config.variant);
            rsx! {
                MilestonePathDemo { presentation }
            }
        }
        "organism-assembly" => {
            let variant = organism_kind(&config.variant);
            rsx! {
                OrganismAssembly { key: "{config.variant}", default_value: variant }
            }
        }
        "organism-composition" => {
            let variant = organism_kind(&config.variant);
            rsx! {
                OrganismComposition { kind: variant, assembled: true }
            }
        }
        "profile-card" => {
            rsx! {
                ProfileCard { name: "Mira Chen", initials: "MC", description: "Field illustrator" }
            }
        }
        "resizable" => {
            let variant = resizable_orientation(&config.variant);
            rsx! {
                ResizablePanelGroup { orientation: variant, style: "height:280px;min-width:0",
                    ResizablePanel { default_size: "35%", min_size: "20%",
                        div { style: "padding:20px", strong { "Notes" } p { "Morning pages" } p { "Reading list" } }
                    }
                    ResizableHandle { aria_label: "Resize notebook panels" }
                    ResizablePanel { default_size: "65%", min_size: "25%",
                        div { style: "padding:20px", strong { "Room to think" } p { "Drag the handle, or focus it and use the arrow keys, to adjust your space." } }
                    }
                }
            }
        }
        "swapy" => {
            let variant = swapy_variant(&config.variant);
            let mut order = use_signal(Vec::<String>::new);
            let items = [
                ("Collect", SignatureShape::Daisy12, ShapeArtworkTone::Pink),
                (
                    "Connect",
                    SignatureShape::CloverSoft,
                    ShapeArtworkTone::Olive,
                ),
                (
                    "Continue",
                    SignatureShape::PebbleSoft,
                    ShapeArtworkTone::Blue,
                ),
                ("Grow", SignatureShape::Petal7, ShapeArtworkTone::Yellow),
            ]
            .into_iter()
            .map(|(label, name, tone)| SwapyItem {
                id: label.into(),
                label: label.into(),
                content: rsx! { ShapeArtwork { name, tone, aria_hidden: "true" } },
            })
            .collect::<Vec<_>>();
            rsx! {
                div { style: "display:grid;gap:16px;width:100%",
                    Swapy { items, variant, order, on_order_change: move |next| order.set(next) }
                    Button { variant: ButtonVariant::Secondary, onclick: move |_| order.set(vec!["Collect".into(), "Connect".into(), "Continue".into(), "Grow".into()]), "Restore original order" }
                }
            }
        }
        "table" => {
            let appearance = table_appearance(&config.variant);
            rsx! {
                TableDemo { appearance }
            }
        }
        "tooltip" => {
            let appearance = tooltip_appearance(&config.appearance);
            rsx! {
                TooltipDemo { appearance }
            }
        }
        "tree" => {
            rsx! {
                TreeDemo { variant: config.variant.clone(), compact: config.compact }
            }
        }
        "typography" => {
            let lead = config.appearance != "body";
            let paragraph = "Mist settled over the river. We followed the bank until the path opened into a meadow.";
            let supporting = "A few notes from the walk, written before the details faded.";

            rsx! {
                Typography {
                    Caps { "Field journal" }
                    Hero {
                        r#as: move |slot: Slot| rsx! { h3 { ..slot.attributes, {slot.children} } },
                        style: "font-size:clamp(36px,9vw,72px);white-space:normal;",
                        "A morning walk"
                    }
                    Display {
                        r#as: move |slot: Slot| rsx! { h4 { ..slot.attributes, {slot.children} } },
                        "Along the river"
                    }
                    SectionTitle {
                        r#as: move |slot: Slot| rsx! { h5 { ..slot.attributes, {slot.children} } },
                        "Things worth keeping"
                    }
                    Title {
                        r#as: move |slot: Slot| rsx! { h6 { ..slot.attributes, {slot.children} } },
                        "First light"
                    }
                    if lead {
                        Lead { "{paragraph}" }
                        Body { "{supporting}" }
                    } else {
                        Body { "{paragraph}" }
                        Lead { "{supporting}" }
                    }
                    BodySecondary { "Cloudy, with breaks in the afternoon." }
                    ControlText { "Save entry" }
                    Meta { "Updated today at 09:41" }
                    Value { "128" }
                    Identifier { "entry-07" }
                }
            }
        }
        "work-side-panel" => {
            rsx! {
                WorkSidePanel {}
            }
        }
        _ => rsx! {},
    }
}
