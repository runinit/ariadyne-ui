//! How icons move: pure frames in the 24 unit drawing, and the browser side that paints them.

use super::{IconData, Node};
use crate::motion::{
    animation::{Ease, Transition},
    browser::{
        dom::{self, ElementExt, Listener, Visibility},
        lane::LiveLane,
        timer::{self, Timer},
    },
    shapes::push_short,
};
use std::{
    cell::{Cell, RefCell},
    f64::consts::PI,
    fmt::Write,
    rc::Rc,
};
use wasm_bindgen::JsCast;
use web_sys::{
    Element, Event, FocusEvent, HtmlElement, HtmlLabelElement, KeyboardEvent, PointerEvent,
    SvgGeometryElement,
};

/// How some parts of an icon move. Amounts are what is added at the peak.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Motion {
    /// Indices of the nodes that move, or empty for the whole drawing.
    pub parts: &'static [usize],
    pub shift: Option<(f64, f64)>,
    pub scale: Option<(f64, f64)>,
    pub pivot: (f64, f64),
    /// Degrees.
    pub rotate: f64,
    /// Rotate steadily instead of there and back.
    pub turn: bool,
    /// Draw the stroke from its start.
    pub trace: bool,
    pub opacity: Option<f64>,
    /// Share of the whole that passes first.
    pub delay: f64,
    /// Half swings of a damped oscillation; 0 for a single pulse.
    pub waves: f64,
}

impl Motion {
    pub const STILL: Self = Self {
        parts: &[],
        shift: None,
        scale: None,
        pivot: (12.0, 12.0),
        rotate: 0.0,
        turn: false,
        trace: false,
        opacity: None,
        delay: 0.0,
        waves: 0.0,
    };
}

/// What moves: the whole drawing or one node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Glyph,
    Node(usize),
}

/// One part at one moment. Absent values are left alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Pose {
    pub transform: Option<String>,
    /// Share of the stroke that is drawn.
    pub draw: Option<f64>,
    pub opacity: Option<f64>,
}

impl Pose {
    pub fn transform(value: String) -> Self {
        Self {
            transform: Some(value),
            ..Self::default()
        }
    }
    pub fn draw(share: f64) -> Self {
        Self {
            draw: Some(share),
            ..Self::default()
        }
    }
}

pub(crate) type Frame = Vec<(Part, Pose)>;

/// Where an icon points, as steps to the right and down. Independent of reading direction.
pub(crate) fn direction(icon: &IconData) -> (f64, f64) {
    let name = icon.canonical;
    let step = |back: &str, on: &str| match () {
        () if name.contains(back) => -1.0,
        () if name.contains(on) => 1.0,
        () => 0.0,
    };
    match name {
        "send" | "arrow-ur" | "external-link" => (1.0, -1.0),
        "download" => (0.0, 1.0),
        "upload" => (0.0, -1.0),
        "arrow-r" => (1.0, 0.0),
        "arrow-l" => (-1.0, 0.0),
        _ => (step("left", "right"), step("up", "down")),
    }
}

fn play<'a>(motions: impl IntoIterator<Item = &'a Motion>, p: f64, amount: f64) -> Frame {
    let mut frame = Frame::new();
    for motion in motions {
        let t = ((p - motion.delay) / (1.0 - motion.delay)).clamp(0.0, 1.0);
        let pulse = amount
            * if motion.waves == 0.0 {
                (PI * t).sin()
            } else {
                (PI * t * motion.waves).sin() * (1.0 - t)
            };
        let (cx, cy) = motion.pivot;
        let mut transform = Vec::new();
        if let Some((x, y)) = motion.shift {
            transform.push(format!("translate({} {})", x * pulse, y * pulse));
        }
        if motion.rotate != 0.0 {
            let turned = motion.rotate * if motion.turn { t } else { pulse };
            transform.push(format!("rotate({turned} {cx} {cy})"));
        }
        if let Some((x, y)) = motion.scale {
            let size = |v: f64| (1.0 + v * pulse).max(0.08);
            transform.push(about(
                motion.pivot,
                &format!("scale({} {})", size(x), size(y)),
            ));
        }
        let pose = Pose {
            transform: (!transform.is_empty()).then(|| transform.join(" ")),
            draw: motion.trace.then(|| (t * 1.8).min(1.0)),
            opacity: motion.opacity.map(|v| (1.0 + v * pulse).clamp(0.15, 1.0)),
        };
        if motion.parts.is_empty() {
            frame.push((Part::Glyph, pose));
        } else {
            frame.extend(motion.parts.iter().map(|i| (Part::Node(*i), pose.clone())));
        }
    }
    frame
}

