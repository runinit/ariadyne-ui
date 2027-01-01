//! Upstream finds icons by name at run time and downloads most of them on first use. Here every icon
//! is a constant in [`icons`], so a wrong name does not compile, and only icons that are used add to
//! the size. The lists of names and descriptions of motions behind upstream's icon explorer are left
//! out, apart from [`icons::ALL`].

use crate::{
    attributes::{merge, style},
    motion::{
        MorphCategory, animation::Ease, choreography::ease::SETTLE, use_choreography,
        use_flow_press, use_live_behaviour, use_morph,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::any::Any;

/// Every icon, by its [Lucide](https://lucide.dev/icons) name.
#[rustfmt::skip]
#[path = "icon/data.rs"]
pub mod icons;
pub(crate) mod motion;

/// An element's tag and attributes.
type Node = (&'static str, &'static [(&'static str, &'static str)]);

/// A drawing in a 24 by 24 box, from [`icons`].
#[derive(Clone, Copy)]
pub struct IconData {
    name: &'static str,
    /// The name of the drawing, when `name` is another word for it.
    canonical: &'static str,
    nodes: &'static [Node],
    motions: &'static [motion::Motion],
    /// Redrawn for [`IconTreatment::Organic`].
    organic: Option<&'static [Node]>,
}

impl IconData {
    /// The icon's name, such as `arrow-left`.
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// Names are unique, so the drawing need not be compared.
impl PartialEq for IconData {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl std::fmt::Debug for IconData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("IconData").field(&self.name).finish()
    }
}

/// Width and height of an [`Icon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconSize {
    /// Fits next to control text.
    #[default]
    Default,
    /// For dense rows.
    Sm,
    /// Stands alone.
    Lg,
}

/// How an [`Icon`] is drawn. All treatments keep the same footprint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconTreatment {
    /// Plain lines.
    #[default]
    Outline,
    /// Lines over a soft tint.
    Duotone,
    /// Slightly bent lines.
    Organic,
}

/// Accent colour of a duotone or organic [`Icon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconTone {
    /// The colour of the text.
    #[default]
    Current,
    /// Pink.
    Pink,
    /// Blue.
    Blue,
    /// Olive.
    Olive,
    /// Yellow.
    Yellow,
}

impl IconTone {
    fn color(self) -> &'static str {
        match self {
            Self::Current => "currentColor",
            Self::Pink => "var(--v-pink)",
            Self::Blue => "var(--v-blue)",
            Self::Olive => "var(--v-olive)",
            Self::Yellow => "var(--v-yellow)",
        }
    }
}

/// Pace of an icon's motion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum IconEase {
    /// Quick at first, then slow.
    #[default]
    Gentle,
    /// The pace of other settling surfaces.
    Settle,
    /// Even.
    Linear,
    /// The four numbers of a CSS `cubic-bezier`.
    Curve([f64; 4]),
}

impl IconEase {
    pub(crate) fn curve(self) -> Ease {
        match self {
            Self::Gentle => [0.22, 0.72, 0.22, 1.0],
            Self::Settle => SETTLE,
            Self::Linear => [0.0, 0.0, 1.0, 1.0],
            Self::Curve(curve) => curve,
        }
    }
}

