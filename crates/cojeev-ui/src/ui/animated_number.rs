//! Locale-aware animated numbers with accessible final text and interruptible visual motion.
//!
//! Exports [`AnimatedNumber`], [`AnimatedNumberTreatment`], and the formatting option types
//! re-exported from [`super::number_motion`].

pub use super::number_motion::{
    CompactDisplay, CurrencySign, NumberFormatOptions, NumberFormatStyle, NumberNotation,
    SignDisplay, UnitDisplay,
};

use super::{living_link::use_local_quiet, number_motion::NumberFormatter};
use crate::{
    attributes::merge,
    motion::{use_behaviour, use_choreography, use_motion_visibility},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

#[cfg(target_arch = "wasm32")]
use super::number_motion::{mix_number, number_parts, rolling_target};
#[cfg(target_arch = "wasm32")]
use crate::motion::{
    animation::Transition,
    browser::{
        dom::{self, ElementExt, StyleExt},
        lane::LiveLane,
    },
    choreography::ease,
};
#[cfg(target_arch = "wasm32")]
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlElement, Node};

/// Visual animation mode for [`AnimatedNumber`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedNumberTreatment {
    /// Smoothly interpolate the numeric value and write the formatted text.
    #[default]
    Count,
    /// Roll each decimal digit independently inside its own track.
    Roll,
    /// Advance through twelve hand-drawn poses with subtle jitter before settling.
    Steps,
}

impl AnimatedNumberTreatment {
    fn as_str(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Roll => "roll",
            Self::Steps => "steps",
        }
    }
}

#[derive(Clone, PartialEq)]
struct UpdateConfig {
    value: Option<f64>,
    locale: String,
    format: NumberFormatOptions,
    signature: String,
    treatment: AnimatedNumberTreatment,
    duration_ms: f64,
    still: bool,
    enabled: bool,
    in_view: bool,
    local_quiet: bool,
    fallback: String,
    from: Option<f64>,
}

#[cfg(target_arch = "wasm32")]
fn clean_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

#[cfg(target_arch = "wasm32")]
fn clear_children(element: &DomElement) {
    while let Some(child) = element.first_child() {
        let _ = element.remove_child(&child);
    }
}

#[cfg(target_arch = "wasm32")]
fn is_numeric_part(key: &str) -> bool {
    key.starts_with("integer:")
        || key.starts_with("fraction:")
        || key.starts_with("decimal:")
        || key.starts_with("group:")
}

#[cfg(target_arch = "wasm32")]
struct Wheel {
    element: HtmlElement,
    lane: LiveLane,
    reveal: LiveLane,
}

#[cfg(target_arch = "wasm32")]
impl Drop for Wheel {
    fn drop(&mut self) {
        self.lane.stop();
        self.reveal.stop();
    }
}

#[cfg(target_arch = "wasm32")]
struct NumberPainter {
    element: DomElement,
    current: Rc<Cell<Option<f64>>>,
    target: Option<f64>,
    signature: String,
    mode: Option<AnimatedNumberTreatment>,
    formatter: Rc<NumberFormatter>,
    wheels: HashMap<String, Wheel>,
    count_lane: Option<LiveLane>,
}

#[cfg(target_arch = "wasm32")]
impl NumberPainter {
    fn new(element: DomElement, initial: Option<f64>) -> Self {
        Self {
            element,
            current: Rc::new(Cell::new(initial)),
            target: initial,
            signature: String::new(),
            mode: None,
            formatter: Rc::new(NumberFormatter::new(
                "en-US",
                &NumberFormatOptions::default(),
            )),
            wheels: HashMap::new(),
            count_lane: None,
        }
    }

    fn reset_wheels(&mut self) {
        for wheel in self.wheels.values() {
            wheel.lane.stop();
            wheel.reveal.stop();
        }
        self.wheels.clear();
    }

    fn clear(&mut self) {
        if let Some(lane) = self.count_lane.take() {
            lane.stop();
        }
        self.reset_wheels();
        clear_children(&self.element);
    }