/// A transform around a point.
pub(crate) fn about((x, y): (f64, f64), transform: &str) -> String {
    format!("translate({x} {y}) {transform} translate({} {})", -x, -y)
}

/// Motion for the many icons without their own, by what their name says they are. It does not guess
/// which of their nodes is a hinge.
fn family(icon: &IconData, p: f64, amount: f64) -> Frame {
    let name = icon.canonical;
    let starts = |words: &[&str]| words.iter().any(|word| name.starts_with(word));
    let one = |motion: Motion| play([&motion], p, amount);
    if starts(&[
        "arrow",
        "chevron",
        "move",
        "corner",
        "undo",
        "redo",
        "send",
        "navigation",
    ]) && !name.contains("up-down")
        && !name.contains("left-right")
    {
        let (x, y) = direction(icon);
        if (x, y) != (0.0, 0.0) {
            return one(Motion {
                shift: Some((2.0 * x, 2.0 * y)),
                ..Motion::STILL
            });
        }
    } else if starts(&[
        "leaf", "flower", "sprout", "tree", "feather", "wind", "cloud", "bird", "fish", "flame",
        "wheat", "rainbow",
    ]) {
        return one(Motion {
            rotate: 5.0,
            pivot: (12.0, 21.0),
            scale: Some((-0.025, 0.04)),
            ..Motion::STILL
        });
    } else if starts(&["message", "mail", "speech", "contact", "inbox"]) {
        return one(Motion {
            scale: Some((0.07, 0.1)),
            pivot: (6.0, 20.0),
            ..Motion::STILL
        });
    } else if starts(&[
        "heart", "audio", "volume", "radio", "wifi", "signal", "radar", "sun", "sparkle",
    ]) {
        return one(Motion {
            scale: Some((0.11, 0.11)),
            waves: 3.0,
            ..Motion::STILL
        });
    }
    (0..icon.nodes.len())
        .map(|i| {
            let delay = (i as f64 * 0.035).min(0.24);
            let t = ((p - delay) / (1.0 - delay)).clamp(0.0, 1.0);
            (Part::Node(i), Pose::draw((t * 1.8).min(1.0)))
        })
        .collect()
}

/// The icon's own motion at `progress` from 0 to 1.
pub(crate) fn frame(icon: &IconData, progress: f64, amplitude: f64) -> Frame {
    let p = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let amount = amount(amplitude);
    if amount == 0.0 {
        return Frame::new();
    }
    if !icon.motions.is_empty() {
        return play(icon.motions, p, amount);
    }
    let pulse = (PI * p).sin() * amount;
    let grow = |by: f64| Pose::transform(about((12.0, 12.0), &format!("scale({})", 1.0 + by)));
    let shift = |x: f64, y: f64| Pose::transform(format!("translate({x} {y})"));
    let turn = |degrees: f64, y: f64| Pose::transform(format!("rotate({degrees} 12 {y})"));
    use Part::{Glyph, Node};
    match icon.canonical {
        "check" => vec![(Node(0), Pose::draw((p * 1.8).min(1.0)))],
        "circle-check" | "circle-check-big" => vec![(Node(1), Pose::draw((p * 1.8).min(1.0)))],
        "activity" => vec![(Node(0), Pose::draw((p * 1.5).min(1.0)))],
        "x" => vec![(Glyph, grow(-0.12 * pulse))],
        "alert-triangle" | "alert-circle" => vec![(Node(1), shift(0.0, -1.2 * pulse))],
        "triangle-alert" | "circle-alert" => vec![
            (Node(1), shift(0.0, -1.2 * pulse)),
            (Node(2), shift(0.0, -0.5 * pulse)),
        ],
        "info" => vec![(Node(2), shift(0.0, -1.5 * pulse))],
        "loader-circle" | "refresh-cw" => vec![(Glyph, turn(360.0 * p, 12.0))],
        "search" => {
            let lens = about((11.0, 11.0), &format!("scale({})", 1.0 + 0.07 * pulse));
            vec![(Node(1), Pose::transform(lens))]
        }
        "bell" => {
            let swing = (4.0 * PI * p).sin() * (1.0 - p) * amount;
            vec![
                (Node(0), shift(-1.8 * swing, 0.0)),
                (Node(1), turn(12.0 * swing, 3.0)),
            ]
        }
        "download" => vec![
            (Node(0), shift(0.0, 2.0 * pulse)),
            (Node(2), shift(0.0, 2.0 * pulse)),
        ],
        "upload" => vec![
            (Node(0), shift(0.0, -2.0 * pulse)),
            (Node(1), shift(0.0, -2.0 * pulse)),
        ],
        "copy" => vec![(Node(0), shift(1.2 * pulse, 1.2 * pulse))],
        "settings" => vec![(Node(0), turn(60.0 * p, 12.0))],
        "trash-2" => {
            let lid = Pose::transform(format!(
                "translate(0 {}) rotate({} 6 6)",
                -1.5 * pulse,
                -12.0 * pulse
            ));
            vec![(Node(3), lid.clone()), (Node(4), lid)]
        }
        "plus" => vec![(Glyph, turn(90.0 * p, 12.0))],
        "heart" => {
            let beat = (2.0 * PI * p).sin().powi(2) * (PI * p).sin() * amount;
            vec![(Glyph, grow(0.13 * beat))]
        }
        "star" => vec![(Glyph, grow(0.12 * pulse))],
        "thumbs-up" => vec![(Node(0), shift(0.0, -1.4 * pulse))],
        _ => family(icon, p, amount),
    }
}

