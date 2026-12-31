use super::EmbedConfig;
use ariadyne_ui::{
    Slot,
    ui::{Meta, *},
};
use dioxus::prelude::*;
use std::collections::BTreeMap;

fn calendar_selection(value: &str) -> CalendarSelection {
    match value {
        "range" => CalendarSelection::Range(None),
        "multiple" => CalendarSelection::Multiple(Vec::new()),
        _ => CalendarSelection::Single(None),
    }
}

fn week_numbers(value: &str) -> bool {
    value == "true"
}

fn field_appearance(value: &str) -> FieldAppearance {
    match value {
        "editorial" => FieldAppearance::Editorial,
        "inset" => FieldAppearance::Inset,
        _ => FieldAppearance::Contour,
    }
}

fn navigation_menu_appearance(variant: &str, appearance: &str) -> NavigationMenuAppearance {
    let raw = match variant {
        "directory" | "shelf" | "compact" => variant,
        _ => appearance,
    };
    match raw {
        "shelf" => NavigationMenuAppearance::Shelf,
        "compact" => NavigationMenuAppearance::Compact,
        _ => NavigationMenuAppearance::Directory,
    }
}

fn radio_group_appearance(value: &str) -> RadioGroupAppearance {
    match value {
        "card" => RadioGroupAppearance::Card,
        "chip" => RadioGroupAppearance::Chip,
        _ => RadioGroupAppearance::Row,
    }
}

fn selector_size(value: &str) -> SelectorSize {
    match value {
        "sm" => SelectorSize::Sm,
        "lg" => SelectorSize::Lg,
        _ => SelectorSize::Default,
    }
}

fn slider_variant(value: &str) -> SliderVariant {
    match value {
        "pink" => SliderVariant::Pink,
        _ => SliderVariant::Default,
    }
}

fn slider_appearance(value: &str) -> SliderAppearance {
    match value {
        "line" => SliderAppearance::Line,
        "segmented" => SliderAppearance::Segmented,
        "rubber" => SliderAppearance::Rubber,
        _ => SliderAppearance::Organic,
    }
}

fn switch_appearance(value: &str) -> SwitchAppearance {
    match value {
        "rocker" => SwitchAppearance::Rocker,
        "latch" => SwitchAppearance::Latch,
        _ => SwitchAppearance::Capsule,
    }
}

fn tabs_variant(value: &str) -> TabsVariant {
    match value {
        "pills" => TabsVariant::Pills,
        "underline" => TabsVariant::Underline,
        "lenses" => TabsVariant::Lenses,
        "notebook" => TabsVariant::Notebook,
        "rail" => TabsVariant::Rail,
        _ => TabsVariant::Default,
    }
}

fn toast_variant(value: &str) -> ToastVariant {
    match value {
        "" | "cream" => ToastVariant::Cream,
        "danger" => ToastVariant::Danger,
        _ => ToastVariant::Default,
    }
}

fn toast_appearance(value: &str) -> ToastAppearance {
    match value {
        "actionable" => ToastAppearance::Actionable,
        "receipt" => ToastAppearance::Receipt,
        _ => ToastAppearance::Compact,
    }
}

fn toggle_variant(value: &str) -> ToggleVariant {
    match value {
        "pink" => ToggleVariant::Pink,
        "circle" => ToggleVariant::Circle,
        "pressed" => ToggleVariant::Pressed,
        _ => ToggleVariant::Default,
    }
}

fn toggle_appearance(value: &str) -> ToggleAppearance {
    match value {
        "bookmark" => ToggleAppearance::Bookmark,
        "preference" => ToggleAppearance::Preference,
        _ => ToggleAppearance::Tool,
    }
}

fn toggle_group_mode(value: &str) -> ToggleGroupMode {
    match value {
        "single" => ToggleGroupMode::Single,
        _ => ToggleGroupMode::Multiple,
    }
}

pub(super) fn render(name: &str, config: &EmbedConfig, compact: bool) -> Element {
    let wide = matches!(
        name,
        "calendar"
            | "combobox"
            | "navigation-menu"
            | "radio-group"
            | "select"
            | "slider"
            | "switch"
            | "tabs"
            | "toast"
            | "toggle"
    );
    let max_width = match name {
        "calendar" | "combobox" | "command" | "context-menu" | "dropdown-menu" | "menubar"
        | "navigation-menu" | "select" | "slider" | "tabs" | "toggle" | "toggle-group" => "none",
        "toast" => "40rem",
        "radio-group" | "switch" => "36rem",
        _ => "26rem",
    };
    let class = if wide {
        "embed-demo embed-demo--wide"
    } else {
        "embed-demo"
    };
    let demo = match name {
        "calendar" => {
            rsx! {
                CalendarDemo {
                    default_selection: calendar_selection(&config.secondary),
                    weeks: week_numbers(&config.appearance),
                    compact,
                }
            }
        }
        "combobox" => rsx! { ComboboxDemo {} },
        "command" => rsx! { CommandDemo {} },
        "context-menu" => rsx! { ContextMenuDemo {} },
        "dropdown-menu" => rsx! { DropdownMenuDemo {} },
        "menubar" => rsx! { MenubarDemo {} },
        "navigation-menu" => {
            rsx! {
                NavigationMenuDemo {
                    appearance: navigation_menu_appearance(&config.variant, &config.appearance),
                    compact,
                }
            }
        }
        "radio-group" => {
            rsx! {
                RadioGroupDemo {
                    appearance: radio_group_appearance(&config.appearance),
                    size: selector_size(&config.size),
                    radius: config.radius,
                    compact,
                }
            }
        }
        "select" => {
            rsx! {
                SelectDemo {
                    variant: config.variant.clone(),
                    appearance: field_appearance(&config.appearance),
                    radius: config.radius,
                    compact,
                }
            }
        }
        "slider" => {
            rsx! {
                SliderDemo {
                    variant: slider_variant(&config.variant),
                    appearance: slider_appearance(&config.appearance),
                    approach: config.appearance.clone(),
                    compact,
                }
            }
        }
        "switch" => {
            rsx! { SwitchDemo { appearance: switch_appearance(&config.appearance), radius: config.radius } }
        }
        "tabs" => rsx! { TabsDemo { variant: tabs_variant(&config.variant) } },
        "toast" => {
            rsx! { ToastDemo { variant: toast_variant(&config.variant), appearance: toast_appearance(&config.appearance) } }
        }
        "toggle" => {
            rsx! {
                ToggleDemo {
                    variant: toggle_variant(&config.variant),
                    appearance: toggle_appearance(&config.appearance),
                    radius: config.radius,
                    compact,
                }
            }
        }
        "toggle-group" => {
            rsx! { ToggleGroupDemo { variant: toggle_variant(&config.variant), mode: toggle_group_mode(&config.secondary) } }
        }
        _ => return rsx! {},
    };
    let demo_key = format!("{name}-{compact}-{}", config.revision);
    // Keep interactive state across control tweaks; Reset bumps `config.revision`.
    rsx! {
        div {
            key: "{demo_key}",
            class: "{class}",
            style: "max-width:{max_width}",
            {demo}
        }
    }
}

