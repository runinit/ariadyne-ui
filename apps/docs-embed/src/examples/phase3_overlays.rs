use super::EmbedConfig;
use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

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
        "calendar" | "combobox" | "navigation-menu" | "radio-group" | "select" | "slider" | "tabs"
    );
    let max_width = if compact {
        if name == "navigation-menu" {
            "none"
        } else {
            "22rem"
        }
    } else if matches!(name, "navigation-menu" | "calendar") {
        "none"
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
                }
            }
        }
        "combobox" => rsx! { ComboboxDemo {} },
        "command" => rsx! { CommandDemo {} },
        "context-menu" => rsx! { ContextMenuDemo {} },
        "dialog" => rsx! { DialogDemo { appearance: dialog_appearance(&config.appearance) } },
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
            rsx! { SelectDemo { appearance: field_appearance(&config.appearance), radius: config.radius } }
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
            rsx! { ToggleDemo { variant: toggle_variant(&config.variant), appearance: toggle_appearance(&config.appearance), radius: config.radius } }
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

#[component]
fn CalendarDemo(default_selection: CalendarSelection, weeks: bool) -> Element {
    rsx! {
        Calendar { default_selection, show_week_number: weeks }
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
fn DialogDemo(appearance: DialogAppearance) -> Element {
    rsx! {
        Dialog {
            DialogTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { attributes: slot.attributes, {slot.children} }
                },
                "Review reminder"
            }
            DialogContent {
                appearance: appearance,
                DialogHeader { DialogTitle { "Writing time" } }
                DialogDescription { "Your next focused writing session starts at nine. Keep notes close and notifications quiet." }
                DialogFooter { DialogClose { "Got it" } }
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

#[component]
fn SelectDemo(appearance: FieldAppearance, radius: Option<ControlRadius>) -> Element {
    let mut schedule = use_signal(|| Some("Daily".to_owned()));
    let caption = match schedule.read().as_deref() {
        Some("Weekly") => "Leave room for work; review the week together.",
        Some("Off") => "Review only when you choose to.",
        Some(_) => "A small reflection at the end of each day.",
        None => "",
    };
    rsx! {
        div { style: "display:grid;gap:var(--s-2);width:100%",
            Label { r#for: "embed-rhythm-select", "Review rhythm" }
            Select {
                value: schedule,
                on_value_change: move |next| schedule.set(next),
                SelectTrigger {
                    id: "embed-rhythm-select",
                    aria_label: "Review rhythm",
                    appearance: appearance,
                    radius: radius,
                    style: "width:100%",
                    SelectValue { placeholder: "Choose a rhythm", {schedule()} }
                }
                SelectContent {
                    SelectGroup {
                        SelectLabel { "Reflection schedule" }
                        SelectItem { value: "Daily", show_indicator: true, "Daily" }
                        SelectItem { value: "Weekly", show_indicator: true, "Weekly" }
                        SelectItem { value: "Monthly", disabled: true, show_indicator: true, "Monthly · unavailable" }
                        SelectItem { value: "Off", show_indicator: true, "Off" }
                    }
                }
            }
            p { class: "embed-status", style: "text-align:left", "{caption}" }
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
    rsx! {
        ToastProvider {
            lifetime: ToastLifetime::from_secs(5),
            Button { onclick: move |_| open.set(true), "Save note" }
            Toast {
                open,
                on_open_change: move |next| open.set(next),
                variant: variant,
                appearance: appearance,
                ToastTitle { "Note saved locally" }
                ToastClose { aria_label: "Dismiss notification" }
            }
            ToastViewport {}
        }
    }
}

#[component]
fn ToggleDemo(
    variant: ToggleVariant,
    appearance: ToggleAppearance,
    radius: Option<ControlRadius>,
) -> Element {
    rsx! {
        Toggle {
            variant: variant,
            appearance: appearance,
            radius: radius,
            aria_label: "Bookmark",
            Icon { icon: icons::STAR, aria_hidden: "true" }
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