fn amount(amplitude: f64) -> f64 {
    if amplitude.is_finite() {
        amplitude.clamp(0.0, 3.0)
    } else {
        1.0
    }
}

/// Bends a path that is one straight horizontal or vertical line.
pub(super) fn organic_path(d: &str) -> String {
    const BEND: f64 = 0.32;
    let number = |text: &str| {
        text.bytes()
            .all(|c| c.is_ascii_digit() || c == b'.' || c == b'-')
            .then(|| text.parse::<f64>().ok())
            .flatten()
    };
    let bend = |command: char| {
        let (start, length) = d.strip_prefix('M')?.split_once(command)?;
        let (x, y) = start.trim_start().split_once(char::is_whitespace)?;
        let y = y.trim_start();
        let (from_x, from_y) = (number(x)?, number(y)?);
        let length = number(length.trim_start())?;
        let mut out = format!("M{x} {y} Q");
        if command == 'h' {
            let end = from_x + length;
            let _ = write!(
                out,
                "{} {:.3} {end} {y}",
                (from_x + end) / 2.0,
                from_y - BEND
            );
        } else {
            let end = from_y + length;
            let _ = write!(
                out,
                "{:.3} {} {x} {end}",
                from_x + BEND,
                (from_y + end) / 2.0
            );
        }
        Some(out)
    };
    bend('h')
        .or_else(|| bend('v'))
        .unwrap_or_else(|| d.to_string())
}

/// Nudges some of a path's numbers, so that a line drawing breathes.
fn organic_motion_path(d: &str, amount: f64) -> String {
    if amount == 0.0 {
        return d.to_string();
    }
    let mut out = String::with_capacity(d.len());
    let (mut at, mut index, mut command, mut slot) = (0, 0, ' ', 0);
    while let Some(char) = d[at..].chars().next() {
        if char.is_ascii_alphabetic() {
            (command, slot) = (char, 0);
        }
        let length = number_length(&d[at..]);
        if char.is_ascii_alphabetic() || length == 0 {
            out.push(char);
            at += char.len_utf8();
            continue;
        }
        // An arc's fourth and fifth numbers are flags. They stay 0 or 1, even written as `01`.
        let flag = matches!(command, 'A' | 'a') && matches!(slot % 7, 3 | 4);
        index += 1;
        slot += 1;
        if flag && matches!(char, '0' | '1') {
            out.push(char);
            at += 1;
            continue;
        }
        let value = &d[at..at + length];
        at += length;
        let delta = match index {
            _ if flag => 0.0,
            i if i % 5 == 0 => amount,
            i if i % 7 == 0 => -amount * 0.6,
            _ => 0.0,
        };
        match value.parse::<f64>() {
            Ok(number) if delta != 0.0 => {
                // `1.76.33` needs no space, `1.76` and `0.36` do. Upstream leaves it out, and the
                // rest of the line disappears while such an icon moves.
                if out.ends_with(|c: char| c.is_ascii_digit()) && number + delta >= 0.0 {
                    out.push(' ');
                }
                push_short(&mut out, number + delta);
                if d[at..].starts_with('.') {
                    out.push(' ');
                }
            }
            _ => out.push_str(value),
        }
    }
    out
}

