//! Upstream says "full width" twice, as `variant="block"` and as `fullWidth`; only `full_width` is
//! kept, matching [`Button`].

use super::{Button, ButtonSize, ButtonType, ButtonVariant, ControlRadius};
use crate::{
    attributes::{AsChild, merge},
    motion::use_choreography,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

const ARROW_STEM_STR: &str = "M7 14C15 14 24 14 32 14";
const ARROW_HEAD_STR: &str = "M24 7C26 9 29 12 32 14C29 16 26 19 24 21";

#[cfg(any(target_arch = "wasm32", test))]
mod keyframes {
    use crate::motion::{
        animation::bezier,
        choreography::{duration, ease},
        geometry::js_round,
    };
    use std::fmt::Write as _;

    pub const ARROW_STEM: [f64; 8] = [7.0, 14.0, 15.0, 14.0, 24.0, 14.0, 32.0, 14.0];
    pub const STEM_COIL: [f64; 8] = [7.0, 14.0, 7.0, 14.0, 8.0, 14.0, 9.0, 14.0];

    pub const ARROW_HEAD: [f64; 14] = [
        24.0, 7.0, 26.0, 9.0, 29.0, 12.0, 32.0, 14.0, 29.0, 16.0, 26.0, 19.0, 24.0, 21.0,
    ];
    pub const ARROW_COIL: [f64; 14] = [
        14.0, 12.0, 3.0, 1.0, 3.0, 25.0, 14.0, 23.0, 25.0, 21.0, 21.0, 4.0, 14.0, 12.0,
    ];
    pub const ARROW_OPENING: [f64; 14] = [
        19.0, 7.0, 24.0, 7.0, 28.0, 10.0, 32.0, 14.0, 29.0, 18.0, 24.0, 21.0, 19.0, 21.0,
    ];

    const KEYFRAME_TIMES: [f64; 4] = [0.0, 0.3, 0.66, 1.0];
    pub const ACTIVE_DURATION_MS: f64 = 620.0;
    pub const RETURN_DURATION_MS: f64 = duration::QUICK * 1000.0;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct ArrowFrame {
        pub stem: [f64; 8],
        pub head: [f64; 14],
        pub path_len: f64,
        pub done: bool,
    }

    fn lerp(a: f64, b: f64, t: f64) -> f64 {
        a + (b - a) * t
    }

    fn lerp_array<const N: usize>(a: &[f64; N], b: &[f64; N], t: f64) -> [f64; N] {
        std::array::from_fn(|i| lerp(a[i], b[i], t))
    }

    fn keyframe_segment(progress: f64) -> (usize, f64) {
        let p = progress.clamp(0.0, 1.0);
        if p >= 1.0 {
            return (KEYFRAME_TIMES.len() - 2, 1.0);
        }
        let from = KEYFRAME_TIMES
            .iter()
            .rposition(|t| *t <= p)
            .unwrap_or(0)
            .min(KEYFRAME_TIMES.len() - 2);
        let span = KEYFRAME_TIMES[from + 1] - KEYFRAME_TIMES[from];
        let local = if span > 0.0 {
            (p - KEYFRAME_TIMES[from]) / span
        } else {
            1.0
        };
        (from, bezier(ease::ENTER, local))
    }

    pub fn sample_active(elapsed_ms: f64) -> ArrowFrame {
        let progress = (elapsed_ms.max(0.0) / ACTIVE_DURATION_MS).clamp(0.0, 1.0);
        let (seg, mix) = keyframe_segment(progress);
        let stems = [&ARROW_STEM, &STEM_COIL, &ARROW_STEM, &ARROW_STEM];
        let heads = [&ARROW_HEAD, &ARROW_COIL, &ARROW_OPENING, &ARROW_HEAD];
        let lengths = [1.0, 0.05, 0.8, 1.0];
        ArrowFrame {
            stem: lerp_array(stems[seg], stems[seg + 1], mix),
            head: lerp_array(heads[seg], heads[seg + 1], mix),
            path_len: lerp(lengths[seg], lengths[seg + 1], mix),
            done: elapsed_ms >= ACTIVE_DURATION_MS,
        }
    }

    pub fn sample_return(
        elapsed_ms: f64,
        stem_from: [f64; 8],
        head_from: [f64; 14],
        len_from: f64,
    ) -> ArrowFrame {
        let progress = (elapsed_ms.max(0.0) / RETURN_DURATION_MS).clamp(0.0, 1.0);
        let mix = bezier(ease::ENTER, progress);
        ArrowFrame {
            stem: lerp_array(&stem_from, &ARROW_STEM, mix),
            head: lerp_array(&head_from, &ARROW_HEAD, mix),
            path_len: lerp(len_from, 1.0, mix),
            done: elapsed_ms >= RETURN_DURATION_MS,
        }
    }

    pub fn fmt_num(value: f64) -> String {
        let rounded = js_round(value * 1e5) / 1e5;
        let clean = if rounded == 0.0 { 0.0 } else { rounded };
        if clean.fract() == 0.0 {
            format!("{clean:.0}")
        } else {
            let mut s = format!("{clean:.5}");
            while s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
            s
        }
    }

    pub fn format_stem(coords: &[f64; 8]) -> String {
        let mut out = String::with_capacity(48);
        let _ = write!(
            out,
            "M{} {}C{} {} {} {} {} {}",
            fmt_num(coords[0]),
            fmt_num(coords[1]),
            fmt_num(coords[2]),
            fmt_num(coords[3]),
            fmt_num(coords[4]),
            fmt_num(coords[5]),
            fmt_num(coords[6]),
            fmt_num(coords[7]),
        );
        out
    }

    pub fn format_head(coords: &[f64; 14]) -> String {
        let mut out = String::with_capacity(80);
        let _ = write!(
            out,
            "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}",
            fmt_num(coords[0]),
            fmt_num(coords[1]),
            fmt_num(coords[2]),
            fmt_num(coords[3]),
            fmt_num(coords[4]),
            fmt_num(coords[5]),
            fmt_num(coords[6]),
            fmt_num(coords[7]),
            fmt_num(coords[8]),
            fmt_num(coords[9]),
            fmt_num(coords[10]),
            fmt_num(coords[11]),
            fmt_num(coords[12]),
            fmt_num(coords[13]),
        );
        out
    }
}

/// Semantic surface emphasis of a [`HeroButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroButtonVariant {
    /// The primary ink face, or the appearance's authored default palette.
    #[default]
    Default,
    /// Accent pink surface.
    Accent,
    /// Secondary blue surface.
    Secondary,
    /// Quiet paper surface with border.
    Ghost,
    /// Paper surface with border.
    Outline,
    /// Destructive action surface.
    Danger,
}