fn format_calendar_day(date: CalendarDate) -> String {
    format!("{} {} {}", date.day, &date.month_name()[..3], date.year)
}

fn calendar_range_text(range: Option<DateRange>) -> String {
    match range.and_then(|r| r.from.map(|from| (from, r.to))) {
        Some((from, Some(to))) => {
            format!(
                "{} → {}",
                format_calendar_day(from),
                format_calendar_day(to)
            )
        }
        Some((from, None)) => format!("{} → Choose an end date", format_calendar_day(from)),
        None => "Choose the first day of your break.".to_owned(),
    }
}

fn seed_calendar_selection(default_selection: CalendarSelection) -> CalendarSelection {
    match default_selection {
        CalendarSelection::Single(None) => CalendarSelection::Single(Some(CalendarDate {
            year: 2026,
            month: 9,
            day: 12,
        })),
        CalendarSelection::Range(None) => CalendarSelection::Range(Some(DateRange::new(
            Some(CalendarDate {
                year: 2026,
                month: 9,
                day: 22,
            }),
            Some(CalendarDate {
                year: 2026,
                month: 9,
                day: 25,
            }),
        ))),
        CalendarSelection::Multiple(dates) if dates.is_empty() => {
            CalendarSelection::Multiple(vec![
                CalendarDate {
                    year: 2026,
                    month: 9,
                    day: 8,
                },
                CalendarDate {
                    year: 2026,
                    month: 9,
                    day: 15,
                },
                CalendarDate {
                    year: 2026,
                    month: 9,
                    day: 24,
                },
            ])
        }
        other => other,
    }
}

#[component]
fn CalendarDemo(default_selection: CalendarSelection, weeks: bool, compact: bool) -> Element {
    let mode = default_selection.mode();
    let mut selection = use_signal(|| seed_calendar_selection(default_selection.clone()));
    let mut last_mode = use_hook(|| CopyValue::new(mode));
    if mode != *last_mode.peek() {
        last_mode.set(mode);
        selection.set(seed_calendar_selection(default_selection));
    }
    let month = CalendarDate {
        year: 2026,
        month: 9,
        day: 1,
    };
    let today = CalendarDate {
        year: 2026,
        month: 9,
        day: 10,
    };
    let unavailable = CalendarDate {
        year: 2026,
        month: 9,
        day: 20,
    };
    let (title, use_text, try_text) = match mode {
        CalendarMode::Single => (
            "Make time for a conversation",
            "Use when one day anchors an appointment.",
            "Try choosing the 18th; it has a review pencilled in.",
        ),
        CalendarMode::Range => (
            "Leave room for a short break",
            "Use when the days between two dates matter.",
            "Try 29 September to 3 October. The 20th is unavailable.",
        ),
        CalendarMode::Multiple => (
            "Find your weekly rhythm",
            "Use when a few separate days belong together.",
            "Try adding and removing dates. A sixth day starts a new set.",
        ),
    };
    let marks = if mode == CalendarMode::Single {
        BTreeMap::from([
            ("2026-09-18".to_owned(), CalendarMark::Olive),
            ("2026-09-24".to_owned(), CalendarMark::Blue),
        ])
    } else {
        BTreeMap::new()
    };
    let status = match &*selection.read() {
        CalendarSelection::Range(range) => calendar_range_text(*range),
        CalendarSelection::Multiple(dates) => {
            if dates.is_empty() {
                "0 focus days · Choose separate dates".to_owned()
            } else {
                let joined = dates
                    .iter()
                    .map(|d| format_calendar_day(*d))
                    .collect::<Vec<_>>()
                    .join(" · ");
                format!("{} focus days · {joined}", dates.len())
            }
        }
        CalendarSelection::Single(Some(date)) => {
            let note = if date.day == 18 && date.month == 9 {
                "Studio review"
            } else {
                "Available for an appointment"
            };
            format!("{} · {note}", format_calendar_day(*date))
        }
        CalendarSelection::Single(None) => "Choose an appointment day.".to_owned(),
    };
    let (min, max, exclude_disabled, reset_on_select) = match mode {
        CalendarMode::Range => (Some(1), Some(14), true, true),
        CalendarMode::Multiple => (None, Some(5), false, false),
        CalendarMode::Single => (None, None, false, false),
    };

    rsx! {
        div { class: "v-calendar-example", "data-calendar-example": mode.as_str(),
            if !compact {
                div { class: "v-calendar-example__intro",
                    h3 { "{title}" }
                    p { "{use_text}" }
                    p { "{try_text}" }
                }
            }
            Calendar {
                selection,
                on_selection_change: move |next| selection.set(next),
                default_month: Some(month),
                today: Some(today),
                disabled_dates: vec![DateMatcher::Date(unavailable)],
                show_week_number: weeks,
                number_of_months: 1,
                min,
                max,
                exclude_disabled,
                reset_on_select,
                marks,
            }
            div { class: "v-calendar-example__summary", "aria-live": "polite",
                p { role: "status", "{status}" }
                if mode == CalendarMode::Single && !compact {
                    p { "Olive dot · Studio review on 18 September." }
                }
            }
            if !compact {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    style: "justify-self:start;min-height:44px",
                    onclick: move |_| {
                        let empty = match mode {
                            CalendarMode::Range => CalendarSelection::Range(None),
                            CalendarMode::Multiple => CalendarSelection::Multiple(Vec::new()),
                            CalendarMode::Single => CalendarSelection::Single(None),
                        };
                        selection.set(empty);
                    },
                    "Clear selection"
                }
            }
        }
    }
}

