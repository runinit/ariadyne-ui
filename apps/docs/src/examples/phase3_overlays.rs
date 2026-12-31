//! Live examples and Rust source for overlays and selection controls.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
use ariadyne_ui::{
    Slot,
    theme::{ThemeMode, paper_theme, resolve_theme, use_theme},
    ui::{
        AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
        AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
        AlertDialogTrigger, Button, ButtonType, ButtonVariant, CalendarSelection, ControlRadius,
        DatePicker, Dialog, DialogAppearance, DialogBody, DialogClose, DialogContent,
        DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger, FieldAppearance,
        Icon, Input, Label, Meta, icons,
    },
};
use dioxus::prelude::*;
pub(super) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    Some(match name {
        "alert-dialog" => &ComponentGuide {
            name: "alert-dialog",
            description: "Pauses a workflow for a focused confirmation before a consequential action proceeds.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Reserve this prompt for actions with consequences. Put the change on AlertDialogAction so cancelling leaves the draft intact.",
            ],
            accessibility: &[
                "Preserve the dialog title, description, and cancel action so the focused confirmation has an accessible name and a clear exit.",
            ],
            related: &["dialog", "button", "alert"],
            rust_exports: &[
                "AlertDialog",
                "AlertDialogAction",
                "AlertDialogCancel",
                "AlertDialogContent",
                "AlertDialogDescription",
                "AlertDialogFooter",
                "AlertDialogHeader",
                "AlertDialogOverlay",
                "AlertDialogPortal",
                "AlertDialogTitle",
                "AlertDialogTrigger",
            ],
            artwork_shape: "pebble-soft",
        },
        "calendar" => &ComponentGuide {
            name: "calendar",
            description: "Choose one appointment day, a continuous date range, or separate days in an accessible month grid.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "secondary",
                    label: "Mode",
                    options: &["single", "range", "multiple"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Week numbers",
                    options: &["false", "true"],
                },
            ],
            usage: &[
                "Choose CalendarSelection::Single, Range or Multiple. Use default_selection for local state, or pass selection and handle on_selection_change.",
                "Pass a CalendarDate or its signal to month and handle on_month_change to control navigation. Use disabled_dates for date matchers and disabled for the entire calendar.",
            ],
            accessibility: &[
                "Preserve the calendar day and navigation parts for their keyboard and date-label behavior.",
            ],
            related: &["date-picker", "field", "popover"],
            rust_exports: &[
                "Calendar",
                "CalendarCaption",
                "CalendarDayButton",
                "CalendarGrid",
                "CalendarWeekNumber",
                "CalendarDate",
                "CalendarMark",
                "CalendarMode",
                "CalendarSelection",
                "DateRange",
                "DateMatcher",
                "CalendarDay",
                "CalendarWeek",
                "CalendarMonth",
                "CalendarModifiers",
                "build_month",
                "build_months",
                "select_single",
                "select_multiple",
                "select_range",
            ],
            artwork_shape: "clover-soft",
        },
        "combobox" => &ComponentGuide {
            name: "combobox",
            description: "Filters a list of options through text input and stores one selected value.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Build ComboboxOption values with stable IDs and readable labels. Use on_value_change for the selection and ComboboxInput for a custom search field.",
            ],
            accessibility: &[
                "Supply a specific aria-label for the input and preserve the input, list, and item parts that coordinate focus and selection.",
            ],
            related: &["select", "command", "field"],
            rust_exports: &[
                "Combobox",
                "ComboboxContent",
                "ComboboxEmpty",
                "ComboboxGroup",
                "ComboboxInput",
                "ComboboxItem",
                "ComboboxList",
                "ComboboxOption",
            ],
            artwork_shape: "flower-5",
        },
        "command" => &ComponentGuide {
            name: "command",
            description: "Builds a searchable command list that users can navigate and activate from the keyboard.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use CommandDialog for a palette or Command for an inline list. Give each CommandItem a searchable value and close the dialog after selection.",
            ],
            accessibility: &[
                "Give the command input an accessible label and include an empty-results message.",
            ],
            related: &["combobox", "dialog", "kbd"],
            rust_exports: &[
                "Command",
                "CommandDialog",
                "CommandEmpty",
                "CommandGroup",
                "CommandInput",
                "CommandItem",
                "CommandList",
                "CommandSeparator",
                "CommandShortcut",
                "CommandItemVariant",
                "use_command_results_motion",
            ],
            artwork_shape: "sunburst-24",
        },
        "context-menu" => &ComponentGuide {
            name: "context-menu",
            description: "Reveals contextual actions for a target through a context-menu interaction.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Place ContextMenuTrigger around the target. Right-click, long-press or press Shift+F10 to reveal the commands. Supply text_value for typeahead.",
            ],
            accessibility: &[
                "Keep essential actions reachable through a visible control as well as the contextual menu.",
            ],
            related: &["dropdown-menu", "menubar", "button"],
            rust_exports: &[
                "ContextMenu",
                "ContextMenuCheckboxItem",
                "CheckboxState",
                "ContextMenuContent",
                "ContextMenuGroup",
                "ContextMenuItem",
                "ContextMenuLabel",
                "ContextMenuPortal",
                "ContextMenuRadioGroup",
                "ContextMenuRadioItem",
                "ContextMenuSeparator",
                "ContextMenuShortcut",
                "ContextMenuSub",
                "ContextMenuSubContent",
                "ContextMenuSubTrigger",
                "ContextMenuTrigger",
                "ContextMenuItemVariant",
                "Direction",
            ],
            artwork_shape: "crescent",
        },
        "date-picker" => &ComponentGuide {
            name: "date-picker",
            description: "Choose one day, a range, or multiple dates from a labelled field and calendar popover.",
            variants: &[],
            sizes: &[],
            configurable_radius: true,
            extra_controls: &[
                ExtraControl {
                    key: "secondary",
                    label: "Mode",
                    options: &["single", "range", "multiple"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Appearance",
                    options: &["contour", "editorial", "inset"],
                },
            ],
            usage: &[
                "Use default_selection to start in single, range or multiple mode. For controlled dates, pass a CalendarSelection signal to selection and update it in on_selection_change.",
            ],
            accessibility: &[
                "Give the trigger a field-specific accessible name through trigger_attributes and associate any date instructions with it.",
            ],
            related: &["calendar", "field", "popover"],
            rust_exports: &[
                "DatePicker",
                "DatePickerContent",
                "DatePickerTrigger",
                "format_date_default",
                "DatePickerCalendarProps",
                "CalendarSelection",
            ],
            artwork_shape: "star-4",
        },
        "dialog" => &ComponentGuide {
            name: "dialog",
            description: "Opens a focused task over the current page and returns readers to their place when it closes.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["confirmation", "editor", "exhibit"],
            }],
            usage: &[
                "Use DialogTrigger to open a focused task. Set the appearance on DialogContent and keep the title, description and close control together.",
            ],
            accessibility: &[
                "Include DialogTitle and a useful DialogDescription so the overlay has an accessible name and context.",
            ],
            related: &["alert-dialog", "sheet", "drawer"],
            rust_exports: &[
                "Dialog",
                "DialogBody",
                "DialogClose",
                "DialogContent",
                "DialogDescription",
                "DialogFooter",
                "DialogHeader",
                "DialogOverlay",
                "DialogPortal",
                "DialogTitle",
                "DialogTrigger",
                "DialogAppearance",
                "Direction",
            ],
            artwork_shape: "aster-9",
        },
        "dropdown-menu" => &ComponentGuide {
            name: "dropdown-menu",
            description: "Opens a compact menu of actions or stateful choices from a visible trigger.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Open a short list from DropdownMenuTrigger. Use text_value for keyboard search and on_select to handle each command.",
                "Bind checked and on_checked_change to CheckboxState on a DropdownMenuCheckboxItem. Use CheckboxState::Indeterminate for a mixed selection.",
            ],
            accessibility: &[
                "Preserve the supplied trigger and item primitives for keyboard navigation and focus return.",
            ],
            related: &["context-menu", "menubar", "button"],
            rust_exports: &[
                "DropdownMenu",
                "DropdownMenuCheckboxItem",
                "CheckboxState",
                "DropdownMenuContent",
                "DropdownMenuGroup",
                "DropdownMenuItem",
                "DropdownMenuLabel",
                "DropdownMenuPortal",
                "DropdownMenuRadioGroup",
                "DropdownMenuRadioItem",
                "DropdownMenuSeparator",
                "DropdownMenuShortcut",
                "DropdownMenuSub",
                "DropdownMenuSubContent",
                "DropdownMenuSubTrigger",
                "DropdownMenuTrigger",
                "DropdownMenuItemVariant",
                "Direction",
            ],
            artwork_shape: "daisy-12",
        },
        "menubar" => &ComponentGuide {
            name: "menubar",
            description: "Groups application commands into a horizontal row of keyboard-navigable menus.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give each MenubarMenu a unique value. Group related commands under a short trigger and handle activation with on_select.",
            ],
            accessibility: &[
                "Keep the menubar trigger and item primitives intact for their menu keyboard behavior.",
            ],
            related: &["dropdown-menu", "context-menu", "command"],
            rust_exports: &[
                "Menubar",
                "MenubarCheckboxItem",
                "CheckboxState",
                "MenubarContent",
                "MenubarGroup",
                "MenubarItem",
                "MenubarLabel",
                "MenubarMenu",
                "MenubarPortal",
                "MenubarRadioGroup",
                "MenubarRadioItem",
                "MenubarSeparator",
                "MenubarShortcut",
                "MenubarSub",
                "MenubarSubContent",
                "MenubarSubTrigger",
                "MenubarTrigger",
                "Direction",
                "MenubarItemVariant",
            ],
            artwork_shape: "cloud-3",
        },
        "navigation-menu" => &ComponentGuide {
            name: "navigation-menu",
            description: "Organizes destination links and optional expandable navigation panels.",
            variants: &["directory", "shelf", "compact"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use NavigationMenuLink for destinations. Add a trigger and content to an item when several destinations belong together.",
            ],
            accessibility: &[
                "Give the navigation a useful label and use actual links for destinations.",
            ],
            related: &["sidebar", "breadcrumb", "menubar"],
            rust_exports: &[
                "NavigationMenu",
                "NavigationMenuContent",
                "NavigationMenuCount",
                "NavigationMenuGroup",
                "NavigationMenuIndicator",
                "NavigationMenuItem",
                "NavigationMenuLabel",
                "NavigationMenuLink",
                "NavigationMenuList",
                "NavigationMenuTrigger",
                "NavigationMenuViewport",
                "NavigationMenuOrientation",
                "Direction",
                "NavigationMenuAppearance",
            ],
            artwork_shape: "ribbon-soft",
        },
        "radio-group" => &ComponentGuide {
            name: "radio-group",
            description: "Lets users select one option from a labeled set of mutually exclusive choices.",
            variants: &[],
            sizes: &["default", "sm", "lg"],
            configurable_radius: true,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["row", "card", "chip"],
            }],
            usage: &[
                "Use a row for a short list, a card for descriptive choices or a chip for compact labels. Set default_value to the initial item.",
            ],
            accessibility: &[
                "Name the group and associate each item with a visible label. Preserve the supplied radio parts for keyboard navigation and checked state.",
            ],
            related: &["checkbox", "select", "questionnaire"],
            rust_exports: &[
                "RadioGroup",
                "RadioGroupBody",
                "RadioGroupItem",
                "RadioGroupAppearance",
                "RadioGroupOrientation",
                "Direction",
            ],
            artwork_shape: "squircle",
        },
        "select" => &ComponentGuide {
            name: "select",
            description: "Opens a list of options from a trigger and stores one selected value.",
            variants: &["field", "action", "rich"],
            sizes: &[],
            configurable_radius: true,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["contour", "editorial", "inset"],
            }],
            usage: &[
                "Use a full Field, a compact Action selector, or Rich choices with explanatory text. These examples preserve the selected value across layout changes.",
                "SelectItem description is supporting text outside ItemText, so only its actual label appears in SelectValue. Appearance and inherited radius belong to SelectTrigger; Editorial stays borderless.",
                "Menu items use one stable icon by default. Pass Some(ItemAdornmentValue::None) to hide it, or ItemAdornmentConfig for a custom icon or blob.",
                "Compose SelectTrigger, SelectValue, SelectContent, and value-based SelectItem parts. Pass an Option<String> signal to value and handle on_value_change, or omit value for local state.",
                "Selection is shown by the moving background and accessible selected state. Set show_indicator: true only when an additional selected check is needed.",
            ],
            accessibility: &[
                "Associate a visible label with the trigger and retain the supplied item parts for keyboard navigation and selection announcements.",
            ],
            related: &["native-select", "combobox", "field"],
            rust_exports: &[
                "Select",
                "SelectContent",
                "SelectGroup",
                "SelectItem",
                "SelectLabel",
                "SelectScrollDownButton",
                "SelectScrollUpButton",
                "SelectSeparator",
                "SelectTrigger",
                "SelectValue",
                "SelectPosition",
                "Direction",
            ],
            artwork_shape: "pebble-soft",
        },
        "slider" => &ComponentGuide {
            name: "slider",
            description: "Adjusts one or more numeric values by moving labeled thumbs along a track.",
            variants: &["default", "pink"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["organic", "line", "segmented", "rubber"],
            }],
            usage: &[
                "Set range with SliderRange::new(min, max).with_step(step). Each entry in default_value creates a thumb. Use on_value_change for live output.",
            ],
            accessibility: &[
                "Label every thumb with thumb_label. Use SliderThumbLabel::ByIndex for distinct lower and upper bounds.",
            ],
            related: &["input", "adjuster", "progress"],
            rust_exports: &[
                "Slider",
                "SliderOutput",
                "SliderRow",
                "SliderWrapper",
                "SliderVariant",
                "SliderAppearance",
                "SliderOrientation",
                "SliderRange",
                "Direction",
                "SliderThumbLabel",
                "SliderRubberProfile",
            ],
            artwork_shape: "clover-soft",
        },
        "switch" => &ComponentGuide {
            name: "switch",
            description: "Turns a named binary setting on or off.",
            variants: &[],
            sizes: &[],
            configurable_radius: true,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["capsule", "rocker", "latch"],
            }],
            usage: &[
                "Use default_checked for a local setting. Pass checked and on_checked_change when the application owns the value.",
            ],
            accessibility: &[
                "Keep the setting name stable as the state changes and associate it with the switch. The checked state communicates whether it is on.",
            ],
            related: &["checkbox", "toggle", "field"],
            rust_exports: &["Switch", "SwitchRow", "SwitchAppearance"],
            artwork_shape: "flower-5",
        },
        "tabs" => &ComponentGuide {
            name: "tabs",
            description: "Switches between related content panels while keeping the available views visible.",
            variants: &[
                "notebook",
                "default",
                "pills",
                "underline",
                "lenses",
                "rail",
            ],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Match each TabsTrigger value to one TabsContent panel. Set default_value to the view readers should see first.",
            ],
            accessibility: &[
                "Give TabsList a descriptive accessible name and preserve the supplied trigger and panel relationships for keyboard navigation.",
            ],
            related: &["accordion", "toggle-group", "preview"],
            rust_exports: &[
                "Tabs",
                "TabsContent",
                "TabsList",
                "TabsTrigger",
                "TabsVariant",
                "TabsOrientation",
                "TabsActivationMode",
                "Direction",
            ],
            artwork_shape: "sunburst-24",
        },
        "toast" => &ComponentGuide {
            name: "toast",
            description: "Reports a brief outcome in a notification area without moving the user away from the current task.",
            variants: &["default", "cream", "danger"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["compact", "actionable", "receipt"],
            }],
            usage: &[
                "Mount ToastViewport inside ToastProvider. Show a controlled Toast in response to an action and sync dismissal through on_open_change.",
                "Set lifetime on ToastProvider or override it on a Toast. Use ToastLifetime::from_secs for timed dismissal or ToastLifetime::Persistent to wait for an explicit dismissal.",
            ],
            accessibility: &[
                "Keep ToastClose reachable. If you add ToastAction, describe the action with alt_text.",
            ],
            related: &["alert", "button", "spinner"],
            rust_exports: &[
                "Toast",
                "ToastAction",
                "ToastClose",
                "ToastDescription",
                "ToastIndicator",
                "ToastLifetime",
                "ToastProvider",
                "ToastTitle",
                "ToastViewport",
                "ToastVariant",
                "ToastAppearance",
                "ToastSwipeDirection",
                "ToastAnnounceType",
            ],
            artwork_shape: "crescent",
        },
        "toggle" => &ComponentGuide {
            name: "toggle",
            description: "Keeps a tool or preference pressed until the user switches it off.",
            variants: &["default", "pink", "circle", "pressed"],
            sizes: &[],
            configurable_radius: true,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["tool", "bookmark", "preference"],
            }],
            usage: &[
                "Use default_pressed for local state or pair pressed with on_pressed_change to keep a toolbar in sync with your document.",
            ],
            accessibility: &[
                "Keep the accessible name stable so aria-pressed communicates the changing state. Name icon-only toggles explicitly.",
            ],
            related: &["toggle-group", "switch", "button"],
            rust_exports: &["Toggle", "ToggleWell", "ToggleVariant", "ToggleAppearance"],
            artwork_shape: "star-4",
        },
        "toggle-group" => &ComponentGuide {
            name: "toggle-group",
            description: "Groups pressable choices that can allow one or several selected values.",
            variants: &["default", "pink", "circle", "pressed"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Mode",
                options: &["multiple", "single"],
            }],
            usage: &[
                "Choose Single for one selected value or Multiple for independent choices. Listen with on_value_change or on_values_change respectively.",
            ],
            accessibility: &[
                "Name the group and every item, especially when choices use icons, and preserve the supplied pressed states and keyboard behavior.",
            ],
            related: &["toggle", "button-group", "radio-group"],
            rust_exports: &[
                "ToggleGroup",
                "ToggleGroupItem",
                "ToggleGroupMode",
                "ToggleGroupOrientation",
                "Direction",
            ],
            artwork_shape: "aster-9",
        },
        _ => return None,
    })
}