/// A line drawing that names no meaning of its own: label the control around it.
///
/// It moves briefly when the button, link or label it sits in is hovered, focused or pressed.
#[component]
pub fn Icon(
    /// One of [`icons`].
    icon: IconData,
    #[props(default)] size: IconSize,
    #[props(default)] treatment: IconTreatment,
    #[props(default)] tone: IconTone,
    /// Draws the strokes on arrival. Setting it, even to `false`, turns `feedback` off.
    draw: Option<bool>,
    /// Move with the nearest control. Turn it off when something else animates the icon.
    #[props(default = true)]
    feedback: bool,
    /// Seconds a movement takes.
    feedback_duration: Option<f64>,
    /// Pace of a movement.
    #[props(default)]
    feedback_ease: IconEase,
    /// Width of the lines, in the drawing's units.
    stroke_width: Option<f64>,
    #[props(extends = GlobalAttributes, extends = svg)] attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let motion = use_memo(use_reactive(
        (&icon, &draw, &feedback, &feedback_duration, &feedback_ease),
        move |motion| (!choreography().quiet).then_some(motion),
    ));
    let mount = use_live_behaviour(move |svg| -> Option<Box<dyn Any>> {
        match motion()? {
            (_, Some(true), ..) => Some(Box::new(motion::draw(svg))),
            (icon, None, true, duration, ease) => Some(Box::new(motion::feedback(
                svg,
                icon,
                duration,
                ease.curve(),
            )?)),
            _ => None,
        }
    });
    IconGlyph(IconGlyphProps {
        icon,
        size,
        treatment,
        tone,
        stroke_width,
        mount: Some(mount),
        attributes,
    })
}

// AnimatedIcon and StateChevron already own motion, so their SVG needs no feedback hooks.
#[component]
pub(super) fn IconGlyph(
    icon: IconData,
    size: IconSize,
    #[props(default)] treatment: IconTreatment,
    #[props(default)] tone: IconTone,
    stroke_width: Option<f64>,
    mount: Option<crate::motion::Mount>,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let mut base = attributes!(svg {
        class: match size {
            IconSize::Default => "v-icon",
            IconSize::Sm => "v-icon -sm",
            IconSize::Lg => "v-icon -lg",
        },
        "data-slot": "icon",
        "data-icon-name": icon.name,
        "data-icon-treatment": match treatment {
            IconTreatment::Outline => "outline",
            IconTreatment::Duotone => "duotone",
            IconTreatment::Organic => "organic",
        },
        view_box: "0 0 24 24",
        "aria-hidden": "true",
    });
    if let Some(mount) = mount {
        base.extend(attributes!(svg { onmounted: mount }));
    }
    // The stylesheet sets the width, so a plain attribute would lose.
    base.extend(stroke_width.map(|width| style("stroke-width", width)));
    let organic = treatment == IconTreatment::Organic;
    let nodes = icon.organic.filter(|_| organic).unwrap_or(icon.nodes);
    rsx! {
        svg { ..merge(vec![base, attributes]),
            g { "data-icon-ink": "", style: (organic && tone != IconTone::Current).then(|| format!("color:{}", tone.color())),
                g { "data-icon-part": "glyph",
                    for (i , node) in nodes.iter().enumerate() {
                        g { key: "{i}", "data-icon-part": i,
                            if treatment == IconTreatment::Duotone {
                                {tint(node, tone.color())}
                            }
                            {line(node, organic)}
                        }
                    }
                }
            }
        }
    }
}

fn attribute((name, value): &(&'static str, &'static str)) -> Attribute {
    Attribute::new(name, *value, None, false)
}

fn line(node: &Node, organic: bool) -> Element {
    let mut attributes: Vec<_> = node.1.iter().map(attribute).collect();
    if organic
        && node.0 == "path"
        && let Some((_, source)) = node.1.iter().find(|(name, _)| *name == "d")
    {
        let d = motion::organic_path(source);
        attributes.retain(|attribute| attribute.name != "d");
        attributes.extend(attributes!(path {
            d: d.clone(),
            "data-icon-organic-line": "",
            "data-icon-organic-rest": d,
            "data-icon-organic-source": *source,
        }));
    }
    element(node.0, attributes)
}

fn tint(node: &Node, color: &'static str) -> Element {
    let mut attributes: Vec<_> = node.1.iter().map(attribute).collect();
    attributes.extend([
        Attribute::new("data-icon-accent", "", None, false),
        style("stroke", color),
        style("stroke-width", 4.5),
        style(
            "fill",
            if motion::is_closed(node) {
                color
            } else {
                "none"
            },
        ),
        style("opacity", 0.22),
    ]);
    element(node.0, attributes)
}