#[component]
fn ComboboxDemo() -> Element {
    let mut selected = use_signal(|| Some("notes".to_owned()));
    let status = match selected().as_deref() {
        Some("notes") => "Selected collection: Personal notes",
        Some("ideas") => "Selected collection: Project ideas",
        Some("books") => "Selected collection: Reading list",
        _ => "No collection selected.",
    };
    rsx! {
        Combobox {
            style: "width:100%",
            "aria-label": "Choose a collection",
            placeholder: "Search collections…",
            value: selected,
            on_value_change: move |next| selected.set(next),
            options: vec![
                ComboboxOption::new("notes", "Personal notes"),
                ComboboxOption::new("ideas", "Project ideas"),
                ComboboxOption::new("books", "Reading list"),
                ComboboxOption::new("archive", "Archive").disabled(true),
            ],
        }
        div { style: "display:flex;align-items:center;flex-wrap:wrap;gap:var(--s-2)",
            Meta { role: "status", "{status}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| selected.set(None),
                "Clear selection"
            }
        }
    }
}

#[component]
fn CommandDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut status = use_signal(|| "Choose an action with the pointer or keyboard.");
    rsx! {
        Command { style: "width:min(100%, 32.5rem)",
            NotebookCommands { on_action: move |next| status.set(next) }
        }
        Meta { role: "status", "{status}" }
        Button {
            variant: ButtonVariant::Outline,
            aria_haspopup: "dialog",
            aria_expanded: if open() { "true" } else { "false" },
            onclick: move |_| open.set(true),
            "Find an action"
        }
        CommandDialog {
            open,
            on_open_change: move |next| open.set(next),
            NotebookCommands {
                on_action: move |next| {
                    status.set(next);
                    open.set(false);
                },
            }
        }
    }
}

#[component]
fn NotebookCommands(on_action: Callback<&'static str>) -> Element {
    rsx! {
        CommandInput { aria_label: "Search commands", placeholder: "Find an action…" }
        CommandList {
            CommandEmpty { "No matching action." }
            CommandGroup { heading: "Notebook",
                CommandItem {
                    value: "New note",
                    on_select: move |_| on_action.call("Created a blank note"),
                    "New note"
                }
                CommandItem {
                    value: "Reading list",
                    on_select: move |_| on_action.call("Opened your reading list"),
                    "Reading list"
                }
                CommandItem {
                    value: "Archive",
                    on_select: move |_| on_action.call("Showing archived notes"),
                    "Archive"
                }
            }
        }
    }
}

#[component]
fn ContextMenuDemo() -> Element {
    let mut pinned = use_signal(|| CheckboxState::Unchecked);
    let mut status = use_signal(|| "Ready");
    let set_pin = use_callback(move |next: CheckboxState| {
        pinned.set(next);
        status.set(if next == CheckboxState::Checked {
            "Example note pinned"
        } else {
            "Example note unpinned"
        });
    });
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                tabindex: "0",
                "aria-label": "Example note context menu",
                style: "box-sizing:border-box;width:100%;display:grid;align-content:center;padding:clamp(16px, 5vw, 40px);min-height:122px;background:var(--v-paper);border-radius:var(--r-card);cursor:context-menu",
                strong { "Morning note" }
                span { style: "color:var(--v-text-2)", "Right-click or press Shift+F10 for actions." }
            }
            ContextMenuContent {
                aria_label: "Note actions",
                ContextMenuLabel { "Note actions" }
                ContextMenuItem {
                    text_value: "Duplicate",
                    on_select: move |_| status.set("A copy of the example note was created"),
                    "Duplicate"
                }
                ContextMenuSeparator {}
                ContextMenuCheckboxItem {
                    text_value: "Pin note",
                    checked: pinned,
                    on_checked_change: move |next| set_pin.call(next),
                    "Pin note"
                }
            }
        }
        Meta { role: "status", "{status}" }
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            onclick: move |_| set_pin.call(if pinned() == CheckboxState::Checked {
                CheckboxState::Unchecked
            } else {
                CheckboxState::Checked
            }),
            if pinned() == CheckboxState::Checked { "Unpin note" } else { "Pin note" }
        }
    }
}