fn calendar_selection(value: &str) -> (CalendarSelection, &'static str) {
    match value {
        "range" => (
            CalendarSelection::Range(None),
            "CalendarSelection::Range(None)",
        ),
        "multiple" => (
            CalendarSelection::Multiple(vec![]),
            "CalendarSelection::Multiple(vec![])",
        ),
        _ => (
            CalendarSelection::Single(None),
            "CalendarSelection::Single(None)",
        ),
    }
}

fn week_numbers(value: &str) -> bool {
    value == "true"
}

fn field_appearance(value: &str) -> &'static str {
    match value {
        "editorial" => "Editorial",
        "inset" => "Inset",
        _ => "Contour",
    }
}

fn dialog_appearance(value: &str) -> &'static str {
    match value {
        "editor" => "Editor",
        "exhibit" => "Exhibit",
        _ => "Confirmation",
    }
}

fn dialog_appearance_value(value: &str) -> DialogAppearance {
    match value {
        "editor" => DialogAppearance::Editor,
        "exhibit" => DialogAppearance::Exhibit,
        _ => DialogAppearance::Confirmation,
    }
}

fn navigation_menu_appearance(value: &str) -> &'static str {
    match value {
        "directory" => "Directory",
        "compact" => "Compact",
        _ => "Shelf",
    }
}