/// Length of the number `text` starts with, or 0.
fn number_length(text: &str) -> usize {
    let digits = |from: usize| {
        text.as_bytes()[from..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .count()
    };
    let start = usize::from(text.starts_with('-'));
    let whole = start + digits(start);
    if text[whole..].starts_with('.') && digits(whole + 1) > 0 {
        whole + 1 + digits(whole + 1)
    } else if whole > start {
        whole
    } else {
        0
    }
}

struct Written {
    element: Element,
    attribute: &'static str,
    before: Option<String>,
    value: String,
}

/// Paints frames on a rendered icon. It only writes to the icon's own groups, and gives them back
/// when dropped.
pub(crate) struct Painter {
    parts: Vec<(String, Element)>,
    organic: Vec<(Element, String)>,
    draw_lines: Vec<(Element, Vec<(Element, f64)>)>,
    amplitude: f64,
    frames: Box<dyn Fn(f64) -> Frame>,
    written: Vec<Written>,
}

impl Painter {
    pub fn new(svg: &Element, amplitude: f64, frames: impl Fn(f64) -> Frame + 'static) -> Self {
        let parts = select(svg, "[data-icon-part]")
            .into_iter()
            .filter_map(|part| Some((part.get_attribute("data-icon-part")?, part)))
            .collect();
        let organic = select(svg, "path[data-icon-organic-line]")
            .into_iter()
            .filter_map(|path| {
                let source = path.get_attribute("data-icon-organic-source")?;
                Some((path, source))
            })
            .collect();
        Self {
            parts,
            organic,
            draw_lines: Vec::new(),
            amplitude,
            frames: Box::new(frames),
            written: Vec::new(),
        }
    }

    fn set(&mut self, element: &Element, attribute: &'static str, value: String) {
        let now = element.get_attribute(attribute);
        match self
            .written
            .iter_mut()
            .find(|w| w.attribute == attribute && w.element == *element)
        {
            // Someone else has set it since: it is theirs.
            Some(written) if now.as_ref() != Some(&written.value) => return,
            Some(written) => written.value.clone_from(&value),
            None => self.written.push(Written {
                element: element.clone(),
                attribute,
                before: now,
                value: value.clone(),
            }),
        }
        element.attr(attribute, &value);
    }

    pub fn paint(&mut self, progress: f64) {
        let organic = std::mem::take(&mut self.organic);
        for (path, source) in &organic {
            let pulse = (PI * progress.clamp(0.0, 1.0)).sin() * amount(self.amplitude);
            self.set(path, "d", organic_motion_path(source, pulse * 0.18));
        }
        self.organic = organic;
        for (part, pose) in (self.frames)(progress) {
            let name = match part {
                Part::Glyph => "glyph".to_string(),
                Part::Node(i) => i.to_string(),
            };
            let Some(group) = self
                .parts
                .iter()
                .find(|(part, _)| *part == name)
                .map(|(_, group)| group.clone())
            else {
                continue;
            };
            if let Some(transform) = pose.transform {
                self.set(&group, "transform", transform);
            }
            if let Some(opacity) = pose.opacity {
                self.set(&group, "opacity", opacity.to_string());
            }
            if let Some(draw) = pose.draw {
                let index = match self.draw_lines.iter().position(|(key, _)| *key == group) {
                    Some(index) => index,
                    None => {
                        let lines =
                            select(&group, "path,line,polyline,polygon,rect,circle,ellipse")
                                .into_iter()
                                .map(|line| {
                                    let length = line
                                        .dyn_ref::<SvgGeometryElement>()
                                        .map_or(0.0, |line| f64::from(line.get_total_length()));
                                    (line, length)
                                })
                                .collect();
                        self.draw_lines.push((group.clone(), lines));
                        self.draw_lines.len() - 1
                    }
                };
                let lines = std::mem::take(&mut self.draw_lines[index].1);
                for (line, length) in &lines {
                    self.set(line, "stroke-dasharray", format!("{length} {length}"));
                    self.set(
                        line,
                        "stroke-dashoffset",
                        (length * (1.0 - draw)).to_string(),
                    );
                }
                self.draw_lines[index].1 = lines;
            }
        }
    }

    pub fn restore(&mut self) {
        for written in self.written.drain(..) {
            if written.element.get_attribute(written.attribute).as_ref() != Some(&written.value) {
                continue;
            }
            match written.before {
                Some(before) => written.element.attr(written.attribute, &before),
                None => {
                    let _ = written.element.remove_attribute(written.attribute);
                }
            }
        }
    }
}

impl Drop for Painter {
    fn drop(&mut self) {
        self.restore();
    }
}

fn select(root: &Element, selector: &str) -> Vec<Element> {
    root.query_selector_all(selector)
        .map(|found| {
            (0..found.length())
                .filter_map(|i| found.item(i)?.dyn_into().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Paints the drawing of an icon from nothing. The strokes stay whole if it is dropped early.
pub(super) fn draw(svg: &Element) -> LiveLane {
    let painter = Rc::new(RefCell::new(Painter::new(svg, 1.0, |p| {
        vec![(Part::Glyph, Pose::draw(p))]
    })));
    let lane = LiveLane::new(0.0, {
        let painter = painter.clone();
        move |progress| painter.borrow_mut().paint(progress)
    });
    lane.jump(0.0);
    let transition = Transition::tween(0.5, crate::motion::choreography::ease::ENTER);
    lane.to(1.0, transition, move || painter.borrow_mut().restore());
    lane
}

/// The control an icon belongs to.
pub(crate) const CONTROL: &str = r#"button,a[href],summary,[role="button"],[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"],[role="option"],[role="tab"],[role="checkbox"],[role="radio"],[role="switch"],label"#;
const DISABLED: &str =
    r#":disabled,[disabled],[aria-disabled="true"],[data-disabled]:not([data-disabled="false"])"#;
const STILL: &str = r#"[inert],[hidden],[data-motion="off"],[data-flow="off"]"#;
const STATE: [&str; 7] = [
    "disabled",
    "aria-disabled",
    "data-disabled",
    "inert",
    "hidden",
    "data-motion",
    "data-flow",
];

/// Only labels need a second disabled check on their associated control.
fn associated(control: &Element) -> Option<Element> {
    control
        .dyn_ref::<HtmlLabelElement>()?
        .control()
        .map(Into::into)
}

/// Whether the control and what it stands for are enabled, and nothing around it forbids motion.
pub(crate) fn allows_motion(control: &Element) -> bool {
    control.within(STILL).is_none()
        && !control.is(DISABLED)
        && !associated(control).is_some_and(|el| el.is(DISABLED))
}

/// Calls `f` when the answer of [`allows_motion`] may have changed.
pub(crate) fn watch_control(
    control: &Element,
    f: impl FnMut() + 'static,
) -> Option<dom::AncestorWatch> {
    dom::AncestorWatch::new(control, associated(control), &STATE, f)
}

#[derive(Clone, Copy, PartialEq)]
enum Cause {
    Hover,
    Focus,
    Press,
}

struct Feedback {
    svg: Element,
    control: Element,
    painter: Rc<RefCell<Painter>>,
    lane: LiveLane,
    in_view: Cell<bool>,
    active: Rc<Cell<bool>>,
    duration: Option<f64>,
    ease: Ease,
    /// A key press already moved the icon, so the click that follows it should not.
    pressed_key: Cell<bool>,
    key_release: RefCell<Option<Timer>>,
}

fn finish(svg: &Element, painter: &RefCell<Painter>, active: &Cell<bool>) {
    painter.borrow_mut().restore();
    active.set(false);
    let _ = svg.remove_attribute("data-icon-feedback");
}

impl Feedback {
    fn stop(&self) {
        self.lane.stop();
        finish(&self.svg, &self.painter, &self.active);
    }

    fn eligible(&self) -> bool {
        self.in_view.get()
            && !dom::hidden()
            && self.svg.within(STILL).is_none()
            && allows_motion(&self.control)
            && self.svg.get_client_rects().length() > 0
            && self.svg.computed("visibility") != "hidden"
    }

    fn start(&self, cause: Cause) {
        self.stop();
        if !self.eligible() {
            return;
        }
        self.active.set(true);
        let (name, usual) = match cause {
            Cause::Hover => ("hover", 0.62),
            Cause::Focus => ("focus", 0.62),
            Cause::Press => ("press", 0.48),
        };
        self.svg.attr("data-icon-feedback", name);
        let seconds = self
            .duration
            .filter(|seconds| seconds.is_finite())
            .map_or(usual, |seconds| seconds.clamp(0.08, 10.0));
        self.lane.jump(0.0);
        let (svg, painter, active) = (self.svg.clone(), self.painter.clone(), self.active.clone());
        self.lane
            .to(1.0, Transition::tween(seconds, self.ease), move || {
                finish(&svg, &painter, &active)
            });
    }
}

/// Moves an icon when its control is hovered, focused or pressed, until dropped.
pub(super) struct FeedbackGuard {
    state: Rc<Feedback>,
    _registration: FeedbackRegistration,
    _visibility: Option<Visibility>,
    _changes: Option<dom::AncestorWatch>,
}

impl Drop for FeedbackGuard {
    fn drop(&mut self) {
        self.state.stop();
    }
}

fn is_press_key(event: &KeyboardEvent) -> bool {
    matches!(event.key().as_str(), "Enter" | " ")
}

#[derive(Default)]
struct FeedbackHub {
    next_id: u64,
    entries: Vec<(u64, Rc<Feedback>)>,
    listeners: Vec<Listener>,
    visibility: Option<dom::VisibilityChangeGuard>,
}

thread_local! {
    static FEEDBACK_HUB: RefCell<FeedbackHub> = const {
        RefCell::new(FeedbackHub {
            next_id: 0,
            entries: Vec::new(),
            listeners: Vec::new(),
            visibility: None,
        })
    };
}

fn matching_feedback(event: &Event, mut pred: impl FnMut(&Feedback) -> bool) -> Vec<Rc<Feedback>> {
    let target = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
    let Some(target) = target else {
        return Vec::new();
    };
    FEEDBACK_HUB.with(|hub| {
        let Ok(hub) = hub.try_borrow() else {
            return Vec::new();
        };
        hub.entries
            .iter()
            .filter(|(_, state)| state.control.contains(Some(&target)) && pred(state))
            .map(|(_, state)| Rc::clone(state))
            .collect()
    })
}

fn install_feedback_hub(hub: &mut FeedbackHub) {
    if !hub.listeners.is_empty() {
        return;
    }
    let Some(doc) = dom::document() else {
        return;
    };
    hub.listeners = vec![
        dom::capture(&doc, "pointerover", |event: PointerEvent| {
            if event.pointer_type() == "touch" {
                return;
            }
            let related = event
                .related_target()
                .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
            for state in matching_feedback(&event, |s| !s.control.contains(related.as_ref())) {
                state.start(Cause::Hover);
            }
        }),
        dom::capture(&doc, "pointerout", |event: PointerEvent| {
            let related = event
                .related_target()
                .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
            for state in matching_feedback(&event, |s| !s.control.contains(related.as_ref())) {
                state.stop();
            }
        }),
        dom::listen(&doc, "focusin", |event: Event| {
            for state in matching_feedback(&event, |_| true) {
                state.start(Cause::Focus);
            }
        }),
        dom::listen(&doc, "focusout", |event: FocusEvent| {
            let next = event
                .related_target()
                .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
            for state in matching_feedback(&event, |s| !s.control.contains(next.as_ref())) {
                state.stop();
            }
        }),
        dom::listen(&doc, "keydown", |event: KeyboardEvent| {
            if event.repeat() || !is_press_key(&event) {
                return;
            }
            for state in matching_feedback(&event, |_| true) {
                state.key_release.take();
                state.pressed_key.set(true);
                state.start(Cause::Press);
            }
        }),
        dom::listen(&doc, "keyup", |event: KeyboardEvent| {
            if !is_press_key(&event) {
                return;
            }
            for state in matching_feedback(&event, |_| true) {
                let released = Rc::downgrade(&state);
                *state.key_release.borrow_mut() = Some(timer::after(0.0, move || {
                    if let Some(state) = released.upgrade() {
                        state.pressed_key.set(false);
                    }
                }));
            }
        }),
        dom::listen(&doc, "click", |event: Event| {
            for state in matching_feedback(&event, |_| true) {
                state.key_release.take();
                if !state.pressed_key.replace(false) {
                    state.start(Cause::Press);
                }
            }
        }),
    ];
    hub.visibility = Some(dom::on_visibility_change(|| {
        if !dom::hidden() {
            return;
        }
        let entries: Vec<Rc<Feedback>> = FEEDBACK_HUB.with(|hub| {
            let Ok(hub) = hub.try_borrow() else {
                return Vec::new();
            };
            hub.entries.iter().map(|(_, s)| Rc::clone(s)).collect()
        });
        for state in entries {
            state.stop();
        }
    }));
}

struct FeedbackRegistration(u64);

impl FeedbackRegistration {
    fn register(state: Rc<Feedback>) -> Self {
        let id = FEEDBACK_HUB.with(|hub| {
            let mut hub = hub.borrow_mut();
            install_feedback_hub(&mut hub);
            hub.next_id = hub.next_id.wrapping_add(1).max(1);
            let id = hub.next_id;
            hub.entries.push((id, state));
            id
        });
        Self(id)
    }
}

impl Drop for FeedbackRegistration {
    fn drop(&mut self) {
        let _ = FEEDBACK_HUB.try_with(|hub| {
            if let Ok(mut hub) = hub.try_borrow_mut() {
                hub.entries.retain(|(id, _)| *id != self.0);
                if hub.entries.is_empty() {
                    hub.listeners.clear();
                    hub.visibility = None;
                }
            }
        });
    }
}

pub(super) fn feedback(
    svg: &HtmlElement,
    icon: IconData,
    duration: Option<f64>,
    ease: Ease,
) -> Option<FeedbackGuard> {
    let control = svg.within(CONTROL)?;
    let painter = Rc::new(RefCell::new(Painter::new(svg, 1.0, move |p| {
        frame(&icon, p, 1.0)
    })));
    let active = Rc::new(Cell::new(false));
    let lane = LiveLane::new(0.0, {
        let (painter, active) = (painter.clone(), active.clone());
        move |progress| {
            if active.get() {
                painter.borrow_mut().paint(progress);
            }
        }
    });
    let state = Rc::new(Feedback {
        svg: svg.clone().into(),
        control: control.clone(),
        painter,
        lane,
        in_view: Cell::new(false),
        active,
        duration,
        ease,
        pressed_key: Cell::new(false),
        key_release: RefCell::default(),
    });
    let registration = FeedbackRegistration::register(Rc::clone(&state));
    let visibility = Visibility::new(svg, 0.1, {
        let state = state.clone();
        move |in_view| {
            state.in_view.set(in_view);
            if !in_view {
                state.stop();
            }
        }
    });
    let changes = watch_control(&control, {
        let state = state.clone();
        move || {
            if state.active.get() && !state.eligible() {
                state.stop();
            }
        }
    });
    Some(FeedbackGuard {
        state,
        _registration: registration,
        _visibility: visibility,
        _changes: changes,
    })
}

/// Whether a node's outline is closed, so that a tint can fill it.
pub(super) fn is_closed((tag, attributes): &Node) -> bool {
    match *tag {
        "circle" | "rect" | "ellipse" | "polygon" => true,
        _ => attributes
            .iter()
            .any(|(name, d)| *name == "d" && d.trim_end().ends_with(['z', 'Z'])),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::icons::{self, ALL},
        *,
    };

    fn at(icon: &IconData, progress: f64, node: usize) -> Option<Pose> {
        frame(icon, progress, 1.0)
            .into_iter()
            .rev()
            .find(|(part, _)| *part == Part::Node(node))
            .map(|(_, pose)| pose)
    }

    /// Upstream's `icon-library.test.ts`.
    #[test]
    fn every_icon_has_geometry_and_moves_parts_it_has() {
        assert!(ALL.len() >= 1703);
        let mut names: Vec<_> = ALL.iter().map(|icon| icon.name).collect();
        names.dedup();
        assert_eq!(names.len(), ALL.len());
        for icon in ALL {
            assert!(!icon.nodes.is_empty(), "{}", icon.name);
            for progress in [0.0, 0.25, 0.75, 1.0] {
                let frame = frame(icon, progress, 1.0);
                assert!(!frame.is_empty(), "{}", icon.name);
                for (part, pose) in frame {
                    if let Part::Node(i) = part {
                        assert!(i < icon.nodes.len(), "{} has no part {i}", icon.name);
                    }
                    let text = format!("{pose:?}");
                    assert!(!text.contains("NaN") && !text.contains("inf"), "{text}");
                }
            }
        }
    }

    /// Upstream's `action-icons.test.ts`.
    #[test]
    fn direction_follows_the_drawing() {
        for (icon, expected) in [
            (icons::ARROW_LEFT, (-1.0, 0.0)),
            (icons::CHEVRON_UP, (0.0, -1.0)),
            (icons::ARROW_DOWN_RIGHT, (1.0, 1.0)),
            (icons::SEND, (1.0, -1.0)),
            (icons::DOWNLOAD, (0.0, 1.0)),
            (icons::UPLOAD, (0.0, -1.0)),
        ] {
            assert_eq!(direction(&icon), expected, "{}", icon.name);
        }
    }

    #[test]
    fn stationary_parts_stay_put() {
        let transform = |icon: &IconData, node| at(icon, 0.5, node).and_then(|p| p.transform);
        assert_eq!(at(&icons::DOWNLOAD, 0.5, 1), None);
        assert_eq!(
            transform(&icons::DOWNLOAD, 0),
            transform(&icons::DOWNLOAD, 2)
        );
        assert_eq!(transform(&icons::DOWNLOAD, 0).unwrap(), "translate(0 2)");
        assert_eq!(transform(&icons::UPLOAD, 0).unwrap(), "translate(0 -2)");
        assert_eq!(at(&icons::CHECK_CIRCLE, 0.5, 0), None);
        assert_eq!(at(&icons::SETTINGS, 0.5, 1), None);
        assert_eq!(at(&icons::TRASH, 0.5, 2), None);
        assert_eq!(at(&icons::TRASH, 0.5, 3), at(&icons::TRASH, 0.5, 4));
        assert_eq!(at(&icons::VOLUME_2, 0.25, 0), None);
        assert!(at(&icons::VOLUME_2, 0.25, 1).unwrap().transform.is_some());
        assert_eq!(at(&icons::CLOCK, 0.25, 0), None);
        assert!(transform(&icons::CLOCK, 1).unwrap().contains("rotate"));
        assert_eq!(at(&icons::FILE_TEXT, 0.25, 0), None);
        assert!(at(&icons::FILE_TEXT, 0.25, 3).unwrap().draw.is_some());
        assert_eq!(at(&icons::GIFT, 0.25, 1), None);
        assert!(at(&icons::GIFT, 0.25, 3).unwrap().transform.is_some());
    }

    #[test]
    fn malformed_progress_and_amplitude_are_ignored() {
        assert_eq!(
            frame(&icons::DOWNLOAD, f64::NAN, f64::NAN),
            frame(&icons::DOWNLOAD, 1.0, 1.0)
        );
        assert_eq!(frame(&icons::DOWNLOAD, 0.5, 0.0), vec![]);
        assert_eq!(at(&icons::CHECK, 1.0, 0).unwrap().draw, Some(1.0));
    }

    /// Flags of every arc, or a panic where one is not a single 0 or 1.
    fn arc_flags(d: &str) -> Vec<char> {
        let mut flags = Vec::new();
        for arc in d.split(['A', 'a']).skip(1) {
            let mut rest = arc.split(|c: char| c.is_ascii_alphabetic()).next().unwrap();
            let skip = |text: &'_ str| text.len() - text.trim_start_matches([' ', ',']).len();
            rest = &rest[skip(rest)..];
            while !rest.is_empty() {
                for slot in 0..7 {
                    rest = &rest[skip(rest)..];
                    let length = if matches!(slot, 3 | 4) {
                        let flag = rest.chars().next().unwrap();
                        assert!(matches!(flag, '0' | '1'), "{d}");
                        flags.push(flag);
                        1
                    } else {
                        number_length(rest)
                    };
                    assert!(length > 0, "{d}");
                    rest = &rest[length..];
                }
                rest = &rest[skip(rest)..];
            }
        }
        flags
    }

    /// Upstream's `icon-organic-arcs.test.ts`.
    #[test]
    fn organic_motion_keeps_arc_flags() {
        let own = [
            "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
            "M9.1 9a3 3 0 0 1 5.8 1c0 2-3 2-3 4",
            "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0",
            "M3 12a9 9 0 0 1 9-9 9 9 0 0 1 9 9a1 1 0 00 2 2",
            "M10 10A5 5 0 01 15 15a2.5 2.5 0 10-3-3A1 1 0 1,1 4 4",
        ];
        let drawn = ALL.iter().flat_map(|icon| icon.nodes).flat_map(|n| n.1);
        let drawn = drawn.filter(|(name, _)| *name == "d").map(|(_, d)| *d);
        for d in own.into_iter().chain(drawn) {
            for amount in [0.05, 0.18, 0.54] {
                let moved = organic_motion_path(d, amount);
                assert_eq!(arc_flags(&moved), arc_flags(d), "{d} -> {moved}");
            }
        }
        assert_eq!(
            organic_motion_path(own[0], 0.18),
            "M21 15v4a2 2.18 0 0 1-2 2.18H5a2 2 -0.108 0 1-2-2v-4"
        );
    }

    #[test]
    fn organic_paths_bend_only_single_lines() {
        assert_eq!(organic_path("M4 6h16"), "M4 6 Q12 5.680 20 6");
        assert_eq!(organic_path("M12 3v12"), "M12 3 Q12.320 9 12 15");
        assert_eq!(organic_path("M4 6h16v2"), "M4 6h16v2");
    }
}
