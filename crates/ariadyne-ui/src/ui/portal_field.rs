//! A theme-colored halo with an SVG still behind caller content.

use super::living_shader::FieldTone;
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::fmt::Write;

/// Renderer state of the portal canvas.
pub use super::living_shader::LivingShaderStatus as PortalStatus;

/// Minimum height and padding of the portal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PortalSize {
    /// Compact halo.
    Sm,
    /// Standard halo.
    #[default]
    Default,
    /// Tall halo.
    Lg,
}

impl PortalSize {
    /// Value for the host's data-size attribute.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Bounded controls shared by the still and the animated halo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PortalParams {
    /// Relative animation rate.
    pub speed: f64,
    /// Strength of the halo.
    pub intensity: f64,
    /// Amount of organic warping.
    pub distortion: f64,
}

fn finite(value: f64, max: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, max)
    } else {
        fallback
    }
}

/// Clamp finite controls and replace nonfinite values with the component defaults.
pub fn normalize_portal(speed: f64, intensity: f64, distortion: f64) -> PortalParams {
    PortalParams {
        speed: finite(speed, 3.0, 0.7),
        intensity: finite(intensity, 2.0, 1.0),
        distortion: finite(distortion, 1.5, 0.7),
    }
}

// Exact binary ties at three decimal places are odd sixteenths.
// JS toFixed rounds them away from zero, while Rust rounds to even.
fn fixed_input(value: f64) -> f64 {
    if (value.abs() * 8.0).fract() == 0.5 {
        value.abs().next_up().copysign(value)
    } else {
        value
    }
}

/// Closed 96-point SVG path. Use offset 14 for the fringe and zero for the core.
pub fn portal_contour(time: f64, distortion: f64, offset: f64) -> String {
    let t = finite(time, 1e9, 0.0);
    let d = finite(distortion, 1.5, 0.7);
    let mut path = String::with_capacity(1537);
    for i in 0..96 {
        let a = f64::from(i) / 96.0 * std::f64::consts::PI * 2.0;
        let r = 126.0
            + offset
            + ((a * 3.0 + t * 0.4).sin() * 13.0 + (a * 5.0 - t * 0.3).cos() * 7.0) * d;
        let x = fixed_input(320.0 + a.cos() * r * 1.3);
        let y = fixed_input(220.0 + a.sin() * r);
        path.push(if i == 0 { 'M' } else { 'L' });
        let _ = write!(path, "{x:.3} {y:.3}");
    }
    path.push('Z');
    path
}