fn radio_group_appearance(value: &str) -> &'static str {
    match value {
        "card" => "Card",
        "chip" => "Chip",
        _ => "Row",
    }
}

fn selector_size(value: &str) -> &'static str {
    match value {
        "sm" => "Sm",
        "lg" => "Lg",
        _ => "Default",
    }
}

fn slider_variant(value: &str) -> &'static str {
    match value {
        "pink" => "Pink",
        _ => "Default",
    }
}

fn slider_appearance(value: &str) -> &'static str {
    match value {
        "line" => "Line",
        "segmented" => "Segmented",
        "rubber" => "Rubber",
        _ => "Organic",
    }
}

fn switch_appearance(value: &str) -> &'static str {
    match value {
        "rocker" => "Rocker",
        "latch" => "Latch",
        _ => "Capsule",
    }
}

fn tabs_variant(value: &str) -> &'static str {
    match value {
        "pills" => "Pills",
        "underline" => "Underline",
        "lenses" => "Lenses",
        "notebook" => "Notebook",
        "rail" => "Rail",
        _ => "Default",
    }
}

fn toast_variant(value: &str) -> &'static str {
    match value {
        "cream" => "Cream",
        "danger" => "Danger",
        _ => "Default",
    }
}

fn toast_appearance(value: &str) -> &'static str {
    match value {
        "actionable" => "Actionable",
        "receipt" => "Receipt",
        _ => "Compact",
    }
}

