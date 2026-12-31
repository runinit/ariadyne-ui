use super::EmbedConfig;
use ariadyne_ui::{
    Slot,
    theme::{ThemeMode, paper_theme, resolve_theme, use_theme},
    ui::*,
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

fn dialog_appearance(value: &str) -> DialogAppearance {
    match value {
        "editor" => DialogAppearance::Editor,
        "exhibit" => DialogAppearance::Exhibit,
        _ => DialogAppearance::Confirmation,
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
        "cream" => ToastVariant::Cream,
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
            | "dialog"
            | "navigation-menu"
            | "radio-group"
            | "select"
            | "slider"
            | "tabs"
            | "toast"
            | "toggle"
    );
    let max_width = if compact {
        if name == "navigation-menu" {
            "none"
        } else {
            "22rem"
        }
    } else if matches!(name, "navigation-menu" | "calendar") {
        "none"
    } else if matches!(name, "dialog" | "toast" | "toggle" | "select") {
        "40rem"
    } else if matches!(name, "command" | "menubar") {
        "36rem"
    } else if matches!(name, "tabs" | "slider" | "radio-group") {
        "32rem"
    } else {
        "26rem"
    };
    let class = if wide {
        "embed-demo embed-demo--wide"
    } else {
        "embed-demo"
    };
    let demo = match name {
        "alert-dialog" => rsx! { AlertDialogDemo {} },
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
        "dialog" => {
            rsx! { DialogDemo { appearance: dialog_appearance(&config.appearance), compact } }
        }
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
            rsx! { RadioGroupDemo { appearance: radio_group_appearance(&config.appearance), size: selector_size(&config.size), radius: config.radius } }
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
            rsx! { SliderDemo { variant: slider_variant(&config.variant), appearance: slider_appearance(&config.appearance) } }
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
    // Some compound controls capture their initial appearance and mode in context.
    rsx! {
        div {
            key: "{config:?}",
            class: "{class}",
            style: "max-width:{max_width}",
            {demo}
        }
    }
}

#[component]
fn AlertDialogDemo() -> Element {
    let mut discarded = use_signal(|| false);
    rsx! {
        AlertDialog {
            AlertDialogTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { variant: ButtonVariant::Danger, attributes: slot.attributes, {slot.children} }
                },
                "Discard draft"
            }
            AlertDialogContent {
                AlertDialogHeader { AlertDialogTitle { "Discard this draft?" } }
                AlertDialogDescription { "Your unsaved edits to this notebook entry will be permanently removed." }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep editing" }
                    AlertDialogAction { onclick: move |_| discarded.set(true), "Discard" }
                }
            }
        }
        if discarded() {
            p { class: "embed-status", role: "status", "Draft discarded in this example." }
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

fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 32);
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

fn exhibit_study_data_uri(theme: Option<ariadyne_ui::theme::ThemeContext>) -> String {
    let resolved = theme
        .map(|ctx| (ctx.resolved)())
        .or_else(|| resolve_theme(&paper_theme(), ThemeMode::Light, 60.0).ok());
    let tok = |name: &str| {
        resolved
            .as_ref()
            .and_then(|r| r.token(name))
            .unwrap_or("currentColor")
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 600"><rect width="800" height="600" fill="{blue}"/><path d="M0 470Q180 150 370 380T800 290V600H0" fill="{olive}"/><circle cx="500" cy="210" r="154" fill="{pink}"/><circle cx="140" cy="90" r="90" fill="{yellow}"/><path d="M50 500Q270 30 710 480M30 550Q330 90 750 530" fill="none" stroke="{ink}" stroke-width="3"/><path d="M500 110v200M400 210h200" stroke="{ink}" stroke-width="2"/></svg>"#,
        blue = tok("--v-blue"),
        olive = tok("--v-olive"),
        pink = tok("--v-pink"),
        yellow = tok("--v-yellow"),
        ink = tok("--v-ink"),
    );
    format!("data:image/svg+xml,{}", encode_uri_component(&svg))
}

#[component]
fn CalendarDemo(default_selection: CalendarSelection, weeks: bool, compact: bool) -> Element {
    let mode = default_selection.mode();
    let mut selection = use_signal(move || seed_calendar_selection(default_selection));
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
    rsx! {
        Combobox {
            "aria-label": "Choose a collection",
            placeholder: "Search collections…",
            options: vec![
                ComboboxOption::new("notes", "Field notes"),
                ComboboxOption::new("ideas", "Ideas"),
                ComboboxOption::new("books", "Reading list"),
            ],
        }
    }
}

#[component]
fn CommandDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut selected = use_signal(|| "No action selected");
    rsx! {
        Button { onclick: move |_| open.set(true), "Find an action" }
        CommandDialog {
            open,
            on_open_change: move |next| open.set(next),
            CommandInput { aria_label: "Find an action", placeholder: "Search actions…" }
            CommandList {
                CommandEmpty { "No matching actions." }
                for action in ["New note", "Open archive"] {
                    CommandItem {
                        key: "{action}",
                        value: action.to_owned(),
                        on_select: move |_| {
                            selected.set(action);
                            open.set(false);
                        },
                        "{action}"
                    }
                }
            }
        }
        output { "{selected}" }
    }
}

