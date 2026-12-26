use super::EmbedConfig;
use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn calendar_mode(value: &str) -> CalendarMode {
    match value {
        "range" => CalendarMode::Range,
        "multiple" => CalendarMode::Multiple,
        _ => CalendarMode::Single,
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

fn navigation_menu_appearance(value: &str) -> NavigationMenuAppearance {
    match value {
        "directory" => NavigationMenuAppearance::Directory,
        "compact" => NavigationMenuAppearance::Compact,
        _ => NavigationMenuAppearance::Shelf,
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
    let width = if compact { "20rem" } else { "24rem" };
    let demo = match name {
        "alert-dialog" => rsx! { AlertDialogDemo {} },
        "calendar" => {
            rsx! { CalendarDemo { mode: calendar_mode(&config.secondary), weeks: week_numbers(&config.appearance) } }
        }
        "combobox" => rsx! { ComboboxDemo {} },
        "command" => rsx! { CommandDemo {} },
        "context-menu" => rsx! { ContextMenuDemo {} },
        "date-picker" => {
            rsx! { DatePickerDemo { mode: calendar_mode(&config.secondary), appearance: field_appearance(&config.appearance), radius: config.radius } }
        }
        "dialog" => rsx! { DialogDemo { appearance: dialog_appearance(&config.appearance) } },
        "dropdown-menu" => rsx! { DropdownMenuDemo {} },
        "menubar" => rsx! { MenubarDemo {} },
        "navigation-menu" => {
            rsx! { NavigationMenuDemo { appearance: navigation_menu_appearance(&config.appearance) } }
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
            style: "display:grid;grid-template-columns:minmax(0,1fr);gap:var(--s-3);width:100%;max-width:{width};min-width:0;max-height:36rem;overflow:auto;overscroll-behavior:contain;padding:var(--s-2);box-sizing:border-box",
            {demo}
        }
    }
}

#[component]
fn AlertDialogDemo() -> Element {
    let mut discarded = use_signal(|| false);
    rsx! {
        AlertDialog {
            AlertDialogTrigger { style: "padding:0.6rem 1rem;border:1px solid var(--v-border);border-radius:var(--r-pill);cursor:pointer", "Discard draft" }
            AlertDialogContent {
                AlertDialogHeader { AlertDialogTitle { "Discard this draft?" } }
                AlertDialogDescription { "Your unsaved edits will be lost." }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep editing" }
                    AlertDialogAction { onclick: move |_| discarded.set(true), "Discard" }
                }
            }
        }
        if discarded() { p { role: "status", "Draft discarded in this example." } }
    }
}

#[component]
fn CalendarDemo(mode: CalendarMode, weeks: bool) -> Element {
    rsx! {
        Calendar { mode: mode, show_week_number: weeks }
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
            open: open(),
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
                style: "display:block;padding:1rem;border:1px dashed var(--v-border);cursor:context-menu",
                "Field notes · Right-click or press Shift+F10"
            }
            ContextMenuContent {
                aria_label: "Note actions",
                ContextMenuItem { text_value: "Pin", on_select: move |_| pinned.set(true), "Pin" }
                ContextMenuItem { text_value: "Unpin", on_select: move |_| pinned.set(false), "Unpin" }
            }
        }
        Button { onclick: move |_| pinned.toggle(), if pinned() { "Unpin note" } else { "Pin note" } }
    }
}

#[component]
fn DatePickerDemo(
    mode: CalendarMode,
    appearance: FieldAppearance,
    radius: Option<ControlRadius>,
) -> Element {
    rsx! {
        DatePicker {
            mode: mode,
            appearance: appearance,
            radius: radius,
            trigger_attributes: vec![Attribute::new("aria-label", "Visit dates", None, false)],
        }
    }
}

#[component]
fn DialogDemo(appearance: DialogAppearance) -> Element {
    rsx! {
        Dialog {
            DialogTrigger { style: "padding:0.6rem 1rem;border:1px solid var(--v-border);border-radius:var(--r-pill);cursor:pointer", "Review reminder" }
            DialogContent {
                appearance: appearance,
                DialogHeader { DialogTitle { "Writing time" } }
                DialogDescription { "Your next writing session starts at nine." }
                DialogFooter { DialogClose { "Got it" } }
            }
        }
    }
}

#[component]
fn DropdownMenuDemo() -> Element {
    let mut sort = use_signal(|| "Title");
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { style: "padding:0.6rem 1rem;border:1px solid var(--v-border);border-radius:var(--r-pill);cursor:pointer", chevron: true, "Sort notes" }
            DropdownMenuContent {
                aria_label: "Sort notes",
                for order in ["Title", "Last edited"] {
                    DropdownMenuItem {
                        key: "{order}",
                        text_value: order,
                        on_select: move |_| sort.set(order),
                        "{order}"
                    }
                }
            }
        }
        output { "Sorted by {sort}" }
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

#[component]
fn NavigationMenuDemo(appearance: NavigationMenuAppearance) -> Element {
    rsx! {
        NavigationMenu { appearance: appearance, aria_label: "Component guides",
            NavigationMenuList {
                NavigationMenuItem { value: "browse",
                    NavigationMenuTrigger { "Browse" }
                    NavigationMenuContent {
                        NavigationMenuLink { href: "tabs", "Tabs" }
                        NavigationMenuLink { href: "select", "Select" }
                    }
                }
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
    let mut schedule = use_signal(|| "Daily".to_owned());
    rsx! {
        span { "Digest schedule" }
        Select {
            value: Some(schedule()),
            on_value_change: move |next| schedule.set(next),
            SelectTrigger {
                aria_label: "Digest schedule",
                appearance: appearance,
                radius: radius,
                SelectValue { "Digest: {schedule}" }
            }
            SelectContent {
                SelectItem { value: "Daily", "Daily" }
                SelectItem { value: "Weekly", "Weekly" }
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
                step: 5.0,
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
    rsx! {
        Tabs { variant: variant, default_value: "drafts".to_owned(),
            TabsList { aria_label: "Notebook views",
                TabsTrigger { value: "drafts".to_owned(), "Drafts" }
                TabsTrigger { value: "sent".to_owned(), "Sent" }
            }
            TabsContent { value: "drafts".to_owned(), "Two notes in progress" }
            TabsContent { value: "sent".to_owned(), "One note shared" }
        }
    }
}

#[component]
fn ToastDemo(variant: ToastVariant, appearance: ToastAppearance) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        ToastProvider {
            Button { onclick: move |_| open.set(true), "Save note" }
            Toast {
                open: Some(open()),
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