#[component]
fn DropdownMenuDemo() -> Element {
    let mut pinned = use_signal(|| CheckboxState::Unchecked);
    let mut duplicated = use_signal(|| false);
    let mut sort = use_signal(|| Some("Title".to_string()));
    let current = sort().unwrap_or_else(|| "Title".to_string());
    let status = if duplicated() {
        "Example note duplicated"
    } else if pinned() == CheckboxState::Checked {
        "Note pinned"
    } else {
        "Note unpinned"
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                },
                chevron: true,
                "Note actions"
            }
            DropdownMenuContent {
                aria_label: "Note actions",
                DropdownMenuLabel { "Morning note" }
                DropdownMenuItem {
                    text_value: "Duplicate",
                    on_select: move |_| duplicated.set(true),
                    "Duplicate"
                }
                DropdownMenuCheckboxItem {
                    checked: pinned,
                    text_value: "Pin note",
                    on_checked_change: move |next| {
                        pinned.set(next);
                        duplicated.set(false);
                    },
                    "Pin note"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { disabled: true, "Share link · unavailable in example" }
            }
        }
        Meta { role: "status", "{status}" }
        DropdownMenu {
            DropdownMenuTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { variant: ButtonVariant::Outline, attributes: slot.attributes, {slot.children} }
                },
                chevron: true,
                "Sort notes"
            }
            DropdownMenuContent {
                aria_label: "Sort notes",
                DropdownMenuRadioGroup {
                    value: sort,
                    on_value_change: move |next: Option<String>| {
                        if let Some(order) = next {
                            sort.set(Some(order));
                        }
                    },
                    for order in ["Title", "Last edited", "Created", "Word count"] {
                        DropdownMenuRadioItem {
                            key: "{order}",
                            value: order,
                            text_value: order,
                            "{order}"
                        }
                    }
                }
            }
        }
        Meta { role: "status", "Sorted by {current}" }
    }
}

#[component]
fn MenubarDemo() -> Element {
    let mut status = use_signal(|| "Choose a menu action.");
    let mut compact = use_signal(|| CheckboxState::Unchecked);
    rsx! {
        Menubar { aria_label: "Notebook commands", style: "display:flex;width:100%;box-sizing:border-box",
            MenubarMenu { value: "notebook",
                MenubarTrigger { "Notebook" }
                MenubarContent {
                    MenubarItem {
                        text_value: "New notebook",
                        on_select: move |_| status.set("New notebook created in the example"),
                        "New notebook"
                    }
                    MenubarItem {
                        text_value: "Rename",
                        on_select: move |_| status.set("Example notebook renamed"),
                        "Rename"
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        text_value: "Save",
                        on_select: move |_| status.set("Saved"),
                        "Save"
                    }
                    MenubarItem {
                        text_value: "Undo",
                        on_select: move |_| status.set("Undone"),
                        "Undo"
                    }
                }
            }
            MenubarMenu { value: "view",
                MenubarTrigger { "View" }
                MenubarContent {
                    MenubarCheckboxItem {
                        text_value: "Compact view",
                        checked: compact,
                        on_checked_change: move |next| {
                            compact.set(next);
                            status.set(if next == CheckboxState::Checked { "Compact view on" } else { "Compact view off" });
                        },
                        "Compact view"
                    }
                }
            }
        }
        Meta { role: "status", "{status}" }
    }
}

struct NavGroup {
    name: &'static str,
    icon: IconData,
    heading: &'static str,
    description: &'static str,
    items: &'static [(&'static str, &'static str)],
}