#[component]
fn ContextMenuDemo() -> Element {
    let mut pinned = use_signal(|| false);
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                tabindex: "0",
                class: "embed-card-target",
                strong { "Field notes" }
                span { class: "embed-status", "Right-click or press Shift+F10" }
            }
            ContextMenuContent {
                aria_label: "Note actions",
                ContextMenuItem { text_value: "Pin", on_select: move |_| pinned.set(true), "Pin to top" }
                ContextMenuItem { text_value: "Unpin", on_select: move |_| pinned.set(false), "Unpin" }
            }
        }
        div { class: "embed-actions",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| pinned.toggle(),
                if pinned() { "Unpin note" } else { "Pin note" }
            }
        }
    }
}

#[component]
fn DialogDemo(appearance: DialogAppearance, compact: bool) -> Element {
    let mut open = use_signal(|| false);
    let mut name = use_signal(|| "Room for good ideas".to_owned());
    let mut draft = use_signal(|| "Room for good ideas".to_owned());
    let mut kept = use_signal(|| false);
    let stamp_icon = match appearance {
        DialogAppearance::Editor => icons::PENCIL,
        DialogAppearance::Exhibit => icons::EYE,
        DialogAppearance::Confirmation => icons::BOOKMARK,
    };
    let title = match appearance {
        DialogAppearance::Confirmation => "Give this idea a home.".to_owned(),
        DialogAppearance::Editor => "A name worth keeping.".to_owned(),
        DialogAppearance::Exhibit => name(),
    };
    let description = match appearance {
        DialogAppearance::Confirmation => {
            "Keep this note in the local sample collection. Nothing is sent anywhere."
        }
        DialogAppearance::Editor => {
            "A small change to this sample note. Cancel leaves the original intact."
        }
        DialogAppearance::Exhibit => "A field study in colour, contour and a little room to think.",
    };
    let theme_ctx = use_theme();
    let study_uri =
        (appearance == DialogAppearance::Exhibit).then(|| exhibit_study_data_uri(theme_ctx));
    let form_id = "embed-dialog-editor-form";
    let input_id = "embed-dialog-editor-name";
    let status_prefix = if kept() {
        "Kept in this sample collection."
    } else {
        "Not yet kept."
    };

    rsx! {
        div { class: "v-dialog-example",
            div { class: "v-dialog-example__slip",
                if !compact {
                    span { class: "v-dialog-example__eyebrow", "One note. Three moments." }
                }
                strong { "{name}" }
                if !compact {
                    p { "Confirm a choice, shape a draft or look a little closer." }
                }
            }
            Dialog {
                open,
                on_open_change: move |next| {
                    open.set(next);
                    if next {
                        draft.set(name());
                    }
                },
                DialogTrigger {
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            style: "min-height:44px",
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    },
                    Icon { icon: icons::PLUS, aria_hidden: "true" }
                    "Open note"
                }
                DialogContent {
                    appearance: Some(appearance),
                    show_close_button: true,
                    DialogHeader {
                        span { class: "v-dialog__stamp", "aria-hidden": "true",
                            Icon { icon: stamp_icon, aria_hidden: "true" }
                        }
                        DialogTitle { "{title}" }
                        DialogDescription { "{description}" }
                    }
                    DialogBody { aria_label: "Note detail",
                        match appearance {
                            DialogAppearance::Confirmation => rsx! {
                                p { style: "margin:0;line-height:1.7",
                                    strong { "{name}" }
                                    br {}
                                    "An idea can start small. Keep it nearby until the next piece arrives."
                                }
                            },
                            DialogAppearance::Editor => rsx! {
                                form {
                                    id: form_id,
                                    style: "display:grid;gap:12px;padding:12px",
                                    onsubmit: move |event: FormEvent| {
                                        event.prevent_default();
                                        let trimmed = draft().trim().to_owned();
                                        if !trimmed.is_empty() {
                                            name.set(trimmed);
                                            open.set(false);
                                        }
                                    },
                                    Label { r#for: input_id, "Note name" }
                                    Input {
                                        id: input_id,
                                        value: draft,
                                        oninput: move |event: FormEvent| draft.set(event.value()),
                                        appearance: FieldAppearance::Editorial,
                                        autocomplete: "off",
                                        required: true,
                                        maxlength: "80",
                                    }
                                    small { "Up to 80 characters. Saved in this example only." }
                                }
                            },
                            DialogAppearance::Exhibit => rsx! {
                                div { class: "v-dialog__exhibit",
                                    if let Some(src) = study_uri {
                                        img {
                                            src: "{src}",
                                            alt: "Pink sun, olive hills and two fine ink contours",
                                        }
                                    }
                                    div {
                                        strong { "Collect. Connect. Continue." }
                                        p { style: "line-height:1.7",
                                            "A simple composition with a clear centre of attention. The ink line carries your eye through it."
                                        }
                                        dl {
                                            dt { "Medium" }
                                            dd { "Locally authored SVG" }
                                            dt { "Collection" }
                                            dd { "Notebook studies · 01" }
                                        }
                                    }
                                }
                            },
                        }
                    }
                    DialogFooter {
                        DialogClose {
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    style: "min-height:44px",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            "Cancel"
                        }
                        if appearance == DialogAppearance::Editor {
                            Button {
                                r#type: ButtonType::Submit,
                                form: form_id,
                                style: "min-height:44px",
                                disabled: draft().trim().is_empty(),
                                "Save name"
                                Icon { icon: icons::ARROW_RIGHT, aria_hidden: "true" }
                            }
                        } else {
                            Button {
                                style: "min-height:44px",
                                onclick: move |_| {
                                    kept.toggle();
                                    open.set(false);
                                },
                                if kept() {
                                    "Remove from collection"
                                } else {
                                    "Keep this note"
                                }
                                Icon { icon: icons::BOOKMARK, aria_hidden: "true" }
                            }
                        }
                    }
                }
            }
            if !compact {
                p { role: "status", "{status_prefix} Current name: {name}." }
            }
        }
    }
}

