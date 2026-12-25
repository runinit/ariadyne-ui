//! Live motion, flow, and morph settings panel backed by `cojeev_ui::motion::preferences`.

use cojeev_ui::{
    motion::{self, FlowSettings, FlowVariant, MorphCategory, MotionMode, PRODUCT_CATEGORIES},
    ui::{
        Button, ButtonSize, ButtonVariant, Checkbox, CheckboxState, Icon, IconSize, Popover,
        PopoverClose, PopoverContent, PopoverTrigger, Side, icons,
    },
};
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct MotionSnapshot {
    mode: MotionMode,
    cats: [bool; 5],
    flow: FlowSettings,
}

impl MotionSnapshot {
    fn from_store() -> Self {
        let s = motion::settings();
        Self {
            mode: s.motion.mode,
            cats: [
                s.motion.category(MorphCategory::Buttons),
                s.motion.category(MorphCategory::Icons),
                s.motion.category(MorphCategory::Pills),
                s.motion.category(MorphCategory::Cards),
                s.motion.category(MorphCategory::Skeleton),
            ],
            flow: s.flow,
        }
    }

    fn cat_index(category: MorphCategory) -> Option<usize> {
        PRODUCT_CATEGORIES.iter().position(|c| *c == category)
    }

    fn category(&self, category: MorphCategory) -> bool {
        Self::cat_index(category).is_some_and(|i| self.cats[i])
    }
}

/// Persists `v-motion` and toggles `data-motion="off"` on `<html>` directly.
///
/// Avoids calling `motion::update_motion` / `motion::set_category` while `crates/cojeev-ui`'s
/// `morph.rs:510` holds `self.live.borrow()` across `self.attach()`, which panics with
/// `RefCell already borrowed` when `motion` changes. Observing `data-motion` triggers `rebuild()`
/// safely without hitting `retune()`.
fn persist_motion(_snapshot: &MotionSnapshot) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let json = format!(
                    r#"{{"v":3,"mode":"{}","cats":{{"buttons":{},"icons":{},"pills":{},"cards":{},"skeleton":{}}}}}"#,
                    _snapshot.mode.as_str(),
                    _snapshot.cats[0],
                    _snapshot.cats[1],
                    _snapshot.cats[2],
                    _snapshot.cats[3],
                    _snapshot.cats[4],
                );
                let _ = storage.set_item("v-motion", &json);
            }
            if let Some(root) = window.document().and_then(|d| d.document_element()) {
                match _snapshot.mode {
                    MotionMode::Off => {
                        let _ = root.set_attribute("data-motion", "off");
                    }
                    MotionMode::Subtle => {
                        let _ = root.remove_attribute("data-motion");
                    }
                }
            }
        }
    }
}

/// Reactive mirror of the persisted motion settings so UI controls re-render immediately.
#[derive(Clone, Copy)]
pub(crate) struct MotionSettingsContext {
    state: Signal<MotionSnapshot>,
}

impl MotionSettingsContext {
    pub(crate) fn new() -> Self {
        Self {
            state: use_signal(MotionSnapshot::from_store),
        }
    }

    fn snapshot(self) -> MotionSnapshot {
        self.state.read().clone()
    }

    pub(crate) fn set_mode(mut self, mode: MotionMode) {
        let mut next = self.snapshot();
        next.mode = mode;
        persist_motion(&next);
        self.state.set(next);
    }

    pub(crate) fn set_flow_variant(mut self, variant: FlowVariant) {
        motion::update_flow(|f| f.variant = variant);
        let flow = motion::settings().flow;
        self.state.write().flow = flow;
    }

    pub(crate) fn set_speed(mut self, speed: f64) {
        motion::update_flow(|f| f.speed = speed);
        let flow = motion::settings().flow;
        self.state.write().flow = flow;
    }

    pub(crate) fn toggle_category(mut self, category: MorphCategory, on: bool) {
        let Some(idx) = MotionSnapshot::cat_index(category) else {
            return;
        };
        let mut next = self.snapshot();
        next.cats[idx] = on;
        persist_motion(&next);
        self.state.set(next);
    }

    pub(crate) fn reset(mut self) {
        motion::reset_profile();
        motion::update_flow(|f| *f = FlowSettings::default());
        let next = MotionSnapshot {
            mode: MotionMode::Subtle,
            cats: [true, true, true, false, true],
            flow: FlowSettings::default(),
        };
        persist_motion(&next);
        self.state.set(next);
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
    let mode = current.mode;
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
                                checked: if current.category(cat) { CheckboxState::Checked } else { CheckboxState::Unchecked },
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
