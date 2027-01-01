use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER,
        browser::{dom::ElementExt, lane::LiveLane},
        shapes, use_choreography, use_live_behaviour, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::RefCell, rc::Rc};

macro_rules! names {
    ($(#[$doc:meta])* $type:ident: $($(#[$variant_doc:meta])* $variant:ident = $name:literal,)*) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        #[allow(missing_docs, reason = "a shape's name says what it is")]
        pub enum $type { $($(#[$variant_doc])* $variant,)* }

        impl $type {
            /// Every shape.
            pub const ALL: &[Self] = &[$(Self::$variant),*];

            /// Upstream's name for the shape.
            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $name),* }
            }
        }
    };
}

names! {
    /// What a [`Shape`] shows.
    ShapeName:
    Arc = "arc",
    Blob4 = "blob-4",
    Circle = "circle",
    Crescent = "crescent",
    Cross = "cross",
    Droplet = "droplet",
    Heart = "heart",
    Hex = "hex",
    #[default]
    Star4 = "star-4",
    Star8 = "star-8",
    Triangle = "triangle",
    Daisy12 = "daisy-12",
    Petal7 = "petal-7",
    Aster9 = "aster-9",
    Sunburst24 = "sunburst-24",
    CloverSoft = "clover-soft",
    Cloud3 = "cloud-3",
    PebbleSoft = "pebble-soft",
    PebbleTall = "pebble-tall",
    RibbonSoft = "ribbon-soft",
    ScallopedSquare = "scalloped-square",
    Cushion = "cushion",
    SeedWing = "seed-wing",
    Star5 = "star-5",
    Star6 = "star-6",
    Flower5 = "flower-5",
    Flower6 = "flower-6",
    Flower8 = "flower-8",
    Splat4 = "splat-4",
    Splat5 = "splat-5",
    Scallop = "scallop",
    Pebble = "pebble",
    Squircle = "squircle",
    Egg = "egg",
    Bean = "bean",
    Leaf = "leaf",
}

names! {
    /// What a [`ShapeMorph`] shows. Any of these can turn into any other.
    SignatureShape:
    #[default]
    Daisy12 = "daisy-12",
    Petal7 = "petal-7",
    Aster9 = "aster-9",
    Sunburst24 = "sunburst-24",
    CloverSoft = "clover-soft",
    Cloud3 = "cloud-3",
    PebbleSoft = "pebble-soft",
    PebbleTall = "pebble-tall",
    RibbonSoft = "ribbon-soft",
    ScallopedSquare = "scalloped-square",
    Cushion = "cushion",
    SeedWing = "seed-wing",
}

impl SignatureShape {
    /// Returns the 96-cubic-segment SVG path string matching upstream `signatureShapePaths[name]`.
    pub fn path(self) -> String {
        shapes::find(self.name())
            .map(shapes::Shape::path)
            .unwrap_or_default()
    }
}

fn path(name: &str) -> String {
    shapes::find(name)
        .map(shapes::Shape::path)
        .unwrap_or_default()
}

/// The shape as a CSS image, spelled as upstream spells it so that parity can compare them.
fn mask(shape: ShapeName) -> String {
    use ShapeName::*;
    let drawing = match shape {
        Arc => r##"<path d="M50 10A40 40 0 0 1 84.6 70" fill="none" stroke="#000" stroke-width="18" stroke-linecap="round"></path>"##.into(),
        Circle => r#"<circle cx="50" cy="50" r="46"></circle>"#.into(),
        Hex => r#"<polygon points="25,6.7 75,6.7 100,50 75,93.3 25,93.3 0,50"></polygon>"#.into(),
        Star8 => r#"<polygon points="50,2 61.48,22.28 83.94,16.06 77.72,38.52 98,50 77.72,61.48 83.94,83.94 61.48,77.72 50,98 38.52,77.72 16.06,83.94 22.28,61.48 2,50 22.28,38.52 16.06,16.06 38.52,22.28"></polygon>"#.into(),
        Blob4 | Crescent | Cross | Droplet | Heart | Star4 | Triangle => format!(r#"<path d="{}"></path>"#, path(shape.name())),
        _ => format!(r#"<path d="{}"/>"#, path(shape.name())),
    };
    let root = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">"#;
    let root = if drawing.ends_with("/>") {
        root.into()
    } else {
        root.replace('"', "'")
    };
    let mut url = String::from(r#"url("data:image/svg+xml,"#);
    for c in root.chars().chain(drawing.chars()).chain("</svg>".chars()) {
        if c.is_ascii_alphanumeric() || "-_.!~*()".contains(c) {
            url.push(c);
        } else {
            url.push_str(&format!("%{:02X}", u32::from(c)));
        }
    }
    url + r#"")"#
}

/// A decorative silhouette the size of the text around it, in the text's colour. Set `--c` for
/// another colour.
#[component]
pub fn Shape(
    #[props(default)] name: ShapeName,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = i)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mask = use_memo(use_reactive(&name, mask));
    let mut base = attributes!(i {
        class: format!("v-shape -{}", name.name()),
        "data-slot": "shape",
        aria_hidden: "true",
    });
    base.extend([
        style("--m", mask()),
        style("mask", "var(--m) center / contain no-repeat"),
    ]);
    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { i { ..attributes, {children} } },
    }
}

/// How a [`ShapeMorph`] is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShapeMorphVariant {
    /// Filled with the colour of the text.
    #[default]
    Fill,
    /// A thin line.
    Outline,
}

/// A silhouette that turns into the next one when `name` changes. It fills its container.
#[component]
pub fn ShapeMorph(
    #[props(default)] name: SignatureShape,
    #[props(default)] variant: ShapeMorphVariant,
    /// Says what the drawing means. Leave it out for decoration.
    #[props(into)]
    label: Option<String>,
    #[props(extends = GlobalAttributes, extends = svg)] attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let (watch, stage) = use_motion_visibility();
    let target = use_memo(use_reactive(&name, |name| path(name.name())));
    let first = use_hook(|| target.peek().clone());
    let shown = use_hook(|| Rc::new(RefCell::new(first.clone())));
    let animate = use_live_behaviour(move |svg| {
        let to = target.read();
        if *shown.borrow() == *to {
            return None;
        }
        let line = svg.query_selector("path").ok()??;
        let (shown, from, to) = (shown.clone(), shown.borrow().clone(), to.clone());
        let choreography = choreography();
        if choreography.quiet || !stage().enabled || !stage().in_view {
            line.attr("d", &to);
            let mut buf = shown.borrow_mut();
            buf.clear();
            buf.push_str(&to);
            return None;
        }
        let blended = shapes::BlendedPath::new(&from, &to);
        let lane = LiveLane::new(0.0, move |percent| {
            let mut buf = shown.borrow_mut();
            if percent == 100.0 {
                buf.clear();
                buf.push_str(&to);
            } else {
                blended.write_into(percent / 100.0, &mut buf);
            }
            line.attr("d", &buf);
        });
        lane.to(100.0, choreography.transition, || {});
        Some(lane)
    });
    let fill = variant == ShapeMorphVariant::Fill;
    let label = label.filter(|label| !label.is_empty());
    let base = attributes!(svg {
        class: "v-shape-morph",
        "data-slot": "shape-morph",
        "data-shape": name.name(),
        "data-variant": if fill { "fill" } else { "outline" },
        view_box: "0 0 100 100",
        role: label.is_some().then_some("img"),
        "aria-hidden": label.is_none().then_some("true"),
        "aria-label": label,
        "focusable": "false",
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            animate.call(event);
        },
    });
    rsx! {
        svg { ..merge(vec![base, attributes]),
            path {
                // In a browser the engine leads the way from one outline to the next.
                d: if BROWSER { first } else { target() },
                fill: if fill { "currentColor" } else { "none" },
                stroke: if fill { "none" } else { "currentColor" },
                stroke_width: if fill { "0" } else { "2" },
                "vector-effect": "non-scaling-stroke",
            }
        }
    }
}
