//! Live selection settings and body profile authoring. Only the motion store persists changes.

use super::{
    BodySecondary, Button, ButtonSize, ButtonVariant, CopyButton, Icon, IconSize, Label, Meta,
    Slider, SliderThumbLabel, Switch, Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant, icons,
};
use crate::{
    attributes::merge,
    motion::{
        self, BROWSER, FlowSettings, FlowVariant, MorphCategory, MotionMode, PRODUCT_CATEGORIES,
        Settings, TierName,
        browser::{dom, store},
        use_flow_press, use_morph,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

fn use_panel_id() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    use_hook(|| format!("adjuster-{}", NEXT.fetch_add(1, Ordering::Relaxed)))
}

fn use_settings() -> Settings {
    let mut snapshot = use_signal(motion::settings);
    let refresh = use_callback(move |()| snapshot.set(motion::settings()));
    use_hook(|| CopyValue::new(BROWSER.then(|| store::subscribe(move || refresh.call(())))));
    snapshot()
}

fn use_reduced_motion() -> bool {
    let mut reduced = use_signal(|| BROWSER && dom::reduced());
    let refresh = use_callback(move |()| reduced.set(dom::reduced()));
    use_hook(|| CopyValue::new(BROWSER.then(|| dom::on_reduced(move |_| refresh.call(())))));
    reduced()
}

fn enable_motion(enabled: bool) {
    motion::update_motion(|m| {
        m.mode = if enabled {
            MotionMode::Subtle
        } else {
            MotionMode::Off
        }
    });
}

fn reset_flow() {
    motion::update_flow(|flow| *flow = FlowSettings::default());
}

fn selection_code(mode: MotionMode, flow: FlowSettings) -> String {
    format!(
        r#"import {{ setMotionMode, setFlowSettings }} from "@/lib/cojeev-motion/settings";

setMotionMode("{}");
setFlowSettings({{
  "variant": "{}",
  "hover": {},
  "speed": {},
  "intensity": {},
  "hoverStrength": {}
}});"#,
        mode.as_str(),
        flow.variant.as_str(),
        flow.hover,
        flow.speed,
        flow.intensity,
        flow.hover_strength
    )
}

fn character(variant: FlowVariant) -> &'static str {
    match variant {
        FlowVariant::Glide => "Glide",
        FlowVariant::Stretch => "Stretch",
        FlowVariant::Jelly => "Jelly",
        FlowVariant::Comet => "Comet",
        FlowVariant::Drop => "Ink drop",
        FlowVariant::Rubber => "Rubber",
        FlowVariant::Pebble => "Pebble",
        FlowVariant::Ripple => "Ripple",
        FlowVariant::Halo => "Halo",
        FlowVariant::Off => "Off",
    }
}

fn description(variant: FlowVariant) -> &'static str {
    match variant {
        FlowVariant::Glide => "A smooth, direct slide for everyday interfaces.",
        FlowVariant::Stretch => "An elastic stretch that follows the selection.",
        FlowVariant::Jelly => "A soft, playful wobble as the selection lands.",
        FlowVariant::Comet => "A quick movement with a trailing accent.",
        FlowVariant::Drop => "An ink-like gather, movement and soft landing.",
        FlowVariant::Rubber => "A flexible pull between neighbouring choices.",
        FlowVariant::Pebble => "A rounded shape with a gentle rolling feel.",
        FlowVariant::Ripple => "A moving selection with a ripple on arrival.",
        FlowVariant::Halo => "A subtle glow around the selected item.",
        FlowVariant::Off => "Selection motion is paused. Choose a character to resume.",
    }
}

fn intensity_note(variant: FlowVariant) -> &'static str {
    match variant {
        FlowVariant::Glide => "Glide has no landing to shape, so Intensity is off.",
        FlowVariant::Stretch => "Stretch reaches as far as the move itself, so Intensity is off.",
        FlowVariant::Comet => "Comet's trail follows its speed, so Intensity is off.",
        FlowVariant::Drop => "Ink drop always gathers to the same droplet, so Intensity is off.",
        FlowVariant::Rubber => "Rubber pulls as far as the move itself, so Intensity is off.",
        FlowVariant::Jelly => "Shapes how far Jelly squashes and wobbles as it lands.",
        FlowVariant::Pebble => "Shapes how far Pebble squashes and leans as it lands.",
        FlowVariant::Ripple => "Shapes how wide Ripple's ring spreads on arrival.",
        FlowVariant::Halo => "Shapes how wide and bright Halo glows on arrival.",
        FlowVariant::Off => "Selection motion is paused.",
    }
}