fn element(tag: &str, attributes: Vec<Attribute>) -> Element {
    match tag {
        "circle" => rsx! { circle { ..attributes } },
        "ellipse" => rsx! { ellipse { ..attributes } },
        "line" => rsx! { line { ..attributes } },
        "polygon" => rsx! { polygon { ..attributes } },
        "polyline" => rsx! { polyline { ..attributes } },
        "rect" => rsx! { rect { ..attributes } },
        _ => rsx! { path { ..attributes } },
    }
}

/// Colour of a [`Disk`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiskVariant {
    /// Beige, or blue in a colourful theme.
    #[default]
    Default,
    /// Pink.
    Pink,
    /// Yellow.
    Yellow,
    /// Olive.
    Olive,
    /// Blue.
    Blue,
    /// The strongest contrast.
    Ink,
    /// The colour of the page.
    Cream,
    /// Beige in every theme.
    Beige,
}

/// Diameter of a [`Disk`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiskSize {
    /// Fits a list row.
    #[default]
    Default,
    /// For dense rows.
    Sm,
    /// For a card's header.
    Lg,
}

fn classes(names: [&'static str; 3]) -> String {
    let names: Vec<_> = names.into_iter().filter(|name| !name.is_empty()).collect();
    names.join(" ")
}

/// A round backdrop for an [`Icon`].
#[component]
pub fn Disk(
    #[props(default)] variant: DiskVariant,
    #[props(default)] size: DiskSize,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Icons);
    let base = attributes!(span {
        class: classes([
            "v-disk",
            match variant {
                DiskVariant::Default => "",
                DiskVariant::Pink => "-pink",
                DiskVariant::Yellow => "-yellow",
                DiskVariant::Olive => "-olive",
                DiskVariant::Blue => "-blue",
                DiskVariant::Ink => "-ink",
                DiskVariant::Cream => "-cream",
                DiskVariant::Beige => "-beige",
            },
            match size {
                DiskSize::Default => "",
                DiskSize::Sm => "-sm",
                DiskSize::Lg => "-lg",
            },
        ]),
        "data-slot": "disk",
        onmounted: morph,
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Emphasis of an [`IconButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconButtonVariant {
    /// A thin outline.
    #[default]
    Default,
    /// A dashed outline, for adding something.
    Dashed,
    /// The strongest contrast.
    Ink,
    /// Pink.
    Pink,
    /// Beige.
    Beige,
    /// The colour of the page.
    Cream,
}

/// Diameter of an [`IconButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconButtonSize {
    /// Matches a default button's height.
    #[default]
    Default,
    /// For dense rows.
    Sm,
    /// Matches a large button's height.
    Lg,
    /// For the main action of a dock.
    Xl,
}

/// A round button that shows only an [`Icon`]. Give it an `aria_label`.
#[component]
pub fn IconButton(
    #[props(default)] variant: IconButtonVariant,
    #[props(default)] size: IconButtonSize,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Icons);
    let press = use_flow_press();
    let mut base = attributes!(button {
        class: classes([
            "v-ibtn",
            match variant {
                IconButtonVariant::Default => "",
                IconButtonVariant::Dashed => "-dashed",
                IconButtonVariant::Ink => "-ink",
                IconButtonVariant::Pink => "-pink",
                IconButtonVariant::Beige => "-beige",
                IconButtonVariant::Cream => "-cream",
            },
            match size {
                IconButtonSize::Default => "",
                IconButtonSize::Sm => "-sm",
                IconButtonSize::Lg => "-lg",
                IconButtonSize::Xl => "-xl",
            },
        ]),
        "data-slot": "icon-button",
        r#type: "button",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            press.call(event);
        },
    });
    base.extend(
        onclick
            .into_iter()
            .flat_map(|onclick| attributes!(button { onclick })),
    );
    rsx! {
        button { ..merge(vec![base, attributes]), {children} }
    }
}