    fn update(&mut self, config: &UpdateConfig, start_override: Option<f64>) {
        let changed = self.signature != config.signature || self.mode != Some(config.treatment);
        if changed {
            self.clear();
            self.signature.clone_from(&config.signature);
            self.mode = Some(config.treatment);
            self.formatter = Rc::new(NumberFormatter::new(&config.locale, &config.format));
        }
        let Some(value) = config.value else {
            self.clear();
            self.current.set(None);
            self.target = None;
            self.element.set_text_content(Some(&config.fallback));
            return;
        };
        if let Some(start) = start_override {
            self.current.set(Some(start));
            self.target = Some(start);
            self.reset_wheels();
        }
        let start = self.current.get().unwrap_or(value);
        let previous_target = self.target.unwrap_or(start);
        self.target = Some(value);
        let still = config.still || config.duration_ms == 0.0;
        let transition = Transition::tween(config.duration_ms / 1000.0, ease::SETTLE);

        if config.treatment == AnimatedNumberTreatment::Roll {
            self.update_roll(value, start, previous_target, still, transition);
            return;
        }
        self.update_text(value, start, config.treatment, still, transition);
    }

    fn update_roll(
        &mut self,
        value: f64,
        start: f64,
        previous_target: f64,
        still: bool,
        transition: Transition,
    ) {
        if let Some(lane) = self.count_lane.take() {
            lane.stop();
        }
        let Some(document) = dom::document() else {
            return;
        };
        let parts = number_parts(&self.formatter, value);
        let previous_parts: HashMap<String, Option<usize>> = number_parts(&self.formatter, start)
            .into_iter()
            .map(|part| (part.key, part.digit))
            .collect();
        let keep: HashSet<&str> = parts.iter().map(|part| part.key.as_str()).collect();
        self.wheels.retain(|key, wheel| {
            if keep.contains(key.as_str()) {
                true
            } else {
                wheel.lane.stop();
                wheel.reveal.stop();
                let node: &DomElement = wheel.element.as_ref();
                node.remove();
                false
            }
        });

        let mut top_nodes: Vec<Node> = Vec::new();
        let mut run: Option<DomElement> = None;
        let diff = value - previous_target;
        let direction = if diff < 0.0 { -1.0 } else { 1.0 };

        for part in &parts {
            let numeric = is_numeric_part(&part.key);
            if numeric
                && run.is_none()
                && let Ok(bdi) = document.create_element("bdi")
            {
                bdi.attr("dir", "ltr");
                bdi.attr("class", "v-animated-number__run");
                top_nodes.push(bdi.clone().into());
                run = Some(bdi);
            }
            if !numeric {
                run = None;
            }
            let mut append = |child: &Node| {
                if let Some(ref bdi) = run {
                    let _ = bdi.append_child(child);
                } else {
                    top_nodes.push(child.clone());
                }
            };

            let (Some(digit), Some(glyphs)) = (part.digit, part.glyphs.as_ref()) else {
                if let Ok(literal) = document.create_element("span") {
                    literal.set_text_content(Some(&part.text));
                    append(&literal.into());
                }
                continue;
            };

            if !self.wheels.contains_key(&part.key) {
                let (Ok(cell_el), Ok(track_el), Ok(first), Ok(second)) = (
                    document.create_element("span"),
                    document.create_element("span"),
                    document.create_element("span"),
                    document.create_element("span"),
                ) else {
                    continue;
                };
                cell_el.attr("class", "v-animated-number__digit");
                track_el.attr("class", "v-animated-number__track");
                let _ = track_el.append_child(&first);
                let _ = track_el.append_child(&second);
                let _ = cell_el.append_child(&track_el);
                let cell: HtmlElement = cell_el.unchecked_into();
                let track: HtmlElement = track_el.unchecked_into();
                let glyphs = glyphs.clone();
                let paint = {
                    let first = first.clone();
                    let second = second.clone();
                    let track = track.clone();
                    move |position: f64| {
                        let integer = position.floor();
                        let fraction = position - integer;
                        let idx0 = integer.rem_euclid(10.0) as usize;
                        let idx1 = (integer + 1.0).rem_euclid(10.0) as usize;
                        first.set_text_content(Some(&glyphs[idx0]));
                        second.set_text_content(Some(&glyphs[idx1]));
                        track
                            .style_to("translate", &format!("0 {}%", clean_zero(-fraction * 50.0)));
                    }
                };
                let previous = previous_parts.get(&part.key).copied().flatten();
                let origin = if still {
                    digit as f64
                } else {
                    previous.unwrap_or(0) as f64
                };
                let lane = LiveLane::new(origin, paint.clone());
                paint(origin);

                let paint_reveal = {
                    let cell = cell.clone();
                    move |amount: f64| {
                        cell.style_to("opacity", &amount.to_string());
                        cell.style_to(
                            "translate",
                            &format!("0 {}em", clean_zero((1.0 - amount) * 0.2)),
                        );
                    }
                };
                let revealed = if still || previous.is_some() {
                    1.0
                } else {
                    0.0
                };
                let reveal = LiveLane::new(revealed, paint_reveal.clone());
                paint_reveal(revealed);

                self.wheels.insert(
                    part.key.clone(),
                    Wheel {
                        element: cell,
                        lane,
                        reveal,
                    },
                );
            }

            if let Some(wheel) = self.wheels.get(&part.key) {
                let node: Node = wheel.element.clone().into();
                append(&node);
                if still {
                    wheel.lane.jump(digit as f64);
                    wheel.reveal.jump(1.0);
                } else {
                    let current_pos = wheel.lane.get();
                    let destination = rolling_target(current_pos, digit as f64, direction);
                    if (destination - current_pos).abs() > 1e-7 {
                        wheel.lane.to(destination, transition, || {});
                    }
                    wheel.reveal.to(1.0, transition, || {});
                }
            }
        }

        clear_children(&self.element);
        for node in top_nodes {
            let _ = self.element.append_child(&node);
        }
        self.current.set(Some(value));
    }

