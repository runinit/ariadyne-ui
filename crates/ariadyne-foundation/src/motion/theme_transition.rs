//! Organic view-transition reveal and origin selection for theme changes.

use super::{
    animation::Transition,
    browser::{
        dom::{self, ElementExt, StyleExt},
        lane::LiveLane,
        store, timer,
    },
    choreography::Choreography,
    hooks::BROWSER,
};
use std::{
    any::Any,
    cell::{Cell, RefCell},
    f64::consts::PI,
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, HtmlElement};

/// Active colour theme mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    /// Light surface palette.
    #[default]
    Light,
    /// Dark surface palette.
    Dark,
}

impl ThemeMode {
    /// The attribute value written to `data-mode`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Parses a `data-mode` attribute or preference string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }

    /// Returns the opposite theme mode.
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    fn from_attr(value: Option<&str>) -> Self {
        if value == Some("dark") {
            Self::Dark
        } else {
            Self::Light
        }
    }
}

/// Viewport pixel coordinates where a theme reveal starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRevealOrigin {
    /// Horizontal offset in CSS pixels from the viewport's left edge.
    pub x: f64,
    /// Vertical offset in CSS pixels from the viewport's top edge.
    pub y: f64,
}

/// Metadata supplied alongside a theme change request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeChangeDetails {
    /// Origin chosen when the theme control was activated.
    pub origin: ThemeRevealOrigin,
}

/// Options controlling how [`apply_theme`] starts the reveal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThemeRevealOptions {
    /// Explicit viewport origin overriding the remembered or varied default.
    pub origin: Option<ThemeRevealOrigin>,
}

/// Result of picking a region for the next theme reveal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeOriginChoice {
    /// Clamped viewport pixel origin.
    pub origin: ThemeRevealOrigin,
    /// Zone index in `0..9`.
    pub zone: usize,
}

const ZONES: [(f64, f64); 9] = [
    (0.07, 0.07),
    (0.93, 0.07),
    (0.93, 0.93),
    (0.07, 0.93),
    (0.06, 0.5),
    (0.94, 0.5),
    (0.5, 0.06),
    (0.5, 0.94),
    (0.5, 0.5),
];

/// Choose corners, edges and centre without repeating the previous region.
pub fn varied_theme_origin(
    width: f64,
    height: f64,
    mut random: impl FnMut() -> f64,
    previous: Option<usize>,
) -> ThemeOriginChoice {
    let draw = random().clamp(0.0, 0.999_999);
    let count = if previous.is_some() { 8.0 } else { 9.0 };
    let mut zone = (draw * count).floor() as usize;
    if let Some(prev) = previous
        && zone >= prev
    {
        zone += 1;
    }
    let zone = zone.min(ZONES.len() - 1);
    let (zx, zy) = ZONES[zone];
    let mut jitter = || (random().clamp(0.0, 1.0) - 0.5) * 0.07;
    let x = (width * (zx + jitter())).min(width - 12.0).max(12.0);
    let y = (height * (zy + jitter())).min(height - 12.0).max(12.0);
    ThemeOriginChoice {
        origin: ThemeRevealOrigin { x, y },
        zone,
    }
}

/// Format a number matching JS `Number(n.toFixed(2)).toString()`.
fn fmt2(n: f64) -> String {
    let rounded = (n * 100.0).round() / 100.0;
    let value = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_string()
    } else {
        text.to_string()
    }
}