impl HeroButtonVariant {
    fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Accent => "accent",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Outline => "outline",
            Self::Danger => "danger",
        }
    }

    fn button_variant(self) -> ButtonVariant {
        match self {
            Self::Default | Self::Ghost => ButtonVariant::Ghost,
            Self::Accent => ButtonVariant::Accent,
            Self::Secondary => ButtonVariant::Secondary,
            Self::Outline => ButtonVariant::Outline,
            Self::Danger => ButtonVariant::Danger,
        }
    }
}

/// Height and text scale of a [`HeroButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroButtonSize {
    /// Compact 48px hero action.
    Sm,
    /// Standard 56px hero action.
    Default,
    /// Flagship 62px hero action.
    #[default]
    Lg,
}

impl HeroButtonSize {
    fn name(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }

    fn button_size(self) -> ButtonSize {
        match self {
            Self::Sm => ButtonSize::Sm,
            Self::Default => ButtonSize::Default,
            Self::Lg => ButtonSize::Lg,
        }
    }
}

/// Resting rim silhouette of a [`HeroButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroButtonShape {
    /// Restrained living contour.
    #[default]
    Organic,
    /// Regular resting capsule rim.
    Capsule,
}

impl HeroButtonShape {
    fn name(self) -> &'static str {
        match self {
            Self::Organic => "organic",
            Self::Capsule => "capsule",
        }
    }
}

