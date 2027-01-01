//! Shared scoped Canvas 2D surface powering Phase 6 pointer and field effects.
//!
//! Ported from `upstream/registry/cojeev/lib/reference-field.tsx` and
//! `upstream/registry/cojeev/lib/reference-field-paint.ts`.

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::{
    attributes::{merge, style},
    motion::{geometry::format_coord, use_motion_visibility},
    ui::reference_effect_geometry::{bounded_count, bounded_number},
};

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, f64::consts::PI, rc::Rc};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

#[cfg(target_arch = "wasm32")]
use web_sys::{
    CanvasRenderingContext2d, Element as WebElement, HtmlCanvasElement, HtmlElement,
    HtmlImageElement, MouseEvent, PointerEvent,
};

#[cfg(target_arch = "wasm32")]
use crate::{
    motion::browser::{dom, frame},
    ui::reference_effect_geometry::{
        Point, Ripple, SwarmPoint, make_swarm, ripple_offset, step_swarm,
    },
};

/// Accent palette token used by `ReferenceField` effects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ReferenceFieldTone {
    /// `--v-pink` accent.
    #[default]
    Pink,
    /// `--v-olive` accent.
    Olive,
    /// `--v-blue` accent.
    Blue,
    /// `--v-yellow` accent.
    Yellow,
}

impl ReferenceFieldTone {
    /// Upstream `data-tone` string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pink => "pink",
            Self::Olive => "olive",
            Self::Blue => "blue",
            Self::Yellow => "yellow",
        }
    }

    /// Palette slot index (`0..=3`).
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub const fn index(self) -> usize {
        match self {
            Self::Pink => 0,
            Self::Olive => 1,
            Self::Blue => 2,
            Self::Yellow => 3,
        }
    }
}

/// Which scoped Canvas 2D effect painter [`ReferenceField`] runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FieldKind {
    SwarmCursor,
    GhostCursor,
    ClickSpark,
    MagicRings,
    Strands,
    MetaBalls,
    ElasticMesh,
    RippleDistortion,
    ImageTrail,
}

impl FieldKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SwarmCursor => "swarm-cursor",
            Self::GhostCursor => "ghost-cursor",
            Self::ClickSpark => "click-spark",
            Self::MagicRings => "magic-rings",
            Self::Strands => "strands",
            Self::MetaBalls => "meta-balls",
            Self::ElasticMesh => "elastic-mesh",
            Self::RippleDistortion => "ripple-distortion",
            Self::ImageTrail => "image-trail",
        }
    }
}

