use super::{BloomOptions, BloomPoint, BloomSimulation, Command};
use crate::motion::browser::{
    dom::{self, ElementExt},
    frame,
};
use dioxus::prelude::Callback;
use std::{cell::RefCell, f64::consts::TAU, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, Element, HtmlCanvasElement, PointerEvent};

struct Field {
    host: Element,
    wordmark: Element,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    simulation: BloomSimulation,
    centers: Vec<BloomPoint>,
    words: Vec<(Element, bool)>,
    notify: Callback<(String, usize)>,
    colors: [String; 4],
    connection: String,
    width: f64,
    previous: Option<f64>,
    pointer: Option<BloomPoint>,
}

impl Field {
    fn palette(&mut self) {
        let Some(style) =
            dom::window().and_then(|w| w.get_computed_style(&self.host).ok().flatten())
        else {
            return;
        };
        let color = |name: &str, fallback: &str| {
            let value = style.get_property_value(name).unwrap_or_default();
            if value.trim().is_empty() {
                fallback.to_owned()
            } else {
                value.trim().to_owned()
            }
        };
        self.colors = std::array::from_fn(|i| color(&format!("--bloom-color-{i}"), "#F5B8DB"));
        self.connection = color("--bloom-connection", &self.colors[0]);
    }

    fn measure(&mut self) -> Vec<(String, usize)> {
        let rect = self.host.get_bounding_client_rect();
        let w = f64::from(self.host.client_width().max(1));
        let h = f64::from(self.host.client_height().max(1));
        let dpr = dom::window()
            .map(|win| win.device_pixel_ratio())
            .filter(|v| *v > 0.)
            .unwrap_or(1.)
            .min(2.)
            .min((2_000_000. / (w * h)).sqrt());
        self.simulation.resize(w, h);
        self.canvas.set_width((w * dpr).round().max(1.) as u32);
        self.canvas.set_height((h * dpr).round().max(1.) as u32);
        let _ = self.ctx.set_transform(
            f64::from(self.canvas.width()) / w,
            0.,
            0.,
            f64::from(self.canvas.height()) / h,
            0.,
            0.,
        );
        self.words.clear();
        self.centers.clear();
        if let Ok(nodes) = self.wordmark.query_selector_all("[data-bloom-word]") {
            for i in 0..nodes.length() {
                let Some(el) = nodes.get(i).and_then(|n| n.dyn_into::<Element>().ok()) else {
                    continue;
                };
                let r = el.get_bounding_client_rect();
                self.centers.push(BloomPoint {
                    x: r.left() - rect.left() - f64::from(self.host.client_left()) + r.width() / 2.,
                    y: r.top() - rect.top() - f64::from(self.host.client_top()) + r.height() / 2.,
                });
                let active = el.get_attribute("data-active").as_deref() == Some("true");
                self.words.push((el, active));
            }
        }
        self.draw()
    }

    fn draw(&mut self) -> Vec<(String, usize)> {
        let ctx = &self.ctx;
        let sim = &self.simulation;
        ctx.clear_rect(0., 0., sim.width, sim.height);
        ctx.set_line_width(self.width);
        let dist = sim.options().connection_distance;
        let dist2 = dist * dist;
        // Each disc covers the earlier connections beneath it.
        let particles = sim.particles();
        for (i, p) in particles.iter().enumerate() {
            ctx.set_global_alpha(0.8);
            ctx.set_fill_style_str(&self.colors[p.color]);
            ctx.begin_path();
            let _ = ctx.arc(p.x, p.y, p.radius, 0., TAU);
            ctx.fill();
            if self.width > 0. {
                ctx.set_global_alpha(0.15);
                ctx.set_stroke_style_str(&self.connection);
                for q in &particles[i + 1..] {
                    let dx = p.x - q.x;
                    let dy = p.y - q.y;
                    if dx * dx + dy * dy < dist2 {
                        ctx.begin_path();
                        ctx.move_to(p.x, p.y);
                        ctx.line_to(q.x, q.y);
                        ctx.stroke();
                    }
                }
            }
        }
        ctx.set_global_alpha(1.);
        let mut activated = Vec::new();
        for (i, ((el, active), &center)) in self.words.iter_mut().zip(&self.centers).enumerate() {
            let threshold = if *active { 60. } else { 30. };
            let next = particles.iter().any(|p| p.distance(center) < threshold);
            if next != *active {
                *active = next;
                let _ = el.set_attribute("data-active", if next { "true" } else { "false" });
                if next {
                    activated.push((el.text_content().unwrap_or_default(), i));
                }
            }
        }
        activated
    }

    fn tick(&mut self, now: f64) -> Vec<(String, usize)> {
        if let Some(previous) = self.previous.replace(now) {
            self.simulation
                .advance((now - previous) / 1000., &self.centers, self.pointer);
        }
        self.draw()
    }
}

pub(super) struct Runtime {
    pub seed: f64,
    field: Rc<RefCell<Field>>,
    ticker: Option<frame::Ticker>,
    _resize: Option<dom::Resizes>,
    _theme: Option<dom::Mutations>,
    _font: Option<dom::Listener>,
}

