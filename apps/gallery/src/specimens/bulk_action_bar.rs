//! Selection across pages and filters, including callers that decline a clear.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn actions() -> Vec<BulkAction> {
    vec![
        BulkAction::new("tag", "Tag"),
        BulkAction::destructive("archive", "Archive"),
        BulkAction::new("export", "Export").with_disabled(true),
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut veto = use_signal(|| true);
    let mut declined = use_signal(|| BulkSelection::items(["a"]));
    let mut requests = use_signal(|| 0usize);
    let one = use_signal(|| vec![BulkSelectableItem::new("a")]);
    rsx! {
        div { style: "display:grid;gap:var(--s-4);min-width:0;grid-template-columns:minmax(0,1fr)",
            SelectionTable {}
            h3 { "Controlled selection" }
            BulkActionBar {
                id: "bulk-empty", visible_items: one, actions: actions(), on_action: |_| {},
                selection: BulkSelection::empty(), default_selection: BulkSelection::items(["a"]),
            }
            BulkActionBar {
                id: "bulk-declined", label: "Deferred clear", return_focus_id: "bulk-select-all",
                visible_items: one, actions: actions(), selection: declined,
                on_selection_change: move |_| requests += 1, on_action: |_| {},
            }
            Button { id: "bulk-approve", disabled: requests() == 0, onclick: move |_| declined.set(BulkSelection::empty()),
                "Approve clear ({requests})"
            }
            h3 { "Right to left" }
            Direction { dir: Direction::Rtl,
                BulkActionBar {
                    id: "bulk-rtl", label: "Right to left", visible_items: one, actions: actions(),
                    default_selection: BulkSelection::items(["a"]), on_action: |_| {},
                }
            }
            Checkbox {
                id: "bulk-veto-toggle", checked: if veto() { CheckboxState::Checked } else { CheckboxState::Unchecked },
                on_checked_change: move |value| veto.set(value == CheckboxState::Checked), "Prevent Escape"
            }
            BulkActionBar {
                id: "bulk-veto", label: "Escape veto", visible_items: one, actions: actions(),
                default_selection: BulkSelection::items(["a"]), on_action: |_| {},
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Escape && *veto.peek() { event.prevent_default(); }
                },
            }
            h3 { "Disabled" }
            BulkActionBar {
                id: "bulk-disabled", label: "Disabled", disabled: true, visible_items: one, actions: actions(),
                default_selection: BulkSelection::items(["a"]), on_action: |_| {},
            }
        }
    }
}

#[component]
fn SelectionTable() -> Element {
    let catalog = use_signal(|| {
        ["a", "b", "locked", "c", "d", "e"]
            .map(|id| BulkSelectableItem::new(id).with_disabled(id == "locked"))
            .to_vec()
    });
    let mut filter = use_signal(|| "All");
    let mut page = use_signal(|| 1usize);
    let mut selection = use_signal(BulkSelection::empty);
    let mut status = use_signal(String::new);
    let matches = use_memo(move || {
        let filter = filter();
        catalog
            .read()
            .iter()
            .filter(|row| match filter {
                "Active" => matches!(row.id.as_str(), "b" | "c" | "e"),
                "Empty" => false,
                _ => true,
            })
            .cloned()
            .collect::<Vec<_>>()
    });
    let visible = use_memo(move || {
        matches
            .read()
            .iter()
            .skip((page() - 1) * 3)
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
    });
    let locked = matches.read().iter().filter(|row| row.disabled).count();
    let count = Some(matches.read().len() - locked);
    let summary = selection.read().summarize(&visible.read(), count);

    rsx! {
        div { style: "display:flex;gap:var(--s-2);flex-wrap:wrap",
            for value in ["All", "Active", "Empty"] {
                Button {
                    key: "{value}", id: "bulk-filter-{value}", aria_pressed: (filter() == value).to_string(),
                    variant: if filter() == value { ButtonVariant::Accent } else { ButtonVariant::Outline },
                    onclick: move |_| {
                        if *filter.peek() != value {
                            selection.with_mut(|s| *s = s.on_filter_change(true));
                            filter.set(value);
                            page.set(1);
                        }
                    },
                    "{value}"
                }
            }
            for number in [1usize, 2] {
                Button {
                    key: "{number}", id: "bulk-page-{number}", disabled: number == 2 && matches.read().len() <= 3,
                    aria_pressed: (page() == number).to_string(), variant: ButtonVariant::Outline,
                    onclick: move |_| page.set(number), "Page {number}"
                }
            }
        }
        Table { id: "bulk-table", aria_label: "Records",
            TableHeader { TableRow {
                TableHead { BulkSelectAllCheckbox {
                    id: "bulk-select-all", summary,
                    on_toggle: move |_| selection.with_mut(|s| *s = s.toggle_visible(&visible.peek(), count)),
                } }
                TableHead { "Record" }
            } }
            TableBody {
                if visible.read().is_empty() {
                    TableRow { TableCell { colspan: "2", "No records" } }
                }
                for row in visible.read().iter() {
                    {
                        let id = row.id.clone();
                        let disabled = row.disabled;
                        let checked = selection.read().contains(&id, disabled);
                        rsx! {
                            TableRow { key: "{row.id}", "data-selected": checked,
                                TableCell {
                                    Checkbox {
                                        id: "bulk-row-{row.id}", aria_label: "Select {row.id}",
                                        style: "min-inline-size:44px;justify-content:center", disabled,
                                        checked: if checked { CheckboxState::Checked } else { CheckboxState::Unchecked },
                                        on_checked_change: move |_| selection.with_mut(|s| *s = s.toggle_item(&id, disabled, count)),
                                    }
                                }
                                TableCell { "{row.id}" }
                            }
                        }
                    }
                }
            }
        }
        BulkActionBar {
            id: "bulk-bar", label: "Record actions", return_focus_id: "bulk-select-all",
            visible_items: visible, matching_count: count, locked_count: Some(locked),
            selection, on_selection_change: move |next| selection.set(next), actions: actions(),
            on_action: move |request: BulkActionRequest| {
                let ids = request.selection.resolve_ids(&catalog.peek(), &matches.peek());
                status.set(format!("{} · {} · {} · confirmed={} · {}", request.action_id, request.summary.scope.as_str(),
                    request.summary.selected_count, request.confirmed, ids.join(", ")));
            },
        }
        output { id: "bulk-result", aria_live: "polite", "{status}" }
    }
}