/// Shared scoped Canvas 2D host for all 9 `reference-field` effect components.
#[component]
pub(crate) fn ReferenceField(
    kind: FieldKind,
    #[props(default)] paused: bool,
    #[props(default)] tone: ReferenceFieldTone,
    #[props(default = 1.0)] speed: f64,
    #[props(default = 18.0)] count: f64,
    #[props(default = 320.0)] height: f64,
    src: Option<String>,
    #[props(default)] images: Vec<String>,
    children: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (vis_mount, stage) = use_motion_visibility();
    let safe_count = bounded_count(count, 18, 64);
    let safe_speed = bounded_number(speed, 1.0, 0.1, 3.0);
    let safe_height = bounded_number(height, 320.0, 120.0, 1000.0);
    let running = stage().enabled && stage().in_view && !paused;
    let images_key = images.join("\u{0}");

    #[cfg(target_arch = "wasm32")]
    let mut host_el = use_signal(|| None::<HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut canvas_el = use_signal(|| None::<HtmlCanvasElement>);
    #[cfg(target_arch = "wasm32")]
    let mut mount_rev = use_signal(|| 0_u64);
    #[cfg(target_arch = "wasm32")]
    let live_state = use_hook(|| {
        CopyValue::new(Rc::new(RefCell::new(LiveParams {
            running,
            speed: safe_speed,
        })))
    });
    #[cfg(target_arch = "wasm32")]
    {
        live_state.peek().borrow_mut().running = running;
        live_state.peek().borrow_mut().speed = safe_speed;
    }
    #[cfg(target_arch = "wasm32")]
    let mut runtime = use_hook(|| CopyValue::new(None::<FieldRuntime>));
    #[cfg(target_arch = "wasm32")]
    let wake_cell: WakeCell = use_hook(|| Rc::new(RefCell::new(None)));
    #[cfg(target_arch = "wasm32")]
    let ticker_rc: Rc<RefCell<Option<frame::Ticker>>> = use_hook(|| Rc::new(RefCell::new(None)));
    #[cfg(target_arch = "wasm32")]
    let ticker_drop = Rc::clone(&ticker_rc);
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        let _ = ticker_drop.borrow_mut().take();
    });

    #[cfg(target_arch = "wasm32")]
    let ticker_mount = Rc::clone(&ticker_rc);
    #[cfg(target_arch = "wasm32")]
    let wake_mount = Rc::clone(&wake_cell);
    #[cfg(target_arch = "wasm32")]
    use_effect(use_reactive(
        (&kind, &safe_count, &src, &images_key, &tone),
        move |(k, cnt, src_opt, imgs_key, t)| {
            let _ = ticker_mount.borrow_mut().take();
            runtime.set(None);
            let (Some(element), Some(canvas)) = (host_el(), canvas_el()) else {
                return;
            };
            let Some(rt) = FieldRuntime::mount(
                element,
                canvas,
                k,
                cnt,
                src_opt,
                imgs_key,
                t,
                Rc::clone(&*live_state.peek()),
                Rc::clone(&wake_mount),
            ) else {
                return;
            };
            runtime.set(Some(rt));
            let _ = mount_rev
                .try_write()
                .map(|mut rev| *rev = rev.wrapping_add(1));
        },
    ));

    #[cfg(target_arch = "wasm32")]
    use_effect(use_reactive((&running,), move |(is_running,)| {
        let _ = mount_rev();
        let _ = ticker_rc.borrow_mut().take();
        *wake_cell.borrow_mut() = None;
        let guard = runtime.peek();
        let Some(rt) = guard.as_ref() else {
            return;
        };
        if !is_running {
            rt.painter.borrow_mut().draw(0.0, false);
            return;
        }
        let painter = Rc::clone(&rt.painter);
        let live = Rc::clone(&*live_state.peek());
        let ticker_slot = Rc::clone(&ticker_rc);
        let start_loop: Rc<dyn Fn()> = Rc::new(move || {
            if ticker_slot.borrow().is_some() {
                return;
            }
            let painter_cb = Rc::clone(&painter);
            let live_cb = Rc::clone(&live);
            let slot_cb = Rc::clone(&ticker_slot);
            let prev = RefCell::new(0.0_f64);
            let handle = frame::repeat(move |elapsed| {
                let mut last = prev.borrow_mut();
                let raw_delta = if *last == 0.0 {
                    0.0
                } else {
                    (elapsed - *last).max(0.0)
                };
                *last = elapsed;
                let delta = raw_delta.min(33.0) * live_cb.borrow().speed;
                let mut p = painter_cb.borrow_mut();
                p.draw(delta, true);
                if p.is_idle() {
                    let _ = slot_cb.borrow_mut().take();
                }
            });
            *ticker_slot.borrow_mut() = Some(handle);
        });
        *wake_cell.borrow_mut() = Some(Rc::clone(&start_loop));
        if rt.painter.borrow().is_idle() {
            rt.painter.borrow_mut().draw(0.0, true);
        } else {
            start_loop();
        }
    }));

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (safe_count, safe_speed, src, images_key);

    let class_name = format!("v-{}", kind.as_str());
    let mut base = attributes!(div {
        class: class_name,
        "data-slot": kind.as_str(),
        "data-running": if running { "true" } else { "false" },
        "data-tone": tone.as_str(),
        onmounted: move |event: MountedEvent| {
            vis_mount.call(event.clone());
            #[cfg(target_arch = "wasm32")]
            if let Some(el) = event.data().downcast::<WebElement>() {
                let _ = host_el
                    .try_write()
                    .map(|mut slot| *slot = Some(el.clone().unchecked_into::<HtmlElement>()));
            }
        },
    });
    for (prop, val) in [
        ("position", "relative".to_string()),
        ("isolation", "isolate".to_string()),
        ("overflow", "hidden".to_string()),
        ("min-width", "0".to_string()),
        ("width", "100%".to_string()),
        ("height", format!("{}px", format_coord(safe_height))),
        ("border-radius", "var(--r-panel)".to_string()),
        ("color", "var(--v-text)".to_string()),
        ("background", "var(--v-beige)".to_string()),
    ] {
        base.push(style(prop, val));
    }

    rsx! {
        div { ..merge(vec![base, attributes]),
            canvas {
                "aria-hidden": "true",
                style: "position:absolute;inset:0;width:100%;height:100%;pointer-events:none",
                onmounted: move |event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(el) = event.data().downcast::<WebElement>() {
                        canvas_el.set(el.clone().dyn_into::<HtmlCanvasElement>().ok());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = event;
                },
            }
            if let Some(content) = children {
                div {
                    style: "position:relative;z-index:1;min-height:100%;display:grid;place-items:center;padding:24px;pointer-events:none",
                    div { style: "pointer-events:auto;max-width:100%", {content} }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct LiveParams {
    running: bool,
    speed: f64,
}

#[cfg(target_arch = "wasm32")]
struct Trail {
    x: f64,
    y: f64,
    time: f64,
    index: usize,
}

#[cfg(target_arch = "wasm32")]
struct FieldPainter {
    kind: FieldKind,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    count: usize,
    width: f64,
    height: f64,
    time: f64,
    active: bool,
    pointer: Point,
    last_trail: Point,
    waves: Vec<Ripple>,
    trails: Vec<Trail>,
    bursts: Vec<Ripple>,
    swarm: Vec<SwarmPoint>,
    mesh: Vec<SwarmPoint>,
    meta_prev: Vec<f64>,
    meta_curr: Vec<f64>,
    vertices: Vec<Point>,
    texture: Option<HtmlCanvasElement>,
    texture_dirty: bool,
    palette: [String; 4],
    ink: String,
    tone: usize,
    images: Vec<HtmlImageElement>,
}

#[cfg(target_arch = "wasm32")]
impl FieldPainter {
    fn new(
        kind: FieldKind,
        canvas: HtmlCanvasElement,
        ctx: CanvasRenderingContext2d,
        count: usize,
    ) -> Self {
        let needs_texture = matches!(kind, FieldKind::ElasticMesh | FieldKind::RippleDistortion);
        let texture = needs_texture
            .then(|| {
                dom::document()
                    .and_then(|d| d.create_element("canvas").ok())
                    .and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok())
            })
            .flatten();
        Self {
            kind,
            canvas,
            ctx,
            count,
            width: 1.0,
            height: 1.0,
            time: 0.0,
            active: false,
            pointer: Point { x: 0.5, y: 0.5 },
            last_trail: Point {
                x: -999.0,
                y: -999.0,
            },
            waves: Vec::new(),
            trails: Vec::new(),
            bursts: Vec::new(),
            swarm: match kind {
                FieldKind::SwarmCursor => make_swarm(count),
                FieldKind::GhostCursor => make_swarm(1),
                _ => Vec::new(),
            },
            mesh: if kind == FieldKind::ElasticMesh {
                vec![SwarmPoint::default(); 17 * 11]
            } else {
                Vec::new()
            },
            meta_prev: Vec::new(),
            meta_curr: Vec::new(),
            vertices: Vec::new(),
            texture,
            texture_dirty: true,
            palette: [
                "#f5b8db".to_string(),
                "#9aab63".to_string(),
                "#b6caeb".to_string(),
                "#f5d867".to_string(),
            ],
            ink: "#111111".to_string(),
            tone: 0,
            images: Vec::new(),
        }
    }

    fn is_mesh_settled(&self) -> bool {
        !self.active
            && self.mesh.iter().all(|p| {
                p.x.abs() < 1e-3 && p.y.abs() < 1e-3 && p.vx.abs() < 1e-3 && p.vy.abs() < 1e-3
            })
    }

    fn is_idle(&self) -> bool {
        match self.kind {
            FieldKind::ClickSpark => self.bursts.is_empty(),
            FieldKind::ImageTrail => self.trails.is_empty(),
            FieldKind::RippleDistortion => self.waves.is_empty(),
            FieldKind::ElasticMesh => self.is_mesh_settled(),
            _ => false,
        }
    }

    fn invalidate(&mut self) {
        self.texture_dirty = true;
    }

    fn resize(&mut self, w: f64, h: f64) {
        let old = Point {
            x: self.width,
            y: self.height,
        };
        self.width = w;
        self.height = h;
        self.pointer = Point {
            x: w / 2.0,
            y: h / 2.0,
        };
        for p in &mut self.swarm {
            if (old.x - 1.0).abs() < f64::EPSILON {
                p.x += w / 2.0;
            } else {
                p.x = p.x / old.x * w;
            }
            if (old.y - 1.0).abs() < f64::EPSILON {
                p.y += h / 2.0;
            } else {
                p.y = p.y / old.y * h;
            }
        }
        self.texture_dirty = true;
    }

    fn move_to(&mut self, p: Point) {
        self.pointer = p;
        self.active = true;
        if self.kind == FieldKind::RippleDistortion
            && self
                .waves
                .last()
                .is_none_or(|last| self.time - last.time > 0.06)
        {
            push_capped(
                &mut self.waves,
                Ripple {
                    x: p.x,
                    y: p.y,
                    time: self.time,
                },
                12,
            );
        }
        if self.kind == FieldKind::ImageTrail
            && (p.x - self.last_trail.x).hypot(p.y - self.last_trail.y) > 42.0
        {
            let index = self.trails.last().map_or(0, |last| last.index + 1);
            push_capped(
                &mut self.trails,
                Trail {
                    x: p.x,
                    y: p.y,
                    time: self.time,
                    index,
                },
                10,
            );
            self.last_trail = p;
        }
    }

    fn leave(&mut self) {
        self.active = false;
        self.last_trail = Point {
            x: -999.0,
            y: -999.0,
        };
    }

    fn click(&mut self, p: Point) {
        self.pointer = p;
        self.active = true;
        push_capped(
            &mut self.bursts,
            Ripple {
                x: p.x,
                y: p.y,
                time: self.time,
            },
            8,
        );
        push_capped(
            &mut self.waves,
            Ripple {
                x: p.x,
                y: p.y,
                time: self.time,
            },
            12,
        );
        for (i, particle) in self.swarm.iter_mut().enumerate() {
            let angle = i as f64 * 2.4;
            particle.vx += angle.cos() * 650.0;
            particle.vy += angle.sin() * 650.0;
        }
        if self.kind == FieldKind::ImageTrail {
            let index = self.trails.last().map_or(0, |last| last.index + 1);
            push_capped(
                &mut self.trails,
                Trail {
                    x: p.x,
                    y: p.y,
                    time: self.time,
                    index,
                },
                10,
            );
        }
    }

    fn dot(&self, x: f64, y: f64, r: f64, color: &str) {
        self.ctx.set_fill_style_str(color);
        self.ctx.begin_path();
        let _ = self.ctx.arc(x, y, r.max(0.1), 0.0, PI * 2.0);
        self.ctx.fill();
    }

    fn draw(&mut self, delta: f64, running: bool) {
        if running {
            self.time += delta / 1000.0;
        }
        let width = self.width;
        let height = self.height;
        let time = self.time;
        let color = self.palette[self.tone.min(3)].clone();
        let target = if self.active {
            self.pointer
        } else {
            Point {
                x: width / 2.0,
                y: height / 2.0,
            }
        };

        self.ctx.clear_rect(0.0, 0.0, width, height);
        self.ctx.set_global_alpha(1.0);
        self.ctx.set_line_cap("round");
        self.ctx.set_line_join("round");

        match self.kind {
            FieldKind::SwarmCursor => {
                if running {
                    step_swarm(
                        &mut self.swarm,
                        target,
                        delta,
                        time,
                        (width * 0.13).min(45.0),
                    );
                }
                for (i, p) in self.swarm.iter().enumerate() {
                    let shade = &self.palette[i % 4];
                    self.ctx.set_stroke_style_str(shade);
                    self.ctx.set_line_width(2.0);
                    self.ctx.set_global_alpha(0.3);
                    self.ctx.begin_path();
                    self.ctx.move_to(p.x, p.y);
                    self.ctx.line_to(p.x - p.vx * 0.07, p.y - p.vy * 0.07);
                    self.ctx.stroke();

                    self.ctx.set_global_alpha(0.85);
                    self.ctx.save();
                    let _ = self.ctx.translate(p.x, p.y);
                    let _ = self.ctx.rotate(p.vy.atan2(p.vx));
                    let _ = self.ctx.scale(1.4, 0.82);
                    self.dot(0.0, 0.0, 4.0 + (i % 3) as f64, shade);
                    self.ctx.restore();
                }
            }
            FieldKind::GhostCursor => {
                if running {
                    step_swarm(&mut self.swarm, target, delta, time, 10.0);
                }
                if let Some(head) = self.swarm.first().copied() {
                    if running {
                        push_capped(
                            &mut self.trails,
                            Trail {
                                x: head.x,
                                y: head.y,
                                time,
                                index: 0,
                            },
                            28,
                        );
                    }
                    let len = self.trails.len().max(1) as f64;
                    self.ctx.set_fill_style_str(&color);
                    for (i, item) in self.trails.iter().enumerate() {
                        let frac = i as f64 / len;
                        self.ctx.set_global_alpha(frac * 0.18);
                        self.ctx.begin_path();
                        let _ = self
                            .ctx
                            .arc(item.x, item.y, 8.0 + frac * 18.0, 0.0, PI * 2.0);
                        self.ctx.fill();
                    }
                    self.ctx.set_global_alpha(0.75);
                    self.ctx.set_stroke_style_str(&color);
                    self.ctx.set_line_width(1.5);
                    self.ctx.begin_path();
                    let _ = self.ctx.ellipse(
                        head.x,
                        head.y,
                        18.0,
                        23.0,
                        time.sin() * 0.2,
                        0.0,
                        PI * 2.0,
                    );
                    self.ctx.stroke();
                }
            }
            FieldKind::ClickSpark => {
                self.bursts.retain(|burst| time - burst.time < 0.7);
                let spokes = self.count.clamp(1, 24);
                for burst in &self.bursts {
                    let p = (time - burst.time) / 0.7;
                    let eased = 1.0 - (1.0 - p).powi(3);
                    let r = 8.0 + eased * 44.0;
                    let len = 12.0 * (1.0 - p);
                    self.ctx.set_line_width(3.0 * (1.0 - p));
                    self.ctx.set_global_alpha(1.0 - p);
                    for bucket in 0..4.min(spokes) {
                        self.ctx.set_stroke_style_str(&self.palette[bucket]);
                        self.ctx.begin_path();
                        let mut i = bucket;
                        while i < spokes {
                            let angle = i as f64 / spokes as f64 * PI * 2.0;
                            let (sin_a, cos_a) = angle.sin_cos();
                            self.ctx.move_to(burst.x + cos_a * r, burst.y + sin_a * r);
                            self.ctx
                                .line_to(burst.x + cos_a * (r + len), burst.y + sin_a * (r + len));
                            i += 4;
                        }
                        self.ctx.stroke();
                    }
                }
            }
            FieldKind::MagicRings => {
                let cx = width / 2.0
                    + if self.active {
                        (self.pointer.x - width / 2.0) * 0.1
                    } else {
                        0.0
                    };
                let cy = height / 2.0
                    + if self.active {
                        (self.pointer.y - height / 2.0) * 0.1
                    } else {
                        0.0
                    };
                let rings = self.count.clamp(1, 10);
                let base_r = width.min(height) * 0.43;
                for i in 0..rings {
                    let phase = (time * 0.18 + i as f64 / rings as f64) % 1.0;
                    let r = 16.0 + phase * base_r;
                    self.ctx.set_global_alpha((phase * PI).sin() * 0.9);
                    self.ctx.set_stroke_style_str(&self.palette[i % 4]);
                    self.ctx.set_line_width(1.5 + (1.0 - phase) * 2.0);
                    self.ctx.begin_path();
                    let _ = self.ctx.ellipse(
                        cx,
                        cy,
                        r,
                        r * (0.72 + 0.08 * (time + i as f64).sin()),
                        -0.3,
                        0.1 + time * 0.1,
                        PI * 2.0 - 0.4 + time * 0.1,
                    );
                    self.ctx.stroke();
                }
            }
            FieldKind::Strands => {
                let strands = self.count.clamp(1, 12);
                let half = strands as f64 / 2.0;
                for i in 0..strands {
                    self.ctx.set_stroke_style_str(&self.palette[i % 4]);
                    self.ctx.set_global_alpha(0.72);
                    self.ctx.set_line_width(1.5 + (i % 3) as f64);
                    self.ctx.begin_path();
                    let mut x = 0.0;
                    while x <= width {
                        let frac = x / width.max(1.0);
                        let envelope = (frac * PI).sin();
                        let y = height / 2.0
                            + (frac * (6.0 + i as f64 * 0.25)
                                + time * (0.4 + i as f64 * 0.035)
                                + i as f64 * 0.6)
                                .sin()
                                * height
                                * 0.23
                                * envelope
                            + (i as f64 - half) * 3.0;
                        if x == 0.0 {
                            self.ctx.move_to(x, y);
                        } else {
                            self.ctx.line_to(x, y);
                        }
                        x += 5.0;
                    }
                    self.ctx.stroke();
                }
            }
            FieldKind::MetaBalls => {
                let n = self.count.clamp(1, 10);
                let mut balls = [(0.0_f64, 0.0_f64, 0.0_f64); 11];
                for (i, slot) in balls.iter_mut().take(n).enumerate() {
                    let br = 21.0 + (i % 3) as f64 * 5.0;
                    *slot = (
                        width / 2.0 + (time * 0.4 + i as f64 * 2.2).sin() * width * 0.24,
                        height / 2.0 + (time * 0.47 + i as f64 * 1.7).cos() * height * 0.22,
                        br * br,
                    );
                }
                let ball_count = if self.active {
                    balls[n] = (self.pointer.x, self.pointer.y, 26.0 * 26.0);
                    n + 1
                } else {
                    n
                };
                let active_balls = &balls[..ball_count];
                let step = (width / 110.0).max(4.0);
                let cols = (width / step).ceil().max(1.0) as usize;
                let rows = (height / step).ceil().max(1.0) as usize;
                let field = |x: f64, y: f64| -> f64 {
                    let mut acc = 0.0;
                    for &(bx, by, r2) in active_balls {
                        let dx = x - bx;
                        let dy = y - by;
                        acc += r2 / (dx * dx + dy * dy).max(1.0);
                    }
                    acc
                };
                self.meta_prev.resize(cols + 1, 0.0);
                self.meta_curr.resize(cols + 1, 0.0);
                for gx in 0..=cols {
                    self.meta_prev[gx] = field(gx as f64 * step, 0.0);
                }
                self.ctx.set_fill_style_str(&color);
                self.ctx.begin_path();
                for gy in 0..rows {
                    let y = gy as f64 * step;
                    let y1 = y + step;
                    for gx in 0..=cols {
                        self.meta_curr[gx] = field(gx as f64 * step, y1);
                    }
                    for gx in 0..cols {
                        let x = gx as f64 * step;
                        let x1 = x + step;
                        let values = [
                            self.meta_prev[gx],
                            self.meta_prev[gx + 1],
                            self.meta_curr[gx + 1],
                            self.meta_curr[gx],
                        ];
                        if values[0] < 1.0 && values[1] < 1.0 && values[2] < 1.0 && values[3] < 1.0
                        {
                            continue;
                        }
                        let corners = [
                            Point { x, y },
                            Point { x: x1, y },
                            Point { x: x1, y: y1 },
                            Point { x, y: y1 },
                        ];
                        let mut poly = [Point { x: 0.0, y: 0.0 }; 8];
                        let mut len = 0usize;
                        for i in 0..4 {
                            let next = (i + 1) & 3;
                            let (a, b) = (corners[i], corners[next]);
                            let (av, bv) = (values[i], values[next]);
                            if av >= 1.0 {
                                poly[len] = a;
                                len += 1;
                            }
                            if (av >= 1.0) != (bv >= 1.0) {
                                let t = (1.0 - av) / (bv - av);
                                poly[len] = Point {
                                    x: a.x + (b.x - a.x) * t,
                                    y: a.y + (b.y - a.y) * t,
                                };
                                len += 1;
                            }
                        }
                        if len > 0 {
                            self.ctx.move_to(poly[0].x, poly[0].y);
                            for pt in &poly[1..len] {
                                self.ctx.line_to(pt.x, pt.y);
                            }
                            self.ctx.close_path();
                        }
                    }
                    std::mem::swap(&mut self.meta_prev, &mut self.meta_curr);
                }
                self.ctx.fill();
            }
            FieldKind::ImageTrail => {
                self.trails.retain(|item| time - item.time < 1.5);
                let fallback = [Trail {
                    x: width / 2.0,
                    y: height / 2.0,
                    time,
                    index: 0,
                }];
                let items: &[Trail] = if running || !self.trails.is_empty() {
                    &self.trails
                } else {
                    &fallback
                };
                let side = (width * 0.27).min(110.0);
                for item in items {
                    let age = (time - item.time).max(0.0);
                    let img = (!self.images.is_empty())
                        .then(|| &self.images[item.index % self.images.len()]);
                    let opacity = (age * 12.0 + 0.15).min(1.0) * ((1.5 - age) * 2.0).min(1.0);
                    self.ctx.save();
                    self.ctx
                        .set_global_alpha(if running { opacity.max(0.0) } else { 0.8 });
                    let _ = self.ctx.translate(item.x, item.y - age * 12.0);
                    let _ = self.ctx.rotate(((item.index % 5) as f64 - 2.0) * 0.09);
                    round_rect_path(
                        &self.ctx,
                        -side / 2.0,
                        -side * 0.62,
                        side,
                        side * 1.24,
                        12.0,
                    );
                    self.ctx.clip();
                    self.ctx.set_fill_style_str(&self.palette[item.index % 4]);
                    self.ctx
                        .fill_rect(-side / 2.0, -side * 0.62, side, side * 1.24);
                    if let Some(image) = img
                        && image.complete()
                        && image.natural_width() > 0
                    {
                        let _ = self.ctx.draw_image_with_html_image_element_and_dw_and_dh(
                            image,
                            -side / 2.0,
                            -side * 0.62,
                            side,
                            side * 1.24,
                        );
                    } else {
                        self.ctx.set_global_alpha(self.ctx.global_alpha() * 0.8);
                        self.dot(0.0, 0.0, side * 0.28, &self.ink);
                    }
                    self.ctx.restore();
                }
            }
            FieldKind::RippleDistortion | FieldKind::ElasticMesh => {
                let Some(texture) = self.texture.clone() else {
                    return;
                };
                if self.texture_dirty {
                    texture.set_width(width.round().max(1.0) as u32);
                    texture.set_height(height.round().max(1.0) as u32);
                    if let Ok(Some(raw)) = texture.get_context("2d")
                        && let Ok(paint) = raw.dyn_into::<CanvasRenderingContext2d>()
                    {
                        paint.set_fill_style_str(&self.palette[(self.tone + 2) % 4]);
                        paint.fill_rect(0.0, 0.0, width, height);
                        for i in 0..7 {
                            paint.set_fill_style_str(&self.palette[i % 4]);
                            paint.begin_path();
                            let _ = paint.ellipse(
                                width * (0.2 + (i % 3) as f64 * 0.3),
                                height * (0.2 + (i / 3) as f64 * 0.3),
                                width * 0.19,
                                height * 0.19,
                                i as f64,
                                0.0,
                                PI * 2.0,
                            );
                            paint.fill();
                            paint.set_stroke_style_str(&self.ink);
                            paint.set_line_width(1.0);
                            paint.stroke();
                        }
                        if let Some(image) = self.images.first()
                            && image.complete()
                            && image.natural_width() > 0
                        {
                            let iw = image.natural_width() as f64;
                            let ih = image.natural_height() as f64;
                            let ratio = (width / iw).max(height / ih);
                            let dw = iw * ratio;
                            let dh = ih * ratio;
                            let _ = paint.draw_image_with_html_image_element_and_dw_and_dh(
                                image,
                                (width - dw) / 2.0,
                                (height - dh) / 2.0,
                                dw,
                                dh,
                            );
                        }
                    }
                    self.texture_dirty = false;
                }
                self.waves.retain(|wave| time - wave.time < 1.6);
                if self.kind == FieldKind::RippleDistortion && self.waves.is_empty() {
                    let _ = self
                        .ctx
                        .draw_image_with_html_canvas_element(&texture, 0.0, 0.0);
                    self.ctx.set_global_alpha(1.0);
                    return;
                }
                if self.kind == FieldKind::ElasticMesh && self.is_mesh_settled() {
                    let _ = self
                        .ctx
                        .draw_image_with_html_canvas_element(&texture, 0.0, 0.0);
                    self.ctx.set_stroke_style_str(&self.ink);
                    self.ctx.set_global_alpha(0.13);
                    self.ctx.set_line_width(0.5);
                    self.ctx.begin_path();
                    for y in 0..10 {
                        let py = y as f64 / 10.0 * height;
                        self.ctx.move_to(0.0, py);
                        self.ctx.line_to(width, py);
                    }
                    for x in 1..=16 {
                        let px = x as f64 / 16.0 * width;
                        self.ctx.move_to(px, 0.0);
                        self.ctx.line_to(px, height);
                    }
                    self.ctx.stroke();
                    self.ctx.set_global_alpha(1.0);
                    return;
                }
                let (columns, rows) = if self.kind == FieldKind::ElasticMesh {
                    (16usize, 10usize)
                } else {
                    (32usize, 20usize)
                };
                let stride = columns + 1;
                self.vertices.clear();
                self.vertices.reserve((rows + 1) * stride);
                let dt = (delta / 1000.0).min(0.033);
                let damp = (-8.0 * dt).exp();
                for y in 0..=rows {
                    for x in 0..=columns {
                        let px = x as f64 / columns as f64 * width;
                        let py = y as f64 / rows as f64 * height;
                        let mut offset = ripple_offset(px, py, &self.waves, time);
                        if self.kind == FieldKind::ElasticMesh {
                            let idx = y * stride + x;
                            let d = (self.pointer.x - px).hypot(self.pointer.y - py);
                            let influence = if self.active && running {
                                (-(d * d) / 9000.0).exp()
                            } else {
                                0.0
                            };
                            let p = &mut self.mesh[idx];
                            if running {
                                p.vx = (p.vx
                                    + ((self.pointer.x - px) * influence * 0.38 - p.x) * 80.0 * dt)
                                    * damp;
                                p.vy = (p.vy
                                    + ((self.pointer.y - py) * influence * 0.38 - p.y) * 80.0 * dt)
                                    * damp;
                                p.x += p.vx * dt;
                                p.y += p.vy * dt;
                            }
                            offset = Point { x: p.x, y: p.y };
                        }
                        let edge = (x as f64 / columns as f64 * PI).sin()
                            * (y as f64 / rows as f64 * PI).sin();
                        self.vertices.push(Point {
                            x: px + offset.x * edge,
                            y: py + offset.y * edge,
                        });
                    }
                }
                let sw = width / columns as f64;
                let sh = height / rows as f64;
                for y in 0..rows {
                    for x in 0..columns {
                        let a = self.vertices[y * stride + x];
                        let b = self.vertices[y * stride + x + 1];
                        let c = self.vertices[(y + 1) * stride + x];
                        let d = self.vertices[(y + 1) * stride + x + 1];
                        let sx = x as f64 / columns as f64 * width;
                        let sy = y as f64 / rows as f64 * height;
                        draw_triangle(
                            &self.ctx,
                            &texture,
                            [
                                Point { x: sx, y: sy },
                                Point { x: sx + sw, y: sy },
                                Point { x: sx, y: sy + sh },
                            ],
                            [a, b, c],
                        );
                        draw_triangle(
                            &self.ctx,
                            &texture,
                            [
                                Point {
                                    x: sx + sw,
                                    y: sy + sh,
                                },
                                Point { x: sx, y: sy + sh },
                                Point { x: sx + sw, y: sy },
                            ],
                            [d, c, b],
                        );
                    }
                }
                if self.kind == FieldKind::ElasticMesh {
                    self.ctx.set_stroke_style_str(&self.ink);
                    self.ctx.set_global_alpha(0.13);
                    self.ctx.set_line_width(0.5);
                    self.ctx.begin_path();
                    for y in 0..rows {
                        for x in 0..columns {
                            let a = self.vertices[y * stride + x];
                            let b = self.vertices[y * stride + x + 1];
                            let d = self.vertices[(y + 1) * stride + x + 1];
                            self.ctx.move_to(a.x, a.y);
                            self.ctx.line_to(b.x, b.y);
                            self.ctx.line_to(d.x, d.y);
                        }
                    }
                    self.ctx.stroke();
                    self.ctx.set_global_alpha(1.0);
                }
            }
        }
        self.ctx.set_global_alpha(1.0);
    }
}

#[cfg(target_arch = "wasm32")]
fn push_capped<T>(buf: &mut Vec<T>, item: T, cap: usize) {
    if buf.len() >= cap {
        let drop_count = buf.len() + 1 - cap;
        buf.drain(..drop_count);
    }
    buf.push(item);
}

#[cfg(target_arch = "wasm32")]
fn round_rect_path(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let radius = r.min(w / 2.0).min(h / 2.0).max(0.0);
    ctx.begin_path();
    ctx.move_to(x + radius, y);
    let _ = ctx.arc_to(x + w, y, x + w, y + h, radius);
    let _ = ctx.arc_to(x + w, y + h, x, y + h, radius);
    let _ = ctx.arc_to(x, y + h, x, y, radius);
    let _ = ctx.arc_to(x, y, x + w, y, radius);
    ctx.close_path();
}

#[cfg(target_arch = "wasm32")]
fn draw_triangle(
    ctx: &CanvasRenderingContext2d,
    image: &HtmlCanvasElement,
    source: [Point; 3],
    destination: [Point; 3],
) {
    let [s0, s1, s2] = source;
    let [d0, d1, d2] = destination;
    let (sx1, sy1) = (s1.x - s0.x, s1.y - s0.y);
    let (sx2, sy2) = (s2.x - s0.x, s2.y - s0.y);
    let determinant = sx1 * sy2 - sx2 * sy1;
    if determinant.abs() < 0.001 {
        return;
    }
    let (dx1, dy1) = (d1.x - d0.x, d1.y - d0.y);
    let (dx2, dy2) = (d2.x - d0.x, d2.y - d0.y);
    let a = (dx1 * sy2 - dx2 * sy1) / determinant;
    let b = (dy1 * sy2 - dy2 * sy1) / determinant;
    let c = (dx2 * sx1 - dx1 * sx2) / determinant;
    let d = (dy2 * sx1 - dy1 * sx2) / determinant;
    let lengths = [
        (d1.x - d2.x).hypot(d1.y - d2.y),
        (d0.x - d2.x).hypot(d0.y - d2.y),
        (d0.x - d1.x).hypot(d0.y - d1.y),
    ];
    let perimeter = lengths[0] + lengths[1] + lengths[2];
    if perimeter <= 0.0 {
        return;
    }
    let radius = (dx1 * dy2 - dx2 * dy1).abs() / perimeter;
    if radius < 0.001 {
        return;
    }
    let cx = (d0.x * lengths[0] + d1.x * lengths[1] + d2.x * lengths[2]) / perimeter;
    let cy = (d0.y * lengths[0] + d1.y * lengths[1] + d2.y * lengths[2]) / perimeter;
    let expand = |pt: Point| Point {
        x: pt.x + (pt.x - cx) / radius,
        y: pt.y + (pt.y - cy) / radius,
    };
    let c0 = expand(d0);
    let c1 = expand(d1);
    let c2 = expand(d2);
    ctx.save();
    ctx.begin_path();
    ctx.move_to(c0.x, c0.y);
    ctx.line_to(c1.x, c1.y);
    ctx.line_to(c2.x, c2.y);
    ctx.close_path();
    ctx.clip();
    let _ = ctx.transform(
        a,
        b,
        c,
        d,
        d0.x - a * s0.x - c * s0.y,
        d0.y - b * s0.x - d * s0.y,
    );
    let _ = ctx.draw_image_with_html_canvas_element(image, 0.0, 0.0);
    ctx.restore();
}

#[cfg(target_arch = "wasm32")]
type WakeCell = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

#[cfg(target_arch = "wasm32")]
struct AssetHandle {
    image: HtmlImageElement,
    _onload: Closure<dyn FnMut()>,
    _onerror: Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
struct FieldRuntime {
    painter: Rc<RefCell<FieldPainter>>,
    assets: Vec<AssetHandle>,
    _resize: Option<dom::Resizes>,
    _theme: dom::ThemeObserver,
    _move: dom::Listener,
    _leave: dom::Listener,
    _click: dom::Listener,
}

#[cfg(target_arch = "wasm32")]
impl Drop for FieldRuntime {
    fn drop(&mut self) {
        for asset in &self.assets {
            asset.image.set_onload(None);
            asset.image.set_onerror(None);
        }
        if let Ok(painter) = self.painter.try_borrow() {
            painter.canvas.set_width(1);
            painter.canvas.set_height(1);
            if let Some(tex) = &painter.texture {
                tex.set_width(1);
                tex.set_height(1);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl FieldRuntime {
    #[allow(clippy::too_many_arguments)]
    fn mount(
        element: HtmlElement,
        canvas: HtmlCanvasElement,
        kind: FieldKind,
        safe_count: usize,
        src: Option<String>,
        images_key: String,
        tone: ReferenceFieldTone,
        live: Rc<RefCell<LiveParams>>,
        wake_cell: WakeCell,
    ) -> Option<Self> {
        let context = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok());
        let Some(context) = context else {
            let _ = element.set_attribute("data-render-state", "unavailable");
            return None;
        };

        let painter = Rc::new(RefCell::new(FieldPainter::new(
            kind,
            canvas.clone(),
            context.clone(),
            safe_count,
        )));
        let urls: Vec<String> = match src.filter(|url| !url.is_empty()) {
            Some(url) => vec![url],
            None if images_key.is_empty() => Vec::new(),
            None => images_key.split('\u{0}').map(str::to_owned).collect(),
        };
        let mut assets = Vec::new();
        let mut img_els = Vec::new();
        for url in urls.into_iter().take(12) {
            let Ok(image) = HtmlImageElement::new() else {
                continue;
            };
            let p_load = Rc::clone(&painter);
            let live_load = Rc::clone(&live);
            let on_load = Closure::<dyn FnMut()>::new(move || {
                let mut r = p_load.borrow_mut();
                r.invalidate();
                let running = r.is_idle() && live_load.borrow().running;
                r.draw(0.0, running);
            });
            let el_err = element.clone();
            let on_err = Closure::<dyn FnMut()>::new(move || {
                let _ = el_err.set_attribute("data-asset-state", "fallback");
            });
            image.set_onload(Some(on_load.as_ref().unchecked_ref()));
            image.set_onerror(Some(on_err.as_ref().unchecked_ref()));
            image.set_src(&url);
            img_els.push(image.clone());
            assets.push(AssetHandle {
                image,
                _onload: on_load,
                _onerror: on_err,
            });
        }
        painter.borrow_mut().images = img_els;

        let appearance_key = Rc::new(RefCell::new(String::new()));
        let repaint = {
            let el = element.clone();
            let painter = Rc::clone(&painter);
            let appearance_key = Rc::clone(&appearance_key);
            let live = Rc::clone(&live);
            move || {
                let Some(style_decl) =
                    dom::window().and_then(|w| w.get_computed_style(&el).ok()?)
                else {
                    return false;
                };
                let fallbacks = ["#f5b8db", "#9aab63", "#b6caeb", "#f5d867"];
                let vars = ["--v-pink", "--v-olive", "--v-blue", "--v-yellow"];
                let palette = [
                    read_var(&style_decl, vars[0], fallbacks[0]),
                    read_var(&style_decl, vars[1], fallbacks[1]),
                    read_var(&style_decl, vars[2], fallbacks[2]),
                    read_var(&style_decl, vars[3], fallbacks[3]),
                ];
                let ink = style_decl.get_property_value("color").unwrap_or_default();
                let next_key = format!("{}|{ink}", palette.join("|"));
                if *appearance_key.borrow() == next_key {
                    return false;
                }
                *appearance_key.borrow_mut() = next_key;
                let mut r = painter.borrow_mut();
                r.palette = palette;
                r.ink = ink;
                r.invalidate();
                let running = r.is_idle() && live.borrow().running;
                r.draw(0.0, running);
                true
            }
        };

        let resize_fn = {
            let el = element.clone();
            let canvas = canvas.clone();
            let ctx = context;
            let painter = Rc::clone(&painter);
            let repaint = repaint.clone();
            let live = Rc::clone(&live);
            let tone_idx = tone.index();
            move || {
                let w = el.client_width().max(1) as f64;
                let h = el.client_height().max(1) as f64;
                let dpr = dom::window()
                    .map_or(1.0, |win| win.device_pixel_ratio())
                    .max(0.0);
                let ratio = (if dpr == 0.0 { 1.0 } else { dpr })
                    .min(2.0)
                    .min((900_000.0 / (w * h)).sqrt());
                canvas.set_width((w * ratio).round().max(1.0) as u32);
                canvas.set_height((h * ratio).round().max(1.0) as u32);
                let _ = ctx.set_transform(ratio, 0.0, 0.0, ratio, 0.0, 0.0);
                {
                    let mut r = painter.borrow_mut();
                    r.resize(w, h);
                    r.tone = tone_idx;
                }
                if !repaint() {
                    let mut r = painter.borrow_mut();
                    let running = r.is_idle() && live.borrow().running;
                    r.draw(0.0, running);
                }
                let _ = el.set_attribute("data-render-state", "ready");
            }
        };

        let resize_obs = dom::Resizes::new({
            let resize_fn = resize_fn.clone();
            move |_| resize_fn()
        });
        if let Some(obs) = &resize_obs {
            obs.observe(element.as_ref());
        }

        let rp = repaint.clone();
        let theme = dom::ThemeObserver::new(element.as_ref(), move || {
            let _ = rp();
        });

        let point_from = |el: &HtmlElement, ev: &MouseEvent| {
            let rect = el.get_bounding_client_rect();
            let cw = el.client_width().max(1) as f64;
            let ch = el.client_height().max(1) as f64;
            let (cx, cy) = dom::mouse_position(ev);
            Point {
                x: (cx - rect.left()) * cw / rect.width().max(1.0),
                y: (cy - rect.top()) * ch / rect.height().max(1.0),
            }
        };

        let move_listener = {
            let el = element.clone();
            let p = Rc::clone(&painter);
            let live = Rc::clone(&live);
            let wake = Rc::clone(&wake_cell);
            dom::listen(&element, "pointermove", move |ev: PointerEvent| {
                if live.borrow().running {
                    let mouse: &MouseEvent = ev.unchecked_ref();
                    let pt = point_from(&el, mouse);
                    p.borrow_mut().move_to(pt);
                    if let Some(f) = wake.borrow().as_ref() {
                        f();
                    }
                }
            })
        };
        let leave_listener = {
            let p = Rc::clone(&painter);
            dom::listen(&element, "pointerleave", move |_: PointerEvent| {
                p.borrow_mut().leave();
            })
        };
        let click_listener = {
            let el = element.clone();
            let p = Rc::clone(&painter);
            let live = Rc::clone(&live);
            let wake = Rc::clone(&wake_cell);
            dom::listen(&element, "click", move |ev: MouseEvent| {
                if !live.borrow().running {
                    return;
                }
                let pt = if ev.detail() == 0 {
                    Point {
                        x: el.client_width() as f64 / 2.0,
                        y: el.client_height() as f64 / 2.0,
                    }
                } else {
                    point_from(&el, &ev)
                };
                p.borrow_mut().click(pt);
                if let Some(f) = wake.borrow().as_ref() {
                    f();
                }
            })
        };

        resize_fn();

        Some(Self {
            painter,
            assets,
            _resize: resize_obs,
            _theme: theme,
            _move: move_listener,
            _leave: leave_listener,
            _click: click_listener,
        })
    }
}

#[cfg(target_arch = "wasm32")]
fn read_var(decl: &web_sys::CssStyleDeclaration, name: &str, fallback: &str) -> String {
    let val = decl.get_property_value(name).unwrap_or_default();
    let trimmed = val.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}