/// Twelve smooth lobed segments, in viewport pixels, expanding beyond every corner.
pub fn theme_reveal_path(
    progress: f64,
    origin: ThemeRevealOrigin,
    width: f64,
    height: f64,
    phase: f64,
) -> String {
    let p = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let w = if width.is_finite() {
        width.max(1.0)
    } else {
        1.0
    };
    let h = if height.is_finite() {
        height.max(1.0)
    } else {
        1.0
    };
    let x = if origin.x.is_finite() {
        origin.x.clamp(0.0, w)
    } else {
        w / 2.0
    };
    let y = if origin.y.is_finite() {
        origin.y.clamp(0.0, h)
    } else {
        h / 2.0
    };
    let reach = x.max(w - x).hypot(y.max(h - y)) / 0.72;
    let mut points = [(0.0_f64, 0.0_f64); 12];
    for (index, point) in points.iter_mut().enumerate() {
        let angle = index as f64 * PI / 6.0;
        let radius = reach
            * p
            * (1.0
                + 0.12 * (angle * 3.0 + p * 0.65 + phase).sin()
                + 0.065 * (angle * 5.0 - p * 0.35 - phase * 0.7).cos());
        *point = (x + angle.cos() * radius, y + angle.sin() * radius);
    }
    let mut path = format!("M{} {}", fmt2(points[0].0), fmt2(points[0].1));
    for i in 0..points.len() {
        let before = points[(i + 11) % 12];
        let start = points[i];
        let end = points[(i + 1) % 12];
        let after = points[(i + 2) % 12];
        path.push_str(&format!(
            "C{} {} {} {} {} {}",
            fmt2(start.0 + (end.0 - before.0) / 6.0),
            fmt2(start.1 + (end.1 - before.1) / 6.0),
            fmt2(end.0 - (after.0 - start.0) / 6.0),
            fmt2(end.1 - (after.1 - start.1) / 6.0),
            fmt2(end.0),
            fmt2(end.1),
        ));
    }
    path.push('Z');
    path
}

/// Returns whether a computed CSS paint string and optional face opacity are fully opaque.
fn is_opaque_paint(paint: &str, face_opacity: Option<f64>) -> bool {
    if paint == "none" || paint == "transparent" || paint.is_empty() {
        return false;
    }
    if let Some(opacity) = face_opacity
        && opacity < 0.999
    {
        return false;
    }
    if let Some(alpha) = super::parse_css_alpha(paint)
        && alpha < 0.999
    {
        return false;
    }
    true
}

struct PendingOrigin {
    origin: ThemeRevealOrigin,
    element: HtmlElement,
    time: f64,
}

struct GlyphTile {
    x: f64,
    y: f64,
    right: f64,
    bottom: f64,
}

struct RevealGeometry {
    origin: ThemeRevealOrigin,
    width: f64,
    height: f64,
    phase: f64,
    control_path: String,
}