    fn update_text(
        &mut self,
        value: f64,
        start: f64,
        mode: AnimatedNumberTreatment,
        still: bool,
        transition: Transition,
    ) {
        self.reset_wheels();
        if let Some(lane) = self.count_lane.take() {
            lane.stop();
        }
        if still || start == value {
            self.current.set(Some(value));
            self.element
                .set_text_content(Some(&self.formatter.format(value)));
            return;
        }
        let pose = Rc::new(Cell::new(-1_i64));
        let element = self.element.clone();
        let formatter = self.formatter.clone();
        let current = self.current.clone();
        let paint = {
            let element = element.clone();
            let formatter = formatter.clone();
            let current = current.clone();
            move |progress: f64| {
                let next_pose = (progress * 12.0).floor().min(12.0) as i64;
                if mode == AnimatedNumberTreatment::Steps && next_pose == pose.get() {
                    return;
                }
                pose.set(next_pose);
                let amount = if mode == AnimatedNumberTreatment::Steps {
                    next_pose as f64 / 12.0
                } else {
                    progress
                };
                let mixed = mix_number(start, value, amount);
                current.set(Some(mixed));
                let text = formatter.format(mixed);
                if mode != AnimatedNumberTreatment::Steps || amount == 1.0 {
                    element.set_text_content(Some(&text));
                    return;
                }
                let Some(document) = dom::document() else {
                    element.set_text_content(Some(&text));
                    return;
                };
                let mut nodes = Vec::new();
                for (index, ch) in text.chars().enumerate() {
                    if let Ok(glyph_el) = document.create_element("span") {
                        glyph_el.set_text_content(Some(&ch.to_string()));
                        glyph_el.attr("class", "v-animated-number__pose");
                        let glyph: HtmlElement = glyph_el.unchecked_into();
                        let rotate =
                            ((next_pose + 1) as f64 * 2.7 + index as f64 * 1.9).sin() * 1.8;
                        let ty = (next_pose as f64 * 1.7 + index as f64).cos() * 0.025;
                        glyph.style_to("rotate", &format!("{}deg", clean_zero(rotate)));
                        glyph.style_to("translate", &format!("0 {}em", clean_zero(ty)));
                        nodes.push(glyph.into());
                    }
                }
                clear_children(&element);
                for node in nodes {
                    let _ = element.append_child(&node);
                }
            }
        };
        let lane = LiveLane::new(0.0, paint.clone());
        paint(0.0);
        lane.to(1.0, transition, move || {
            current.set(Some(value));
            element.set_text_content(Some(&formatter.format(value)));
        });
        self.count_lane = Some(lane);
    }

    fn dispose(&mut self) {
        self.clear();
    }
}

#[cfg(target_arch = "wasm32")]
struct PainterGuard(
    Rc<RefCell<NumberPainter>>,
    Signal<Option<Rc<RefCell<NumberPainter>>>>,
);

#[cfg(target_arch = "wasm32")]
impl Drop for PainterGuard {
    fn drop(&mut self) {
        self.0.borrow_mut().dispose();
        let _ = self.1.try_write().map(|mut slot| *slot = None);
    }
}

