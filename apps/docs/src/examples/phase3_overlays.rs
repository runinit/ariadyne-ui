//! Live examples and Rust source for overlays and selection controls.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
use ariadyne_ui::{
    Slot,
    theme::{ThemeMode, paper_theme, resolve_theme, use_theme},
    ui::{
        AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
        AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
        AlertDialogTrigger, Button, ButtonType, ButtonVariant, CalendarDate, CalendarMark,
        CalendarMode, CalendarSelection, ControlRadius, DateMatcher, DatePicker,
        DatePickerCalendarProps, DateRange, Dialog, DialogAppearance, DialogBody, DialogClose,
        DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger,
        FieldAppearance, Icon, Input, Label, Meta, format_date_default, icons,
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
                ExtraControl {
                    key: "tone",
                    label: "Week numbers",
                    options: &["hide", "show"],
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
                options: &[
                    "organic",
                    "line",
                    "segmented",
                    "rubber",
                    "range",
                    "vertical",
                ],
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
            variants: &["cream", "default", "danger"],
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
        "" | "cream" => "Cream",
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
        "combobox" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "command" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "context-menu" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "date-picker" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let default_selection = $selection;
    let appearance = $appearance;
    let radius = $radius;
    let weeks = $weeks;
    let compact = false;
    let single = use_signal(|| CalendarSelection::Single(None));
    let range = use_signal(|| CalendarSelection::Range(None));
    let multiple = use_signal(|| CalendarSelection::Multiple(Vec::new()));
    let mode = default_selection.mode();
    let (mut selection, title, label, placeholder, cue, help, empty) = match mode {
        CalendarMode::Single => (
            single,
            "Make time for a conversation",
            "Appointment day",
            "Choose an appointment day",
            "Try choosing the 18th, when the studio review is scheduled.",
            "Choose one day. Escape closes the calendar.",
            "No appointment day chosen yet.",
        ),
        CalendarMode::Range => (
            range,
            "Leave room for a short break",
            "Time away",
            "Choose dates for a break",
            "Try 29 September to 3 October. The 20th is unavailable.",
            "Choose a start and an end. At least one night.",
            "No break dates chosen yet.",
        ),
        CalendarMode::Multiple => (
            multiple,
            "Find your weekly rhythm",
            "Focus days",
            "Choose your focus days",
            "Try adding and removing dates. A sixth day starts a new set.",
            "Choose separate days, then select Done.",
            "No focus days chosen yet.",
        ),
    };
    let status = match selection() {
        CalendarSelection::Single(Some(date)) => {
            let review = if CalendarDate::new(2026, 9, 18) == Some(date) { " · Studio review" } else { "" };
            format!("Appointment · {}{review}", format_date_default(date))
        }
        CalendarSelection::Range(Some(DateRange { from: Some(from), to })) => match to {
            Some(to) => format!("{} → {}", format_date_default(from), format_date_default(to)),
            None => format!("{} · Choose an end date", format_date_default(from)),
        },
        CalendarSelection::Multiple(dates) if !dates.is_empty() => format!(
            "{} focus days · {}",
            dates.len(),
            dates.into_iter().map(format_date_default).collect::<Vec<_>>().join(" · ")
        ),
        _ => empty.to_owned(),
    };
    let field_id = format!("appointment-date-{}", dioxus::dioxus_core::current_scope_id().0);
    let help_id = format!("{field_id}-help");
    let calendar_props = DatePickerCalendarProps {
        default_month: CalendarDate::new(2026, 9, 1),
        today: CalendarDate::new(2026, 9, 10),
        disabled_dates: CalendarDate::new(2026, 9, 20).into_iter().map(DateMatcher::Date).collect(),
        show_week_number: weeks,
        marks: [("2026-09-18".to_owned(), CalendarMark::Olive)].into(),
        max: match mode {
            CalendarMode::Single => None,
            CalendarMode::Range => Some(14),
            CalendarMode::Multiple => Some(5),
        },
        exclude_disabled: mode == CalendarMode::Range,
        reset_on_select: mode == CalendarMode::Range,
        ..Default::default()
    };
    rsx! {
        div { class: "v-calendar-example",
            if !compact {
                div { class: "v-calendar-example__intro",
                    h3 { "{title}" }
                    p { "{cue}" }
                }
            }
            div { style: "display:grid;gap:var(--s-2);min-width:0",
                Label { r#for: field_id.clone(), "{label}" }
                DatePicker {
                    key: "{mode.as_str()}",
                    default_selection: $selection,
                    selection,
                    on_selection_change: move |next| selection.set(next),
                    appearance,
                    radius,
                    placeholder,
                    calendar_props,
                    style: "width:100%",
                    trigger_attributes: vec![
                        Attribute::new("id", field_id, None, false),
                        Attribute::new("aria-describedby", help_id.clone(), None, false),
                        Attribute::new("style", "width:100%", None, false),
                    ],
                }
                p { id: help_id, class: "v-form-example__hint", "{help}" }
            }
            div { class: "v-calendar-example__summary",
                p { role: "status", "{status}" }
            }
        }
    }
}"#.replace("$selection", calendar_selection(&config.secondary).1)
            .replace("$appearance", &format!("FieldAppearance::{}", field_appearance(&config.appearance)))
            .replace("$radius", &radius_code(config.radius))
            .replace("$weeks", if config.tone == "show" { "true" } else { "false" }),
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
        "dropdown-menu" => r#"use ariadyne_ui::{Slot, ui::{Meta, *}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "menubar" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
            r#"use ariadyne_ui::ui::{Meta, *};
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
        "select" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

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
pub fn Example() -> Element {
    let variant = $variant.to_owned();
    let appearance = $appearance;
    let radius = $radius;
    let compact = false;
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
}"#.replace("$variant", &format!("{:?}", config.variant))
            .replace("$appearance", &format!("FieldAppearance::{}", field_appearance(&config.appearance)))
            .replace("$radius", &radius_code(config.radius)),
        "slider" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let variant = $variant;
    let appearance = $appearance;
    let approach = $approach.to_owned();
    let compact = false;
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
}"#.replace("$variant", &format!("SliderVariant::{}", slider_variant(&config.variant)))
            .replace("$appearance", &format!("SliderAppearance::{}", slider_appearance(&config.appearance)))
            .replace("$approach", &format!("{:?}", config.appearance)),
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
    let variant = $variant;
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
}"#.replace("$variant", &format!("TabsVariant::{}", tabs_variant(&config.variant))),
        "toast" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let variant = $variant;
    let appearance = $appearance;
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
}"#.replace("$variant", &format!("ToastVariant::{}", toast_variant(&config.variant)))
            .replace("$appearance", &format!("ToastAppearance::{}", toast_appearance(&config.appearance))),
        "toggle" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let variant = $variant;
    let appearance = $appearance;
    let radius = $radius;
    let compact = false;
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
}"#.replace("$variant", &format!("ToggleVariant::{}", toggle_variant(&config.variant)))
            .replace("$appearance", &format!("ToggleAppearance::{}", toggle_appearance(&config.appearance)))
            .replace("$radius", &radius_code(config.radius)),
        "toggle-group" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let variant = $variant;
    let mode = $mode;
    let mut single = use_signal(|| Some("bold".to_owned()));
    let mut multiple = use_signal(|| vec!["bold".to_owned(), "italic".to_owned()]);
    let active = |name: &str| match mode {
        ToggleGroupMode::Single => single.read().as_deref() == Some(name),
        ToggleGroupMode::Multiple => multiple.read().iter().any(|value| value == name),
    };
    let weight = if active("bold") { 700 } else { 400 };
    let font_style = if active("italic") { "italic" } else { "normal" };
    let decoration = if active("underline") { "underline" } else { "none" };
    let selected = [("bold", "Bold"), ("italic", "Italic"), ("underline", "Underline")]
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
            Some(rsx! {
                DatePickerDemo {
                    key: "{config.revision}",
                    default_selection,
                    appearance,
                    radius: config.radius,
                    weeks: config.tone == "show",
                    compact,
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
fn DatePickerDemo(
    default_selection: CalendarSelection,
    appearance: FieldAppearance,
    radius: Option<ControlRadius>,
    weeks: bool,
    compact: bool,
) -> Element {
    let single = use_signal(|| CalendarSelection::Single(None));
    let range = use_signal(|| CalendarSelection::Range(None));
    let multiple = use_signal(|| CalendarSelection::Multiple(Vec::new()));
    let mode = default_selection.mode();
    let (mut selection, title, label, placeholder, cue, help, empty) = match mode {
        CalendarMode::Single => (
            single,
            "Make time for a conversation",
            "Appointment day",
            "Choose an appointment day",
            "Try choosing the 18th, when the studio review is scheduled.",
            "Choose one day. Escape closes the calendar.",
            "No appointment day chosen yet.",
        ),
        CalendarMode::Range => (
            range,
            "Leave room for a short break",
            "Time away",
            "Choose dates for a break",
            "Try 29 September to 3 October. The 20th is unavailable.",
            "Choose a start and an end. At least one night.",
            "No break dates chosen yet.",
        ),
        CalendarMode::Multiple => (
            multiple,
            "Find your weekly rhythm",
            "Focus days",
            "Choose your focus days",
            "Try adding and removing dates. A sixth day starts a new set.",
            "Choose separate days, then select Done.",
            "No focus days chosen yet.",
        ),
    };
    let status = match selection() {
        CalendarSelection::Single(Some(date)) => {
            let review = if CalendarDate::new(2026, 9, 18) == Some(date) {
                " · Studio review"
            } else {
                ""
            };
            format!("Appointment · {}{review}", format_date_default(date))
        }
        CalendarSelection::Range(Some(DateRange {
            from: Some(from),
            to,
        })) => match to {
            Some(to) => format!(
                "{} → {}",
                format_date_default(from),
                format_date_default(to)
            ),
            None => format!("{} · Choose an end date", format_date_default(from)),
        },
        CalendarSelection::Multiple(dates) if !dates.is_empty() => format!(
            "{} focus days · {}",
            dates.len(),
            dates
                .into_iter()
                .map(format_date_default)
                .collect::<Vec<_>>()
                .join(" · ")
        ),
        _ => empty.to_owned(),
    };
    let field_id = format!(
        "appointment-date-{}",
        dioxus::dioxus_core::current_scope_id().0
    );
    let help_id = format!("{field_id}-help");
    let calendar_props = DatePickerCalendarProps {
        default_month: CalendarDate::new(2026, 9, 1),
        today: CalendarDate::new(2026, 9, 10),
        disabled_dates: CalendarDate::new(2026, 9, 20)
            .into_iter()
            .map(DateMatcher::Date)
            .collect(),
        show_week_number: weeks,
        marks: [("2026-09-18".to_owned(), CalendarMark::Olive)].into(),
        max: match mode {
            CalendarMode::Single => None,
            CalendarMode::Range => Some(14),
            CalendarMode::Multiple => Some(5),
        },
        exclude_disabled: mode == CalendarMode::Range,
        reset_on_select: mode == CalendarMode::Range,
        ..Default::default()
    };
    rsx! {
        div { class: "v-calendar-example",
            if !compact {
                div { class: "v-calendar-example__intro",
                    h3 { "{title}" }
                    p { "{cue}" }
                }
            }
            div { style: "display:grid;gap:var(--s-2);min-width:0",
                Label { r#for: field_id.clone(), "{label}" }
                DatePicker {
                    key: "{mode.as_str()}",
                    default_selection,
                    selection,
                    on_selection_change: move |next| selection.set(next),
                    appearance,
                    radius,
                    placeholder,
                    calendar_props,
                    style: "width:100%",
                    trigger_attributes: vec![
                        Attribute::new("id", field_id, None, false),
                        Attribute::new("aria-describedby", help_id.clone(), None, false),
                        Attribute::new("style", "width:100%", None, false),
                    ],
                }
                p { id: help_id, class: "v-form-example__hint", "{help}" }
            }
            div { class: "v-calendar-example__summary",
                p { role: "status", "{status}" }
            }
        }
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
