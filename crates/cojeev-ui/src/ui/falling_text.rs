//! Measured word rectangles fall, collide, and settle inside their own bounded stage.
//!
//! Exports [`FallingText`].
//!
//! Upstream accepts `replayKey?: string | number`; this port takes `replay_key: ReadSignal<u64>`
//! to match [`super::reference_text::use_reference_clock`].

#[cfg(any(target_arch = "wasm32", test))]
use super::reference_text::{FallingBody, bounded, fall_step};
use super::reference_text::{ReferenceTextSize, use_reference_clock, use_reference_text};
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
#[cfg(target_arch = "wasm32")]
use {
    crate::motion::browser::dom::{self, StyleExt},
    std::{cell::RefCell, rc::Rc},
    wasm_bindgen::JsCast,
    web_sys::{Element as DomElement, HtmlElement},
};

const MAX_WORDS: usize = 80;
#[cfg(target_arch = "wasm32")]
const FALL_DURATION_MS: f64 = 4200.0;
#[cfg(target_arch = "wasm32")]
const STAGE_INSET: f64 = 8.0;

#[cfg(any(target_arch = "wasm32", test))]
const MIN_GRAVITY: f64 = 100.0;
#[cfg(any(target_arch = "wasm32", test))]
const MAX_GRAVITY: f64 = 2400.0;
#[cfg(any(target_arch = "wasm32", test))]
const DEFAULT_GRAVITY: f64 = 900.0;

/// Splits a phrase into non-empty whitespace-delimited words.
fn split_words(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}

/// Deterministic initial horizontal velocity matching upstream `Math.sin(i * 3.2) * 65`.
#[cfg(any(target_arch = "wasm32", test))]
fn initial_vx(index: usize) -> f64 {
    (index as f64 * 3.2).sin() * 65.0
}

/// Resolves pairwise axis-aligned box collisions between falling word bodies.
#[cfg(any(target_arch = "wasm32", test))]
fn resolve_collisions(bodies: &mut [FallingBody], width: f64, height: f64) {
    let len = bodies.len();
    for i in 0..len {
        for j in (i + 1)..len {
            let a = bodies[i];
            let b = bodies[j];
            let ox = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
            let oy = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
            if ox > 0.0 && oy > 0.0 {
                if oy < ox {
                    let (top_idx, bottom_idx) = if a.y < b.y { (i, j) } else { (j, i) };
                    bodies[top_idx].y = (bodies[top_idx].y - oy * 0.65).max(0.0);
                    let bottom_floor = height - bodies[bottom_idx].h;
                    bodies[bottom_idx].y = (bodies[bottom_idx].y + oy * 0.35).min(bottom_floor);
                    bodies[top_idx].vy = -bodies[top_idx].vy.abs() * 0.22;
                    bodies[top_idx].vx *= 0.94;
                } else {
                    let (left_idx, right_idx) = if a.x < b.x { (i, j) } else { (j, i) };
                    bodies[left_idx].x = (bodies[left_idx].x - ox * 0.5).max(0.0);
                    let right_wall = width - bodies[right_idx].w;
                    bodies[right_idx].x = (bodies[right_idx].x + ox * 0.5).min(right_wall);
                    bodies[left_idx].vx = -bodies[left_idx].vx.abs() * 0.3;
                    bodies[right_idx].vx = bodies[right_idx].vx.abs() * 0.3;
                }
            }
        }
    }
}

/// Steps all bodies under bounded gravity and resolves pairwise collisions.
#[cfg(any(target_arch = "wasm32", test))]
fn step_bodies(bodies: &mut [FallingBody], width: f64, height: f64, dt: f64, gravity: f64) {
    let g = bounded(gravity, MIN_GRAVITY, MAX_GRAVITY, DEFAULT_GRAVITY);
    for body in bodies.iter_mut() {
        *body = fall_step(*body, width, height, dt, g);
    }
    resolve_collisions(bodies, width, height);
}

#[cfg(target_arch = "wasm32")]
#[derive(Default)]
struct SimState {
    host: Option<HtmlElement>,
    letters: Vec<HtmlElement>,
    bodies: Vec<FallingBody>,
    width: f64,
    height: f64,
    gravity: f64,
    active: bool,
    last_content_size: Option<(f64, f64)>,
}

#[cfg(target_arch = "wasm32")]
fn collect_words(host: &HtmlElement) -> Vec<HtmlElement> {
    let mut words = Vec::new();
    if let Ok(nodes) = host.query_selector_all("[data-falling-word]") {
        for idx in 0..nodes.length() {
            if let Some(node) = nodes.item(idx)
                && let Ok(word) = node.dyn_into::<HtmlElement>()
            {
                words.push(word);
            }
        }
    }
    words
}

#[cfg(target_arch = "wasm32")]
fn clear_words(host: &HtmlElement) {
    for word in collect_words(host) {
        let _ = word.remove_attribute("style");
    }
    let _ = host.set_attribute("data-state", "still");
}