/// Locale-aware numbers with a final accessible value and interruptible visual motion.
#[component]
pub fn AnimatedNumber(
    /// Numeric value to display. Non-finite values display `fallback` instead of zero.
    value: ReadSignal<f64>,
    /// BCP 47 locale tag used to format the number (defaults to `"en-US"`).
    #[props(into, default = "en-US".to_string())]
    locale: String,
    /// Optional formatting rules matching `Intl.NumberFormatOptions`.
    #[props(default)]
    format: Option<NumberFormatOptions>,
    /// Transition time in milliseconds, bounded to `0..=2000` and scaled by Flow speed.
    #[props(default = 500.0)]
    duration: f64,
    /// Count through values, roll each digit, or count in twelve drawn poses.
    #[props(default)]
    treatment: AnimatedNumberTreatment,
    /// Optional starting value for the first visible entrance. SSR always shows the final value.
    #[props(default)]
    from: Option<f64>,
    /// Text for `NaN` or infinite values; never presents missing data as zero.
    #[props(into, default = "—".to_string())]
    fallback: String,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let (watch_vis, stage) = use_motion_visibility();
    let (watch_quiet, local_quiet) = use_local_quiet();
    let current_value = value();
    let safe_value = current_value.is_finite().then_some(current_value);
    let options = format.unwrap_or_default();
    let format_key = options.signature_key();
    let signature = format!("{locale}:{format_key}");
    let formatter = NumberFormatter::new(&locale, &options);
    let formatted = safe_value.map_or_else(|| fallback.clone(), |v| formatter.format(v));
    let initial = use_hook(|| formatted.clone());
    let _initial_value = use_hook(|| safe_value);

    #[cfg(target_arch = "wasm32")]
    let painter: Signal<Option<Rc<RefCell<NumberPainter>>>> = use_signal(|| None);
    #[cfg(target_arch = "wasm32")]
    let entered = use_hook(|| Rc::new(Cell::new(false)));

    #[cfg(target_arch = "wasm32")]
    let mount_painter = {
        let mut painter = painter;
        use_behaviour(move |el| {
            let element: DomElement = el.into();
            let instance = Rc::new(RefCell::new(NumberPainter::new(element, _initial_value)));
            painter.set(Some(instance.clone()));
            PainterGuard(instance, painter)
        })
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mount_painter = use_behaviour(|_el| ());

    let stage_state = stage();
    let local_quiet_state = local_quiet();
    let still = !stage_state.enabled || !stage_state.in_view || local_quiet_state;

    // Reading choreography subscribes to Flow speed updates.
    let _ = choreography();
    let speed = crate::motion::settings().flow.speed;
    let safe_speed = if speed.is_finite() && speed > 0.0 {
        speed
    } else {
        1.0
    };
    let base_duration = if duration.is_finite() {
        duration.clamp(0.0, 2000.0)
    } else {
        500.0
    };
    let config = UpdateConfig {
        value: safe_value,
        locale,
        format: options,
        signature,
        treatment,
        duration_ms: base_duration / safe_speed,
        still,
        enabled: stage_state.enabled,
        in_view: stage_state.in_view,
        local_quiet: local_quiet_state,
        fallback,
        from,
    };

    #[cfg(target_arch = "wasm32")]
    use_effect(use_reactive((&config,), move |(config,)| {
        let Some(instance) = painter() else { return };
        let entrance = !entered.get() && config.enabled && config.in_view && !config.local_quiet;
        if config.in_view && config.enabled {
            entered.set(true);
        }
        let start = if entrance {
            config.from.filter(|v| v.is_finite())
        } else {
            None
        };
        instance.borrow_mut().update(&config, start);
    }));
    #[cfg(not(target_arch = "wasm32"))]
    let _ = &config;

    let base = attributes!(span {
        class: "v-animated-number",
        "data-slot": "animated-number",
        "data-treatment": treatment.as_str(),
        "data-quiet": still,
        onmounted: move |event: MountedEvent| {
            watch_vis.call(event.clone());
            watch_quiet.call(event);
        },
    });

    rsx! {
        span { ..merge(vec![base, attributes]),
            span { class: "v-animated-number__accessible", "{formatted}" }
            span {
                class: "v-animated-number__visual",
                aria_hidden: "true",
                onmounted: move |event: MountedEvent| mount_painter.call(event),
                "{initial}"
            }
        }
    }
}