/// Compact selection settings with an optional replayable tab preview.
#[component]
pub fn MotionControls(
    /// Show the tabs and replay action.
    #[props(default = true)]
    show_preview: bool,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
) -> Element {
    let Settings { motion, flow, .. } = use_settings();
    let reduced = use_reduced_motion();
    let id = use_panel_id();
    let mut preview = use_signal(|| "overview".to_owned());
    let play = use_callback(move |()| {
        let next = if preview.peek().as_str() == "overview" {
            "settings"
        } else {
            "overview"
        };
        preview.set(next.to_owned());
    });
    let mode = motion.mode;
    let enabled = mode != MotionMode::Off && flow.variant != FlowVariant::Off;
    let choose = use_callback(move |variant| {
        motion::update_flow(|f| f.variant = variant);
        if show_preview && mode != MotionMode::Off && !reduced {
            play.call(());
        }
    });
    let intensity = matches!(
        flow.variant,
        FlowVariant::Jelly | FlowVariant::Pebble | FlowVariant::Ripple | FlowVariant::Halo
    );
    let movement = if flow.variant == FlowVariant::Off {
        "the selection".to_owned()
    } else {
        character(flow.variant).to_lowercase()
    };
    let base = attributes!(section { "data-slot": "motion-controls", class: "v-motion-controls" });
    let attributes = merge(vec![base, attributes]);
    rsx! {
        section { ..attributes,
            div { class: "v-motion-controls__row",
                div {
                    Label { r#for: "{id}-enabled", "Enable motion" }
                    Meta { "Changes apply across this site." }
                }
                Switch {
                    id: "{id}-enabled", checked: Some(enabled),
                    on_checked_change: move |next| {
                        enable_motion(next);
                        if next && flow.variant == FlowVariant::Off {
                            motion::update_flow(|f| f.variant = FlowVariant::Glide);
                        }
                    },
                }
            }
            if reduced {
                BodySecondary { role: "status",
                    "Your device prefers reduced motion. Selections stay still; your chosen settings are saved."
                }
            }
            div { class: "v-motion-controls__section",
                Label { id: "{id}-characters", "Choose a character" }
                div { class: "v-motion-controls__characters", role: "group", "aria-labelledby": "{id}-characters",
                    for variant in FlowVariant::ALL.iter().copied().filter(|v| *v != FlowVariant::Off) {
                        Button {
                            key: "{variant.as_str()}",
                            size: ButtonSize::Sm,
                            variant: if flow.variant == variant { ButtonVariant::Default } else { ButtonVariant::Secondary },
                            "aria-pressed": if flow.variant == variant { "true" } else { "false" },
                            onclick: move |_| choose.call(variant),
                            {character(variant)}
                        }
                    }
                }
                BodySecondary { class: "v-motion-controls__description", {description(flow.variant)} }
            }
            if show_preview {
                div { class: "v-motion-controls__preview",
                    div { class: "v-motion-controls__row",
                        Meta { "Try the movement" }
                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, onclick: move |_| play.call(()),
                            Icon { icon: icons::REFRESH, size: IconSize::Sm }
                            "Replay selection motion"
                        }
                    }
                    if !enabled {
                        Meta { "Motion is off. Enable it above to see the movement; tab selection still works." }
                    }
                    Tabs {
                        value: Some(preview()), on_value_change: move |next| preview.set(next),
                        variant: TabsVariant::Pills,
                        TabsList { "aria-label": "Motion preview", "data-flow-label": "land",
                            TabsTrigger { value: "overview", "Overview" }
                            TabsTrigger { value: "activity", "Activity" }
                            TabsTrigger { value: "settings", "Settings" }
                        }
                        TabsContent { value: "overview",
                            BodySecondary { "Choose another tab to see " "{movement}" " in action." }
                        }
                        TabsContent { value: "activity",
                            BodySecondary { "Try switching back quickly. The indicator follows your latest choice." }
                        }
                        TabsContent { value: "settings",
                            BodySecondary { "Keep the character you like, then adjust its speed and intensity below." }
                        }
                    }
                }
            }
            div { class: "v-motion-controls__section",
                div { class: "v-motion-controls__row",
                    Label { id: "{id}-speed", "Speed" }
                    Meta { "{flow.speed:.2}" "×" }
                }
                Slider {
                    "aria-labelledby": "{id}-speed", thumb_label: SliderThumbLabel::text("Motion speed"),
                    min: 0.25, max: flow.speed.max(3.0), step: 0.05, value: vec![flow.speed],
                    on_value_change: move |values: Vec<f64>| {
                        if let Some(&speed) = values.first() { motion::update_flow(|f| f.speed = speed); }
                    },
                }
            }
            div { class: "v-motion-controls__section",
                div { class: "v-motion-controls__row",
                    Label { id: "{id}-intensity", "Intensity" }
                    Meta { "{flow.intensity:.2}" "×" }
                }
                Slider {
                    "aria-labelledby": "{id}-intensity", thumb_label: SliderThumbLabel::text("Motion intensity"),
                    disabled: !intensity, "aria-describedby": "{id}-intensity-note",
                    min: 0.0, max: flow.intensity.max(2.0), step: 0.05, value: vec![flow.intensity],
                    on_value_change: move |values: Vec<f64>| {
                        if let Some(&value) = values.first() { motion::update_flow(|f| f.intensity = value); }
                    },
                }
                Meta { id: "{id}-intensity-note", {intensity_note(flow.variant)} }
            }
            div { class: "v-motion-controls__row",
                div {
                    Label { r#for: "{id}-hover", "Pointer preview" }
                    Meta { "A hint before you select. Pointer devices only." }
                }
                Switch {
                    id: "{id}-hover", checked: Some(flow.hover),
                    on_checked_change: move |hover| motion::update_flow(|f| f.hover = hover),
                }
            }
            div { class: "v-motion-controls__section",
                div { class: "v-motion-controls__row",
                    Label { id: "{id}-ghost-strength", "Pointer preview strength" }
                    Meta { "{flow.hover_strength:.2}" "×" }
                }
                Slider {
                    "aria-labelledby": "{id}-ghost-strength", thumb_label: SliderThumbLabel::text("Pointer preview strength"),
                    disabled: !flow.hover, min: 0.0, max: flow.hover_strength.max(2.0), step: 0.05,
                    value: vec![flow.hover_strength],
                    on_value_change: move |values: Vec<f64>| {
                        if let Some(&strength) = values.first() { motion::update_flow(|f| f.hover_strength = strength); }
                    },
                }
                Meta {
                    if !flow.hover { "Pointer preview is off." }
                    else if flow.hover_strength == 0.0 { "Strength is zero, so the pointer preview is invisible. Increase it to see the hint." }
                    else { "Hover an unselected tab in the preview to see its surface." }
                }
            }
            div { class: "v-motion-controls__row",
                Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                    onclick: move |_| { enable_motion(true); reset_flow(); },
                    "Reset motion settings"
                }
                CopyButton { code: selection_code(mode, flow), "Copy selection settings" }
            }
        }
    }
}