/// Authored material and interaction treatment of a [`HeroButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroButtonAppearance {
    /// Shared living contour and drawing arrow.
    #[default]
    Liquid,
    /// Arrow inside its own sliding pill tab.
    SplitArrow,
    /// Paper sheet with a lifting folded corner.
    PaperFold,
    /// Raised key that settles under pointer or focus.
    PressedKey,
    /// Directional ribbon with trailing skew stripes.
    Ribbon,
    /// Perforated admission ticket with an edition stub.
    Ticket,
    /// Scalloped circular seal with rotating inner rim.
    Seal,
    /// Paper button with a sweeping ink stroke.
    InkSweep,
    /// Arrow orbited by a small satellite ring and dot.
    Orbit,
    /// Words roll upward through a clipped window.
    SlidingWindow,
    /// Two offset sheets fan beneath the top face.
    StackedPaper,
    /// Pointer-tracking pool of light over the face.
    Spotlight,
}

impl HeroButtonAppearance {
    /// Canonical string identifier matching upstream's `data-hero-appearance`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Liquid => "liquid",
            Self::SplitArrow => "split-arrow",
            Self::PaperFold => "paper-fold",
            Self::PressedKey => "pressed-key",
            Self::Ribbon => "ribbon",
            Self::Ticket => "ticket",
            Self::Seal => "seal",
            Self::InkSweep => "ink-sweep",
            Self::Orbit => "orbit",
            Self::SlidingWindow => "sliding-window",
            Self::StackedPaper => "stacked-paper",
            Self::Spotlight => "spotlight",
        }
    }

    const fn is_card_tier(self) -> bool {
        matches!(
            self,
            Self::PaperFold | Self::PressedKey | Self::Ribbon | Self::Ticket | Self::StackedPaper
        )
    }
}

/// All 12 authored [`HeroButtonAppearance`] values in upstream order.
pub const HERO_BUTTON_APPEARANCES: [HeroButtonAppearance; 12] = [
    HeroButtonAppearance::Liquid,
    HeroButtonAppearance::SplitArrow,
    HeroButtonAppearance::PaperFold,
    HeroButtonAppearance::PressedKey,
    HeroButtonAppearance::Ribbon,
    HeroButtonAppearance::Ticket,
    HeroButtonAppearance::Seal,
    HeroButtonAppearance::InkSweep,
    HeroButtonAppearance::Orbit,
    HeroButtonAppearance::SlidingWindow,
    HeroButtonAppearance::StackedPaper,
    HeroButtonAppearance::Spotlight,
];

fn attr_is_true(attributes: &[Attribute], name: &str) -> bool {
    attributes.iter().any(|attr| {
        attr.name == name
            && match &attr.value {
                dioxus::core::AttributeValue::Bool(v) => *v,
                dioxus::core::AttributeValue::Text(v) => v == "true",
                _ => false,
            }
    })
}

#[cfg(target_arch = "wasm32")]
mod driver {
    use super::keyframes::*;
    use crate::motion::browser::{dom::ElementExt, frame};
    use std::{cell::RefCell, rc::Rc};
    use wasm_bindgen::JsCast;
    use web_sys::{Element, HtmlElement, SvgElement};

    struct Inner {
        root: HtmlElement,
        stem: [f64; 8],
        head: [f64; 14],
        path_len: f64,
        last_moving: Option<bool>,
        running: Option<frame::Ticker>,
    }

    impl Inner {
        fn find_svg(&self, slot: &str) -> Option<SvgElement> {
            self.root
                .query_selector(&format!("[data-slot=\"{slot}\"]"))
                .ok()
                .flatten()
                .and_then(|node: Element| node.dyn_into::<SvgElement>().ok())
        }

        fn apply(&mut self, stem: [f64; 8], head: [f64; 14], path_len: f64) {
            self.stem = stem;
            self.head = head;
            self.path_len = path_len;
            if let Some(stem_el) = self.find_svg("hero-button-stem") {
                stem_el.attr("d", &format_stem(&stem));
                stem_el.attr("stroke-dasharray", &format!("{} 1", fmt_num(path_len)));
                stem_el.attr("stroke-dashoffset", "0");
            }
            if let Some(head_el) = self.find_svg("hero-button-head") {
                head_el.attr("d", &format_head(&head));
            }
        }