/// A softly distorted, pointer-responsive halo behind semantic content.
#[component]
pub fn PortalField(
    #[props(default)] tone: FieldTone,
    #[props(default = 0.7)] speed: f64,
    #[props(default = 1.0)] intensity: f64,
    #[props(default = 0.7)] distortion: f64,
    #[props(default)] paused: bool,
    #[props(default = true)] interactive: bool,
    #[props(default)] size: PortalSize,
    children: Option<Element>,
    onpointermove: Option<EventHandler<PointerEvent>>,
    onpointerleave: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let params = normalize_portal(speed, intensity, distortion);
    #[cfg(target_arch = "wasm32")]
    let (mount, status, running, pointer) = browser::use_field(params, tone, paused);
    #[cfg(not(target_arch = "wasm32"))]
    let (mount, status, running) = {
        let _ = (paused, interactive);
        (
            use_callback(|_: MountedEvent| {}),
            PortalStatus::Pending,
            false,
        )
    };
    let moved = use_callback(move |event: PointerEvent| {
        if let Some(handler) = onpointermove {
            handler.call(event.clone());
        }
        #[cfg(target_arch = "wasm32")]
        if interactive {
            pointer.call(Some(event));
        }
    });
    let left = use_callback(move |event: PointerEvent| {
        if let Some(handler) = onpointerleave {
            handler.call(event);
        }
        #[cfg(target_arch = "wasm32")]
        pointer.call(None);
    });
    let base = attributes!(div {
        class: "v-portal-field",
        "data-slot": "portal-field",
        "data-tone": tone.as_str(),
        "data-size": size.as_str(),
        "data-renderer": status.as_str(),
        "data-running": if running { "true" } else { "false" },
        onmounted: mount,
        onpointermove: moved,
        onpointerleave: left,
    });
    let opacity = params.intensity.min(1.0);
    let distortion = params.distortion;
    let contours = use_memo(use_reactive(&distortion, |distortion| {
        (
            portal_contour(0.0, distortion, 14.0),
            portal_contour(0.0, distortion, 0.0),
        )
    }));
    let (fringe_d, core_d) = &*contours.read();
    rsx! {
        div { ..merge(vec![base, attributes]),
            svg {
                class: "v-portal-field__fallback",
                view_box: "0 0 640 440",
                "aria-hidden": "true",
                style: "opacity: {opacity};",
                path { d: "{fringe_d}", class: "v-portal-field__fringe" }
                path { d: "{core_d}", class: "v-portal-field__core" }
            }
            canvas { class: "v-portal-field__canvas", "aria-hidden": "true" }
            if let Some(content) = children {
                div { class: "v-portal-field__content", {content} }
            }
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
        cell::{Cell, OnceCell},
        rc::Rc,
    };
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{
        Event, HtmlCanvasElement, HtmlElement, WebGl2RenderingContext as Gl, WebGlBuffer,
        WebGlProgram, WebGlShader, WebGlUniformLocation,
    };

    use crate::motion::Mount;
    use crate::ui::living_shader::{ShaderSize, gl, shader_resolution};

    #[derive(Clone, Copy, PartialEq)]
    struct Options {
        params: PortalParams,
        tone: FieldTone,
        visible: bool,
        moving: bool,
    }

    const VERTEX: &str =
        r"attribute vec2 aPosition;void main(){gl_Position=vec4(aPosition,0.,1.);}";

    const FRAGMENT: &str = r"precision mediump float;
uniform vec2 uSize;uniform vec2 uPointer;uniform float uTime;uniform float uIntensity;uniform float uDistortion;
uniform vec3 uPaper;uniform vec3 uCore;uniform vec3 uFringe;
float wave(vec2 p,float t){return sin(p.x*5.3+t)*cos(p.y*4.7-t*.63)*.6+sin(p.y*8.1+p.x*2.3+t*.4)*.25;}
void main(){
 vec2 uv=gl_FragCoord.xy/uSize;float aspect=uSize.x/max(uSize.y,1.);
 vec2 p=(uv-.5)*vec2(aspect,1.);p+=(uPointer-.5)*.035;p.x*=.83;
 float t=uTime*.24;
 vec2 q=p+vec2(wave(p.yx*1.5,t),wave(p*1.8,-t*.8))*.07*uDistortion;
 float a=atan(q.y,q.x),r=length(q);
 float contour=.30+(sin(a*3.+t)*.023+cos(a*5.-t*.6)*.012)*uDistortion;
 float d1=abs(r-contour),d2=abs(r-contour-.045-wave(q*2.,t)*.014*uDistortion);
 float arc=.5+.5*smoothstep(-.6,.8,sin(a*2.+t*.5));
 float core=exp(-d1*145.)*arc,fringe=exp(-d2*31.)*(.6+.4*cos(a-t));
 float bloom=exp(-d1*21.)*.3,inside=exp(-r*r*9.)*.06;
 vec3 color=mix(uPaper,uFringe,clamp((fringe*.44+bloom+inside)*uIntensity,0.,.88));
 color=mix(color,uCore,clamp(core*.9*uIntensity,0.,1.));
 float fine=sin(gl_FragCoord.x*1.71+gl_FragCoord.y*2.13)*.002;
 gl_FragColor=vec4(clamp(color+fine,0.,1.),1.);
}";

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
        distortion: Location,
        pointer: Location,
        colors: [Location; 3],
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
                distortion: uniform("uDistortion"),
                pointer: uniform("uPointer"),
                colors: ["uPaper", "uCore", "uFringe"].map(uniform),
                gl,
                program,
                vertex,
                fragment,
                buffer,
            })
        }

        fn repaint(&self, host: &HtmlElement, probe: Option<&gl::ColorProbe>, tone: FieldTone) {
            let [core, fringe] = match tone {
                FieldTone::Warm => ["--v-pink", "--v-yellow"],
                FieldTone::Cool => ["--v-blue", "--v-olive"],
                FieldTone::Balanced => ["--v-pink", "--v-blue"],
            };
            let defaults = ["#fbf4e6", "#f5b8db", "#b6caeb"];
            for ((location, token), fallback) in self
                .colors
                .iter()
                .zip(["--v-paper", core, fringe])
                .zip(defaults)
            {
                let [r, g, b] = probe.map_or([0.8, 0.7, 0.7], |p| {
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
        on_status: Box<dyn Fn(PortalStatus)>,
        options: Cell<Options>,
        probe: Option<gl::ColorProbe>,
        program: Cell<Option<Program>>,
        disposed: Cell<bool>,
        lost: Cell<bool>,
        failed: Cell<bool>,
        dirty: Cell<bool>,
        target: Cell<[f64; 2]>,
        pointer: Cell<[f64; 2]>,
        previous: Cell<f64>,
        elapsed: Cell<f64>,
        frame: Cell<Option<i32>>,
        callback: OnceCell<Closure<dyn FnMut(f64)>>,
    }

    impl Field {
        fn cancel(&self) {
            if let Some(id) = self.frame.take()
                && let Some(window) = dom::window()
            {
                let _ = window.cancel_animation_frame(id);
            }
            self.previous.set(0.0);
        }

        fn can_draw(&self) -> bool {
            !self.disposed.get()
                && !self.lost.get()
                && !self.failed.get()
                && self.options.get().visible
                && !priority::decorative_yielded()
                && !dom::hidden()
        }

        fn request(self: &Rc<Self>) {
            if self.frame.get().is_some() || !self.can_draw() {
                return;
            }
            let callback = self.callback.get_or_init(|| {
                let weak = Rc::downgrade(self);
                Closure::new(move |time: f64| {
                    if let Some(field) = weak.upgrade() {
                        field.draw(time);
                    }
                })
            });
            self.frame.set(dom::window().and_then(|window| {
                window
                    .request_animation_frame(callback.as_ref().unchecked_ref())
                    .ok()
            }));
        }

        fn repaint(self: &Rc<Self>) {
            self.dirty.set(true);
            self.request();
        }

        fn draw(self: &Rc<Self>, time: f64) {
            self.frame.set(None);
            if !self.can_draw() {
                self.previous.set(0.0);
                return;
            }
            let slot = self.program.take();
            let first = slot.is_none();
            let Some(program) = slot.or_else(|| Program::new(&self.canvas)) else {
                self.cancel();
                self.failed.set(true);
                (self.on_status)(PortalStatus::Fallback);
                return;
            };
            let gl = &program.gl;
            let options = self.options.get();
            if self.dirty.take() || first {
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

                program.repaint(&self.host, self.probe.as_ref(), options.tone);
            }
            let previous = self.previous.replace(time);
            let params = options.params;
            let mut pointer = self.pointer.get();
            if options.moving {
                if previous != 0.0 {
                    let delta = ((time - previous) / 1000.0).clamp(0.0, 0.05);
                    self.elapsed.set(self.elapsed.get() + delta * params.speed);
                }
                for (value, target) in pointer.iter_mut().zip(self.target.get()) {
                    *value += (target - *value) * 0.08;
                }
                self.pointer.set(pointer);
            }
            gl.uniform1f(program.time.as_ref(), self.elapsed.get() as f32);
            gl.uniform1f(program.intensity.as_ref(), params.intensity as f32);
            gl.uniform1f(program.distortion.as_ref(), params.distortion as f32);
            gl.uniform2f(
                program.pointer.as_ref(),
                pointer[0] as f32,
                pointer[1] as f32,
            );
            gl.draw_arrays(Gl::TRIANGLES, 0, 3);
            self.program.set(Some(program));
            if first {
                (self.on_status)(PortalStatus::Webgl);
            }
            if options.moving {
                self.request();
            } else {
                self.previous.set(0.0);
            }
        }
    }

    /// Owns the observers, event listeners, frame callback and GPU resources for one field.
    struct Handle {
        _resume: priority::DecorativeResumeGuard,
        field: Rc<Field>,
        _listeners: Vec<dom::Listener>,
        _resizes: Option<dom::Resizes>,
        _theme: dom::ThemeObserver,
    }

    impl Handle {
        fn update(&self, options: Options) {
            let field = &self.field;
            if field.options.replace(options).tone != options.tone {
                field.dirty.set(true);
            }
            field.cancel();
            field.request();
        }

        fn pointer(&self, event: Option<PointerEvent>) {
            let Some(event) = event else {
                self.field.target.set([0.5; 2]);
                return;
            };
            if !self.field.options.get().moving || !event.default_action_enabled() {
                return;
            }
            let data = event.data();
            let Some(raw) = data.downcast::<web_sys::PointerEvent>() else {
                return;
            };
            if raw.default_prevented() || raw.pointer_type() == "touch" {
                return;
            }
            let rect = self.field.host.get_bounding_client_rect();
            if rect.width() > 0.0 && rect.height() > 0.0 {
                let (x, y) = dom::position(raw);
                self.field.target.set([
                    ((x - rect.left()) / rect.width()).clamp(0.0, 1.0),
                    (1.0 - (y - rect.top()) / rect.height()).clamp(0.0, 1.0),
                ]);
            }
        }
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            // `Program::drop` retires the WebGL2 context only once the canvas is detached.
            self.field.disposed.set(true);
            self.field.cancel();
            self.field.program.take();
        }
    }

    /// Attach a field. The first visible update requests lazy GPU initialization.
    fn create_portal(
        canvas: HtmlCanvasElement,
        host: HtmlElement,
        on_status: impl Fn(PortalStatus) + 'static,
    ) -> Handle {
        let field = Rc::new(Field {
            canvas,
            host,
            on_status: Box::new(on_status),
            options: Cell::new(Options {
                params: normalize_portal(0.7, 1.0, 0.7),
                tone: FieldTone::Balanced,
                visible: false,
                moving: false,
            }),
            probe: gl::ColorProbe::new(),
            program: Cell::default(),
            disposed: Cell::new(false),
            lost: Cell::new(false),
            failed: Cell::new(false),
            dirty: Cell::new(true),
            pointer: Cell::new([0.5; 2]),
            target: Cell::new([0.5; 2]),
            previous: Cell::new(0.0),
            elapsed: Cell::new(0.0),
            frame: Cell::new(None),
            callback: OnceCell::new(),
        });
        let lost = field.clone();
        let restored = field.clone();
        let mut listeners = vec![
            dom::listen_active(&field.canvas, "webglcontextlost", move |event: Event| {
                event.prevent_default();
                lost.lost.set(true);
                lost.cancel();
                lost.program.take();
                (lost.on_status)(PortalStatus::Lost);
            }),
            dom::listen(&field.canvas, "webglcontextrestored", move |_: Event| {
                restored.lost.set(false);
                restored.failed.set(false);
                restored.repaint();
            }),
        ];
        if let Some(document) = dom::document() {
            let field = field.clone();
            listeners.push(dom::listen(
                &document,
                "visibilitychange",
                move |_: Event| {
                    field.cancel();
                    field.request();
                },
            ));
        }
        let size = field.clone();
        let resizes = dom::Resizes::new(move |_| size.repaint());
        if let Some(observer) = &resizes {
            observer.observe(&field.host);
        }
        let theme_field = field.clone();
        let theme = dom::ThemeObserver::new(&field.host, move || theme_field.repaint());
        let resume_field = field.clone();
        let resume = priority::on_decorative_resume(move || {
            resume_field.previous.set(0.0);
            resume_field.request();
        });
        Handle {
            _resume: resume,
            field,
            _listeners: listeners,
            _resizes: resizes,
            _theme: theme,
        }
    }

    type PointerHandler = Callback<Option<PointerEvent>>;

    pub(super) fn use_field(
        params: PortalParams,
        tone: FieldTone,
        paused: bool,
    ) -> (Mount, PortalStatus, bool, PointerHandler) {
        let (visibility, stage) = use_motion_visibility();
        let stage = stage();
        let moving = stage.enabled
            && stage.in_view
            && !paused
            && params.speed > 0.0
            && params.intensity > 0.0;
        let options = Options {
            params,
            tone,
            visible: stage.in_view,
            moving,
        };
        let mut status = use_signal(|| PortalStatus::Pending);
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
        let mut owner = use_hook(|| CopyValue::new(None::<Handle>));
        let pointer = use_callback(move |event| {
            if let Ok(current) = owner.try_read()
                && let Some(handle) = current.as_ref()
            {
                handle.pointer(event);
            }
        });
        use_effect(use_reactive((&options,), move |(options,)| {
            let Some(element) = host() else { return };
            let Ok(mut current) = owner.try_write() else {
                return;
            };
            if let Some(handle) = current.as_ref()
                && handle.field.host == element
            {
                handle.update(options);
                return;
            }
            *current = None;
            let Some(canvas) = element
                .query_selector("canvas.v-portal-field__canvas")
                .ok()
                .flatten()
                .and_then(|el| el.dyn_into().ok())
            else {
                report.call(PortalStatus::Fallback);
                return;
            };
            report.call(PortalStatus::Pending);
            let handle = create_portal(canvas, element, move |next| report.call(next));
            handle.update(options);
            *current = Some(handle);
        }));
        let status = status();
        (
            mount,
            status,
            status == PortalStatus::Webgl && moving,
            pointer,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_and_nonfinite_defaults() {
        assert_eq!(
            normalize_portal(f64::NAN, f64::INFINITY, -900.0),
            normalize_portal(0.7, 1.0, 0.0)
        );
        assert_eq!(
            normalize_portal(-1.0, -1.0, f64::NEG_INFINITY),
            normalize_portal(0.0, 0.0, 0.7)
        );
        assert_eq!(
            normalize_portal(4.0, 3.0, 2.0),
            PortalParams {
                speed: 3.0,
                intensity: 2.0,
                distortion: 1.5,
            }
        );
    }

    #[test]
    fn still_is_closed_repeatable_and_distorted() {
        let path = portal_contour(0.0, 0.7, 0.0);
        assert_eq!(path, portal_contour(f64::NAN, f64::INFINITY, 0.0));
        assert_ne!(path, portal_contour(0.0, 0.0, 0.0));
        assert!(path.starts_with("M490.170 220.000L"));
        assert!(path.ends_with('Z'));
        let vertices: Vec<_> = path[1..path.len() - 1].split('L').collect();
        assert_eq!(vertices.len(), 96);
        assert_eq!(vertices[24], "320.000 336.900");
        assert_eq!(vertices[48], "162.570 220.000");
        for point in vertices {
            let Some((x, y)) = point.split_once(' ') else {
                panic!("missing coordinate in {point}");
            };
            for value in [x, y] {
                assert!(value.parse::<f64>().is_ok_and(f64::is_finite));
                assert!(
                    value
                        .split_once('.')
                        .is_some_and(|(_, frac)| frac.len() == 3)
                );
            }
        }
        assert!(portal_contour(0.0, 0.7, 14.0).starts_with("M508.370 220.000L"));
        assert_eq!(format!("{:.3}", fixed_input(1.0625)), "1.063");
    }
}