struct RevealState {
    scope: HtmlElement,
    canvas: HtmlElement,
    to: ThemeMode,
    requested: ThemeMode,
    ready: bool,
    done: bool,
    duration: f64,
    geometry: RevealGeometry,
    lane: Option<LiveLane>,
    animation: Option<JsValue>,
    view: Option<JsValue>,
    saved_styles: Vec<(&'static str, String)>,
    saved_attrs: Vec<(&'static str, Option<String>)>,
    /// Owned listeners and JS closures retired safely on a 0ms tick after `finish`.
    handles: Vec<Box<dyn Any>>,
}

struct ActiveReveal {
    state: Rc<RefCell<RevealState>>,
}

thread_local! {
    static PENDING_ORIGIN: RefCell<Option<PendingOrigin>> = const { RefCell::new(None) };
    static PREVIOUS_ZONE: Cell<Option<usize>> = const { Cell::new(None) };
    static ACTIVE: RefCell<Option<ActiveReveal>> = const { RefCell::new(None) };
    /// Keeps finished listeners/closures alive until the current JS call stack unwinds.
    static RETIRED: RefCell<Vec<Box<dyn Any>>> = const { RefCell::new(Vec::new()) };
    static RETIRE_TIMER: RefCell<Option<timer::Timer>> = const { RefCell::new(None) };
}

fn retire_handles(handles: Vec<Box<dyn Any>>) {
    if handles.is_empty() {
        return;
    }
    RETIRED.with_borrow_mut(|retired| retired.extend(handles));
    RETIRE_TIMER.with_borrow_mut(|slot| {
        if slot.is_none() {
            *slot = Some(timer::after(0.0, || {
                RETIRED.with_borrow_mut(Vec::clear);
                RETIRE_TIMER.with_borrow_mut(|slot| *slot = None);
            }));
        }
    });
}

fn random() -> f64 {
    js_sys::Math::random()
}

fn css_supports_clip_path() -> bool {
    let Some(window) = dom::window() else {
        return false;
    };
    let Ok(css) = js_sys::Reflect::get(&window, &JsValue::from_str("CSS")) else {
        return false;
    };
    let Ok(supports) = js_sys::Reflect::get(&css, &JsValue::from_str("supports")) else {
        return false;
    };
    let Ok(func) = supports.dyn_into::<js_sys::Function>() else {
        return false;
    };
    func.call2(
        &css,
        &JsValue::from_str("clip-path"),
        &JsValue::from_str(r#"path("M0 0L1 0L1 1Z")"#),
    )
    .ok()
    .and_then(|v| v.as_bool())
    .unwrap_or(false)
}

fn is_quiet(canvas_doc: &web_sys::Document, quiet: bool) -> bool {
    quiet || canvas_doc.hidden() || Choreography::new(&store::settings(), dom::reduced()).quiet
}

fn svg_data_url(svg: &str) -> String {
    let encoded: String = js_sys::encode_uri_component(svg).into();
    format!(r#"url("data:image/svg+xml,{encoded}")"#)
}

fn mask_svg(width: f64, height: f64, tile: &GlyphTile) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><path fill="white" fill-rule="evenodd" d="M0 0H{width}V{height}H0ZM{} {}H{}V{}H{}Z"/></svg>"#,
        tile.x, tile.y, tile.right, tile.bottom, tile.x
    )
}

fn paint_glyph(
    doc: &web_sys::Document,
    canvas: &HtmlElement,
    toggle: Option<&HtmlElement>,
    glyph: Option<&Element>,
    glyph_box: Option<&web_sys::DomRect>,
    glyph_tile: Option<&GlyphTile>,
    viewport: (f64, f64),
) {
    let (width, height) = viewport;
    let (Some(toggle), Some(glyph), Some(glyph_box), Some(glyph_tile)) =
        (toggle, glyph, glyph_box, glyph_tile)
    else {
        return;
    };
    let face = toggle
        .query_selector("svg.v-morph [data-morph-body]")
        .ok()
        .flatten();
    // Read all computed styles before mutating inline custom properties on `canvas`.
    let (paint, face_opacity) = if let Some(face) = face.as_ref() {
        let style = dom::computed_style(face);
        let prop = |name: &str| {
            style
                .as_ref()
                .and_then(|s| s.get_property_value(name).ok())
                .unwrap_or_default()
        };
        (prop("fill"), prop("opacity").trim().parse::<f64>().ok())
    } else {
        (toggle.computed("background-color"), None)
    };
    if !is_opaque_paint(&paint, face_opacity) {
        canvas.style_to("--v-theme-glyph", "");
        canvas.style_to("--v-theme-glyph-mask", "");
        return;
    }
    let glyph_color = dom::computed_style(glyph)
        .and_then(|s| s.get_property_value("color").ok())
        .unwrap_or_default();
    canvas.style_to(
        "--v-theme-glyph-mask",
        &svg_data_url(&mask_svg(width, height, glyph_tile)),
    );
    let Ok(cloned_node) = glyph.clone_node_with_deep(true) else {
        return;
    };
    let Ok(copy) = cloned_node.dyn_into::<web_sys::SvgElement>() else {
        return;
    };
    copy.attr("xmlns", "http://www.w3.org/2000/svg");
    copy.style_to("color", &glyph_color);
    copy.attr("width", &glyph_box.width().to_string());
    copy.attr("height", &glyph_box.height().to_string());
    copy.attr("x", &(glyph_box.x() - glyph_tile.x).to_string());
    copy.attr("y", &(glyph_box.y() - glyph_tile.y).to_string());
    let Ok(tile) = doc.create_element_ns(Some("http://www.w3.org/2000/svg"), "svg") else {
        return;
    };
    tile.attr("xmlns", "http://www.w3.org/2000/svg");
    tile.attr("width", &(glyph_tile.right - glyph_tile.x).to_string());
    tile.attr("height", &(glyph_tile.bottom - glyph_tile.y).to_string());
    let Ok(back) = doc.create_element_ns(Some("http://www.w3.org/2000/svg"), "rect") else {
        return;
    };
    back.attr("width", "100%");
    back.attr("height", "100%");
    back.attr("fill", &paint);
    let _ = tile.append_with_node_2(&back, &copy);
    canvas.style_to("--v-theme-glyph", &svg_data_url(&tile.outer_html()));
}

fn skip_view_transition(view: &JsValue) {
    if let Ok(skip) = js_sys::Reflect::get(view, &JsValue::from_str("skipTransition"))
        && let Ok(func) = skip.dyn_into::<js_sys::Function>()
    {
        let _ = func.call0(view);
    }
}

fn cancel_animation(anim: &JsValue) {
    if let Ok(cancel) = js_sys::Reflect::get(anim, &JsValue::from_str("cancel"))
        && let Ok(func) = cancel.dyn_into::<js_sys::Function>()
    {
        let _ = func.call0(anim);
    }
}

fn start_waapi_reveal(state: &Rc<RefCell<RevealState>>, duration_s: f64) -> Option<JsValue> {
    let (canvas, origin, width, height, phase, control_path) = {
        let s = state.borrow();
        (
            s.canvas.clone(),
            s.geometry.origin,
            s.geometry.width,
            s.geometry.height,
            s.geometry.phase,
            s.geometry.control_path.clone(),
        )
    };
    let animate_fn = js_sys::Reflect::get(&canvas, &JsValue::from_str("animate"))
        .ok()
        .and_then(|v| v.dyn_into::<js_sys::Function>().ok())?;
    const STEPS: usize = 28;
    let keyframes = js_sys::Array::new();
    for i in 0..=STEPS {
        let u = i as f64 / STEPS as f64;
        let p = crate::motion::animation::bezier([0.42, 0.0, 0.18, 1.0], u);
        let path = theme_reveal_path(p, origin, width, height, phase);
        let frame = js_sys::Object::new();
        let _ = js_sys::Reflect::set(
            &frame,
            &JsValue::from_str("clipPath"),
            &JsValue::from_str(&format!(r#"path("{path}{control_path}")"#)),
        );
        keyframes.push(&frame);
    }
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("duration"),
        &JsValue::from_f64(duration_s * 1000.0),
    );
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("easing"),
        &JsValue::from_str("linear"),
    );
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("pseudoElement"),
        &JsValue::from_str("::view-transition-new(root)"),
    );
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("fill"),
        &JsValue::from_str("forwards"),
    );
    let anim = animate_fn.call2(&canvas, &keyframes, &opts).ok()?;
    if let Ok(finished) = js_sys::Reflect::get(&anim, &JsValue::from_str("finished"))
        && let Ok(promise) = finished.dyn_into::<js_sys::Promise>()
    {
        let done_state = state.clone();
        let on_done = Closure::<dyn FnMut(JsValue)>::new(move |_: JsValue| {
            finish_reveal(&done_state);
        });
        let err_state = state.clone();
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |_: JsValue| {
            finish_reveal(&err_state);
        });
        let _ = promise.then2(&on_done, &on_err);
        let mut s = state.borrow_mut();
        s.handles.push(Box::new(on_done));
        s.handles.push(Box::new(on_err));
    }
    Some(anim)
}

