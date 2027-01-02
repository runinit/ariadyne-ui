//! Shared renderer for decorative pigment and contour fields.

use crate::motion::Mount;
use dioxus::prelude::*;

/// Accent selection from the inherited theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldTone {
    /// Pink, blue and yellow.
    #[default]
    Balanced,
    /// Pink, yellow and olive.
    Warm,
    /// Blue, olive and pink.
    Cool,
}

impl FieldTone {
    /// Value for `data-tone`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::Warm => "warm",
            Self::Cool => "cool",
        }
    }
}

/// Unknown tones use the balanced palette.
pub fn parse_field_tone(value: &str) -> FieldTone {
    match value {
        "warm" => FieldTone::Warm,
        "cool" => FieldTone::Cool,
        _ => FieldTone::Balanced,
    }
}

/// Artwork drawn by the field program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingShaderKind {
    /// Soft washes of color.
    Pigment,
    /// Topographic lines.
    Contour,
}

/// State of the canvas over the still artwork.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingShaderStatus {
    /// Waiting for the first visible frame.
    Pending,
    /// The program has drawn at least one frame.
    Webgl,
    /// The renderer could not initialize.
    Fallback,
    /// Waiting for context restoration.
    Lost,
}

impl LivingShaderStatus {
    /// Value for `data-renderer`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Webgl => "webgl",
            Self::Fallback => "fallback",
            Self::Lost => "lost",
        }
    }
}

/// Normalized field controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderMotion {
    /// Relative pace, from zero to three.
    pub speed: f64,
    /// Color and relief strength, from zero to two.
    pub intensity: f64,
}

/// Drawing buffer dimensions in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderSize {
    /// Pixel columns.
    pub width: u32,
    /// Pixel rows.
    pub height: u32,
}

fn finite(value: f64, min: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        1.0
    }
}

/// Preserve deliberate zeroes and replace missing or nonfinite controls with one.
pub fn normalize_shader_motion(speed: Option<f64>, intensity: Option<f64>) -> ShaderMotion {
    ShaderMotion {
        speed: finite(speed.unwrap_or(1.0), 0.0, 3.0),
        intensity: finite(intensity.unwrap_or(1.0), 0.0, 2.0),
    }
}

/// Scale both axes together to bound retina surfaces to two million pixels.
pub fn shader_resolution(css_width: f64, css_height: f64, device_ratio: f64) -> ShaderSize {
    if css_width <= 0.0 || css_height <= 0.0 {
        return ShaderSize {
            width: 1,
            height: 1,
        };
    }
    let width = finite(css_width, 1.0, 1e7);
    let height = finite(css_height, 1.0, 1e7);
    let scale = finite(device_ratio, 1.0, 2.0)
        .min(4096.0 / width)
        .min(4096.0 / height)
        .min((2_000_000.0 / (width * height)).sqrt());
    ShaderSize {
        width: (width * scale).floor().max(1.0) as u32,
        height: (height * scale).floor().max(1.0) as u32,
    }
}

/// Live controls for a mounted canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LivingShaderOptions {
    /// Relative animation pace.
    pub speed: f64,
    /// Color and relief strength.
    pub intensity: f64,
    /// Theme accents to sample.
    pub tone: FieldTone,
    /// Whether the host intersects the viewport.
    pub visible: bool,
    /// Whether playback and motion preferences allow time to advance.
    pub moving: bool,
}

/// Mount and markup values shared by both field components.
#[derive(Clone, Copy)]
pub struct LivingShaderBinding {
    /// Attach to the host containing `canvas[data-slot="field-canvas"]`.
    pub mount: Mount,
    /// Current renderer state.
    pub status: LivingShaderStatus,
    /// Palette for the fallback artwork.
    pub tone: FieldTone,
    /// Normalized strength for `--field-intensity`.
    pub intensity: f64,
    /// True only while the visible WebGL field is playing.
    pub moving: bool,
}

/// Owns the field until detached. Dropping this handle leaves the canvas reusable.
#[cfg(not(target_arch = "wasm32"))]
pub struct LivingShaderHandle;

#[cfg(not(target_arch = "wasm32"))]
impl LivingShaderHandle {
    /// Native rendering keeps the still artwork.
    pub fn update(&self, _options: LivingShaderOptions) {}
}

#[cfg(target_arch = "wasm32")]
pub use browser::{LivingShaderHandle, create_living_shader};

