//! One specimen per component, named after its upstream file. `tools/parity/specimens` holds the
//! same specimens written against upstream; change both together.

use dioxus::prelude::*;

macro_rules! specimens {
    ($($name:literal => $module:ident,)*) => {
        $(mod $module;)*

        /// Names in display order.
        pub const NAMES: &[&str] = &[$($name),*];

        /// Every variant, size and state of one component.
        #[component]
        pub fn Specimen(name: String) -> Element {
            match name.as_str() {
                $($name => rsx! { $module::Specimen {} },)*
                _ => rsx! { "No specimen named {name}" },
            }
        }
    };
}

specimens! {
    "accordion" => accordion,
    "action-dock" => action_dock,
    "activity-feed" => activity_feed,
    "agent-chat" => agent_chat,
    "agent-state" => agent_state,
    "alert" => alert,
    "alert-dialog" => alert_dialog,
    "animated-icon" => animated_icon,
    "animated-number" => animated_number,
    "aspect-ratio" => aspect_ratio,
    "assembly-part" => assembly_part,
    "attachment" => attachment,
    "avatar" => avatar,
    "badge" => badge,
    "bento-builder" => bento_builder,
    "bento-grid" => bento_grid,
    "breadcrumb" => breadcrumb,
    "bubble" => bubble,
    "button" => button,
    "button-group" => button_group,
    "buy-me-coffee" => buy_me_coffee,
    "calendar" => calendar,
    "card" => card,
    "carousel" => carousel,
    "checkbox" => checkbox,
    "collapsible" => collapsible,
    "combobox" => combobox,
    "command" => command,
    "compact-dashboard" => compact_dashboard,
    "context-menu" => context_menu,
    "conversation-panel" => conversation_panel,
    "data-table" => data_table,
    "date-picker" => date_picker,
    "dialog" => dialog,
    "direction" => direction,
    "dock" => dock,
    "drawer" => drawer,
    "dropdown-menu" => dropdown_menu,
    "dropzone" => dropzone,
    "empty" => empty,
    "field" => field,
    "flow" => flow,
    "focus-session" => focus_session,
    "hero-button" => hero_button,
    "hover-card" => hover_card,
    "icon" => icon,
    "input" => input,
    "input-group" => input_group,
    "input-otp" => input_otp,
    "invite-card" => invite_card,
    "item" => item,
    "item-adornment" => item_adornment,
    "kbd" => kbd,
    "label" => label,
    "linear-modal" => linear_modal,
    "living-link" => living_link,
    "marker" => marker,
    "menubar" => menubar,
    "message" => message,
    "message-scroller" => message_scroller,
    "milestone-path" => milestone_path,
    "motion-drawer" => motion_drawer,
    "multi-select" => multi_select,
    "native-select" => native_select,
    "navigation-menu" => navigation_menu,
    "number-input" => number_input,
    "option-wheel" => option_wheel,
    "organism-assembly" => organism_assembly,
    "organism-composition" => organism_composition,
    "pagination" => pagination,
    "popover" => popover,
    "presence" => presence,
    "profile-card" => profile_card,
    "progress" => progress,
    "questionnaire" => questionnaire,
    "radio-group" => radio_group,
    "reading-trail" => reading_trail,
    "resizable" => resizable,
    "scroll-area" => scroll_area,
    "select" => select,
    "separator" => separator,
    "shape" => shape,
    "sheet" => sheet,
    "sidebar" => sidebar,
    "skeleton" => skeleton,
    "slider" => slider,
    "spinner" => spinner,
    "swapy" => swapy,
    "switch" => switch,
    "table" => table,
    "tabs" => tabs,
    "textarea" => textarea,
    "theme-toggle" => theme_toggle,
    "toast" => toast,
    "toggle" => toggle,
    "toggle-group" => toggle_group,
    "tooltip" => tooltip,
    "tree" => tree,
    "typography" => typography,
}