#[component]
fn NavigationMenuDemo(appearance: NavigationMenuAppearance, compact: bool) -> Element {
    let mut collection = use_signal(|| "Notes");
    const GROUPS: &[NavGroup] = &[
        NavGroup {
            name: "Collections",
            icon: icons::NOTEBOOK,
            heading: "Keep a thought close",
            description: "A place for the things you notice, imagine and want to revisit.",
            items: &[
                ("Notes", "Small observations, worth keeping"),
                ("Ideas", "Possibilities still taking shape"),
                ("Reading", "Follow a thread that interests you"),
            ],
        },
        NavGroup {
            name: "Resources",
            icon: icons::COMPASS,
            heading: "Find your next direction",
            description: "A starting point, a repeatable practice, or a useful example.",
            items: &[
                ("Getting started", "A short introduction to the notebook"),
                ("Templates", "Begin with a useful structure"),
                ("Field guide", "Make room for a daily practice"),
            ],
        },
    ];

    let is_directory = appearance == NavigationMenuAppearance::Directory;
    let is_shelf = appearance == NavigationMenuAppearance::Shelf;
    let is_compact = appearance == NavigationMenuAppearance::Compact;
    let orientation = if is_directory {
        NavigationMenuOrientation::Vertical
    } else {
        NavigationMenuOrientation::Horizontal
    };
    let stage_style = if !compact && is_shelf {
        "width:100%;min-height:420px;align-content:start"
    } else if !compact && is_compact {
        "width:100%;min-height:300px;align-content:start"
    } else {
        "width:100%"
    };

    rsx! {
        div { class: "v-navigation-example", style: stage_style,
            NavigationMenu {
                appearance: Some(appearance),
                orientation: orientation,
                aria_label: "Notebook navigation",
                NavigationMenuList {
                    for group in GROUPS {
                        NavigationMenuItem { key: "{group.name}", value: group.name.to_owned(),
                            if is_directory {
                                div { class: "v-nav__directory-heading",
                                    "{group.name}"
                                    small { "{group.items.len()} places" }
                                }
                                for (item_name, detail) in group.items {
                                    NavigationMenuLink {
                                        key: "{item_name}",
                                        href: Some("#navigation-result".to_owned()),
                                        adornment_id: Some((*item_name).to_owned()),
                                        active: collection() == *item_name,
                                        onclick: move |e: MouseEvent| {
                                            e.prevent_default();
                                            collection.set(*item_name);
                                        },
                                        span { class: "v-nav__destination",
                                            span { "{item_name}" }
                                            small { "{detail}" }
                                        }
                                    }
                                }
                            } else {
                                NavigationMenuTrigger {
                                    adornment: Some(ItemAdornmentValue::None),
                                    "{group.name}"
                                }
                                NavigationMenuContent {
                                    div {
                                        class: if is_shelf { "v-nav__shelf-content" } else { "v-nav__compact-content" },
                                        if is_shelf {
                                            div { class: "v-nav__feature",
                                                Icon { icon: group.icon, aria_hidden: "true" }
                                                div {
                                                    strong { "{group.heading}" }
                                                    p { "{group.description}" }
                                                }
                                            }
                                        } else {
                                            p { "{group.heading}" }
                                        }
                                        div {
                                            for (item_name, detail) in group.items {
                                                NavigationMenuLink {
                                                    key: "{item_name}",
                                                    href: Some("#navigation-result".to_owned()),
                                                    adornment_id: Some((*item_name).to_owned()),
                                                    active: collection() == *item_name,
                                                    onclick: move |e: MouseEvent| {
                                                        e.prevent_default();
                                                        collection.set(*item_name);
                                                    },
                                                    span { class: "v-nav__destination",
                                                        span { "{item_name}" }
                                                        if !is_compact {
                                                            small { "{detail}" }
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
                }
                if !is_directory {
                    NavigationMenuViewport {}
                }
            }
            div { class: "v-navigation-example__result", id: "navigation-result", role: "status",
                strong { "Collection: {collection}" }
                p { "Local demonstration · each destination updates this notebook view." }
            }
        }
    }
}

const CHOICE_OPTIONS: &[(&str, &str, &str)] = &[
    (
        "notes",
        "Working notes",
        "A useful trail of decisions, questions, and next steps.",
    ),
    (
        "sketches",
        "Quick sketches",
        "Make space for rough ideas before the details settle.",
    ),
    (
        "links",
        "Reading list",
        "Keep the sources you want to return to close at hand.",
    ),
];

#[component]
fn RadioGroupDemo(
    appearance: RadioGroupAppearance,
    size: SelectorSize,
    radius: Option<ControlRadius>,
    compact: bool,
) -> Element {
    let mut selected = use_signal(|| Some("notes".to_owned()));
    let appearance_str = match appearance {
        RadioGroupAppearance::Card => "card",
        RadioGroupAppearance::Chip => "chip",
        RadioGroupAppearance::Row => "row",
    };
    let is_chip = appearance == RadioGroupAppearance::Chip;
    let selected_label = CHOICE_OPTIONS
        .iter()
        .find(|(id, _, _)| selected.read().as_deref() == Some(*id))
        .map(|(_, label, _)| label.to_ascii_lowercase())
        .unwrap_or_else(|| "working notes".to_owned());

    rsx! {
        section {
            class: "v-choice-example",
            "data-choice-example": "radio-group",
            if !compact {
                header {
                    strong { "Choose a starting point" }
                    p { "Choose one way to open your next project." }
                }
            }
            RadioGroup {
                class: "v-choice-options",
                "data-approach": appearance_str,
                appearance: Some(appearance),
                radius,
                size: Some(size),
                value: selected,
                on_value_change: move |next: Option<String>| {
                    if next.is_some() {
                        selected.set(next);
                    }
                },
                aria_label: "Project starting point",
                for &(id, label, description) in CHOICE_OPTIONS {
                    RadioGroupItem { key: "{id}", value: id,
                        RadioGroupBody {
                            b { "{label}" }
                            if !is_chip {
                                small { "{description}" }
                            }
                        }
                    }
                }
            }
            p { class: "v-choice-result", role: "status",
                "Your project opens with {selected_label}."
            }
        }
    }
}

const RHYTHM_OPTIONS: &[(&str, &str, &str, IconData, bool)] = &[
    (
        "Daily",
        "Daily",
        "A small reflection at the end of each day.",
        icons::SUN,
        false,
    ),
    (
        "Weekly",
        "Weekly",
        "Leave room for work; review the week together.",
        icons::CALENDAR,
        false,
    ),
    (
        "Monthly",
        "Monthly · unavailable",
        "Not available in this demonstration.",
        icons::CALENDAR,
        true,
    ),
    (
        "Off",
        "Off",
        "Review only when you choose to.",
        icons::PAUSE,
        false,
    ),
];

#[component]
fn SelectDemo(
    variant: String,
    appearance: FieldAppearance,
    radius: Option<ControlRadius>,
    compact: bool,
) -> Element {
    let approach = match variant.as_str() {
        "action" | "rich" => variant.as_str(),
        _ => "field",
    };
    let mut schedule = use_signal(|| Some("Daily".to_owned()));
    let mut receipt = use_signal(String::new);
    let selected = schedule.read().clone();
    let (selected_label, caption) = match selected.as_deref() {
        Some(val) => RHYTHM_OPTIONS
            .iter()
            .find(|(opt_val, _, _, _, _)| *opt_val == val)
            .map(|(_, label, desc, _, _)| (*label, *desc))
            .unwrap_or(("Daily", "A small reflection at the end of each day.")),
        None => ("", ""),
    };
    let (intro_title, intro_cue) = match approach {
        "action" => (
            "Choose, then make it count",
            "Keep a small setting beside the action it changes.",
        ),
        "rich" => (
            "The choice comes with context",
            "Compare what each choice means before committing.",
        ),
        _ => (
            "A rhythm that fits your work",
            "A familiar field with keyboard navigation and a clear selected value.",
        ),
    };
    let status_text = {
        let r = receipt();
        if !r.is_empty() {
            r
        } else if !selected_label.is_empty() {
            format!("Selected: {selected_label}.")
        } else {
            "No rhythm selected.".to_owned()
        }
    };

    rsx! {
        div {
            class: "v-form-example",
            "data-form-example": "select",
            if !compact {
                div { class: "v-form-example__intro",
                    strong { "{intro_title}" }
                    p { "{intro_cue}" }
                }
            }
            div { class: (approach == "action").then_some("v-form-example__selection-action"),
                div { style: "display:grid;gap:8px;min-width:0",
                    Label { r#for: "embed-rhythm-select", "Review rhythm" }
                    Select {
                        value: schedule,
                        on_value_change: move |next| {
                            receipt.set(String::new());
                            schedule.set(next);
                        },
                        name: "rhythm",
                        SelectTrigger {
                            id: "embed-rhythm-select",
                            aria_label: "Review rhythm",
                            aria_describedby: "embed-rhythm-select-help",
                            appearance,
                            radius,
                            style: "width:100%",
                            SelectValue { placeholder: "Choose a rhythm", {schedule()} }
                        }
                        SelectContent {
                            SelectGroup {
                                SelectLabel { "Reflection schedule" }
                                for (opt_val, label, desc, icon, disabled) in RHYTHM_OPTIONS {
                                    SelectItem {
                                        key: "{opt_val}",
                                        value: (*opt_val).to_owned(),
                                        text_value: (*label).to_owned(),
                                        disabled: *disabled,
                                        show_indicator: true,
                                        adornment: if approach == "rich" {
                                            Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
                                                icon: Some(*icon),
                                                show_background: Some(false),
                                                ..Default::default()
                                            }))
                                        } else {
                                            Some(ItemAdornmentValue::None)
                                        },
                                        description: (approach == "rich")
                                            .then(|| (*desc).to_owned()),
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
                if approach == "action" {
                    Button {
                        "data-stable-hit": "",
                        aria_label: "Apply rhythm",
                        onclick: move |_| {
                            if !selected_label.is_empty() {
                                receipt.set(format!("Applied locally: {selected_label}."));
                            }
                        },
                        "Apply"
                        Icon { icon: icons::CHECK, size: IconSize::Sm, aria_hidden: "true" }
                    }
                }
            }
            p {
                id: "embed-rhythm-select-help",
                class: "v-form-example__hint embed-status",
                style: "text-align:left",
                "{caption}"
            }
            p { role: "status", class: "v-form-example__status", "{status_text}" }
        }
    }
}

#[component]
fn SliderDemo(
    variant: SliderVariant,
    appearance: SliderAppearance,
    approach: String,
    compact: bool,
) -> Element {
    let duration = use_signal(|| vec![45.0]);
    let tension = use_signal(|| vec![45.0]);
    let cadence = use_signal(|| vec![50.0]);
    let interval = use_signal(|| vec![20.0, 70.0]);
    let mix = use_signal(|| vec![68.0]);
    let vertical = approach == "vertical";
    let ranged = approach == "range";
    let rubber = appearance == SliderAppearance::Rubber;
    let segmented = appearance == SliderAppearance::Segmented;
    let (label, mut values, max, step) = match approach.as_str() {
        "segmented" => ("Review cadence", cadence, 100.0, 25.0),
        "range" => ("Working interval", interval, 100.0, 1.0),
        "vertical" => ("Voice mix", mix, 100.0, 1.0),
        "rubber" => ("Elastic tension", tension, 100.0, 1.0),
        _ => ("Focus duration", duration, 90.0, 5.0),
    };
    let current = values.read();
    let output = if ranged {
        format!("{}–{}", current[0], current[1])
    } else if vertical || segmented || rubber {
        format!("{}%", current[0])
    } else {
        format!("{} min", current[0])
    };
    drop(current);
    let slider = rsx! {
        Slider {
            variant,
            appearance,
            orientation: if vertical { SliderOrientation::Vertical } else { SliderOrientation::Horizontal },
            value: values,
            on_value_change: move |next| values.set(next),
            range: SliderRange::new(0.0, max).with_step(step),
            min_steps_between_thumbs: if ranged { 5.0 } else { 0.0 },
            thumb_label: if ranged {
                SliderThumbLabel::by_index(|index| {
                    if index == 0 { "Interval start" } else { "Interval end" }.to_owned()
                })
            } else {
                SliderThumbLabel::text(label)
            },
            style: if vertical { Some("--h:184px") } else { None },
        }
    };
    rsx! {
        SliderWrapper { style: if compact { "gap:18px" } else { "gap:28px" },
            SliderRow { Label { "{label}" } SliderOutput { "{output}" } }
            if vertical {
                div { style: "display:flex;align-items:center;gap:20px;min-height:208px",
                    {slider}
                    if !compact {
                        div { style: "display:grid;gap:4px",
                            Meta { "Foreground" }
                            Meta { "Lower this for a quieter mix." }
                        }
                    }
                }
            } else {
                {slider}
                if segmented {
                    div { "aria-hidden": "true", style: "display:flex;justify-content:space-between;margin-top:-8px",
                        for mark in [0, 25, 50, 75, 100] {
                            Meta { key: "{mark}", "{mark}" }
                        }
                    }
                }
                if !compact {
                    Meta {
                        if ranged {
                            "Use the arrow keys to adjust each bound independently."
                        } else if segmented {
                            "Each step moves the review cadence by 25 percentage points."
                        } else if rubber {
                            "Pull it like chewing gum: a short strand is thick; stretching it makes the middle thinner. Try Home, End or the arrow keys."
                        } else {
                            "Drag or use the arrow keys to adjust the duration."
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SwitchDemo(appearance: SwitchAppearance, radius: Option<ControlRadius>) -> Element {
    let mut enabled = use_signal(|| true);
    let id = "embed-switch-quiet-hours";
    let status = if enabled() {
        "On · Non-essential alerts are paused."
    } else {
        "Off · All alerts can come through."
    };

    rsx! {
        section {
            class: "v-choice-example",
            "data-choice-example": "switch",
            header {
                strong { "Make room for focus" }
                p { "One setting, applied immediately." }
            }
            SwitchRow { r#for: id,
                b { "Quiet hours" }
                small { "Pause non-essential alerts while you work." }
                Switch {
                    id,
                    appearance,
                    radius,
                    checked: enabled,
                    on_checked_change: move |next| enabled.set(next),
                }
            }
            p { class: "v-choice-result", role: "status", "{status}" }
        }
    }
}

#[component]
fn TabsDemo(variant: TabsVariant) -> Element {
    let mut selected = use_signal(|| "notes".to_owned());
    let mut saved = use_signal(Vec::<&'static str>::new);
    let sections: &[(&'static str, &str, &str, &str, IconData, usize)] = &[
        (
            "notes",
            "Notes",
            "12 useful notes",
            "Little things you wanted to remember. Keep a thought close for the next time you need it.",
            icons::FILE_TEXT,
            12,
        ),
        (
            "ideas",
            "Ideas",
            "8 ideas taking shape",
            "A question, a sketch, a possible next step. Give curiosity somewhere to land.",
            icons::SPARKLES,
            8,
        ),
        (
            "reading",
            "Reading",
            "4 things to read",
            "Follow a thread that interests you. Save this collection for a quieter moment.",
            icons::BOOK_OPEN,
            4,
        ),
    ];
    let show_count = matches!(variant, TabsVariant::Notebook | TabsVariant::Rail);
    let orientation = if variant == TabsVariant::Rail {
        TabsOrientation::Vertical
    } else {
        TabsOrientation::Horizontal
    };
    let tabs_list_key = if variant == TabsVariant::Underline {
        "underline"
    } else {
        "other"
    };
    rsx! {
        div { style: "width:100%;min-width:0",
            Tabs {
                variant: variant,
                orientation: orientation,
                value: selected,
                on_value_change: move |next| selected.set(next),
                TabsList { key: "{tabs_list_key}", aria_label: "Notebook sections",
                    for (id, label, _, _, icon, count) in sections {
                        TabsTrigger { key: "{id}", value: (*id).to_owned(),
                            Icon { icon: *icon, size: IconSize::Sm, aria_hidden: "true" }
                            span { "{label}" }
                            if show_count {
                                span { class: "v-tabs__count", aria_hidden: "true", "{count:02}" }
                            }
                        }
                    }
                }
                for (id, label, title, description, _, _) in sections {
                    TabsContent { key: "{id}", value: (*id).to_owned(),
                        div { class: "v-tabs__story",
                            small { "Field notebook / {label}" }
                            h3 { "{title}" }
                            p { "{description}" }
                            Button {
                                variant: ButtonVariant::Outline,
                                onclick: move |_| {
                                    let mut list = saved.write();
                                    if let Some(pos) = list.iter().position(|item| *item == *id) {
                                        list.remove(pos);
                                    } else {
                                        list.push(*id);
                                    }
                                },
                                if saved().contains(id) {
                                    "Collection saved"
                                } else {
                                    "Save collection"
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
fn ToastDemo(variant: ToastVariant, appearance: ToastAppearance) -> Element {
    let mut open = use_signal(|| false);
    let mut saved = use_signal(|| false);
    let mut undone = use_signal(|| false);
    let status = if saved() {
        "Example note saved on this page."
    } else if undone() {
        "Save undone. Your example note is not saved."
    } else {
        "No example note saved."
    };
    let title = if appearance == ToastAppearance::Receipt {
        "A little thought, kept."
    } else {
        "Note saved"
    };
    let description = if appearance == ToastAppearance::Receipt {
        "Field notes.md"
    } else {
        "One small thought is ready for you to return to."
    };

    rsx! {
        ToastProvider {
            lifetime: ToastLifetime::from_secs(5),
            div { class: "v-toast-demo",
                Button {
                    variant: ButtonVariant::Accent,
                    style: "min-height:44px",
                    onclick: move |_| {
                        saved.set(true);
                        undone.set(false);
                        open.set(true);
                    },
                    "Save example note"
                }
                span { class: "v-toast-demo__status", role: "status", "{status}" }
                Toast {
                    open,
                    on_open_change: move |next| open.set(next),
                    variant,
                    appearance: Some(appearance),
                    lifetime: Some(ToastLifetime::Persistent),
                    ToastIndicator {}
                    ToastTitle { "{title}" }
                    if appearance != ToastAppearance::Compact {
                        ToastDescription { "{description}" }
                    }
                    if appearance == ToastAppearance::Receipt {
                        div { class: "v-toast__receipt",
                            span {
                                "Destination"
                                strong { "Personal notebook" }
                            }
                            span {
                                "Storage"
                                strong { "Local example only" }
                            }
                        }
                    }
                    if appearance == ToastAppearance::Actionable {
                        ToastAction {
                            alt_text: "Undo saving this example note",
                            onclick: move |_| {
                                saved.set(false);
                                undone.set(true);
                            },
                            "Undo"
                        }
                    }
                    ToastClose { aria_label: "Dismiss notification" }
                }
                ToastViewport { class: "v-toast-demo__viewport" }
            }
        }
    }
}

#[component]
fn ToggleDemo(
    variant: ToggleVariant,
    appearance: ToggleAppearance,
    radius: Option<ControlRadius>,
    compact: bool,
) -> Element {
    let mut pressed = use_signal(|| false);
    let appearance_attr = match appearance {
        ToggleAppearance::Bookmark => "bookmark",
        ToggleAppearance::Preference => "preference",
        ToggleAppearance::Tool => "tool",
    };
    let is_circle = variant == ToggleVariant::Circle;
    let is_tool = appearance == ToggleAppearance::Tool;
    let toggle_style = if is_circle {
        Some("width:44px;min-width:44px;min-height:44px;padding:0;justify-self:end")
    } else if is_tool {
        Some("flex-wrap:wrap;row-gap:var(--s-1)")
    } else {
        None
    };
    let status = if pressed() {
        "Pinned in this example. Press again to unpin."
    } else {
        "Not pinned. Press Pin note to keep it close."
    };

    rsx! {
        section {
            class: "v-toggle-example",
            "data-appearance": appearance_attr,
            "aria-label": "Keep a note close",
            if !compact {
                header {
                    span { class: "v-toggle-example__eyebrow", "A small everyday action" }
                    h3 { "Keep this one close." }
                    p {
                        "Pin a useful thought without leaving your reading. The same choice, three ways to keep it within reach."
                    }
                }
            }
            div { class: "v-toggle-example__scene",
                Toggle {
                    variant,
                    appearance: Some(appearance),
                    radius,
                    pressed,
                    on_pressed_change: move |next| pressed.set(next),
                    style: toggle_style,
                    aria_label: "Pin note",
                    span { class: "v-toggle-example__stamp", "aria-hidden": "true",
                        Icon {
                            icon: if pressed() { icons::CHECK } else { icons::PIN },
                            aria_hidden: "true",
                        }
                    }
                    if !is_circle {
                        span { class: "v-toggle-example__word",
                            strong { style: "white-space:nowrap", "Pin note" }
                            if appearance == ToggleAppearance::Preference {
                                span { "Keep it at the top of your notebook." }
                            }
                        }
                        span { class: "v-toggle-example__state", "aria-hidden": "true",
                            if pressed() { "Pinned" } else { "Not pinned" }
                        }
                    }
                }
                article {
                    span { "FIELD NOTE · 01" }
                    h4 { "Notice the little things." }
                    p {
                        "One good detail can change the feeling of a whole day. Leave a little space to find it."
                    }
                    div { class: "v-toggle-example__rule", "aria-hidden": "true" }
                }
            }
            if !compact {
                p { role: "status", "{status}" }
                details { class: "v-toggle-example__legacy",
                    summary { "Original toggle treatments" }
                    ToggleWell {
                        for (legacy_variant, label) in [
                            (ToggleVariant::Default, "Default"),
                            (ToggleVariant::Pink, "Pink"),
                            (ToggleVariant::Circle, "Circle"),
                        ] {
                            Toggle {
                                key: "{label}",
                                variant: legacy_variant,
                                pressed,
                                on_pressed_change: move |next| pressed.set(next),
                                style: if legacy_variant == ToggleVariant::Circle {
                                    "min-width:44px;min-height:44px"
                                } else {
                                    "min-height:44px"
                                },
                                aria_label: format!("Legacy {label} pin"),
                                if legacy_variant == ToggleVariant::Circle {
                                    Icon { icon: icons::PIN, aria_hidden: "true" }
                                } else {
                                    "{label}"
                                }
                            }
                        }
                    }
                    Toggle {
                        variant: ToggleVariant::Pressed,
                        default_pressed: true,
                        disabled: true,
                        style: "min-height:44px",
                        aria_label: "Unavailable pin",
                        "Unavailable"
                    }
                    p {
                        "Pressed is state; pink and circle remain independent legacy treatments."
                    }
                }
            }
        }
    }
}

#[component]
fn ToggleGroupDemo(variant: ToggleVariant, mode: ToggleGroupMode) -> Element {
    let mut single = use_signal(|| Some("bold".to_owned()));
    let mut multiple = use_signal(|| vec!["bold".to_owned(), "italic".to_owned()]);
    let active = |name: &str| match mode {
        ToggleGroupMode::Single => single.read().as_deref() == Some(name),
        ToggleGroupMode::Multiple => multiple.read().iter().any(|value| value == name),
    };
    let weight = if active("bold") { 700 } else { 400 };
    let font_style = if active("italic") { "italic" } else { "normal" };
    let decoration = if active("underline") {
        "underline"
    } else {
        "none"
    };
    let selected = [
        ("bold", "Bold"),
        ("italic", "Italic"),
        ("underline", "Underline"),
    ]
    .into_iter()
    .filter_map(|(name, label)| active(name).then_some(label))
    .collect::<Vec<_>>()
    .join(", ");
    rsx! {
        ToggleGroup {
            aria_label: "Text formatting",
            style: "width:100%",
            mode,
            variant,
            value: single,
            on_value_change: move |next| single.set(next),
            values: multiple,
            on_values_change: move |next| multiple.set(next),
            ToggleGroupItem { value: "bold", aria_label: "Bold", "B" }
            ToggleGroupItem { value: "italic", aria_label: "Italic", em { "I" } }
            ToggleGroupItem { value: "underline", aria_label: "Underline", u { "U" } }
        }
        p { style: "margin:0;font-weight:{weight};font-style:{font_style};text-decoration:{decoration}",
            "A thought worth keeping."
        }
        Meta { role: "status",
            if selected.is_empty() { "No formatting selected." } else { "Formatting: {selected}" }
        }
    }
}