fn finish_reveal(state: &Rc<RefCell<RevealState>>) {
    let (scope, canvas, requested, view, saved_styles, saved_attrs, handles, lane, animation) = {
        let mut s = state.borrow_mut();
        if s.done {
            return;
        }
        s.done = true;
        (
            s.scope.clone(),
            s.canvas.clone(),
            s.requested,
            s.view.take(),
            std::mem::take(&mut s.saved_styles),
            std::mem::take(&mut s.saved_attrs),
            std::mem::take(&mut s.handles),
            s.lane.take(),
            s.animation.take(),
        )
    };
    drop(lane);
    if let Some(anim) = animation {
        cancel_animation(&anim);
    }
    scope.attr("data-mode", requested.as_str());
    if let Some(view) = view {
        skip_view_transition(&view);
    }
    let is_active =
        ACTIVE.with_borrow(|active| active.as_ref().is_some_and(|a| Rc::ptr_eq(&a.state, state)));
    if is_active {
        let style = canvas.style();
        for (name, value) in saved_styles {
            dom::set_style_prop(&style, name, &value);
        }
        for (name, value) in saved_attrs {
            match value {
                Some(v) => canvas.attr(name, &v),
                None => {
                    let _ = canvas.remove_attribute(name);
                }
            }
        }
        ACTIVE.with_borrow_mut(|active| *active = None);
    }
    retire_handles(handles);
}