type Control = (&'static str, f64, f64, f64, &'static str);

#[cfg(target_arch = "wasm32")]
fn sync_checked_attr(el: &web_sys::Element, is_checked: bool) {
    if is_checked {
        let _ = el.set_attribute("checked", "");
    } else {
        let _ = el.remove_attribute("checked");
    }
}

#[component]
fn SyncedToggle(
    r#type: &'static str,
    #[props(default)] name: Option<String>,
    checked: bool,
    onchange: EventHandler<FormEvent>,
) -> Element {
    let mut node = use_hook(|| CopyValue::new(None::<web_sys::Element>));
    use_effect(use_reactive((&checked,), move |(is_checked,)| {
        #[cfg(target_arch = "wasm32")]
        if let Some(el) = node.peek().as_ref() {
            sync_checked_attr(el, is_checked);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&is_checked, &node);
    }));
    rsx! {
        input {
            r#type,
            name,
            checked,
            onchange,
            onmounted: move |event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                if let Some(el) = event.data().downcast::<web_sys::Element>() {
                    sync_checked_attr(el, checked);
                    node.set(Some(el.clone()));
                }
                #[cfg(not(target_arch = "wasm32"))]
                let _ = (&event, &mut node);
            },
        }
    }
}

#[component]
fn Range(control: Control, value: f64, change: Callback<f64>) -> Element {
    let id = use_panel_id();
    let (label, min, max, step, unit) = control;
    let name = if unit.is_empty() {
        format!("{label} value")
    } else {
        format!("{label} value in {unit}")
    };
    // A saved profile can extend beyond the convenient slider domain.
    let low = min.min(value);
    let high = max.max(value);
    let number = format!("{value:.6}").parse::<f64>().unwrap_or(value);
    let mut range_el = use_hook(|| CopyValue::new(None::<web_sys::Element>));
    let mut number_el = use_hook(|| CopyValue::new(None::<web_sys::Element>));
    let value_attr = format!("{value}");
    let number_attr = format!("{number}");
    use_effect(use_reactive(
        (&value_attr, &number_attr),
        move |(r_val, n_val)| {
            #[cfg(target_arch = "wasm32")]
            {
                if let Some(el) = range_el.peek().as_ref() {
                    let _ = el.set_attribute("value", &r_val);
                }
                if let Some(el) = number_el.peek().as_ref() {
                    let _ = el.set_attribute("value", &n_val);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = (&r_val, &n_val, &range_el, &number_el);
        },
    ));
    let input = use_callback(move |event: FormEvent| {
        if let Ok(next) = event.value().parse::<f64>()
            && next.is_finite()
        {
            change.call(next);
        }
    });
    rsx! {
        div { "data-part": "control",
            label { r#for: "{id}", "{label}" span { "{unit}" } }
            div { "data-part": "control-inputs",
                input {
                    id: "{id}", r#type: "range", min: "{low}", max: "{high}", step: "{step}",
                    value: "{value}", disabled: low == high, oninput: input,
                    onmounted: move |event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(el) = event.data().downcast::<web_sys::Element>() {
                            let _ = el.set_attribute("value", &value_attr);
                            range_el.set(Some(el.clone()));
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = (&event, &mut range_el, &value_attr);
                    },
                }
                input {
                    r#type: "number", "aria-label": name, min: "{min}", step: "{step}",
                    value: "{number}", oninput: input,
                    onmounted: move |event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(el) = event.data().downcast::<web_sys::Element>() {
                            let _ = el.set_attribute("value", &number_attr);
                            number_el.set(Some(el.clone()));
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = (&event, &mut number_el, &number_attr);
                    },
                }
            }
        }
    }
}

fn behavior_controls(cfg: motion::MorphConfig) -> Element {
    macro_rules! behavior {
        ($field:ident, $label:literal) => {
            rsx! {
                label {
                    SyncedToggle {
                        r#type: "checkbox",
                        checked: cfg.$field,
                        onchange: move |event: FormEvent| motion::update_profile(|p| p.cfg.$field = event.checked()),
                    }
                    {$label}
                }
            }
        };
    }
    rsx! {
        div { "data-part": "choices",
            {behavior!(rest, "Rest breath")}
            {behavior!(reach, "Reach")}
            {behavior!(merge, "Merge on entry")}
            {behavior!(hold, "Hold inside")}
            {behavior!(jiggle_on, "Let-go wobble")}
            {behavior!(press, "Press squash")}
            {behavior!(echo, "Outline echo")}
        }
    }
}

fn texture_controls(cfg: motion::MorphConfig) -> Element {
    macro_rules! slider {
        ($field:ident, $control:expr) => {
            rsx! {
                Range {
                    control: $control, value: cfg.$field,
                    change: move |value| motion::update_profile(|p| p.cfg.$field = value),
                }
            }
        };
    }
    rsx! {
        div { "data-part": "grid",
            {slider!(lobe_k, ("Reach speed", 20.0, 320.0, 5.0, ""))}
            {slider!(lobe_z, ("Reach bounce", 0.3, 1.4, 0.02, "ζ"))}
            {slider!(merge_z, ("Merge bounce", 0.2, 1.2, 0.02, "ζ"))}
            {slider!(arc_k, ("Slide-along speed", 5.0, 140.0, 1.0, ""))}
            {slider!(hold_k, ("Hold follow speed", 10.0, 220.0, 5.0, ""))}
            {slider!(press_k, ("Release speed", 40.0, 320.0, 5.0, ""))}
            {slider!(jiggle, ("Let-go wobble", 0.0, 1.5, 0.05, "×reach"))}
            {slider!(jiggle_decay, ("Wobble fade", 0.4, 4.0, 0.05, "/s"))}
            {slider!(curve, ("Approach easing", 0.4, 2.0, 0.05, ""))}
            {slider!(quality, ("Smoothness", 1.0, 6.0, 0.25, "px/pt"))}
            {slider!(grain, ("Grain", 0.0, 0.4, 0.01, ""))}
            {slider!(sheen, ("Sheen", 0.0, 1.5, 0.05, ""))}
            {slider!(rest_speed, ("Breath speed", 0.0, 3.0, 0.05, "×"))}
            {slider!(drift, ("Arm drift", 0.0, 3.0, 0.05, "×"))}
            {slider!(dots, ("Satellite dots", 0.0, 6.0, 1.0, ""))}
            {slider!(echo_off, ("Echo distance", 0.0, 20.0, 0.5, "px"))}
            {slider!(echo_scale, ("Echo size", 0.9, 1.2, 0.005, "×"))}
        }
    }
}

fn tier_label(tier: TierName) -> &'static str {
    match tier {
        TierName::Pill => "Pill — buttons and selects",
        TierName::Tile => "Tile — icon disks and badges",
        TierName::Nav => "Nav — navigation rows and tabs",
        TierName::Card => "Card — cards and panels",
        TierName::Blob => "Blob — decorative shapes",
        TierName::Spinner => "Spinner — loaders",
    }
}

fn shape_controls(tier: TierName, body: motion::Tier) -> Element {
    let [reach, inside, press, amp, range, sigma] = match tier {
        TierName::Pill | TierName::Tile => [24., 12., 12., 3., 240., 120.],
        TierName::Nav => [12., 6., 4., 1., 160., 80.],
        TierName::Card => [12., 6., 4., 1., 160., 160.],
        TierName::Blob => [32., 16., 16., 8., 320., 160.],
        TierName::Spinner => [0., 0., 0., 20., 0., 8.],
    };
    macro_rules! slider {
        ($field:ident, $control:expr, $factor:literal) => {
            rsx! {
                Range {
                    control: $control, value: body.$field * $factor,
                    change: move |value: f64| motion::update_profile(|p| p.tier_mut(tier).$field = value / $factor),
                }
            }
        };
    }
    rsx! {
        div { "data-part": "grid",
            {slider!(reach, ("Reach", 0.0, reach, 0.5, "px"), 1.0)}
            {slider!(inside, ("Hold bump", 0.0, inside, 0.1, "px"), 1.0)}
            {slider!(press, ("Press squash", 0.0, press, 0.1, "%"), 100.0)}
            {slider!(amp, ("Rest breath", 0.0, amp, 0.01, "%"), 100.0)}
            {slider!(range, ("Sensing distance", 0.0, range, 2.0, "px"), 1.0)}
            {slider!(sigma, ("Lobe width", 1.0, sigma, 1.0, "px"), 1.0)}
            {slider!(lobes, ("Arms", 0.0, 24.0, 1.0, ""), 1.0)}
            {slider!(depth, ("Arm length", 0.0, 0.4, 0.005, "×"), 1.0)}
            {slider!(asym, ("Irregularity", 0.0, 1.0, 0.02, ""), 1.0)}
            {slider!(spread, ("Arm thickness", 0.15, 1.2, 0.01, "×"), 1.0)}
        }
    }
}

// The textarea presents the store's JSON in authoring order, with one space per level.
fn profile_text(json: &str) -> Option<String> {
    fn fields(record: &serde_json::Value, order: &str, indent: &str) -> Option<String> {
        let mut lines = Vec::new();
        for key in order.split_whitespace() {
            let value = record.get(key)?;
            let text = value
                .as_f64()
                .map_or_else(|| value.to_string(), |n| n.to_string());
            lines.push(format!("{indent}\"{key}\": {text}"));
        }
        // Fall back to the complete store export if its schema grows.
        (record.as_object()?.len() == lines.len()).then(|| lines.join(",\n"))
    }
    let profile: serde_json::Value = serde_json::from_str(json).ok()?;
    let cfg = fields(
        &profile["cfg"],
        "quality grain sheen curve lobeK lobeZ mergeZ arcK holdK pressK jiggle jiggleDecay restSpeed drift rest reach merge hold jiggleOn press echo echoOff echoScale dots",
        "  ",
    )?;
    let mut tiers = Vec::new();
    for tier in TierName::ALL {
        let name = tier.as_str();
        let body = fields(
            &profile["TIER"][name],
            "amp reach inside sig R press lobes depth asym spread",
            "   ",
        )?;
        tiers.push(format!("  \"{name}\": {{\n{body}\n  }}"));
    }
    let tiers = tiers.join(",\n");
    Some(format!(
        "{{\n \"version\": {},\n \"cfg\": {{\n{cfg}\n }},\n \"TIER\": {{\n{tiers}\n }}\n}}",
        profile["version"]
    ))
}

#[component]
fn ProfileEditor(id: String) -> Element {
    let mut text = use_signal(String::new);
    let mut result = use_signal(|| Ok::<_, String>(""));
    let export = use_callback(move |()| {
        let json = motion::export_profile();
        let pretty = profile_text(&json).unwrap_or(json);
        text.set(pretty);
        result.set(Ok("Profile JSON is ready to copy."));
    });
    let import = use_callback(move |()| {
        result.set(
            motion::import_profile(&text.peek())
                .map(|()| "Profile imported. Changes are live.")
                .map_err(|err| {
                    let message = err.to_string();
                    if message.starts_with("Invalid JSON:") {
                        "Invalid JSON. Paste an exported morph profile with cfg and TIER."
                            .to_owned()
                    } else if let Some(path) = message.strip_suffix(" has the wrong type.") {
                        let kind = match path {
                            "cfg.rest" | "cfg.reach" | "cfg.merge" | "cfg.hold"
                            | "cfg.jiggleOn" | "cfg.press" | "cfg.echo" => "boolean",
                            _ => "number",
                        };
                        format!("Invalid {path}: expected a finite {kind}.")
                    } else {
                        message
                    }
                }),
        );
    });
    let mut textarea_el = use_hook(|| CopyValue::new(None::<web_sys::Element>));
    let text_val = text();
    use_effect(move || {
        let current = text();
        #[cfg(target_arch = "wasm32")]
        if let Some(el) = textarea_el.peek().as_ref() {
            if let Some(ta) = wasm_bindgen::JsCast::dyn_ref::<web_sys::HtmlTextAreaElement>(el) {
                let _ = ta.set_default_value(&current);
                if ta.value() != current {
                    ta.set_value(&current);
                }
            } else {
                el.set_text_content(Some(&current));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&current, &textarea_el);
    });
    let feedback = result();
    let notice = feedback.as_ref().copied().unwrap_or_default();
    rsx! {
        fieldset {
            legend { "Body profile" }
            p { "Export the shape and response of every body tier. Selection motion has its own controls above." }
            label { r#for: "{id}-json", "Exported or imported profile" }
            textarea {
                id: "{id}-json", value: "{text_val}", oninput: move |event| text.set(event.value()),
                spellcheck: "false", rows: 7,
                onmounted: move |event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(el) = event.data().downcast::<web_sys::Element>() {
                        let current = text.peek().clone();
                        if let Some(ta) = wasm_bindgen::JsCast::dyn_ref::<web_sys::HtmlTextAreaElement>(el) {
                            let _ = ta.set_default_value(&current);
                        } else {
                            el.set_text_content(Some(&current));
                        }
                        textarea_el.set(Some(el.clone()));
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = (&event, &mut textarea_el);
                },
            }
            div { "data-part": "actions",
                button { r#type: "button", onclick: move |_| export.call(()), "Export JSON" }
                button { r#type: "button", onclick: move |_| import.call(()), "Import JSON" }
                button { r#type: "button",
                    onclick: move |_| {
                        motion::reset_profile();
                        result.set(Ok("Shipped runtime restored."));
                    },
                    "Reset morph to runtime"
                }
            }
            if let Err(error) = feedback {
                p { role: "alert", "data-part": "error", "{error}" }
            }
            p { role: "status", "aria-live": "polite", "{notice}" }
        }
    }
}

/// Edits the shared motion settings and body tiers, including profile import and export.
#[component]
pub fn Adjuster(
    /// Start with the editor expanded.
    #[props(default = true)]
    default_open: bool,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
) -> Element {
    let Settings {
        motion,
        flow,
        profile,
        authored,
    } = use_settings();
    let mut open = use_signal(|| default_open);
    let mut tier = use_signal(TierName::default);
    let id = use_panel_id();
    let press = use_flow_press();
    let morph = use_morph(MorphCategory::Buttons);
    let base = attributes!(section { "data-slot": "adjuster", class: "v-adjuster" });
    let attributes = merge(vec![base, attributes]);
    rsx! {
        section { ..attributes,
            header { "data-part": "header",
                div {
                    h2 { "Motion adjuster" }
                    p { if authored { "Authored profile" } else { "Shipped runtime profile" } }
                }
                button {
                    r#type: "button", "aria-expanded": if open() { "true" } else { "false" },
                    "aria-controls": "{id}", onclick: move |_| open.toggle(),
                    if open() { "Close" } else { "Open" }
                }
            }
            div { id: "{id}", hidden: !open(), "data-part": "body",
                fieldset {
                    legend { "Motion" }
                    div { "data-part": "choices",
                        for mode in MotionMode::ALL.iter().copied() {
                            label { key: "{mode.as_str()}",
                                SyncedToggle {
                                    r#type: "radio",
                                    name: Some(format!("{id}-mode")),
                                    checked: motion.mode == mode,
                                    onchange: move |_| motion::update_motion(|m| m.mode = mode),
                                }
                                if mode == MotionMode::Off { "Off" } else { "Subtle" }
                            }
                        }
                    }
                    div { "data-part": "choices",
                        for category in PRODUCT_CATEGORIES.iter().copied() {
                            label { key: "{category.as_str()}",
                                SyncedToggle {
                                    r#type: "checkbox",
                                    checked: motion.category(category),
                                    onchange: move |event: FormEvent| motion::set_category(category, event.checked()),
                                }
                                "{category:?}"
                            }
                        }
                    }
                }
                fieldset {
                    legend { "Selection" }
                    label { "data-part": "select-label",
                        "Character"
                        select {
                            value: "{flow.variant.as_str()}",
                            onchange: move |event| {
                                if let Some(variant) = FlowVariant::parse(&event.value()) {
                                    motion::update_flow(|f| f.variant = variant);
                                }
                            },
                            for variant in FlowVariant::ALL.iter().copied() {
                                option { key: "{variant.as_str()}", value: "{variant.as_str()}", {character(variant)} }
                            }
                        }
                    }
                    label { "data-part": "check",
                        SyncedToggle {
                            r#type: "checkbox",
                            checked: flow.hover,
                            onchange: move |event: FormEvent| motion::update_flow(|f| f.hover = event.checked()),
                        }
                        "Pointer ghost"
                    }
                    Range { control: ("Speed", 0.25, 3.0, 0.05, "×"), value: flow.speed,
                        change: move |value| motion::update_flow(|f| f.speed = value),
                    }
                    Range { control: ("Intensity", 0.0, 2.0, 0.05, "×"), value: flow.intensity,
                        change: move |value| motion::update_flow(|f| f.intensity = value),
                    }
                    Range { control: ("Ghost strength", 0.0, 2.0, 0.05, "×"), value: flow.hover_strength,
                        change: move |value| motion::update_flow(|f| f.hover_strength = value),
                    }
                    button { r#type: "button", onclick: move |_| reset_flow(), "Reset flow" }
                }
                fieldset {
                    legend { "Body behavior" }
                    {behavior_controls(profile.cfg)}
                }
                details {
                    summary { "Feel and texture" }
                    {texture_controls(profile.cfg)}
                }
                fieldset {
                    legend { "Body shape" }
                    label { "data-part": "select-label",
                        "Tier"
                        select {
                            value: "{tier().as_str()}",
                            onchange: move |event| {
                                if let Some(next) = TierName::parse(&event.value()) { tier.set(next); }
                            },
                            for name in TierName::ALL.iter().copied() {
                                option { key: "{name.as_str()}", value: "{name.as_str()}", {tier_label(name)} }
                            }
                        }
                    }
                    div { "data-part": "preview",
                        button {
                            r#type: "button", "data-slot": "adjuster-preview", class: "v-btn v-alive",
                            "data-morph": "fill", "data-tier": "{tier().as_str()}",
                            onmounted: move |event| { morph.call(event.clone()); press.call(event); },
                            "Try this body"
                        }
                        span { "Move toward it, focus it, or press it." }
                    }
                    {shape_controls(tier(), *profile.tier(tier()))}
                }
                ProfileEditor { id: id.clone() }
            }
        }
    }
}
