//! Sheen and grain on lively surfaces, and cycling colours.

use super::dom::{self, ElementExt, StyleExt};
use crate::motion::{
    body::Body,
    geometry::{js_round, path},
    settings::MorphConfig,
};
use std::cell::{Cell, RefCell};
use web_sys::SvgElement;

struct Defs {
    users: usize,
    svg: SvgElement,
}

thread_local! {
    static DEFS: RefCell<Option<Defs>> = const { RefCell::new(None) };
    static SERIAL: Cell<u32> = const { Cell::new(0) };
}

/// One gradient and one noise pattern, on the page while any lively body needs them.
fn acquire() -> Option<u32> {
    DEFS.with_borrow_mut(|shared| {
        if let Some(defs) = shared {
            defs.users += 1;
            return Some(SERIAL.get());
        }
        SERIAL.set(SERIAL.get() + 1);
        let id = SERIAL.get();
        let svg = dom::svg("svg", &[("id", "v-morph-defs"), ("width", "0"), ("height", "0"), ("aria-hidden", "true")])?;
        svg.attr("style", "position:absolute;width:0;height:0;overflow:hidden");
        let defs = dom::svg("defs", &[])?;
        let gradient = dom::svg("linearGradient", &[("id", &format!("v-sheen-{id}")), ("x1", "0"), ("y1", "0"), ("x2", "0"), ("y2", "1")])?;
        for (offset, color, opacity) in [("0", "rgb(255,255,255)", ".09"), (".45", "rgb(255,255,255)", "0"), ("1", "rgb(0,0,0)", ".03")] {
            let _ = gradient.append_child(&*dom::svg("stop", &[("offset", offset), ("stop-color", color), ("stop-opacity", opacity)])?);
        }
        let pattern = dom::svg(
            "pattern",
            &[("id", &format!("v-grain-{id}")), ("patternUnits", "userSpaceOnUse"), ("width", "160"), ("height", "160")],
        )?;
        let grain = js_sys::encode_uri_component(
            "<svg xmlns='http://www.w3.org/2000/svg' width='160' height='160'><filter id='n'><feTurbulence type='fractalNoise' baseFrequency='.9' numOctaves='2' stitchTiles='stitch'/><feColorMatrix values='0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 .6 0'/></filter><rect width='100%' height='100%' filter='url(#n)'/></svg>",
        );
        let _ = pattern.append_child(&*dom::svg("image", &[("href", &format!("data:image/svg+xml,{grain}")), ("width", "160"), ("height", "160")])?);
        let _ = defs.append_with_node_2(&gradient, &pattern);
        let _ = svg.append_child(&defs);
        let _ = dom::document()?.body()?.prepend_with_node_1(&svg);
        *shared = Some(Defs { users: 1, svg });
        Some(id)
    })
}

/// The two extra layers of a lively body.
pub(super) struct Overlays {
    sheen: SvgElement,
    grain: SvgElement,
    drawn: RefCell<String>,
}

impl Overlays {
    pub fn new(svg: &SvgElement) -> Option<Self> {
        let id = acquire()?;
        let layer = |name: &str| {
            dom::svg(
                "path",
                &[
                    ("data-morph-overlay", name),
                    ("fill", &format!("url(#v-{name}-{id})")),
                ],
            )
        };
        let (sheen, grain) = (layer("sheen")?, layer("grain")?);
        grain.style_to("mix-blend-mode", "soft-light");
        let _ = svg.append_with_node_2(&sheen, &grain);
        Some(Self {
            sheen,
            grain,
            drawn: RefCell::default(),
        })
    }

    pub fn paint(&self, points: &[(f64, f64)], body: &Body, cfg: &MorphConfig) {
        let inset: Vec<_> = points
            .iter()
            .zip(&body.base.samples)
            .map(|((x, y), s)| (x - s.nx * 0.75, y - s.ny * 0.75))
            .collect();
        let d = path(&inset, body.base.poly);
        if *self.drawn.borrow() != d {
            self.sheen.attr("d", &d);
            self.grain.attr("d", &d);
            self.drawn.replace(d);
        }
        self.sheen.style_to("opacity", &cfg.sheen.to_string());
        self.grain.style_to("opacity", &cfg.grain.to_string());
    }
}

impl Drop for Overlays {
    fn drop(&mut self) {
        self.sheen.remove();
        self.grain.remove();
        DEFS.with_borrow_mut(|shared| {
            if let Some(defs) = shared {
                defs.users -= 1;
                if defs.users == 0 {
                    defs.svg.remove();
                    *shared = None;
                }
            }
        });
    }
}

/// An authored `#rrggbb` colour.
pub(super) type Rgb = [f64; 3];

pub(super) fn parse(color: &str) -> Option<Rgb> {
    let hex = color
        .trim()
        .strip_prefix('#')
        .filter(|h| h.len() == 6 && h.is_ascii())?;
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok().map(f64::from);
    Some([channel(0)?, channel(2)?, channel(4)?])
}

/// The colour at `seconds` in a slow loop through `colors`.
pub(super) fn cycle(colors: &[Rgb], seconds: f64) -> String {
    let at = (seconds * 0.35) % colors.len() as f64;
    let index = at.floor() as usize;
    let (from, to) = (colors[index], colors[(index + 1) % colors.len()]);
    let [r, g, b] = std::array::from_fn(|i| js_round(from[i] + (to[i] - from[i]) * at.fract()));
    format!("rgb({r},{g},{b})")
}