        fn stop(&mut self) {
            self.running = None;
        }
    }

    pub struct ArrowDriver(Rc<RefCell<Inner>>);

    impl ArrowDriver {
        pub fn mount(root: HtmlElement) -> Self {
            Self(Rc::new(RefCell::new(Inner {
                root,
                stem: ARROW_STEM,
                head: ARROW_HEAD,
                path_len: 1.0,
                last_moving: None,
                running: None,
            })))
        }

        pub fn sync(&self, moving: bool, quiet: bool) {
            if quiet {
                let mut inner = self.0.borrow_mut();
                inner.stop();
                inner.last_moving = Some(false);
                inner.apply(ARROW_STEM, ARROW_HEAD, 1.0);
                return;
            }
            let was = self.0.borrow().last_moving;
            if was == Some(moving) {
                return;
            }
            self.0.borrow_mut().last_moving = Some(moving);
            if moving {
                let weak = Rc::downgrade(&self.0);
                let ticker = frame::repeat(move |elapsed| {
                    let Some(rc) = weak.upgrade() else { return };
                    let frame = sample_active(elapsed);
                    let mut inner = rc.borrow_mut();
                    inner.apply(frame.stem, frame.head, frame.path_len);
                    if frame.done {
                        inner.stop();
                    }
                });
                let mut inner = self.0.borrow_mut();
                inner.apply(ARROW_STEM, ARROW_HEAD, 1.0);
                inner.running = Some(ticker);
            } else {
                let (stem_from, head_from, len_from) = {
                    let inner = self.0.borrow();
                    if inner.stem == ARROW_STEM
                        && inner.head == ARROW_HEAD
                        && (inner.path_len - 1.0).abs() < 1e-9
                    {
                        drop(inner);
                        self.0.borrow_mut().stop();
                        return;
                    }
                    (inner.stem, inner.head, inner.path_len)
                };
                let weak = Rc::downgrade(&self.0);
                let ticker = frame::repeat(move |elapsed| {
                    let Some(rc) = weak.upgrade() else { return };
                    let frame = sample_return(elapsed, stem_from, head_from, len_from);
                    let mut inner = rc.borrow_mut();
                    inner.apply(frame.stem, frame.head, frame.path_len);
                    if frame.done {
                        inner.stop();
                    }
                });
                self.0.borrow_mut().running = Some(ticker);
            }
        }
    }

    impl Drop for ArrowDriver {
        fn drop(&mut self) {
            self.0.borrow_mut().stop();
        }
    }
}

