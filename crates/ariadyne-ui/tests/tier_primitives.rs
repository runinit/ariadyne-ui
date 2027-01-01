//! Integration tests for the `primitives` feature tier.

#[path = "common/mod.rs"]
mod common;

#[path = "tiers/primitives/accordion.rs"]
mod accordion;
#[path = "tiers/primitives/activity_calendar.rs"]
mod activity_calendar;
#[path = "tiers/primitives/adjuster.rs"]
mod adjuster;
#[path = "tiers/primitives/agent_state.rs"]
mod agent_state;
#[path = "tiers/primitives/alert.rs"]
mod alert;
#[path = "tiers/primitives/animated_icon.rs"]
mod animated_icon;
#[path = "tiers/primitives/animated_number.rs"]
mod animated_number;
#[path = "tiers/primitives/annotated_text.rs"]
mod annotated_text;
#[path = "tiers/primitives/applied_filters.rs"]
mod applied_filters;
#[path = "tiers/primitives/aspect_ratio.rs"]
mod aspect_ratio;
#[path = "tiers/primitives/attachment.rs"]
mod attachment;
#[path = "tiers/primitives/avatar.rs"]
mod avatar;
#[path = "tiers/primitives/badge.rs"]
mod badge;
#[path = "tiers/primitives/border_beam.rs"]
mod border_beam;
#[path = "tiers/primitives/bottom_nav.rs"]
mod bottom_nav;
#[path = "tiers/primitives/breadcrumb.rs"]
mod breadcrumb;
#[path = "tiers/primitives/bubble.rs"]
mod bubble;
#[path = "tiers/primitives/bulk_action_bar.rs"]
mod bulk_action_bar;
#[path = "tiers/primitives/button.rs"]
mod button;
#[path = "tiers/primitives/button_group.rs"]
mod button_group;
#[path = "tiers/primitives/buy_me_coffee.rs"]
mod buy_me_coffee;
#[path = "tiers/primitives/calendar.rs"]
mod calendar;
#[path = "tiers/primitives/card.rs"]
mod card;
#[path = "tiers/primitives/checkbox.rs"]
mod checkbox;
#[path = "tiers/primitives/circuit_board.rs"]
mod circuit_board;
#[path = "tiers/primitives/code_block.rs"]
mod code_block;
#[path = "tiers/primitives/code_comparison.rs"]
mod code_comparison;
#[path = "tiers/primitives/collapsible.rs"]
mod collapsible;
#[path = "tiers/primitives/color_contrast.rs"]
mod color_contrast;
#[path = "tiers/primitives/color_field.rs"]
mod color_field;
#[path = "tiers/primitives/color_swatch.rs"]
mod color_swatch;
#[path = "tiers/primitives/color_swatch_picker.rs"]
mod color_swatch_picker;
#[path = "tiers/primitives/dashboard.rs"]
mod dashboard;
#[path = "tiers/primitives/direction.rs"]
mod direction;
#[path = "tiers/primitives/dock.rs"]
mod dock;
#[path = "tiers/primitives/dropzone.rs"]
mod dropzone;
#[path = "tiers/primitives/empty.rs"]
mod empty;
#[path = "tiers/primitives/field.rs"]
mod field;
#[path = "tiers/primitives/form_state.rs"]
mod form_state;
#[path = "tiers/primitives/form_wizard.rs"]
mod form_wizard;
#[path = "tiers/primitives/hero_button.rs"]
mod hero_button;
#[path = "tiers/primitives/hold_button.rs"]
mod hold_button;
#[path = "tiers/primitives/icon.rs"]
mod icon;
#[path = "tiers/primitives/input.rs"]
mod input;
#[path = "tiers/primitives/input_group.rs"]
mod input_group;
#[path = "tiers/primitives/input_otp.rs"]
mod input_otp;
#[path = "tiers/primitives/item.rs"]
mod item;
#[path = "tiers/primitives/kbd.rs"]
mod kbd;
#[path = "tiers/primitives/label.rs"]
mod label;
#[path = "tiers/primitives/layout.rs"]
mod layout;
#[path = "tiers/primitives/living_link.rs"]
mod living_link;
#[path = "tiers/primitives/login.rs"]
mod login;
#[path = "tiers/primitives/marker.rs"]
mod marker;
#[path = "tiers/primitives/message.rs"]
mod message;
#[path = "tiers/primitives/message_scroller.rs"]
mod message_scroller;
#[path = "tiers/primitives/meter.rs"]
mod meter;
#[path = "tiers/primitives/native_select.rs"]
mod native_select;
#[path = "tiers/primitives/number_input.rs"]
mod number_input;
#[path = "tiers/primitives/order.rs"]
mod order;
#[path = "tiers/primitives/pagination.rs"]
mod pagination;
#[path = "tiers/primitives/pattern_background.rs"]
mod pattern_background;
#[path = "tiers/primitives/presence.rs"]
mod presence;
#[path = "tiers/primitives/presentation_density.rs"]
mod presentation_density;
#[path = "tiers/primitives/progress.rs"]
mod progress;
#[path = "tiers/primitives/radio_group.rs"]
mod radio_group;
#[path = "tiers/primitives/rating.rs"]
mod rating;
#[path = "tiers/primitives/reading_trail.rs"]
mod reading_trail;
#[path = "tiers/primitives/resizable.rs"]
mod resizable;
#[path = "tiers/primitives/resources.rs"]
mod resources;
#[path = "tiers/primitives/roving.rs"]
mod roving;
#[path = "tiers/primitives/saved_view_picker.rs"]
mod saved_view_picker;
#[path = "tiers/primitives/scroll_area.rs"]
mod scroll_area;
#[path = "tiers/primitives/search_highlight.rs"]
mod search_highlight;
#[path = "tiers/primitives/separator.rs"]
mod separator;
#[path = "tiers/primitives/shape.rs"]
mod shape;
#[path = "tiers/primitives/sidebar.rs"]
mod sidebar;
#[path = "tiers/primitives/skeleton.rs"]
mod skeleton;
#[path = "tiers/primitives/slider.rs"]
mod slider;
#[path = "tiers/primitives/spinner.rs"]
mod spinner;
#[path = "tiers/primitives/ssr_hydration.rs"]
mod ssr_hydration;
#[path = "tiers/primitives/switch.rs"]
mod switch;
#[path = "tiers/primitives/table.rs"]
mod table;
#[path = "tiers/primitives/tabs.rs"]
mod tabs;
#[path = "tiers/primitives/textarea.rs"]
mod textarea;
#[path = "tiers/primitives/theme_toggle.rs"]
mod theme_toggle;
#[path = "tiers/primitives/theme_tokens_drift.rs"]
mod theme_tokens_drift;
#[path = "tiers/primitives/toggle.rs"]
mod toggle;
#[path = "tiers/primitives/toggle_group.rs"]
mod toggle_group;
#[path = "tiers/primitives/toolbar.rs"]
mod toolbar;
#[path = "tiers/primitives/typography.rs"]
mod typography;
#[path = "tiers/primitives/virtual_table.rs"]
mod virtual_table;
