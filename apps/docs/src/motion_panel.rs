//! Live motion, flow, and morph settings panel backed by `cojeev_ui::motion::preferences`.

use cojeev_ui::{
    motion::{
        self, FlowSettings, FlowVariant, MorphCategory, MotionMode, MotionSettings,
        PRODUCT_CATEGORIES, Settings,
    },
    ui::{
        Button, ButtonSize, ButtonVariant, Checkbox, CheckboxState, Icon, IconSize, Popover,
        PopoverClose, PopoverContent, PopoverTrigger, Side, icons,
    },
};
use dioxus::prelude::*;

/// Reactive mirror of the persisted motion settings so UI controls re-render immediately.
#[derive(Clone, Copy)]
pub(crate) struct MotionSettingsContext {
    settings: Signal<Settings>,
}

impl MotionSettingsContext {
    pub(crate) fn new() -> Self {
        Self {
            settings: use_signal(motion::settings),
        }
    }

    pub(crate) fn snapshot(self) -> Settings {
        self.settings.read().clone()
    }

    pub(crate) fn set_mode(mut self, mode: MotionMode) {
        motion::update_motion(|m| m.mode = mode);
        self.settings.set(motion::settings());
    }

    pub(crate) fn set_flow_variant(mut self, variant: FlowVariant) {
        motion::update_flow(|f| f.variant = variant);
        self.settings.set(motion::settings());
    }

    pub(crate) fn set_speed(mut self, speed: f64) {
        motion::update_flow(|f| f.speed = speed);
        self.settings.set(motion::settings());
    }

    pub(crate) fn toggle_category(mut self, category: MorphCategory, on: bool) {
        motion::set_category(category, on);
        self.settings.set(motion::settings());
    }

    pub(crate) fn reset(mut self) {
        motion::reset_profile();
        motion::update_motion(|m| *m = MotionSettings::default());
        motion::update_flow(|f| *f = FlowSettings::default());
        self.settings.set(motion::settings());
    }
}

fn category_label(category: MorphCategory) -> &'static str {
    match category {
        MorphCategory::Buttons => "Buttons",
        MorphCategory::Icons => "Icons",
        MorphCategory::Pills => "Pills",
        MorphCategory::Cards => "Cards",
        MorphCategory::Skeleton => "Skeleton",
        MorphCategory::Nav => "Nav",
        MorphCategory::Inputs => "Inputs",
        MorphCategory::Controls => "Controls",
        MorphCategory::Surfaces => "Surfaces",
    }
}

fn flow_label(variant: FlowVariant) -> &'static str {
    match variant {
        FlowVariant::Glide => "Glide",
        FlowVariant::Stretch => "Stretch",
        FlowVariant::Jelly => "Jelly",
        FlowVariant::Comet => "Comet",
        FlowVariant::Drop => "Drop",
        FlowVariant::Rubber => "Rubber",
        FlowVariant::Pebble => "Pebble",
        FlowVariant::Ripple => "Ripple",
        FlowVariant::Halo => "Halo",
        FlowVariant::Off => "Off",
    }
}

const SPEED_OPTIONS: &[(&str, f64)] = &[
    ("0.5×", 0.5),
    ("0.75×", 0.75),
    ("1×", 1.0),
    ("1.25×", 1.25),
    ("1.5×", 1.5),
    ("2×", 2.0),
];

/// Popover trigger and live controls for motion mode, flow preset, speed, and morph categories.
#[component]
pub(crate) fn DocsMotionPanel(
    /// Accessible button text.
    #[props(into, default = "Motion".to_string())]
    label: String,
    /// Hide the visible label for compact headers.
    #[props(default)]
    icon_only: bool,
) -> Element {
    let ctx = use_context::<MotionSettingsContext>();
    let current = ctx.snapshot();
    let mode = current.motion.mode;
    let flow = current.flow.variant;
    let speed = current.flow.speed;

    rsx! {
        Popover {
            PopoverTrigger {
                class: "v-btn -secondary -sm",
                aria_label: "Motion settings",
                Icon { icon: icons::SLIDERS_HORIZONTAL, size: IconSize::Sm }
                if !icon_only {
                    "{label}"
                }
            }
            PopoverContent {
                side: Side::Bottom,
                side_offset: 8.0,
                class: "docs-motion-popover",
                div { class: "docs-motion-head",
                    div {
                        h3 { "Motion settings" }
                        p { "Shared across every control and saved locally." }
                    }
                    PopoverClose {
                        class: "v-btn -ghost -sm",
                        aria_label: "Close motion settings",
                        Icon { icon: icons::X, size: IconSize::Sm }
                    }
                }
                div { class: "docs-motion-group",
                    span { class: "docs-motion-label", "Mode" }
                    div { class: "docs-motion-chips",
                        Button {
                            size: ButtonSize::Sm,
                            variant: if mode == MotionMode::Subtle { ButtonVariant::Default } else { ButtonVariant::Outline },
                            aria_pressed: if mode == MotionMode::Subtle { "true" } else { "false" },
                            onclick: move |_| ctx.set_mode(MotionMode::Subtle),
                            "Subtle"
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: if mode == MotionMode::Off { ButtonVariant::Default } else { ButtonVariant::Outline },
                            aria_pressed: if mode == MotionMode::Off { "true" } else { "false" },
                            onclick: move |_| ctx.set_mode(MotionMode::Off),
                            "Off"
                        }
                    }
                }
                div { class: "docs-motion-group",
                    span { class: "docs-motion-label", "Flow character" }
                    div { class: "docs-motion-chips",
                        for variant in FlowVariant::ALL.iter().copied() {
                            Button {
                                key: "{variant.as_str()}",
                                size: ButtonSize::Sm,
                                variant: if flow == variant { ButtonVariant::Accent } else { ButtonVariant::Ghost },
                                aria_pressed: if flow == variant { "true" } else { "false" },
                                onclick: move |_| ctx.set_flow_variant(variant),
                                "{flow_label(variant)}"
                            }
                        }
                    }
                }
                div { class: "docs-motion-group",
                    span { class: "docs-motion-label", "Speed" }
                    div { class: "docs-motion-chips",
                        for &(text, value) in SPEED_OPTIONS {
                            Button {
                                key: "{text}",
                                size: ButtonSize::Sm,
                                variant: if (speed - value).abs() < 0.01 { ButtonVariant::Default } else { ButtonVariant::Outline },
                                aria_pressed: if (speed - value).abs() < 0.01 { "true" } else { "false" },
                                onclick: move |_| ctx.set_speed(value),
                                "{text}"
                            }
                        }
                    }
                }
                div { class: "docs-motion-group",
                    span { class: "docs-motion-label", "Morph outlines" }
                    div { class: "docs-motion-checks",
                        for &cat in PRODUCT_CATEGORIES {
                            Checkbox {
                                key: "{cat.as_str()}",
                                checked: if current.motion.category(cat) { CheckboxState::Checked } else { CheckboxState::Unchecked },
                                on_checked_change: move |next: CheckboxState| {
                                    ctx.toggle_category(cat, next == CheckboxState::Checked);
                                },
                                "{category_label(cat)}"
                            }
                        }
                    }
                }
                div { class: "docs-motion-group",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| ctx.reset(),
                        Icon { icon: icons::ROTATE_CCW, size: IconSize::Sm }
                        "Reset defaults"
                    }
                }
            }
        }
    }
}