#[cfg(target_arch = "wasm32")]
fn measure_stage(state: &mut SimState) {
    let Some(el) = state.host.as_ref() else {
        state.letters.clear();
        state.bodies.clear();
        return;
    };
    let letters = collect_words(el);
    for word in &letters {
        word.style_to("transform", "");
        word.style_to("position", "");
        word.style_to("left", "");
        word.style_to("top", "");
        word.style_to("width", "");
    }
    let box_rect = el.get_bounding_client_rect();
    let width = box_rect.width() - STAGE_INSET * 2.0;
    let height = box_rect.height() - STAGE_INSET * 2.0;
    let bodies: Vec<FallingBody> = letters
        .iter()
        .enumerate()
        .map(|(i, word)| {
            let r = word.get_bounding_client_rect();
            FallingBody {
                x: r.x() - box_rect.x() - STAGE_INSET,
                y: r.y() - box_rect.y() - STAGE_INSET,
                w: r.width(),
                h: r.height(),
                vx: initial_vx(i),
                vy: 0.0,
                angle: 0.0,
            }
        })
        .collect();
    for (word, body) in letters.iter().zip(bodies.iter()) {
        word.style_to("position", "absolute");
        word.style_to("left", "8px");
        word.style_to("top", "8px");
        word.style_to("width", &format!("{}px", body.w));
    }
    state.letters = letters;
    state.bodies = bodies;
    state.width = width;
    state.height = height;
}