/// A native [`Button`] or slotted link with one shared morph body and a drawing arrow.
#[component]
pub fn HeroButton(
    #[props(default)] variant: HeroButtonVariant,
    #[props(default)] size: HeroButtonSize,
    #[props(default)] shape: HeroButtonShape,
    #[props(default)] appearance: HeroButtonAppearance,
    /// Show the trailing animated SVG arrow.
    #[props(default = true)]
    show_arrow: bool,
    /// Corners, when they should differ from the shape's.
    radius: Option<ControlRadius>,
    /// Fills the width of the container.
    #[props(default)]
    full_width: bool,
    /// Shows an indicator and ignores clicks. The button stays focusable and readable.
    #[props(default)]
    loading: ReadSignal<bool>,
    /// Replaces the spinner shown while loading.
    loading_indicator: Option<Element>,
    #[props(default)] disabled: bool,
    /// The native button type. Use [`ButtonType::Submit`] inside a form.
    #[props(default)]
    r#type: ButtonType,
    /// Does not run while the button is disabled or loading.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let choreography = use_choreography();
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);

    #[cfg(target_arch = "wasm32")]
    let mut host = use_signal(|| None::<web_sys::HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut arrow_driver = use_hook(|| CopyValue::new(None::<driver::ArrowDriver>));

    let attr_busy = attr_is_true(&attributes, "aria-busy");
    let attr_disabled = attr_is_true(&attributes, "aria-disabled");
    let blocked = use_memo(use_reactive(
        (&disabled, &attr_busy, &attr_disabled),
        move |(disabled, attr_busy, attr_disabled)| {
            disabled || loading() || attr_busy || attr_disabled
        },
    ));
    let active = use_memo(move || !blocked() && (hovered() || focused()));
    let quiet = choreography().quiet;

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let is_quiet = choreography().quiet;
        let is_moving = active() && !is_quiet;
        let _mounted = host();
        if let Some(driver) = arrow_driver.peek().as_ref() {
            driver.sync(is_moving, is_quiet);
        }
    });

    let card_tier = appearance.is_card_tier();
    let lobes = match (appearance, shape) {
        (HeroButtonAppearance::Seal, _) => "12",
        (_, HeroButtonShape::Organic) => "3",
        (_, HeroButtonShape::Capsule) => "0",
    };
    let depth = match (appearance, shape) {
        (HeroButtonAppearance::Seal, _) => "0.06",
        (_, HeroButtonShape::Organic) => "0.024",
        (_, HeroButtonShape::Capsule) => "0",
    };

    let base = attributes!(button {
        class: "v-hero-button",
        "data-slot": "hero-button",
        "data-hero-variant": variant.name(),
        "data-hero-size": size.name(),
        "data-hero-shape": shape.name(),
        "data-hero-appearance": appearance.as_str(),
        "data-motion-quiet": quiet,
        "data-arrow-active": active(),
        "data-morph": "both",
        "data-tier": if card_tier { "card" } else { "pill" },
        "data-r": card_tier.then_some("12"),
        "data-lobes": lobes,
        "data-depth": depth,
        "data-asym": ".12",
        "data-sw": "1",
        onmounted: move |#[allow(unused_variables)] event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use wasm_bindgen::JsCast;
                let el = event
                    .data()
                    .downcast::<web_sys::Element>()
                    .map(|el| el.clone().unchecked_into::<web_sys::HtmlElement>());
                arrow_driver.set(el.clone().map(driver::ArrowDriver::mount));
                host.set(el);
            }
        },
        onpointerenter: move |event: PointerEvent| {
            #[cfg(target_arch = "wasm32")]
            if !event.default_action_enabled()
                || event
                    .data()
                    .downcast::<web_sys::PointerEvent>()
                    .is_some_and(|e| e.default_prevented())
            {
                return;
            }
            if event.data().pointer_type() != "touch" {
                hovered.set(true);
            }
        },
        onpointerleave: move |_| hovered.set(false),
        onpointermove: move |#[allow(unused_variables)] event: PointerEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use crate::motion::browser::dom::{self, StyleExt};
                let data = event.data();
                let pe = data.downcast::<web_sys::PointerEvent>();
                if pe.is_some_and(|e| e.default_prevented())
                    || appearance != HeroButtonAppearance::Spotlight
                    || choreography.peek().quiet
                    || *blocked.peek()
                {
                    return;
                }
                let Some(el) = host.peek().clone() else { return };
                let (client_x, client_y) = pe.map_or_else(
                    || {
                        let c = data.client_coordinates();
                        (c.x, c.y)
                    },
                    dom::position,
                );
                let rect = el.get_bounding_client_rect();
                el.style_to("--hero-pointer-x", &format!("{}px", client_x - rect.left()));
                el.style_to("--hero-pointer-y", &format!("{}px", client_y - rect.top()));
            }
        },
        onfocus: move |#[allow(unused_variables)] _event: FocusEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use crate::motion::browser::dom::ElementExt;
                if !_event.default_action_enabled()
                    || _event
                        .data()
                        .downcast::<web_sys::FocusEvent>()
                        .is_some_and(|e| e.default_prevented())
                {
                    return;
                }
                if let Some(el) = host.peek().as_ref() {
                    focused.set(el.is(":focus-visible"));
                }
            }
        },
        onblur: move |_| focused.set(false),
    });

    let label = children.clone();
    let content = rsx! {
        span { class: "v-hero-button__paint", aria_hidden: "true",
            i {}
            i {}
            i {}
        }
        if appearance == HeroButtonAppearance::Ticket {
            span { class: "v-hero-button__edition", aria_hidden: "true",
                "ADMIT"
                br {}
                "01"
            }
        }
        span { class: "v-hero-button__window",
            span { "data-slot": "hero-button-label", class: "v-hero-button__label",
                {label}
            }
            if appearance == HeroButtonAppearance::SlidingWindow {
                span { class: "v-hero-button__echo", aria_hidden: "true",
                    {children}
                }
            }
        }
        if show_arrow {
            span { class: "v-hero-button__arrow", aria_hidden: "true",
                svg {
                    "data-slot": "hero-button-arrow",
                    view_box: "0 0 40 28",
                    width: "40",
                    height: "28",
                    fill: "none",
                    "focusable": "false",
                    path {
                        "data-slot": "hero-button-stem",
                        d: ARROW_STEM_STR,
                        "pathLength": "1",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_dasharray: "1 1",
                        stroke_dashoffset: "0",
                    }
                    path {
                        "data-slot": "hero-button-head",
                        d: ARROW_HEAD_STR,
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                    }
                }
            }
        }
    };

    rsx! {
        Button {
            variant: variant.button_variant(),
            size: size.button_size(),
            radius,
            full_width,
            loading,
            loading_indicator,
            disabled,
            r#type,
            onclick,
            r#as,
            attributes: merge(vec![base, attributes]),
            {content}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::keyframes::*;
    use super::*;

    #[test]
    fn keyframes_match_rest_and_coil_endpoints() {
        let start = sample_active(0.0);
        assert_eq!(start.stem, ARROW_STEM);
        assert_eq!(start.head, ARROW_HEAD);
        assert_eq!(start.path_len, 1.0);
        assert!(!start.done);
        assert_eq!(format_stem(&start.stem), ARROW_STEM_STR);
        assert_eq!(format_head(&start.head), ARROW_HEAD_STR);

        let coil = sample_active(ACTIVE_DURATION_MS * 0.3);
        assert_eq!(coil.stem, STEM_COIL);
        assert_eq!(coil.head, ARROW_COIL);
        assert!((coil.path_len - 0.05).abs() < 1e-12);
        assert!(!coil.done);

        let opening = sample_active(ACTIVE_DURATION_MS * 0.66);
        assert_eq!(opening.stem, ARROW_STEM);
        assert_eq!(opening.head, ARROW_OPENING);
        assert!((opening.path_len - 0.8).abs() < 1e-12);
        assert!(!opening.done);

        let end = sample_active(ACTIVE_DURATION_MS);
        assert_eq!(end.stem, ARROW_STEM);
        assert_eq!(end.head, ARROW_HEAD);
        assert_eq!(end.path_len, 1.0);
        assert!(end.done);
    }

    #[test]
    fn active_motion_moves_through_enter_curve() {
        let early = sample_active(64.0);
        assert!(early.path_len < 1.0 && early.path_len > 0.05);
        assert!(early.head[0] < ARROW_HEAD[0] && early.head[0] > ARROW_COIL[0]);
        assert!(!early.done);
    }

    #[test]
    fn return_eases_from_interrupted_frame_to_rest() {
        let coil = sample_active(180.0);
        let mid = sample_return(
            RETURN_DURATION_MS * 0.5,
            coil.stem,
            coil.head,
            coil.path_len,
        );
        assert!(mid.path_len > coil.path_len && mid.path_len < 1.0);
        assert!(!mid.done);

        let settled = sample_return(RETURN_DURATION_MS, coil.stem, coil.head, coil.path_len);
        assert_eq!(settled.stem, ARROW_STEM);
        assert_eq!(settled.head, ARROW_HEAD);
        assert_eq!(settled.path_len, 1.0);
        assert!(settled.done);
    }

    #[test]
    fn appearances_list_all_twelve_unique_names() {
        let names: Vec<_> = HERO_BUTTON_APPEARANCES.iter().map(|a| a.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "liquid",
                "split-arrow",
                "paper-fold",
                "pressed-key",
                "ribbon",
                "ticket",
                "seal",
                "ink-sweep",
                "orbit",
                "sliding-window",
                "stacked-paper",
                "spotlight",
            ]
        );
    }
}