impl Runtime {
    pub fn mount(host: Element, seed: f64, notify: Callback<(String, usize)>) -> Option<Self> {
        let canvas = host
            .query_selector("[data-slot=bloom-canvas]")
            .ok()??
            .dyn_into::<HtmlCanvasElement>()
            .ok()?;
        let wordmark = host.query_selector("[data-slot=bloom-wordmark]").ok()??;
        let ctx = canvas
            .get_context("2d")
            .ok()??
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        let simulation = BloomSimulation::new(
            f64::from(host.client_width().max(1)),
            f64::from(host.client_height().max(1)),
            BloomOptions::default(),
            seed as u32,
        );
        let field = Rc::new(RefCell::new(Field {
            host: host.clone(),
            wordmark: wordmark.clone(),
            canvas,
            ctx,
            simulation,
            notify,
            words: Vec::new(),
            centers: Vec::new(),
            colors: std::array::from_fn(|_| "#F5B8DB".into()),
            connection: "#9AAB63".into(),
            width: 4.,
            previous: None,
            pointer: None,
        }));
        let measure = {
            let weak = Rc::downgrade(&field);
            move || {
                let Some(field) = weak.upgrade() else {
                    return;
                };
                let (notify, events) = {
                    let Ok(mut f) = field.try_borrow_mut() else {
                        return;
                    };
                    (f.notify, f.measure())
                };
                for event in events {
                    notify.call(event);
                }
            }
        };
        let resize = dom::Resizes::new({
            let measure = measure.clone();
            move |_| measure()
        });
        if let Some(observer) = &resize {
            observer.observe(&host);
            observer.observe(&wordmark);
        }
        let theme = dom::Mutations::new({
            let weak = Rc::downgrade(&field);
            move |_| {
                let Some(field) = weak.upgrade() else {
                    return;
                };
                let (notify, events) = {
                    let Ok(mut f) = field.try_borrow_mut() else {
                        return;
                    };
                    f.palette();
                    (f.notify, f.draw())
                };
                for event in events {
                    notify.call(event);
                }
            }
        });
        if let Some(observer) = &theme {
            let root = dom::document().and_then(|d| d.document_element());
            let names = [
                "data-mode",
                "data-palette",
                "data-contrast",
                "class",
                "style",
            ];
            observer.attributes(&host, &names);
            for parent in host.ancestors() {
                observer.attributes(
                    &parent,
                    if Some(&parent) == root.as_ref() {
                        &names
                    } else {
                        &names[..4]
                    },
                );
            }
        }
        let font = dom::document().map(|d| {
            let measure = measure.clone();
            dom::listen::<web_sys::Event>(&d.fonts(), "loadingdone", move |_| measure())
        });
        #[cfg(target_arch = "wasm32")]
        dom::on_fonts_ready(measure);
        field.borrow_mut().palette();
        field.borrow_mut().measure();
        Some(Self {
            seed,
            field,
            ticker: None,
            _resize: resize,
            _theme: theme,
            _font: font,
        })
    }

    pub fn configure(
        &mut self,
        options: BloomOptions,
        width: f64,
        moving: bool,
        interactive: bool,
    ) {
        let Ok(mut f) = self.field.try_borrow_mut() else {
            return;
        };
        f.simulation.configure(options);
        f.width = width;
        f.palette();
        let events = f.measure();
        let notify = f.notify;
        if !moving {
            self.ticker = None;
            f.previous = None;
        } else if self.ticker.is_none() {
            let weak = Rc::downgrade(&self.field);
            self.ticker = Some(frame::repeat(move |now| {
                let Some(field) = weak.upgrade() else {
                    return;
                };
                let (notify, events) = {
                    let Ok(mut f) = field.try_borrow_mut() else {
                        return;
                    };
                    let notify = f.notify;
                    let events = f.tick(now);
                    (notify, events)
                };
                for event in events {
                    notify.call(event);
                }
            }));
        }
        if !interactive || !moving {
            f.pointer = None;
        }
        drop(f);
        for event in events {
            notify.call(event);
        }
    }

    pub fn track(&self, event: &PointerEvent) {
        if self.ticker.is_none() {
            return;
        }
        let Ok(mut f) = self.field.try_borrow_mut() else {
            return;
        };
        let rect = f.host.get_bounding_client_rect();
        let (x, y) = dom::position(event);
        f.pointer = Some(BloomPoint {
            x: x - rect.left() - f64::from(f.host.client_left()),
            y: y - rect.top() - f64::from(f.host.client_top()),
        });
    }
    pub fn clear_pointer(&self) {
        if let Ok(mut f) = self.field.try_borrow_mut() {
            f.pointer = None;
        }
    }
    pub fn command(&self, command: Command) {
        let (notify, events) = {
            let Ok(mut field) = self.field.try_borrow_mut() else {
                return;
            };
            let f = &mut *field;
            match command {
                Command::Gather => {
                    f.simulation.gather();
                    if self.ticker.is_some() {
                        return;
                    }
                    f.simulation.settle(&f.centers);
                }
                Command::Scatter => f.simulation.scatter(),
                Command::Reset => {
                    f.simulation = BloomSimulation::new(
                        f.simulation.width,
                        f.simulation.height,
                        f.simulation.options(),
                        self.seed as u32,
                    );
                    f.previous = None;
                    f.pointer = None;
                }
            }
            (f.notify, f.draw())
        };
        for event in events {
            notify.call(event);
        }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.ticker = None;
        if let Ok(f) = self.field.try_borrow() {
            f.canvas.set_width(1);
            f.canvas.set_height(1);
        }
    }
}