fn toggle_variant(value: &str) -> &'static str {
    match value {
        "pink" => "Pink",
        "circle" => "Circle",
        "pressed" => "Pressed",
        _ => "Default",
    }
}

fn toggle_appearance(value: &str) -> &'static str {
    match value {
        "bookmark" => "Bookmark",
        "preference" => "Preference",
        _ => "Tool",
    }
}

fn toggle_group_mode(value: &str) -> &'static str {
    match value {
        "single" => "Single",
        _ => "Multiple",
    }
}

fn radius_code(radius: Option<ControlRadius>) -> String {
    radius.map_or_else(
        || "None".to_owned(),
        |r| format!("Some(ControlRadius::{r:?})"),
    )
}

pub(super) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "alert-dialog" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "calendar" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        Calendar { default_selection: $selection, show_week_number: $weeks }
    }
}"#.replace("$selection", calendar_selection(&config.secondary).1)
            .replace("$weeks", &format!("{:?}", week_numbers(&config.appearance))),
        "combobox" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "command" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "context-menu" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "date-picker" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        DatePicker {
            default_selection: $selection,
            appearance: $appearance,
            radius: $radius,
        }
    }
}"#.replace("$selection", calendar_selection(&config.secondary).1)
            .replace("$appearance", &format!("FieldAppearance::{}", field_appearance(&config.appearance)))
            .replace("$radius", &radius_code(config.radius)),
        "dialog" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        Dialog {
            DialogTrigger { style: "padding:0.6rem 1rem;border:1px solid var(--v-border);border-radius:var(--r-pill);cursor:pointer", "Review reminder" }
            DialogContent {
                appearance: $appearance,
                DialogHeader { DialogTitle { "Writing time" } }
                DialogDescription { "Your next writing session starts at nine." }
                DialogFooter { DialogClose { "Got it" } }
            }
        }
    }
}"#.replace("$appearance", &format!("DialogAppearance::{}", dialog_appearance(&config.appearance))),
        "dropdown-menu" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "menubar" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "navigation-menu" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        NavigationMenu { appearance: $appearance, aria_label: "Component guides",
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
}"#.replace("$appearance", &format!("NavigationMenuAppearance::{}", navigation_menu_appearance(&config.variant))),
        "radio-group" => {
            let appearance_attr = match config.appearance.as_str() {
                "card" => "card",
                "chip" => "chip",
                _ => "row",
            };
            let description_line = if appearance_attr == "chip" {
                ""
            } else {
                "\n                            small { \"{description}\" }"
            };
            r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| Some("notes".to_owned()));
    let choices = [
        ("notes", "Working notes", "A useful trail of decisions, questions, and next steps."),
        ("sketches", "Quick sketches", "Make space for rough ideas before the details settle."),
        ("links", "Reading list", "Keep the sources you want to return to close at hand."),
    ];
    let selected_label = choices
        .iter()
        .find(|(id, _, _)| selected.read().as_deref() == Some(*id))
        .map(|(_, label, _)| label.to_ascii_lowercase())
        .unwrap_or_else(|| "working notes".to_owned());
    rsx! {
        section { class: "v-choice-example", "data-choice-example": "radio-group",
            header {
                strong { "Choose a starting point" }
                p { "Choose one way to open your next project." }
            }
            RadioGroup {
                class: "v-choice-options",
                "data-approach": "$approach",
                appearance: Some(RadioGroupAppearance::$appearance),
                size: Some(SelectorSize::$size),
                radius: $radius,
                value: selected,
                on_value_change: move |next: Option<String>| {
                    if next.is_some() {
                        selected.set(next);
                    }
                },
                aria_label: "Project starting point",
                for (id, label, description) in choices {
                    RadioGroupItem { key: "{id}", value: id,
                        RadioGroupBody {
                            b { "{label}" }$description
                        }
                    }
                }
            }
            p { class: "v-choice-result", role: "status",
                "Your project opens with {selected_label}."
            }
        }
    }
}"#
            .replace("$approach", appearance_attr)
            .replace("$appearance", radio_group_appearance(&config.appearance))
            .replace("$size", selector_size(&config.size))
            .replace("$radius", &radius_code(config.radius))
            .replace("$description", description_line)
        }
        "select" => {
            let template = match config.variant.as_str() {
                "action" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut schedule = use_signal(|| Some("Daily".to_owned()));
    let mut receipt = use_signal(String::new);
    let label = schedule().unwrap_or_default();
    rsx! {
        div { class: "v-form-example", "data-form-example": "select",
            div { class: "v-form-example__selection-action",
                div { style: "display:grid;gap:8px;min-width:0",
                    Label { r#for: "rhythm-select", "Review rhythm" }
                    Select {
                        value: schedule,
                        on_value_change: move |next| {
                            receipt.set(String::new());
                            schedule.set(next);
                        },
                        SelectTrigger {
                            id: "rhythm-select",
                            appearance: $appearance,
                            radius: $radius,
                            SelectValue { placeholder: "Choose a rhythm", {schedule()} }
                        }
                        SelectContent {
                            SelectGroup {
                                SelectLabel { "Reflection schedule" }
                                SelectItem { value: "Daily", adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Daily" }
                                SelectItem { value: "Weekly", adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Weekly" }
                                SelectItem { value: "Monthly", disabled: true, adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Monthly · unavailable" }
                                SelectItem { value: "Off", adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Off" }
                            }
                        }
                    }
                }
                Button {
                    "data-stable-hit": "",
                    aria_label: "Apply rhythm",
                    onclick: move |_| receipt.set(format!("Applied locally: {label}.")),
                    "Apply"
                    Icon { icon: icons::CHECK, size: IconSize::Sm, aria_hidden: "true" }
                }
            }
            p { role: "status", class: "v-form-example__status",
                if receipt().is_empty() { "Selected: {label}." } else { "{receipt}" }
            }
        }
    }
}"#,
                "rich" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut schedule = use_signal(|| Some("Daily".to_owned()));
    let options = [
        ("Daily", "Daily", "A small reflection at the end of each day.", icons::SUN, false),
        ("Weekly", "Weekly", "Leave room for work; review the week together.", icons::CALENDAR, false),
        ("Monthly", "Monthly · unavailable", "Not available in this demonstration.", icons::CALENDAR, true),
        ("Off", "Off", "Review only when you choose to.", icons::PAUSE, false),
    ];
    rsx! {
        div { class: "v-form-example", "data-form-example": "select",
            Label { r#for: "rhythm-select", "Review rhythm" }
            Select {
                value: schedule,
                on_value_change: move |next| schedule.set(next),
                SelectTrigger {
                    id: "rhythm-select",
                    appearance: $appearance,
                    radius: $radius,
                    SelectValue { placeholder: "Choose a rhythm", {schedule()} }
                }
                SelectContent {
                    SelectGroup {
                        SelectLabel { "Reflection schedule" }
                        for (val, label, desc, icon, disabled) in options {
                            SelectItem {
                                key: "{val}",
                                value: val,
                                disabled,
                                show_indicator: true,
                                adornment: Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
                                    icon: Some(icon),
                                    show_background: Some(false),
                                    ..Default::default()
                                })),
                                description: Some(desc.to_owned()),
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}"#,
                _ => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut schedule = use_signal(|| Some("Daily".to_owned()));
    rsx! {
        div { class: "v-form-example", "data-form-example": "select",
            Label { r#for: "rhythm-select", "Review rhythm" }
            Select {
                value: schedule,
                on_value_change: move |next| schedule.set(next),
                SelectTrigger {
                    id: "rhythm-select",
                    appearance: $appearance,
                    radius: $radius,
                    SelectValue { placeholder: "Choose a rhythm", {schedule()} }
                }
                SelectContent {
                    SelectGroup {
                        SelectLabel { "Reflection schedule" }
                        SelectItem { value: "Daily", adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Daily" }
                        SelectItem { value: "Weekly", adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Weekly" }
                        SelectItem { value: "Monthly", disabled: true, adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Monthly · unavailable" }
                        SelectItem { value: "Off", adornment: Some(ItemAdornmentValue::None), show_indicator: true, "Off" }
                    }
                }
            }
        }
    }
}"#,
            };
            template
                .replace("$appearance", &format!("FieldAppearance::{}", field_appearance(&config.appearance)))
                .replace("$radius", &radius_code(config.radius))
        }
        "slider" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut volume = use_signal(|| 45.0);
    rsx! {
        SliderWrapper {
            SliderRow { Label { "Volume" } SliderOutput { "{volume}%" } }
            Slider {
                variant: $variant,
                appearance: $appearance,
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
}"#.replace("$variant", &format!("SliderVariant::{}", slider_variant(&config.variant)))
            .replace("$appearance", &format!("SliderAppearance::{}", slider_appearance(&config.appearance))),
        "switch" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut enabled = use_signal(|| true);
    let id = "quiet-hours";
    rsx! {
        section { class: "v-choice-example", "data-choice-example": "switch",
            header {
                strong { "Make room for focus" }
                p { "One setting, applied immediately." }
            }
            SwitchRow { r#for: id,
                b { "Quiet hours" }
                small { "Pause non-essential alerts while you work." }
                Switch {
                    id,
                    appearance: $appearance,
                    radius: $radius,
                    checked: enabled,
                    on_checked_change: move |next| enabled.set(next),
                }
            }
            p { class: "v-choice-result", role: "status",
                if enabled() {
                    "On · Non-essential alerts are paused."
                } else {
                    "Off · All alerts can come through."
                }
            }
        }
    }
}"#.replace("$appearance", &format!("SwitchAppearance::{}", switch_appearance(&config.appearance)))
            .replace("$radius", &radius_code(config.radius)),
        "tabs" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        Tabs { variant: $variant, default_value: "drafts".to_owned(),
            TabsList { aria_label: "Notebook views",
                TabsTrigger { value: "drafts".to_owned(), "Drafts" }
                TabsTrigger { value: "sent".to_owned(), "Sent" }
            }
            TabsContent { value: "drafts".to_owned(), "Two notes in progress" }
            TabsContent { value: "sent".to_owned(), "One note shared" }
        }
    }
}"#.replace("$variant", &format!("TabsVariant::{}", tabs_variant(&config.variant))),
        "toast" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        ToastProvider {
            lifetime: ToastLifetime::from_secs(5),
            Button { onclick: move |_| open.set(true), "Save note" }
            Toast {
                open,
                on_open_change: move |next| open.set(next),
                variant: $variant,
                appearance: $appearance,
                ToastTitle { "Note saved locally" }
                ToastClose { aria_label: "Dismiss notification" }
            }
            ToastViewport {}
        }
    }
}"#.replace("$variant", &format!("ToastVariant::{}", toast_variant(&config.variant)))
            .replace("$appearance", &format!("ToastAppearance::{}", toast_appearance(&config.appearance))),
        "toggle" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        Toggle {
            variant: $variant,
            appearance: $appearance,
            radius: $radius,
            aria_label: "Bookmark",
            Icon { icon: icons::STAR, aria_hidden: "true" }
        }
    }
}"#.replace("$variant", &format!("ToggleVariant::{}", toggle_variant(&config.variant)))
            .replace("$appearance", &format!("ToggleAppearance::{}", toggle_appearance(&config.appearance)))
            .replace("$radius", &radius_code(config.radius)),
        "toggle-group" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        ToggleGroup {
            aria_label: "Text formatting",
            mode: $mode,
            variant: $variant,
            ToggleGroupItem { value: "bold", aria_label: "Bold", strong { "B" } }
            ToggleGroupItem { value: "italic", aria_label: "Italic", em { "I" } }
        }
    }
}"#.replace("$variant", &format!("ToggleVariant::{}", toggle_variant(&config.variant)))
            .replace("$mode", &format!("ToggleGroupMode::{}", toggle_group_mode(&config.secondary))),
        _ => String::new(),
    }
}

/// Renders viewport-anchored overlay controls inline so popovers use the host viewport.
pub(super) fn render_inline(name: &str, config: &PreviewConfig, compact: bool) -> Option<Element> {
    match name {
        "alert-dialog" => Some(rsx! { AlertDialogDemo {} }),
        "date-picker" => {
            let (default_selection, _) = calendar_selection(&config.secondary);
            let appearance = match config.appearance.as_str() {
                "editorial" => FieldAppearance::Editorial,
                "inset" => FieldAppearance::Inset,
                _ => FieldAppearance::Contour,
            };
            let radius = config.radius;
            let key = format!(
                "{}-{}-{:?}-{}",
                config.secondary, config.appearance, radius, config.revision
            );
            Some(rsx! {
                div {
                    key: "{key}",
                    style: "display:flex;justify-content:center;width:100%;max-width:100%;min-width:0;box-sizing:border-box;",
                    div { style: "display:flex;flex-direction:column;align-items:stretch;width:100%;max-width:26rem;min-width:0;",
                        DatePicker {
                            default_selection,
                            appearance,
                            radius,
                        }
                    }
                }
            })
        }
        "dialog" => Some(rsx! {
            DialogDemo {
                appearance: dialog_appearance_value(&config.appearance),
                compact,
            }
        }),
        _ => None,
    }
}

#[component]
fn AlertDialogDemo() -> Element {
    let mut discarded = use_signal(|| false);
    rsx! {
        div { style: "display:grid;justify-items:start;gap:12px;",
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
                Meta { role: "status", aria_live: "polite", "Draft discarded in this example." }
            }
        }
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
    let form_id = "docs-dialog-editor-form";
    let input_id = "docs-dialog-editor-name";
    let status_prefix = if kept() {
        "Kept in this sample collection."
    } else {
        "Not yet kept."
    };

    rsx! {
        div { class: "v-dialog-example", style: "width:100%;box-sizing:border-box;",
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