/// Measured word rectangles fall, collide, and settle inside their own bounded stage.
#[component]
pub fn FallingText(
    /// Text phrase whose words fall and settle inside the stage.
    #[props(into)]
    text: ReadSignal<String>,
    /// Downward acceleration in px/s², clamped to `[100, 2400]` with fallback `900`.
    #[props(default = 900.0)]
    gravity: ReadSignal<f64>,
    /// Freezes motion and returns words to their readable resting layout.
    #[props(default)]
    paused: ReadSignal<bool>,
    /// Changing this value re-measures and replays the fall from the top.
    #[props(default)]
    replay_key: ReadSignal<u64>,
    /// Visual stage scale.
    #[props(default)]
    size: ReferenceTextSize,
    /// Attributes merged onto the root stage element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let handle = use_reference_text(paused());
    let animate =
        use_memo(move || (handle.running)() && split_words(&text.read()).len() <= MAX_WORDS);
    let clock_key = use_signal(|| 0_u64);

    #[cfg(target_arch = "wasm32")]
    let mut host = use_signal(|| None::<HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let sim = use_hook(|| Rc::new(RefCell::new(SimState::default())));
    #[cfg(target_arch = "wasm32")]
    let mut last_inputs = use_hook(|| CopyValue::new(None::<(bool, String, u64, u64)>));

    #[cfg(target_arch = "wasm32")]
    {
        let sim_drop = sim.clone();
        use_drop(move || {
            if let Ok(mut state) = sim_drop.try_borrow_mut() {
                state.active = false;
                if let Some(el) = state.host.take() {
                    clear_words(&el);
                }
                state.letters.clear();
                state.bodies.clear();
            }
        });

        let sim_eff = sim.clone();
        let mut clock_key_eff = clock_key;
        use_effect(move || {
            let active = animate();
            let current_text = text();
            let current_gravity = bounded(gravity(), MIN_GRAVITY, MAX_GRAVITY, DEFAULT_GRAVITY);
            let current_replay = replay_key();
            let Some(el) = host() else {
                let mut state = sim_eff.borrow_mut();
                state.active = false;
                state.host = None;
                return;
            };
            let inputs = (
                active,
                current_text,
                current_gravity.to_bits(),
                current_replay,
            );
            let changed = last_inputs.peek().as_ref() != Some(&inputs);
            last_inputs.set(Some(inputs));

            let mut state = sim_eff.borrow_mut();
            state.host = Some(el.clone());
            state.gravity = current_gravity;
            if !active {
                state.active = false;
                state.last_content_size = None;
                state.letters.clear();
                state.bodies.clear();
                clear_words(&el);
                return;
            }
            state.active = true;
            if changed {
                measure_stage(&mut state);
                let _ = el.set_attribute("data-state", "falling");
                let next = clock_key_eff.peek().wrapping_add(1);
                clock_key_eff.set(next);
            }
        });

        let sim_resize = sim.clone();
        let mut clock_key_resize = clock_key;
        let restart = use_callback(move |()| {
            let next = clock_key_resize.peek().wrapping_add(1);
            clock_key_resize.set(next);
        });
        let mut resize_guard = use_hook(|| CopyValue::new(None::<dom::Resizes>));
        use_effect(move || {
            resize_guard.set(None);
            let active = animate();
            let Some(el) = host() else { return };
            if !active {
                return;
            }
            let sim_cb = sim_resize.clone();
            let observer = dom::Resizes::new(move |sizes| {
                let Some(&content_size) = sizes.first() else {
                    return;
                };
                let should_restart = {
                    let Ok(mut state) = sim_cb.try_borrow_mut() else {
                        return;
                    };
                    if !state.active {
                        false
                    } else if let Some(prev) = state.last_content_size {
                        if (prev.0 - content_size.0).abs() > 0.5
                            || (prev.1 - content_size.1).abs() > 0.5
                        {
                            state.last_content_size = Some(content_size);
                            measure_stage(&mut state);
                            true
                        } else {
                            false
                        }
                    } else {
                        state.last_content_size = Some(content_size);
                        false
                    }
                };
                if should_restart {
                    restart.call(());
                }
            });
            if let Some(observer) = observer {
                observer.observe(&el);
                resize_guard.set(Some(observer));
            }
        });
    }

    #[cfg(target_arch = "wasm32")]
    let sim_draw = sim.clone();
    use_reference_clock(animate.into(), clock_key.into(), move |elapsed, delta| {
        #[cfg(target_arch = "wasm32")]
        {
            let Ok(mut state) = sim_draw.try_borrow_mut() else {
                return false;
            };
            if !state.active || state.letters.is_empty() {
                return false;
            }
            let Some(el) = state.host.clone() else {
                return false;
            };
            let width = state.width;
            let height = state.height;
            let gravity = state.gravity;
            step_bodies(&mut state.bodies, width, height, delta, gravity);
            for (word, body) in state.letters.iter().zip(state.bodies.iter()) {
                word.style_to(
                    "transform",
                    &format!("translate({}px,{}px)", body.x, body.y),
                );
            }
            let still_falling = elapsed < FALL_DURATION_MS;
            let _ = el.set_attribute(
                "data-state",
                if still_falling { "falling" } else { "settled" },
            );
            still_falling
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (elapsed, delta);
            false
        }
    });

    let on_host_mounted = use_callback(move |event: MountedEvent| {
        handle.onmounted.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<DomElement>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            host.set(el);
        }
    });

    let is_running = animate();
    let current_text = text();
    let words: Vec<String> = split_words(&current_text)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let base = attributes!(div {
        class: "v-falling-text",
        "data-slot": "falling-text",
        "data-size": size.as_str(),
        "data-running": if is_running { "true" } else { "false" },
        "data-state": if is_running { "falling" } else { "still" },
        onmounted: on_host_mounted,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            span { class: "v-falling-text__accessible", "{current_text}" }
            div { class: "v-falling-text__sentence", "aria-hidden": "true",
                for (i, word) in words.iter().enumerate() {
                    span { key: "{i}", "data-falling-word": "", "{word}" }
                    " "
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_words_ignoring_extra_whitespace() {
        assert_eq!(
            split_words("  Hello   world\t\nagain  "),
            vec!["Hello", "world", "again"]
        );
        assert!(split_words("   ").is_empty());
    }

    #[test]
    fn initial_velocity_matches_upstream_formula() {
        assert_eq!(initial_vx(0), 0.0);
        let expected_1 = (3.2_f64).sin() * 65.0;
        assert!((initial_vx(1) - expected_1).abs() < 1e-12);
    }

    #[test]
    fn resolves_vertical_and_horizontal_collisions() {
        let mut stacked = vec![
            FallingBody {
                x: 10.0,
                y: 10.0,
                vx: 10.0,
                vy: 120.0,
                w: 60.0,
                h: 30.0,
                angle: 0.0,
            },
            FallingBody {
                x: 12.0,
                y: 30.0,
                vx: -10.0,
                vy: 0.0,
                w: 60.0,
                h: 30.0,
                angle: 0.0,
            },
        ];
        resolve_collisions(&mut stacked, 200.0, 200.0);
        assert!(stacked[0].y < 10.0);
        assert!(stacked[1].y > 30.0);
        assert!(stacked[0].vy < 0.0);

        let mut side_by_side = vec![
            FallingBody {
                x: 20.0,
                y: 50.0,
                vx: 40.0,
                vy: 0.0,
                w: 40.0,
                h: 80.0,
                angle: 0.0,
            },
            FallingBody {
                x: 50.0,
                y: 50.0,
                vx: -40.0,
                vy: 0.0,
                w: 40.0,
                h: 80.0,
                angle: 0.0,
            },
        ];
        resolve_collisions(&mut side_by_side, 200.0, 200.0);
        assert!(side_by_side[0].x < 20.0);
        assert!(side_by_side[1].x > 50.0);
        assert!(side_by_side[0].vx < 0.0);
        assert!(side_by_side[1].vx > 0.0);
    }

    #[test]
    fn step_bodies_bounds_gravity_and_stays_in_stage() {
        let mut bodies = vec![FallingBody {
            x: 10.0,
            y: 10.0,
            vx: 50.0,
            vy: 0.0,
            w: 40.0,
            h: 24.0,
            angle: 0.0,
        }];
        step_bodies(&mut bodies, 200.0, 120.0, 16.0, f64::NAN);
        assert!(bodies[0].y > 10.0);
        assert!(bodies[0].vy > 0.0);
        assert!((0.0..=160.0).contains(&bodies[0].x));
        assert!((0.0..=96.0).contains(&bodies[0].y));
    }
}