#[component]
fn DropdownMenuDemo() -> Element {
    let mut sort = use_signal(|| Some("Title".to_string()));
    let current = sort().unwrap_or_else(|| "Title".to_string());
    rsx! {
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
        output { class: "embed-status", "Sorted by {current}" }
    }
}

#[component]
fn MenubarDemo() -> Element {
    let mut status = use_signal(|| "Ready");
    rsx! {
        Menubar { aria_label: "Notebook commands",
            MenubarMenu { value: "file",
                MenubarTrigger { "File" }
                MenubarContent {
                    MenubarItem { text_value: "Save", on_select: move |_| status.set("Saved"), "Save" }
                }
            }
            MenubarMenu { value: "edit",
                MenubarTrigger { "Edit" }
                MenubarContent {
                    MenubarItem { text_value: "Undo", on_select: move |_| status.set("Undone"), "Undo" }
                }
            }
        }
        output { "{status}" }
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

#[component]
fn RadioGroupDemo(
    appearance: RadioGroupAppearance,
    size: SelectorSize,
    radius: Option<ControlRadius>,
) -> Element {
    rsx! {
        RadioGroup {
            aria_label: "Digest schedule",
            default_value: "daily",
            appearance: appearance,
            size: size,
            radius: radius,
            RadioGroupItem { value: "daily", "Daily" }
            RadioGroupItem { value: "weekly", "Weekly" }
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
            "Keyboard navigation and clear selection.",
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
            style: "gap:var(--s-2)",
            div { class: (approach == "action").then_some("v-form-example__selection-action"),
                div { style: "display:grid;gap:4px;min-width:0",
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
            if !compact {
                p { role: "status", class: "v-form-example__status", "{status_text}" }
                div { class: "v-form-example__intro", style: "gap:2px",
                    strong { "{intro_title}" }
                    p { "{intro_cue}" }
                }
            }
        }
    }
}

#[component]
fn SliderDemo(variant: SliderVariant, appearance: SliderAppearance) -> Element {
    let mut volume = use_signal(|| 45.0);
    rsx! {
        SliderWrapper {
            SliderRow { Label { "Volume" } SliderOutput { "{volume}%" } }
            Slider {
                variant: variant,
                appearance: appearance,
                default_value: vec![45.0],
                range: SliderRange::new(0.0, 100.0).with_step(5.0),
                thumb_label: SliderThumbLabel::text("Volume"),
                on_value_change: move |values: Vec<f64>| {
                    if let Some(value) = values.first() {
                        volume.set(*value);
                    }
                },
            }
        }
    }
}

#[component]
fn SwitchDemo(appearance: SwitchAppearance, radius: Option<ControlRadius>) -> Element {
    rsx! {
        SwitchRow { "Daily digest "
            Switch {
                appearance: appearance,
                radius: radius,
                default_checked: true,
                aria_label: "Daily digest",
            }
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
    rsx! {
        div { style: "width:100%;max-width:600px",
            Tabs {
                variant: variant,
                orientation: orientation,
                value: selected,
                on_value_change: move |next| selected.set(next),
                TabsList { aria_label: "Notebook sections",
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
    rsx! {
        ToggleGroup {
            aria_label: "Text formatting",
            mode: mode,
            variant: variant,
            ToggleGroupItem { value: "bold", aria_label: "Bold", strong { "B" } }
            ToggleGroupItem { value: "italic", aria_label: "Italic", em { "I" } }
        }
    }
}