/// Bind a decorative field to visibility, playback and theme changes.
pub fn use_living_shader(
    kind: LivingShaderKind,
    speed: f64,
    intensity: f64,
    tone: FieldTone,
    paused: bool,
) -> LivingShaderBinding {
    let motion = normalize_shader_motion(Some(speed), Some(intensity));
    #[cfg(target_arch = "wasm32")]
    let (mount, status, moving) = browser::use_field(kind, motion, tone, paused);
    #[cfg(not(target_arch = "wasm32"))]
    let (mount, status, moving) = {
        let _ = (kind, paused);
        (
            use_callback(|_: MountedEvent| {}),
            LivingShaderStatus::Pending,
            false,
        )
    };
    LivingShaderBinding {
        mount,
        status,
        moving,
        tone,
        intensity: motion.intensity,
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_channel(token: &str, scale: f32) -> Option<f32> {
    let (v, denom) = match token.strip_suffix('%') {
        Some(pct) => (pct.trim().parse::<f32>().ok()?, 100.0),
        None => (token.parse::<f32>().ok()?, scale),
    };
    v.is_finite().then_some((v / denom).clamp(0.0, 1.0))
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_rgb_body(body: &str, scale: f32, allow_comma_alpha: bool) -> Option<[f32; 3]> {
    let (rgb_part, has_slash) = match body.split_once('/') {
        Some((rgb, alpha)) => {
            let _ = parse_channel(alpha.trim(), 1.0)?;
            (rgb.trim(), true)
        }
        None => (body.trim(), false),
    };
    let mut parts = rgb_part
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|s| !s.is_empty());
    let r = parse_channel(parts.next()?, scale)?;
    let g = parse_channel(parts.next()?, scale)?;
    let b = parse_channel(parts.next()?, scale)?;
    match parts.next() {
        None => Some([r, g, b]),
        Some(alpha) if allow_comma_alpha && !has_slash => {
            let _ = parse_channel(alpha, 1.0)?;
            parts.next().is_none().then_some([r, g, b])
        }
        Some(_) => None,
    }
}

/// Parses hex, `rgb()`/`rgba()`, and `color(srgb ...)` strings without GPU readback.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn parse_css_color_rgb(raw: &str) -> Option<[f32; 3]> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let b = hex.as_bytes();
        return match b.len() {
            3 | 4 => Some([
                f32::from(hex_digit(b[0])? * 17) / 255.0,
                f32::from(hex_digit(b[1])? * 17) / 255.0,
                f32::from(hex_digit(b[2])? * 17) / 255.0,
            ]),
            6 | 8 => Some([
                f32::from(hex_digit(b[0])? * 16 + hex_digit(b[1])?) / 255.0,
                f32::from(hex_digit(b[2])? * 16 + hex_digit(b[3])?) / 255.0,
                f32::from(hex_digit(b[4])? * 16 + hex_digit(b[5])?) / 255.0,
            ]),
            _ => None,
        };
    }
    let lower = s.to_ascii_lowercase();
    if let Some(inner) = lower
        .strip_prefix("rgb(")
        .or_else(|| lower.strip_prefix("rgba("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_rgb_body(inner, 255.0, true);
    }
    if let Some(inner) = lower
        .strip_prefix("color(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let after_space = inner.trim_start().strip_prefix("srgb")?;
        if !after_space.starts_with(char::is_whitespace) {
            return None;
        }
        return parse_rgb_body(after_space, 1.0, false);
    }
    None
}

/// WebGL resources shared by fields and scenes.
#[cfg(target_arch = "wasm32")]
pub(crate) mod gl {
    use crate::motion::browser::{dom, priority};
    use std::{
        cell::{Cell, OnceCell, RefCell},
        collections::HashMap,
        rc::Rc,
    };
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use web_sys::{
        CanvasRenderingContext2d, HtmlCanvasElement, WebGl2RenderingContext as Gl,
        WebGlContextAttributes, WebGlPowerPreference, WebGlProgram, WebGlShader, WebglLoseContext,
    };

    /// Per-canvas scheduling and animation clock, shared by the two field renderers.
    #[derive(Default)]
    pub(crate) struct FieldFrames {
        pending: Cell<Option<i32>>,
        callback: OnceCell<Closure<dyn FnMut(f64)>>,
        previous: Cell<f64>,
        elapsed: Cell<f64>,
        disposed: Cell<bool>,
        unavailable: Cell<bool>,
    }

    impl FieldFrames {
        fn can_draw(&self, visible: bool) -> bool {
            !self.disposed.get()
                && !self.unavailable.get()
                && visible
                && !priority::decorative_yielded()
                && !dom::hidden()
        }

        pub fn request<T: 'static>(&self, field: &Rc<T>, visible: bool, draw: fn(&Rc<T>, f64)) {
            if self.pending.get().is_some() || !self.can_draw(visible) {
                return;
            }
            let callback = self.callback.get_or_init(|| {
                let weak = Rc::downgrade(field);
                Closure::new(move |time: f64| {
                    if let Some(field) = weak.upgrade() {
                        draw(&field, time);
                    }
                })
            });
            self.pending.set(dom::window().and_then(|window| {
                window
                    .request_animation_frame(callback.as_ref().unchecked_ref())
                    .ok()
            }));
        }

        // Visibility and foreground priority can change after a request was queued.
        pub fn begin(&self, visible: bool) -> bool {
            self.pending.set(None);
            let ready = self.can_draw(visible);
            if !ready {
                self.reset_clock();
            }
            ready
        }

        pub fn advance(&self, time: f64, moving: bool, speed: f64) -> f32 {
            let previous = self.previous.replace(time);
            if moving && previous != 0.0 {
                let delta = ((time - previous) / 1000.0).clamp(0.0, 0.05);
                self.elapsed.set(self.elapsed.get() + delta * speed);
            }
            self.elapsed.get() as f32
        }

        pub fn reset_clock(&self) {
            self.previous.set(0.0);
        }

        pub fn cancel(&self) {
            if let Some(id) = self.pending.take()
                && let Some(window) = dom::window()
            {
                let _ = window.cancel_animation_frame(id);
            }
            self.reset_clock();
        }

        // Both failed initialization and context loss wait for a restored context.
        pub fn suspend(&self) {
            self.unavailable.set(true);
            self.cancel();
        }

        pub fn restore(&self) {
            self.unavailable.set(false);
        }

        pub fn dispose(&self) {
            self.disposed.set(true);
            self.cancel();
        }
    }

    /// Acquire a usable low-power WebGL2 context.
    pub fn create_context(
        canvas: &HtmlCanvasElement,
        alpha: bool,
        antialias: bool,
        depth: bool,
    ) -> Option<Gl> {
        let attrs = WebGlContextAttributes::new();
        attrs.set_alpha(alpha);
        attrs.set_antialias(antialias);
        attrs.set_depth(depth);
        attrs.set_stencil(false);
        attrs.set_power_preference(WebGlPowerPreference::LowPower);
        let gl = canvas
            .get_context_with_context_options("webgl2", &attrs)
            .ok()??
            .dyn_into::<Gl>()
            .ok()?;
        (!gl.is_context_lost()).then_some(gl)
    }

    fn compile(gl: &Gl, kind: u32, source: &str) -> Result<WebGlShader, String> {
        let shader = gl.create_shader(kind).ok_or("Shader allocation failed")?;
        gl.shader_source(&shader, source);
        gl.compile_shader(&shader);
        if gl
            .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
            .as_bool()
            == Some(true)
        {
            return Ok(shader);
        }
        let log = gl.get_shader_info_log(&shader);
        gl.delete_shader(Some(&shader));
        Err(log.unwrap_or_else(|| "Shader compilation failed".into()))
    }

    /// Link a program, transferring ownership of the program and both shaders on success.
    pub fn compile_program(
        gl: &Gl,
        vert: &str,
        frag: &str,
    ) -> Result<(WebGlProgram, WebGlShader, WebGlShader), String> {
        let vertex = compile(gl, Gl::VERTEX_SHADER, vert)?;
        let fragment = compile(gl, Gl::FRAGMENT_SHADER, frag)
            .inspect_err(|_| gl.delete_shader(Some(&vertex)))?;
        let result = if let Some(program) = gl.create_program() {
            gl.attach_shader(&program, &vertex);
            gl.attach_shader(&program, &fragment);
            gl.link_program(&program);
            if gl
                .get_program_parameter(&program, Gl::LINK_STATUS)
                .as_bool()
                == Some(true)
            {
                return Ok((program, vertex, fragment));
            }
            let log = gl.get_program_info_log(&program);
            gl.delete_program(Some(&program));
            log.unwrap_or_else(|| "Program link failed".into())
        } else {
            "Program allocation failed".into()
        };
        gl.delete_shader(Some(&vertex));
        gl.delete_shader(Some(&fragment));
        Err(result)
    }

    /// Retire a dedicated scene context when its canvas will never be reused.
    pub fn lose_context(gl: &Gl) {
        if let Ok(Some(extension)) = gl.get_extension("WEBGL_lose_context") {
            // This named extension has no JS constructor for an instanceof check.
            extension
                .unchecked_into::<WebglLoseContext>()
                .lose_context();
        }
    }

    /// Retire a WebGL2 context and shrink its backing store once its canvas is detached.
    ///
    /// Dioxus drops component hooks during diffing before DOM removal mutations flush, so a
    /// canvas may still report `is_connected() == true` inside `Drop`. If already detached,
    /// retire synchronously; otherwise recheck on a microtask after mutations flush so
    /// same-canvas re-initialisation keeps its context alive while unmounted canvases free GPU
    /// memory.
    pub fn retire_if_detached(gl: Gl, canvas: HtmlCanvasElement) {
        let retire = |gl: &Gl, canvas: &HtmlCanvasElement| {
            if !canvas.is_connected() {
                if !gl.is_context_lost() {
                    lose_context(gl);
                }
                canvas.set_width(1);
                canvas.set_height(1);
            }
        };
        if !canvas.is_connected() {
            retire(&gl, &canvas);
            return;
        }
        if let Some(window) = dom::window() {
            let callback = wasm_bindgen::closure::Closure::once_into_js(move || {
                retire(&gl, &canvas);
            });
            window.queue_microtask(callback.unchecked_ref());
        }
    }

    /// Acquire a 2D canvas context configured for frequent CPU readback.
    pub fn context_2d_readback(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
        let attrs = js_sys::Object::new();
        js_sys::Reflect::set(&attrs, &"willReadFrequently".into(), &JsValue::TRUE).ok()?;
        canvas
            .get_context_with_context_options("2d", &attrs)
            .ok()??
            .dyn_into()
            .ok()
    }

    const COLOR_CACHE_LIMIT: usize = 256;

    struct SharedColorProbe {
        _canvas: HtmlCanvasElement,
        context: CanvasRenderingContext2d,
        cache: HashMap<String, [f32; 3]>,
    }

    impl SharedColorProbe {
        fn new() -> Option<Self> {
            let canvas = dom::document()?
                .create_element("canvas")
                .ok()?
                .dyn_into::<HtmlCanvasElement>()
                .ok()?;
            canvas.set_width(1);
            canvas.set_height(1);
            let context = context_2d_readback(&canvas)?;
            Some(Self {
                _canvas: canvas,
                context,
                cache: HashMap::new(),
            })
        }

        fn resolve_rgb(&mut self, value: &str, fallback: &str) -> [f32; 3] {
            let mut key = String::with_capacity(value.len() + fallback.len() + 1);
            key.push_str(value);
            key.push('\0');
            key.push_str(fallback);
            if let Some(&cached) = self.cache.get(&key) {
                return cached;
            }
            let ctx = &self.context;
            ctx.set_fill_style_str(fallback);
            if !value.is_empty() {
                ctx.set_fill_style_str(value);
            }
            let rgb = ctx
                .fill_style()
                .as_string()
                .and_then(|normalized| super::parse_css_color_rgb(&normalized))
                .unwrap_or_else(|| {
                    ctx.clear_rect(0.0, 0.0, 1.0, 1.0);
                    ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
                    let Ok(image) = ctx.get_image_data(0.0, 0.0, 1.0, 1.0) else {
                        return [0.8; 3];
                    };
                    let pixel = image.data();
                    std::array::from_fn(|i| f32::from(pixel.0[i]) / 255.0)
                });
            if self.cache.len() >= COLOR_CACHE_LIMIT {
                self.cache.clear();
            }
            self.cache.insert(key, rgb);
            rgb
        }
    }

    thread_local! {
        static COLOR_PROBE: RefCell<Option<SharedColorProbe>> = const { RefCell::new(None) };
    }

    /// Lightweight handle to the shared thread-local CSS color probe and bounded cache.
    pub struct ColorProbe;

    impl ColorProbe {
        /// Ensure the shared readback surface is available.
        pub fn new() -> Option<Self> {
            COLOR_PROBE.with(|slot| {
                let mut guard = slot.borrow_mut();
                if guard.is_none() {
                    *guard = SharedColorProbe::new();
                }
                guard.is_some().then_some(Self)
            })
        }

        /// Resolve a CSS color, retaining the fallback fill when the value is invalid.
        pub fn resolve_rgb(&self, value: &str, fallback: &str) -> [f32; 3] {
            if !value.is_empty()
                && let Some(rgb) = super::parse_css_color_rgb(value)
            {
                return rgb;
            }
            COLOR_PROBE.with(|slot| {
                let mut guard = slot.borrow_mut();
                guard
                    .as_mut()
                    .map_or([0.8; 3], |probe| probe.resolve_rgb(value, fallback))
            })
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use crate::motion::{
        browser::{
            dom::{self, ElementExt},
            priority,
        },
        use_behaviour, use_motion_visibility,
    };
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };
    use wasm_bindgen::JsCast;
    use web_sys::{
        Event, HtmlCanvasElement, HtmlElement, WebGl2RenderingContext as Gl, WebGlBuffer,
        WebGlProgram, WebGlShader, WebGlUniformLocation,
    };

    // Cojeev's analytic pigment densities and topographic bands.
    const VERTEX: &str = r"
attribute vec2 aPosition;
void main() { gl_Position = vec4(aPosition, 0.0, 1.0); }
";

    const FRAGMENT: &str = r"
precision mediump float;
uniform vec2 uSize;
uniform float uTime;
uniform float uIntensity;
uniform float uKind;
uniform vec3 uPaper;
uniform vec3 uA;
uniform vec3 uB;
uniform vec3 uC;

float mound(vec2 p, vec2 center, vec2 stretch) {
  vec2 d = (p - center) * stretch;
  return exp(-dot(d, d));
}

void main() {
  vec2 uv = gl_FragCoord.xy / uSize;
  float aspect = uSize.x / max(uSize.y, 1.0);
  vec2 p = vec2((uv.x - 0.5) * min(aspect, 2.5), uv.y - 0.5);
  float t = uTime * 0.16;
  vec2 drift = vec2(sin(t * 0.71), cos(t * 0.53)) * 0.12;
  vec2 folded = p + vec2(sin(p.y * 5.7 + t), cos(p.x * 4.1 - t * 0.8)) * 0.09;
  float a = mound(folded, vec2(-0.43, 0.16) + drift, vec2(1.8, 2.8));
  float b = mound(folded, vec2(0.40, -0.23) - drift * 0.8, vec2(2.1, 2.3));
  float c = mound(folded, vec2(0.05, 0.38) + drift.yx * 0.6, vec2(2.9, 1.9));
  vec3 color = uPaper;
  if (uKind < 0.5) {
    float wash = sin(folded.x * 10.0 + folded.y * 7.0 + t * 0.7) * 0.08;
    color = mix(color, uA, smoothstep(0.07, 0.94, a + wash) * 0.70);
    color = mix(color, uB, smoothstep(0.05, 0.90, b - wash) * 0.65);
    color = mix(color, uC, smoothstep(0.08, 0.94, c) * 0.40);
    float edge = exp(-abs(a - 0.42) * 35.0) * 0.035;
    color = mix(color, uA, edge);
  } else {
    float height = a * 1.25 + b * 0.92 + c * 0.55;
    height += sin(folded.x * 4.5 - folded.y * 3.0 + t * 0.3) * 0.13;
    float phase = height * 13.0;
    float distanceToLine = abs(fract(phase) - 0.5);
    float line = 1.0 - smoothstep(0.018, 0.07, distanceToLine);
    float broadLine = 1.0 - smoothstep(0.10, 0.18, distanceToLine);
    vec3 terrain = mix(uA, uB, smoothstep(0.2, 1.5, height));
    color = mix(uPaper, terrain, 0.10 + height * 0.07);
    color = mix(color, terrain, broadLine * 0.16 + line * 0.38);
    color = mix(color, uC, line * smoothstep(0.8, 1.8, height) * 0.24);
  }
  float fiber = sin(gl_FragCoord.x * 1.37 + gl_FragCoord.y * 2.17) * 0.003;
  color = mix(uPaper, color, min(uIntensity, 1.0));
  color = mix(color, color * 0.94, max(uIntensity - 1.0, 0.0));
  gl_FragColor = vec4(clamp(color + fiber * min(uIntensity, 1.0), 0.0, 1.0), 1.0);
}
";

    type Location = Option<WebGlUniformLocation>;

    struct Program {
        canvas: HtmlCanvasElement,
        gl: Gl,
        program: WebGlProgram,
        vertex: WebGlShader,
        fragment: WebGlShader,
        buffer: WebGlBuffer,
        size: Location,
        time: Location,
        intensity: Location,
        kind: Location,
        colors: [Location; 4],
    }

    impl Program {
        fn new(canvas: &HtmlCanvasElement) -> Option<Self> {
            let gl = gl::create_context(canvas, false, false, false)?;
            let (program, vertex, fragment) = gl::compile_program(&gl, VERTEX, FRAGMENT).ok()?;
            let Some(buffer) = gl.create_buffer() else {
                gl.delete_program(Some(&program));
                gl.delete_shader(Some(&vertex));
                gl.delete_shader(Some(&fragment));
                return None;
            };
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
            let triangle = [-1.0_f32, -1.0, 3.0, -1.0, -1.0, 3.0];
            let data = js_sys::Float32Array::from(&triangle[..]);
            gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &data, Gl::STATIC_DRAW);
            gl.use_program(Some(&program));
            let position = u32::try_from(gl.get_attrib_location(&program, "aPosition")).ok()?;
            gl.enable_vertex_attrib_array(position);
            gl.vertex_attrib_pointer_with_i32(position, 2, Gl::FLOAT, false, 0, 0);
            let uniform = |name: &str| gl.get_uniform_location(&program, name);
            Some(Self {
                canvas: canvas.clone(),
                size: uniform("uSize"),
                time: uniform("uTime"),
                intensity: uniform("uIntensity"),
                kind: uniform("uKind"),
                colors: ["uPaper", "uA", "uB", "uC"].map(uniform),
                gl,
                program,
                vertex,
                fragment,
                buffer,
            })
        }

        fn repaint(&self, host: &HtmlElement, probe: Option<&gl::ColorProbe>, tone: FieldTone) {
            let [a, b, c] = match tone {
                FieldTone::Warm => ["--v-pink", "--v-yellow", "--v-olive"],
                FieldTone::Cool => ["--v-blue", "--v-olive", "--v-pink"],
                FieldTone::Balanced => ["--v-pink", "--v-blue", "--v-yellow"],
            };
            let defaults = ["#fbf4e6", "#f5b8db", "#b6caeb", "#f5d867"];
            for ((location, token), fallback) in
                self.colors.iter().zip(["--v-paper", a, b, c]).zip(defaults)
            {
                let [r, g, b] = probe.map_or([0.8; 3], |p| {
                    p.resolve_rgb(host.computed(token).trim(), fallback)
                });
                self.gl.uniform3f(location.as_ref(), r, g, b);
            }
        }
    }

    impl Drop for Program {
        fn drop(&mut self) {
            if !self.gl.is_context_lost() {
                self.gl.use_program(None);
                self.gl.delete_buffer(Some(&self.buffer));
                self.gl.delete_program(Some(&self.program));
                self.gl.delete_shader(Some(&self.vertex));
                self.gl.delete_shader(Some(&self.fragment));
            }
            gl::retire_if_detached(self.gl.clone(), self.canvas.clone());
        }
    }

    struct Field {
        canvas: HtmlCanvasElement,
        host: HtmlElement,
        kind: LivingShaderKind,
        on_status: Box<dyn Fn(LivingShaderStatus)>,
        options: Cell<LivingShaderOptions>,
        probe: Option<gl::ColorProbe>,
        program: RefCell<Option<Program>>,
        theme_dirty: Cell<bool>,
        size_dirty: Cell<bool>,
        frames: gl::FieldFrames,
    }

    impl Field {
        fn request(self: &Rc<Self>) {
            self.frames
                .request(self, self.options.get().visible, Self::draw);
        }

        fn resize(self: &Rc<Self>) {
            self.size_dirty.set(true);
            self.request();
        }

        fn appearance(self: &Rc<Self>) {
            self.theme_dirty.set(true);
            self.request();
        }

        fn draw(self: &Rc<Self>, time: f64) {
            if !self.frames.begin(self.options.get().visible) {
                return;
            }
            let mut slot = self.program.borrow_mut();
            let first = slot.is_none();
            if first {
                *slot = Program::new(&self.canvas);
                self.size_dirty.set(true);
                self.theme_dirty.set(true);
            }
            let Some(program) = slot.as_ref() else {
                drop(slot);
                self.frames.suspend();
                (self.on_status)(LivingShaderStatus::Fallback);
                return;
            };
            let gl = &program.gl;
            let options = self.options.get();
            if self.size_dirty.take() {
                let ShaderSize { width, height } = shader_resolution(
                    f64::from(self.host.client_width()),
                    f64::from(self.host.client_height()),
                    dom::window().map_or(1.0, |w| w.device_pixel_ratio()),
                );
                if self.canvas.width() != width || self.canvas.height() != height {
                    self.canvas.set_width(width);
                    self.canvas.set_height(height);
                }
                gl.viewport(0, 0, width as i32, height as i32);
                gl.uniform2f(program.size.as_ref(), width as f32, height as f32);
            }
            if self.theme_dirty.take() {
                program.repaint(&self.host, self.probe.as_ref(), options.tone);
            }
            let elapsed = self.frames.advance(time, options.moving, options.speed);
            gl.uniform1f(program.time.as_ref(), elapsed);
            gl.uniform1f(program.intensity.as_ref(), options.intensity as f32);
            gl.uniform1f(
                program.kind.as_ref(),
                match self.kind {
                    LivingShaderKind::Pigment => 0.0,
                    LivingShaderKind::Contour => 1.0,
                },
            );
            gl.draw_arrays(Gl::TRIANGLES, 0, 3);
            drop(slot);
            if first {
                (self.on_status)(LivingShaderStatus::Webgl);
            }
            if options.moving && options.speed > 0.0 && options.intensity > 0.0 {
                self.request();
            } else {
                self.frames.reset_clock();
            }
        }
    }

    /// Owns the observers, event listeners, frame callback and GPU resources for one field.
    pub struct LivingShaderHandle {
        _resume: priority::DecorativeResumeGuard,
        field: Rc<Field>,
        _listeners: Vec<dom::Listener>,
        _resizes: Option<dom::Resizes>,
        _theme: dom::ThemeObserver,
    }

    impl LivingShaderHandle {
        /// Update the existing artwork without resetting the animation clock.
        pub fn update(&self, mut options: LivingShaderOptions) {
            let field = &self.field;
            let motion = normalize_shader_motion(Some(options.speed), Some(options.intensity));
            options.speed = motion.speed;
            options.intensity = motion.intensity;
            let old = field.options.replace(options);
            if old.tone != options.tone {
                field.theme_dirty.set(true);
            }
            if !options.visible || !options.moving {
                field.frames.cancel();
            }
            if old != options || field.theme_dirty.get() || field.size_dirty.get() {
                field.request();
            }
        }
    }

    impl Drop for LivingShaderHandle {
        fn drop(&mut self) {
            // `Program::drop` retires the WebGL2 context only once the canvas is detached.
            self.field.frames.dispose();
            self.field.program.take();
        }
    }

    /// Attach a field. The first visible update requests lazy GPU initialization.
    pub fn create_living_shader(
        canvas: HtmlCanvasElement,
        host: HtmlElement,
        kind: LivingShaderKind,
        on_status: impl Fn(LivingShaderStatus) + 'static,
    ) -> LivingShaderHandle {
        let field = Rc::new(Field {
            canvas,
            host,
            kind,
            on_status: Box::new(on_status),
            options: Cell::new(LivingShaderOptions {
                speed: 1.0,
                intensity: 1.0,
                tone: FieldTone::Balanced,
                visible: false,
                moving: false,
            }),
            probe: gl::ColorProbe::new(),
            program: RefCell::default(),
            theme_dirty: Cell::new(true),
            size_dirty: Cell::new(true),
            frames: gl::FieldFrames::default(),
        });
        let lost = field.clone();
        let restored = field.clone();
        let mut listeners = vec![
            dom::listen_active(&field.canvas, "webglcontextlost", move |event: Event| {
                event.prevent_default();
                lost.frames.suspend();
                lost.program.take();
                (lost.on_status)(LivingShaderStatus::Lost);
            }),
            dom::listen(&field.canvas, "webglcontextrestored", move |_: Event| {
                restored.frames.restore();
                restored.theme_dirty.set(true);
                restored.resize();
            }),
        ];
        if let Some(document) = dom::document() {
            let field = field.clone();
            listeners.push(dom::listen(
                &document,
                "visibilitychange",
                move |_: Event| {
                    field.frames.cancel();
                    field.request();
                },
            ));
        }
        if let Some(window) = dom::window() {
            let size = field.clone();
            listeners.push(dom::listen(&window, "resize", move |_: Event| {
                size.resize()
            }));
        }
        let size = field.clone();
        let resizes = dom::Resizes::new(move |_| size.resize());
        if let Some(observer) = &resizes {
            observer.observe(&field.host);
        }
        let theme_field = field.clone();
        let theme = dom::ThemeObserver::new(&field.host, move || theme_field.appearance());
        let resume_field = field.clone();
        let resume = priority::on_decorative_resume(move || {
            resume_field.frames.reset_clock();
            resume_field.request();
        });
        LivingShaderHandle {
            _resume: resume,
            field,
            _listeners: listeners,
            _resizes: resizes,
            _theme: theme,
        }
    }

    pub(super) fn use_field(
        kind: LivingShaderKind,
        motion: ShaderMotion,
        tone: FieldTone,
        paused: bool,
    ) -> (Mount, LivingShaderStatus, bool) {
        let (visibility, stage) = use_motion_visibility();
        let stage = stage();
        let moving = stage.enabled && !paused && motion.speed > 0.0 && motion.intensity > 0.0;
        let options = LivingShaderOptions {
            speed: motion.speed,
            intensity: motion.intensity,
            tone,
            visible: stage.in_view,
            moving,
        };
        let mut status = use_signal(|| LivingShaderStatus::Pending);
        let report = use_callback(move |next| {
            if status.try_read().is_ok_and(|current| *current != next)
                && let Ok(mut current) = status.try_write()
            {
                *current = next;
            }
        });
        let mut host = use_signal(|| None::<HtmlElement>);
        let mounted = use_behaviour(move |element| {
            if let Ok(mut current) = host.try_write() {
                *current = Some(element);
            }
        });
        let mount = use_callback(move |event: MountedEvent| {
            visibility.call(event.clone());
            mounted.call(event);
        });
        let mut owner = use_hook(|| {
            CopyValue::new(None::<(HtmlElement, LivingShaderKind, LivingShaderHandle)>)
        });
        use_effect(use_reactive((&kind, &options), move |(kind, options)| {
            let Some(element) = host() else { return };
            let Ok(mut current) = owner.try_write() else {
                return;
            };
            if let Some((root, artwork, handle)) = current.as_ref()
                && root == &element
                && *artwork == kind
            {
                handle.update(options);
                return;
            }
            *current = None;
            let Some(canvas) = element
                .query_selector("canvas[data-slot='field-canvas']")
                .ok()
                .flatten()
                .and_then(|el| el.dyn_into().ok())
            else {
                report.call(LivingShaderStatus::Fallback);
                return;
            };
            report.call(LivingShaderStatus::Pending);
            let handle =
                create_living_shader(canvas, element.clone(), kind, move |next| report.call(next));
            handle.update(options);
            *current = Some((element, kind, handle));
        }));
        let status = status();
        (
            mount,
            status,
            status == LivingShaderStatus::Webgl && moving && stage.in_view,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_preserves_stillness_and_bounds_uniforms() {
        for (speed, intensity, expected_speed, expected_intensity) in [
            (0.0, 0.0, 0.0, 0.0),
            (-3.0, 99.0, 0.0, 2.0),
            (f64::NAN, f64::INFINITY, 1.0, 1.0),
            (99.0, -4.0, 3.0, 0.0),
        ] {
            assert_eq!(
                normalize_shader_motion(Some(speed), Some(intensity)),
                ShaderMotion {
                    speed: expected_speed,
                    intensity: expected_intensity,
                }
            );
        }
        assert_eq!(
            normalize_shader_motion(None, None),
            ShaderMotion {
                speed: 1.0,
                intensity: 1.0
            }
        );
    }

    #[test]
    fn allocation_bounds_retina_surfaces_and_preserves_aspect() {
        assert_eq!(
            shader_resolution(300.0, 150.0, 4.0),
            ShaderSize {
                width: 600,
                height: 300
            }
        );
        assert_eq!(
            shader_resolution(0.0, 0.0, 2.0),
            ShaderSize {
                width: 1,
                height: 1
            }
        );
        for (w, h, ratio) in [
            (10000.0, 8000.0, 4.0),
            (f64::INFINITY, f64::NAN, f64::INFINITY),
            (1e20, 1e20, 2.0),
            (1e7, 1.0, 2.0),
        ] {
            let ShaderSize { width, height } = shader_resolution(w, h, ratio);
            assert!((1..=4096).contains(&width));
            assert!((1..=4096).contains(&height));
            assert!(width * height <= 2_000_000);
        }
        let wide = shader_resolution(10000.0, 8000.0, 4.0);
        assert!((f64::from(wide.width) / f64::from(wide.height) - 1.25).abs() < 0.003);
    }

    #[test]
    fn markup_uses_known_tones_and_renderer_names() {
        for name in ["warm", "cool", "balanced"] {
            assert_eq!(parse_field_tone(name).as_str(), name);
        }
        assert_eq!(parse_field_tone("Warm"), FieldTone::Balanced);
        assert_eq!(parse_field_tone(""), FieldTone::Balanced);
        assert_eq!(LivingShaderStatus::Pending.as_str(), "pending");
        assert_eq!(LivingShaderStatus::Webgl.as_str(), "webgl");
        assert_eq!(LivingShaderStatus::Fallback.as_str(), "fallback");
        assert_eq!(LivingShaderStatus::Lost.as_str(), "lost");
    }

    #[test]
    fn color_probe_parses_css_formats_and_rejects_exotic() {
        let approx = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
        assert_eq!(
            parse_css_color_rgb("#f0a"),
            Some([1.0, 0.0, f32::from(0xaa_u8) / 255.0])
        );
        assert_eq!(
            parse_css_color_rgb("#f0a8"),
            Some([1.0, 0.0, f32::from(0xaa_u8) / 255.0])
        );
        assert_eq!(
            parse_css_color_rgb("#00ff80"),
            Some([0.0, 1.0, 128.0 / 255.0])
        );
        assert_eq!(
            parse_css_color_rgb("#00ff80cc"),
            Some([0.0, 1.0, 128.0 / 255.0])
        );
        assert_eq!(
            parse_css_color_rgb("rgb(255, 0, 128)"),
            Some([1.0, 0.0, 128.0 / 255.0])
        );
        assert_eq!(
            parse_css_color_rgb("rgba(255, 0, 128, 0.5)"),
            Some([1.0, 0.0, 128.0 / 255.0])
        );
        assert_eq!(
            parse_css_color_rgb("rgb(100% 0% 50% / 50%)"),
            Some([1.0, 0.0, 0.5])
        );
        assert!(
            parse_css_color_rgb("color(srgb 0.2 0.4 0.6 / 0.8)")
                .is_some_and(|rgb| approx(rgb, [0.2, 0.4, 0.6]))
        );
        assert!(parse_css_color_rgb("color(srgb-linear 0.2 0.4 0.6)").is_none());
        assert!(parse_css_color_rgb("oklch(0.7 0.15 200)").is_none());
        assert!(parse_css_color_rgb("oklab(0.6 -0.1 0.1)").is_none());
        assert!(parse_css_color_rgb("not-a-color").is_none());
        assert!(parse_css_color_rgb("#12").is_none());
        assert!(parse_css_color_rgb("rgb(1, 2, 3, 4, 5)").is_none());
    }
}