fn run_reveal(state: &Rc<RefCell<RevealState>>) {
    let (target, duration, existing_anim, existing_lane) = {
        let mut s = state.borrow_mut();
        if s.done {
            return;
        }
        let target = if s.requested == s.to { 1.0 } else { 0.0 };
        let speed = store::settings().flow.speed.max(0.25);
        (
            target,
            s.duration / speed,
            s.animation.clone(),
            s.lane.take(),
        )
    };
    if let Some(anim) = existing_anim {
        if let Ok(rev) = js_sys::Reflect::get(&anim, &JsValue::from_str("reverse"))
            && let Ok(func) = rev.dyn_into::<js_sys::Function>()
        {
            let _ = func.call0(&anim);
        }
        return;
    }
    if existing_lane.is_none()
        && let Some(anim) = start_waapi_reveal(state, duration)
    {
        let mut s = state.borrow_mut();
        if s.done {
            cancel_animation(&anim);
        } else {
            s.animation = Some(anim);
        }
        return;
    }
    let lane = existing_lane.unwrap_or_else(|| {
        let s = state.borrow();
        let canvas = s.canvas.clone();
        let origin = s.geometry.origin;
        let width = s.geometry.width;
        let height = s.geometry.height;
        let phase = s.geometry.phase;
        let control_path = s.geometry.control_path.clone();
        drop(s);
        let lane_state = state.clone();
        LiveLane::new(0.0, move |value| {
            if lane_state.borrow().done {
                return;
            }
            let path = theme_reveal_path(value, origin, width, height, phase);
            dom::set_style_prop(
                &canvas.style(),
                "--v-theme-clip",
                &format!(r#"path("{path}{control_path}")"#),
            );
        })
    });
    let transition = Transition::tween(duration, [0.42, 0.0, 0.18, 1.0]);
    let done_state = state.clone();
    lane.to(target, transition, move || finish_reveal(&done_state));
    let mut s = state.borrow_mut();
    if !s.done && s.lane.is_none() {
        s.lane = Some(lane);
    }
}

/// Record a varied origin at activation, never during rendering or hydration.
pub fn remember_theme_origin(element: &HtmlElement) -> ThemeChangeDetails {
    if !BROWSER {
        return ThemeChangeDetails {
            origin: ThemeRevealOrigin { x: 0.0, y: 0.0 },
        };
    }
    let Some(doc) = element.owner_document() else {
        return ThemeChangeDetails {
            origin: ThemeRevealOrigin { x: 0.0, y: 0.0 },
        };
    };
    let Some(root) = doc.document_element() else {
        return ThemeChangeDetails {
            origin: ThemeRevealOrigin { x: 0.0, y: 0.0 },
        };
    };
    let previous = PREVIOUS_ZONE.with(Cell::get);
    let choice = varied_theme_origin(
        f64::from(root.client_width()),
        f64::from(root.client_height()),
        random,
        previous,
    );
    PREVIOUS_ZONE.with(|z| z.set(Some(choice.zone)));
    PENDING_ORIGIN.with_borrow_mut(|pending| {
        *pending = Some(PendingOrigin {
            origin: choice.origin,
            element: element.clone(),
            time: dom::now(),
        });
    });
    ThemeChangeDetails {
        origin: choice.origin,
    }
}

/// Reveal the destination DOM. Quiet or unsupported clients commit without an overlay.
pub fn apply_theme(
    mode: ThemeMode,
    quiet: bool,
    root: Option<&HtmlElement>,
    options: ThemeRevealOptions,
) {
    if !BROWSER {
        return;
    }
    let Some(default_root) = dom::root() else {
        return;
    };
    let scope = root.unwrap_or(&default_root).clone();
    let Some(doc) = scope.owner_document() else {
        return;
    };
    let Some(canvas_el) = doc.document_element() else {
        return;
    };
    let Ok(canvas) = canvas_el.dyn_into::<HtmlElement>() else {
        return;
    };

    let active_same = ACTIVE.with_borrow(|active| {
        active.as_ref().and_then(|a| {
            let s = a.state.borrow();
            (s.scope == scope && !s.done).then(|| a.state.clone())
        })
    });
    if let Some(state) = active_same {
        let (changed, ready) = {
            let mut s = state.borrow_mut();
            let changed = s.requested != mode;
            s.requested = mode;
            (changed, s.ready)
        };
        PENDING_ORIGIN.with_borrow_mut(|pending| *pending = None);
        if is_quiet(&doc, quiet) {
            finish_reveal(&state);
        } else if changed && ready {
            run_reveal(&state);
        }
        return;
    }

    if let Some(prev) = ACTIVE.with_borrow(|a| a.as_ref().map(|r| r.state.clone())) {
        finish_reveal(&prev);
    }

    if ThemeMode::from_attr(scope.get_attribute("data-mode").as_deref()) == mode
        && scope.get_attribute("data-mode").is_some()
    {
        PENDING_ORIGIN.with_borrow_mut(|pending| *pending = None);
        return;
    }

    let activation = PENDING_ORIGIN.with_borrow_mut(Option::take).filter(|p| {
        let elapsed = dom::now() - p.time;
        elapsed < 1500.0
    });
    let width = f64::from(canvas.client_width());
    let height = f64::from(canvas.client_height());
    let previous = PREVIOUS_ZONE.with(Cell::get);
    let choice = varied_theme_origin(width, height, random, previous);
    let origin = options
        .origin
        .or_else(|| activation.as_ref().map(|a| a.origin))
        .unwrap_or(choice.origin);
    if options.origin.is_none() && activation.is_none() {
        PREVIOUS_ZONE.with(|z| z.set(Some(choice.zone)));
    }
    let toggle = activation.map(|a| a.element).filter(|el| el.is_connected());

    let svt_fn = js_sys::Reflect::get(&doc, &JsValue::from_str("startViewTransition"))
        .ok()
        .and_then(|v| v.dyn_into::<js_sys::Function>().ok());

    if is_quiet(&doc, quiet) || svt_fn.is_none() || !css_supports_clip_path() {
        scope.attr("data-mode", mode.as_str());
        return;
    }
    let Some(svt_fn) = svt_fn else {
        scope.attr("data-mode", mode.as_str());
        return;
    };

    let phase = random() * PI * 2.0;
    let duration = 1.2 + random() * 0.18;
    let saved_styles = [
        "--v-theme-clip",
        "--v-theme-glyph",
        "--v-theme-glyph-position",
        "--v-theme-glyph-size",
        "--v-theme-glyph-mask",
    ]
    .into_iter()
    .map(|name| (name, canvas.inline(name)))
    .collect::<Vec<_>>();
    let saved_attrs = ["data-theme-reveal", "data-theme-origin"]
        .into_iter()
        .map(|name| (name, canvas.get_attribute(name)))
        .collect::<Vec<_>>();

    let control_path = toggle
        .as_ref()
        .map(|el| {
            let c = el.get_bounding_client_rect();
            let h2 = c.height() / 2.0;
            let (l, t, r, b) = (c.left(), c.top(), c.right(), c.bottom());
            format!(
                "M{} {}H{}Q{} {} {} {}Q{} {} {} {}H{}Q{} {} {} {}Q{} {} {} {}Z",
                l + h2,
                t,
                r - h2,
                r,
                t,
                r,
                t + h2,
                r,
                b,
                r - h2,
                b,
                l + h2,
                l,
                b,
                l,
                t + h2,
                l,
                t,
                l + h2,
                t
            )
        })
        .unwrap_or_default();

    let glyph = toggle
        .as_ref()
        .and_then(|el| el.query_selector("svg:not(.v-morph)").ok().flatten());
    let glyph_box = glyph.as_ref().map(|el| el.get_bounding_client_rect());
    let ratio = dom::window()
        .map(|w| w.device_pixel_ratio())
        .filter(|r| *r > 0.0)
        .unwrap_or(1.0);
    let glyph_tile = glyph_box.as_ref().map(|b| GlyphTile {
        x: (b.x() * ratio).floor() / ratio,
        y: (b.y() * ratio).floor() / ratio,
        right: (b.right() * ratio).ceil() / ratio,
        bottom: (b.bottom() * ratio).ceil() / ratio,
    });
    if let Some(tile) = glyph_tile.as_ref() {
        canvas.style_to(
            "--v-theme-glyph-position",
            &format!("{}px {}px", tile.x, tile.y),
        );
        canvas.style_to(
            "--v-theme-glyph-size",
            &format!("{}px {}px", tile.right - tile.x, tile.bottom - tile.y),
        );
        canvas.style_to(
            "--v-theme-glyph-mask",
            &svg_data_url(&mask_svg(width, height, tile)),
        );
    }

    let state = Rc::new(RefCell::new(RevealState {
        scope: scope.clone(),
        canvas: canvas.clone(),
        to: mode,
        requested: mode,
        ready: false,
        done: false,
        duration,
        geometry: RevealGeometry {
            origin,
            width,
            height,
            phase,
            control_path: control_path.clone(),
        },
        lane: None,
        animation: None,
        view: None,
        saved_styles,
        saved_attrs,
        handles: Vec::new(),
    }));

    ACTIVE.with_borrow_mut(|active| {
        *active = Some(ActiveReveal {
            state: state.clone(),
        });
    });
    paint_glyph(
        &doc,
        &canvas,
        toggle.as_ref(),
        glyph.as_ref(),
        glyph_box.as_ref(),
        glyph_tile.as_ref(),
        (width, height),
    );
    let initial_path = theme_reveal_path(0.0, origin, width, height, phase);
    dom::set_style_prop(
        &canvas.style(),
        "--v-theme-clip",
        &format!(r#"path("{initial_path}{control_path}")"#),
    );
    canvas.attr("data-theme-reveal", mode.as_str());
    canvas.attr("data-theme-origin", &format!("{} {}", origin.x, origin.y));

    let mut handles: Vec<Box<dyn Any>> = Vec::new();
    let sub = store::subscribe({
        let state = state.clone();
        let doc = doc.clone();
        move || {
            if is_quiet(&doc, quiet) {
                finish_reveal(&state);
            }
        }
    });
    handles.push(Box::new(sub));

    {
        let state = state.clone();
        let doc = doc.clone();
        handles.push(Box::new(dom::on_reduced_shared(move || {
            if is_quiet(&doc, quiet) {
                finish_reveal(&state);
            }
        })));
    }
    {
        let state = state.clone();
        let doc_check = doc.clone();
        handles.push(Box::new(dom::on_visibility_change(move || {
            if is_quiet(&doc_check, quiet) {
                finish_reveal(&state);
            }
        })));
    }
    {
        let state = state.clone();
        handles.push(Box::new(dom::capture(
            &doc,
            "scroll",
            move |_: web_sys::Event| finish_reveal(&state),
        )));
    }
    if let Some(window) = dom::window() {
        let state = state.clone();
        handles.push(Box::new(dom::listen(
            &window,
            "resize",
            move |_: web_sys::Event| finish_reveal(&state),
        )));
    }

    let update_cb = Closure::<dyn FnMut()>::new({
        let state = state.clone();
        let scope = scope.clone();
        move || {
            if !state.borrow().done {
                scope.attr("data-mode", mode.as_str());
            }
        }
    });
    let view = svt_fn.call1(&doc, update_cb.as_ref().unchecked_ref());

    let Ok(view) = view else {
        handles.push(Box::new(update_cb));
        state.borrow_mut().handles = handles;
        finish_reveal(&state);
        return;
    };

    // Keep ViewTransition callbacks alive until `finished` settles, even if `finish_reveal` runs
    // early (scroll/resize/quiet), so Chromium never invokes a dropped wasm-bindgen Closure.
    let vt_callbacks: Rc<RefCell<Vec<Box<dyn Any>>>> = Rc::new(RefCell::new(Vec::new()));
    vt_callbacks.borrow_mut().push(Box::new(update_cb));

    if let Ok(ready) = js_sys::Reflect::get(&view, &JsValue::from_str("ready"))
        && let Ok(promise) = ready.dyn_into::<js_sys::Promise>()
    {
        let on_ready = Closure::<dyn FnMut(JsValue)>::new({
            let state = state.clone();
            let doc = doc.clone();
            move |_: JsValue| {
                let active = {
                    let mut s = state.borrow_mut();
                    if s.done {
                        return;
                    }
                    s.ready = true;
                    true
                };
                if active {
                    if is_quiet(&doc, quiet) {
                        finish_reveal(&state);
                    } else {
                        run_reveal(&state);
                    }
                }
            }
        });
        let on_err = Closure::<dyn FnMut(JsValue)>::new({
            let state = state.clone();
            move |_: JsValue| finish_reveal(&state)
        });
        let _ = promise.then2(&on_ready, &on_err);
        let mut cbs = vt_callbacks.borrow_mut();
        cbs.push(Box::new(on_ready));
        cbs.push(Box::new(on_err));
    }

    if let Ok(finished) = js_sys::Reflect::get(&view, &JsValue::from_str("finished"))
        && let Ok(promise) = finished.dyn_into::<js_sys::Promise>()
    {
        let settle = {
            let state = state.clone();
            let vt_callbacks = vt_callbacks.clone();
            move || {
                finish_reveal(&state);
                let callbacks = std::mem::take(&mut *vt_callbacks.borrow_mut());
                retire_handles(callbacks);
            }
        };
        let on_done = Closure::<dyn FnMut(JsValue)>::new({
            let settle = settle.clone();
            move |_: JsValue| settle()
        });
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |_: JsValue| settle());
        let _ = promise.then2(&on_done, &on_err);
        let mut cbs = vt_callbacks.borrow_mut();
        cbs.push(Box::new(on_done));
        cbs.push(Box::new(on_err));
    } else {
        let callbacks = std::mem::take(&mut *vt_callbacks.borrow_mut());
        handles.extend(callbacks);
    }

    let mut s = state.borrow_mut();
    s.view = Some(view);
    s.handles = handles;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn outline(path: &str) -> Vec<(f64, f64)> {
        let numbers: Vec<f64> = path
            .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<f64>().unwrap())
            .collect();
        let mut points = Vec::new();
        let mut start = (numbers[0], numbers[1]);
        let mut i = 2;
        while i < numbers.len() {
            let a = (numbers[i], numbers[i + 1]);
            let b = (numbers[i + 2], numbers[i + 3]);
            let end = (numbers[i + 4], numbers[i + 5]);
            for step in 0..24 {
                let t = step as f64 / 24.0;
                let u = 1.0 - t;
                points.push((
                    u.powi(3) * start.0
                        + 3.0 * u * u * t * a.0
                        + 3.0 * u * t * t * b.0
                        + t.powi(3) * end.0,
                    u.powi(3) * start.1
                        + 3.0 * u * u * t * a.1
                        + 3.0 * u * t * t * b.1
                        + t.powi(3) * end.1,
                ));
            }
            start = end;
            i += 6;
        }
        points
    }

    fn contains(points: &[(f64, f64)], x: f64, y: f64) -> bool {
        let mut inside = false;
        let mut j = points.len() - 1;
        for i in 0..points.len() {
            let (a, b) = points[i];
            let (c, d) = points[j];
            if (b > y) != (d > y) && x < (c - a) * (y - b) / (d - b) + a {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    /// Upstream `tests/refinement-theme-scroll.test.ts` test 1.
    #[test]
    fn organic_reveal_starts_at_origin_and_covers_every_viewport_corner() {
        for (width, height) in [(390.0, 844.0), (1440.0, 980.0)] {
            for origin in [
                ThemeRevealOrigin { x: 12.0, y: 12.0 },
                ThemeRevealOrigin {
                    x: width - 12.0,
                    y: height - 12.0,
                },
                ThemeRevealOrigin {
                    x: width / 2.0,
                    y: height / 2.0,
                },
                ThemeRevealOrigin {
                    x: width - 20.0,
                    y: height / 2.0,
                },
            ] {
                for phase in [0.0, 1.0, 3.0, 5.0] {
                    let start = outline(&theme_reveal_path(0.0, origin, width, height, phase));
                    assert!(
                        start.iter().all(
                            |(x, y)| (x - origin.x).abs() < 1e-7 && (y - origin.y).abs() < 1e-7
                        )
                    );
                    let full = outline(&theme_reveal_path(1.0, origin, width, height, phase));
                    for (x, y) in [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)] {
                        assert!(
                            contains(&full, x, y),
                            "{width}x{height}: {x},{y} must be covered"
                        );
                    }
                    let mid = theme_reveal_path(0.4, origin, width, height, phase);
                    assert_eq!(mid.matches('C').count(), 12);
                }
            }
        }
    }

    /// Upstream `tests/refinement-theme-scroll.test.ts` test 2.
    #[test]
    fn default_reveal_origins_visit_all_regions_without_repeating_previous() {
        let mut zones = HashSet::new();
        let mut previous = None;
        for i in 0..72 {
            let draw = ((i * 7) % 71) as f64 / 71.0;
            let choice = varied_theme_origin(390.0, 844.0, || draw, previous);
            assert_ne!(Some(choice.zone), previous);
            zones.insert(choice.zone);
            assert!(choice.origin.x >= 12.0 && choice.origin.x <= 378.0);
            assert!(choice.origin.y >= 12.0 && choice.origin.y <= 832.0);
            previous = Some(choice.zone);
        }
        assert_eq!(zones.len(), 9);
        assert_ne!(
            theme_reveal_path(
                0.5,
                ThemeRevealOrigin { x: 100.0, y: 100.0 },
                390.0,
                844.0,
                0.0
            ),
            theme_reveal_path(
                0.5,
                ThemeRevealOrigin { x: 100.0, y: 100.0 },
                390.0,
                844.0,
                2.0
            ),
        );
    }
}
