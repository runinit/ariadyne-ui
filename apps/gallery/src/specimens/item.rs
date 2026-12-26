use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

const WRAP: &str = "display:grid;gap:12px;width:100%;max-width:560px;min-width:0";
const STATUS: &str = "margin:0;font-size:var(--fs-meta);color:var(--v-text-2);line-height:1.4";
const COVER_STYLE: &str = "display:grid;grid-template-columns:72px minmax(0,1fr) 28px;gap:12px;padding:12px;align-items:center";
const DETAIL_STYLE: &str = "display:grid;gap:12px;padding:12px 14px";
const DETAIL_ACTIONS: &str = "display:flex;flex-wrap:wrap;gap:8px;padding-top:10px;border-top:1px solid var(--v-edge)";
const MARK_BASE: &str = "padding:0;width:28px;height:28px;justify-content:center;border:1px solid var(--v-edge);background:transparent;color:var(--v-text)";
const MARK_ACTIVE: &str = "padding:0;width:28px;height:28px;justify-content:center;border:1px solid transparent;background:var(--v-blue);color:var(--v-on-accent)";

#[component]
pub fn Specimen() -> Element {
    let mut selected = use_signal(|| 0usize);
    let mut kept = use_signal(|| false);

    let sel_label = match selected() {
        0 => "Morning plan",
        1 => "Reading list",
        _ => "Field notes",
    };
    let status_text = if kept() {
        format!("Selected: {sel_label} · Kept")
    } else {
        format!("Selected: {sel_label}")
    };

    rsx! {
        div { style: WRAP,
            ItemGroup { id: "item-flow-group",
                Item {
                    id: "item-row-0",
                    variant: if selected() == 0 { ItemVariant::Selected } else { ItemVariant::Default },
                    aria_pressed: if selected() == 0 { "true" } else { "false" },
                    onclick: move |_| selected.set(0),
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Morning plan"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Daily intentions · 3 items"
                        }
                    }
                    ItemTrailing { variant: ItemTrailingVariant::Blue, "09:15" }
                }
                Item {
                    id: "item-row-1",
                    variant: if selected() == 1 { ItemVariant::Selected } else { ItemVariant::Default },
                    aria_pressed: if selected() == 1 { "true" } else { "false" },
                    onclick: move |_| selected.set(1),
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Reading list"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Saved articles · 8 notes"
                        }
                    }
                    ItemTrailing { variant: ItemTrailingVariant::Pink, "10:30" }
                }
                Item {
                    id: "item-row-2",
                    disabled: true,
                    aria_disabled: "true",
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Archive sync"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Completed earlier today"
                        }
                    }
                    ItemTrailing { variant: ItemTrailingVariant::Olive, "Done" }
                }
            }

            ItemGroup {
                id: "item-grouped",
                variant: ItemGroupVariant::Grouped,
                "data-morph": "none",
                "data-flow": "off",
                Item {
                    id: "item-flat",
                    variant: ItemVariant::Flat,
                    onclick: move |_| selected.set(0),
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Quiet walk"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Weekend notes"
                        }
                    }
                    ItemTrailing { "12m" }
                }
                Item {
                    id: "item-grouped-selected",
                    variant: ItemVariant::Selected,
                    onclick: move |_| selected.set(1),
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Field sketch"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Updated now"
                        }
                    }
                    ItemTrailing { variant: ItemTrailingVariant::Yellow, "Now" }
                }
            }

            ItemGroup {
                id: "item-appearances",
                "data-morph": "none",
                "data-flow": "off",
                style: "gap:10px",
                Item {
                    id: "item-ledger",
                    appearance: ItemAppearance::Ledger,
                    radius: ControlRadius::Soft,
                    variant: if selected() == 2 { ItemVariant::Selected } else { ItemVariant::Default },
                    aria_pressed: if selected() == 2 { "true" } else { "false" },
                    style: "padding:12px 14px;gap:12px",
                    onclick: move |_| selected.set(2),
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Ledger note"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Soft corners · selectable row"
                        }
                    }
                    ItemTrailing {
                        "data-morph": "none",
                        aria_hidden: "true",
                        style: if selected() == 2 { MARK_ACTIVE } else { MARK_BASE },
                        Icon { icon: if selected() == 2 { icons::CHECK } else { icons::ARROW_RIGHT } }
                    }
                }

                Item {
                    id: "item-cover",
                    appearance: ItemAppearance::Cover,
                    radius: ControlRadius::Round,
                    variant: ItemVariant::Default,
                    style: COVER_STYLE,
                    onclick: move |_| selected.set(1),
                    svg {
                        "aria-hidden": "true",
                        width: "72",
                        height: "48",
                        view_box: "0 0 160 110",
                        fill: "none",
                        style: "display:block;width:72px;height:48px;flex:none;pointer-events:none",
                        rect { width: "160", height: "110", rx: "12", fill: "var(--v-blue-soft)" }
                        path { d: "M30 72C-4 22 58-10 83 38C128-3 167 60 111 76C95 127 45 118 30 72Z", fill: "var(--v-blue)" }
                        circle { cx: "118", cy: "85", r: "9", fill: "var(--v-yellow)" }
                    }
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Cover edition"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Round corners · illustrated"
                        }
                    }
                    ItemTrailing {
                        "data-morph": "none",
                        aria_hidden: "true",
                        style: MARK_BASE,
                        Icon { icon: icons::ARROW_RIGHT }
                    }
                }

                Item {
                    id: "item-detail",
                    r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                    appearance: ItemAppearance::Detail,
                    radius: ControlRadius::Square,
                    variant: if selected() == 2 { ItemVariant::Selected } else { ItemVariant::Default },
                    style: DETAIL_STYLE,
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Field notes"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Square corners · article with actions"
                        }
                    }
                    div { style: DETAIL_ACTIONS,
                        Button {
                            id: "item-detail-select",
                            size: ButtonSize::Sm,
                            variant: if selected() == 2 { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if selected() == 2 { "true" } else { "false" },
                            onclick: move |_| selected.set(2),
                            Icon { icon: if selected() == 2 { icons::CHECK } else { icons::ARROW_RIGHT } }
                            if selected() == 2 { "Selected" } else { "Select note" }
                        }
                        Button {
                            id: "item-detail-keep",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            aria_pressed: if kept() { "true" } else { "false" },
                            onclick: move |_| kept.toggle(),
                            Icon { icon: if kept() { icons::CHECK } else { icons::BOOKMARK } }
                            if kept() { "Kept" } else { "Keep" }
                        }
                    }
                }
            }

            p { id: "item-status", role: "status", style: STATUS,
                "{status_text}"
            }
        }
    }
}
