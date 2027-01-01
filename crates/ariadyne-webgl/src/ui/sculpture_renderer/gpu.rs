//! Each allocation is registered before any subsequent fallible setup.

use super::{angles, local_pointer, model, projection, shaders};
use crate::motion::browser::dom::ElementExt;
use crate::ui::{
    MaterialEffect, SculptureStudio, SculptureView, living_shader::gl, sculpture_core::*,
};
use js_sys::{Float32Array, Uint16Array};
use std::collections::HashMap;
use web_sys::{
    HtmlCanvasElement, HtmlElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlFramebuffer,
    WebGlProgram, WebGlRenderbuffer, WebGlShader, WebGlTexture, WebGlUniformLocation,
    WebGlVertexArrayObject,
};

struct Resources {
    gl: Gl,
    canvas: HtmlCanvasElement,
    programs: Vec<(WebGlProgram, WebGlShader, WebGlShader)>,
    arrays: Vec<WebGlVertexArrayObject>,
    buffers: Vec<WebGlBuffer>,
    textures: Vec<WebGlTexture>,
    framebuffer: Option<WebGlFramebuffer>,
    depth: Option<WebGlRenderbuffer>,
}

impl Drop for Resources {
    fn drop(&mut self) {
        let gl = &self.gl;
        if !gl.is_context_lost() {
            gl.use_program(None);
            gl.bind_vertex_array(None);
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
            gl.delete_framebuffer(self.framebuffer.as_ref());
            gl.delete_renderbuffer(self.depth.as_ref());
            for texture in &self.textures {
                gl.delete_texture(Some(texture));
            }
            for array in &self.arrays {
                gl.delete_vertex_array(Some(array));
            }
            for buffer in &self.buffers {
                gl.delete_buffer(Some(buffer));
            }
            for (program, vertex, fragment) in &self.programs {
                gl.delete_program(Some(program));
                gl.delete_shader(Some(vertex));
                gl.delete_shader(Some(fragment));
            }
        }
        if self.canvas.is_connected() {
            self.canvas.set_width(1);
            self.canvas.set_height(1);
        }
        gl::retire_if_detached(self.gl.clone(), self.canvas.clone());
    }
}

struct Pass {
    gl: Gl,
    program: WebGlProgram,
    array: WebGlVertexArrayObject,
    uniforms: HashMap<&'static str, WebGlUniformLocation>,
}

impl Pass {
    fn bind(&self) {
        self.gl.use_program(Some(&self.program));
        self.gl.bind_vertex_array(Some(&self.array));
    }

    fn float(&self, name: &str, value: f64) {
        self.gl.uniform1f(self.uniforms.get(name), value as f32);
    }

    fn color(&self, name: &str, color: [f32; 3]) {
        self.gl
            .uniform3fv_with_f32_array(self.uniforms.get(name), &color);
    }

    fn quad(&self, x: f32, y: f32) {
        self.gl.disable(Gl::DEPTH_TEST);
        self.gl.uniform2f(self.uniforms.get("uvScale"), x, y);
        self.gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
    }
}

impl Resources {
    fn pass(
        &mut self,
        vertex: &str,
        fragment: &str,
        names: &'static [&'static str],
    ) -> Option<Pass> {
        let gl = &self.gl;
        let linked =
            gl::compile_program(gl, vertex, &format!("{}{fragment}", shaders::COLOR)).ok()?;
        let program = linked.0.clone();
        self.programs.push(linked);
        let array = gl.create_vertex_array()?;
        self.arrays.push(array.clone());
        gl.bind_vertex_array(Some(&array));
        let uniforms = names
            .iter()
            .filter_map(|&name| Some((name, gl.get_uniform_location(&program, name)?)))
            .collect();
        Some(Pass {
            gl: gl.clone(),
            program,
            array,
            uniforms,
        })
    }

    fn buffer(&mut self, target: u32) -> Option<WebGlBuffer> {
        let buffer = self.gl.create_buffer()?;
        self.buffers.push(buffer.clone());
        self.gl.bind_buffer(target, Some(&buffer));
        Some(buffer)
    }

    fn attribute(
        &mut self,
        pass: &Pass,
        name: &str,
        width: i32,
        data: &[f32],
        usage: u32,
    ) -> Option<WebGlBuffer> {
        let index = u32::try_from(self.gl.get_attrib_location(&pass.program, name)).ok()?;
        let buffer = self.buffer(Gl::ARRAY_BUFFER)?;
        self.gl.buffer_data_with_array_buffer_view(
            Gl::ARRAY_BUFFER,
            &Float32Array::from(data),
            usage,
        );
        self.gl.enable_vertex_attrib_array(index);
        self.gl
            .vertex_attrib_pointer_with_i32(index, width, Gl::FLOAT, false, 0, 0);
        Some(buffer)
    }

    fn texture(&mut self) -> Option<WebGlTexture> {
        let gl = &self.gl;
        let texture = gl.create_texture()?;
        self.textures.push(texture.clone());
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
        for key in [Gl::TEXTURE_MIN_FILTER, Gl::TEXTURE_MAG_FILTER] {
            gl.tex_parameteri(Gl::TEXTURE_2D, key, Gl::LINEAR as i32);
        }
        for key in [Gl::TEXTURE_WRAP_S, Gl::TEXTURE_WRAP_T] {
            gl.tex_parameteri(Gl::TEXTURE_2D, key, Gl::CLAMP_TO_EDGE as i32);
        }
        Some(texture)
    }
}

fn allocate(gl: &Gl, width: i32, height: i32) -> Option<()> {
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        Gl::TEXTURE_2D,
        0,
        Gl::RGBA as i32,
        width,
        height,
        0,
        Gl::RGBA,
        Gl::UNSIGNED_BYTE,
        None,
    )
    .ok()
}

struct Target {
    quad: Pass,
    picture: WebGlTexture,
    width: i32,
    height: i32,
}

impl Target {
    fn new(resources: &mut Resources, flow: bool) -> Option<Self> {
        let quad = if flow {
            resources.depth = Some(resources.gl.create_renderbuffer()?);
            resources.pass(
                shaders::QUAD,
                shaders::POST,
                &["uvScale", "picture", "field", "strength", "chromatic"],
            )?
        } else {
            resources.pass(
                shaders::QUAD,
                shaders::STUDIO,
                &["uvScale", "paper", "a", "b", "ink", "studio"],
            )?
        };
        resources.attribute(
            &quad,
            "position",
            2,
            &[-1., -1., 1., -1., -1., 1., 1., 1.],
            Gl::STATIC_DRAW,
        )?;
        resources.framebuffer = Some(resources.gl.create_framebuffer()?);
        Some(Self {
            quad,
            picture: resources.texture()?,
            width: 0,
            height: 0,
        })
    }

    fn resize(&mut self, resources: &Resources, width: i32, height: i32) -> Option<()> {
        let gl = &resources.gl;
        let divisor = if resources.depth.is_some() { 1 } else { 2 };
        self.width = (width / divisor).max(1);
        self.height = (height / divisor).max(1);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, resources.framebuffer.as_ref());
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.picture));
        allocate(gl, self.width, self.height)?;
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::COLOR_ATTACHMENT0,
            Gl::TEXTURE_2D,
            Some(&self.picture),
            0,
        );
        if let Some(depth) = &resources.depth {
            gl.bind_renderbuffer(Gl::RENDERBUFFER, Some(depth));
            gl.renderbuffer_storage(
                Gl::RENDERBUFFER,
                Gl::DEPTH_COMPONENT16,
                self.width,
                self.height,
            );
            gl.framebuffer_renderbuffer(
                Gl::FRAMEBUFFER,
                Gl::DEPTH_ATTACHMENT,
                Gl::RENDERBUFFER,
                Some(depth),
            );
        }
        let complete = gl.check_framebuffer_status(Gl::FRAMEBUFFER) == Gl::FRAMEBUFFER_COMPLETE;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        complete.then_some(())
    }
}

struct Points {
    spring: ParticleSpring,
    positions: WebGlBuffer,
    colors: WebGlBuffer,
    scratch: Float32Array,
    pointer: Option<ParticlePointer>,
    dirty: bool,
}

struct Flow {
    field: VelocityField,
    texture: WebGlTexture,
    dirty: bool,
}

pub(super) struct Engine {
    resources: Resources,
    surface: Pass,
    target: Option<Target>,
    flow: Option<Flow>,
    points: Option<Points>,
    count: i32,
    probe: gl::ColorProbe,
    paper: [f32; 3],
    accent: [f32; 3],
    size: Option<MaterialPixelSize>,
    projection: [f32; 16],
    model: [f32; 16],
    tilt: [f64; 2],
    goal: [f64; 2],
    effect: MaterialEffect,
    studio_dirty: bool,
    last_studio: Option<SculptureStudio>,
}

impl Engine {
    pub(super) fn new(
        canvas: &HtmlCanvasElement,
        mesh: &SculptureGeometry,
        effect: MaterialEffect,
    ) -> Option<Self> {
        let mut resources = Resources {
            gl: gl::create_context(canvas, false, true, true)?,
            canvas: canvas.clone(),
            programs: vec![],
            arrays: vec![],
            buffers: vec![],
            textures: vec![],
            framebuffer: None,
            depth: None,
        };
        resources.gl.active_texture(Gl::TEXTURE0);
        let mut points = None;
        let mut flow = None;
        let mut target = None;
        let surface;
        let count;
        if let MaterialEffect::Particle { count: samples, .. } = effect {
            surface = resources.pass(
                shaders::POINT,
                shaders::DISC,
                &["model", "projection", "size"],
            )?;
            let spring = create_particle_spring(sample_sculpture_surface(mesh, samples, 17.).ok()?);
            count = (spring.rest.len() / 3) as i32;
            let positions = resources.attribute(
                &surface,
                "position",
                3,
                &spring.positions,
                Gl::DYNAMIC_DRAW,
            )?;
            let colors =
                resources.attribute(&surface, "color", 3, &spring.rest, Gl::STATIC_DRAW)?;
            let scratch = Float32Array::new_with_length(spring.positions.len() as u32);
            points = Some(Points {
                spring,
                positions,
                colors,
                scratch,
                pointer: None,
                dirty: false,
            });
        } else {
            surface = resources.pass(
                shaders::MESH,
                shaders::SURFACE,
                &[
                    "model",
                    "projection",
                    "accent",
                    "texel",
                    "picture",
                    "ior",
                    "frost",
                    "thickness",
                    "dispersion",
                ],
            )?;
            resources.attribute(&surface, "position", 3, &mesh.positions, Gl::STATIC_DRAW)?;
            resources.attribute(&surface, "normal", 3, &mesh.normals, Gl::STATIC_DRAW)?;
            resources.buffer(Gl::ELEMENT_ARRAY_BUFFER)?;
            let indices = orient_sculpture_triangles(mesh);
            count = indices.len() as i32;
            resources.gl.buffer_data_with_array_buffer_view(
                Gl::ELEMENT_ARRAY_BUFFER,
                &Uint16Array::from(&indices[..]),
                Gl::STATIC_DRAW,
            );
            if matches!(effect, MaterialEffect::Flow { .. }) {
                let texture = resources.texture()?;
                allocate(&resources.gl, 80, 60)?;
                flow = Some(Flow {
                    texture,
                    field: create_velocity_field(80., 60.),
                    dirty: true,
                });
            }
            target = Some(Target::new(&mut resources, flow.is_some())?);
        }
        Some(Self {
            resources,
            surface,
            target,
            points,
            flow,
            count,
            effect,
            probe: gl::ColorProbe::new()?,
            paper: [0.; 3],
            accent: [0.; 3],
            size: None,
            projection: projection(1.),
            model: model([0., 0.], 1.),
            tilt: [0.; 2],
            goal: [0.; 2],
            studio_dirty: true,
            last_studio: None,
        })
    }

    pub(super) fn resize(&mut self, size: MaterialPixelSize) -> Option<()> {
        if self.size == Some(size) {
            return Some(());
        }
        let resources = &self.resources;
        resources.canvas.set_width(size.width);
        resources.canvas.set_height(size.height);
        self.projection = projection(size.css_width / size.css_height);
        if let Some(target) = &mut self.target {
            target.resize(resources, size.width as i32, size.height as i32)?;
        }
        self.size = Some(size);
        self.studio_dirty = true;
        Some(())
    }

    pub(super) fn repaint(&mut self, host: &HtmlElement) {
        let color = |property, fallback| {
            self.probe
                .resolve_rgb(host.computed(property).trim(), fallback)
                .map(|c| {
                    if c <= 0.04045 {
                        c / 12.92
                    } else {
                        ((c + 0.055) / 1.055).powf(2.4)
                    }
                })
        };
        let ink = color("--v-text", "#20252a");
        self.paper = color("background-color", "#ffffff");
        self.accent = color("--material-accent", "#a6bde8");
        if let Some(target) = &self.target
            && self.flow.is_none()
        {
            let quad = &target.quad;
            quad.bind();
            quad.color("paper", self.paper);
            quad.color("a", self.accent);
            quad.color("b", color("--v-yellow", "#edcf70"));
            quad.color("ink", ink);
            self.studio_dirty = true;
        }
        if let Some(points) = &self.points {
            let mut values = Vec::with_capacity(points.spring.rest.len());
            for [_, y, _] in points.spring.rest.as_chunks::<3>().0 {
                let t = 0.58 + (y + 1.) * 0.12;
                for (&a, b) in self.accent.iter().zip(ink) {
                    values.push(a + (b - a) * t);
                }
            }
            let gl = &self.resources.gl;
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&points.colors));
            gl.buffer_data_with_array_buffer_view(
                Gl::ARRAY_BUFFER,
                &Float32Array::from(&values[..]),
                Gl::STATIC_DRAW,
            );
        }
    }

    pub(super) fn leave(&mut self) {
        self.goal = [0.; 2];
        if let Some(points) = &mut self.points {
            points.pointer = None;
        }
    }

    pub(super) fn configure(&mut self, effect: MaterialEffect, quiet: bool, run: bool) {
        if quiet {
            self.leave();
            self.tilt = [0.; 2];
            if let Some(flow) = &mut self.flow {
                clear_velocity_field(&mut flow.field);
                flow.dirty = true;
            }
            if let Some(points) = &mut self.points {
                reset_particle_spring(&mut points.spring);
                points.dirty = true;
            }
        }
        if run {
            match (self.effect, effect) {
                (
                    MaterialEffect::Flow { pulse: old, .. },
                    MaterialEffect::Flow {
                        pulse,
                        spread,
                        swirl,
                        ..
                    },
                ) if old != pulse => {
                    if let Some(flow) = &mut self.flow {
                        stir_velocity_field(&mut flow.field, 0.37, 0.47, 0.7, 0.12, spread, swirl);
                        stir_velocity_field(&mut flow.field, 0.62, 0.56, -0.2, 0.6, spread, swirl);
                        flow.dirty = true;
                    }
                }
                (
                    MaterialEffect::Particle { pulse: old, .. },
                    MaterialEffect::Particle {
                        pulse, strength, ..
                    },
                ) if old != pulse => {
                    if let Some(points) = &mut self.points {
                        pulse_particle_spring(&mut points.spring, strength);
                        points.dirty = true;
                    }
                }
                _ => {}
            }
        }
        self.effect = effect;
    }

    pub(super) fn pointer(&mut self, x: f64, y: f64, dx: f64, dy: f64) {
        match self.effect {
            MaterialEffect::Glass { .. } => self.goal = [(y - 0.5) * -0.24, (x - 0.5) * 0.35],
            MaterialEffect::Flow { spread, swirl, .. } => {
                if let Some(flow) = &mut self.flow {
                    stir_velocity_field(&mut flow.field, x, y, dx * 5., dy * 5., spread, swirl);
                    flow.dirty = true;
                }
            }
            MaterialEffect::Particle {
                radius,
                strength,
                swirl,
                ..
            } => {
                let [x, y, z] = local_pointer(self.model, self.projection, x, y);
                if let Some(points) = &mut self.points {
                    points.pointer = Some(ParticlePointer {
                        x,
                        y,
                        z,
                        radius,
                        strength,
                        swirl,
                    });
                }
            }
        }
    }

    fn surface(&self) {
        let pass = &self.surface;
        pass.bind();
        pass.gl.enable(Gl::DEPTH_TEST);
        pass.gl.enable(Gl::CULL_FACE);
        for (name, data) in [("projection", &self.projection), ("model", &self.model)] {
            pass.gl
                .uniform_matrix4fv_with_f32_array(pass.uniforms.get(name), false, data);
        }
        pass.color("accent", self.accent);
    }

    pub(super) fn draw(
        &mut self,
        view: SculptureView,
        seconds: f64,
        elapsed: f64,
        dt: f64,
    ) -> Option<()> {
        let size = self.size?;
        let gl = &self.resources.gl;
        if dt > 0. {
            let blend = 1. - (-seconds * 9.).exp();
            for (tilt, goal) in self.tilt.iter_mut().zip(self.goal) {
                *tilt += (goal - *tilt) * blend;
            }
        }
        self.model = model(angles(view, elapsed, self.tilt), view.zoom);
        let (w, h) = (size.width as i32, size.height as i32);
        let screen = || {
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
            gl.viewport(0, 0, w, h);
        };
        let clear = |[r, g, b]: [f32; 3]| {
            gl.clear_color(r, g, b, 1.);
            gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        };
        let mesh = || gl.draw_elements_with_i32(Gl::TRIANGLES, self.count, Gl::UNSIGNED_SHORT, 0);
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, None);
        match self.effect {
            MaterialEffect::Glass {
                refraction,
                frost,
                thickness,
                dispersion,
                studio,
            } => {
                let target = self.target.as_ref()?;
                let quad = &target.quad;
                quad.bind();
                quad.float(
                    "studio",
                    match studio {
                        SculptureStudio::Ribbons => 0.,
                        SculptureStudio::Petals => 1.,
                        SculptureStudio::Tiles => 2.,
                    },
                );
                // Match the visible portion of the 12 by 10 studio plane.
                let backdrop = || {
                    quad.quad(
                        1. / (12. * self.projection[0]),
                        1. / (10. * self.projection[5]),
                    )
                };
                if self.studio_dirty || self.last_studio != Some(studio) {
                    gl.bind_framebuffer(Gl::FRAMEBUFFER, self.resources.framebuffer.as_ref());
                    gl.viewport(0, 0, target.width, target.height);
                    backdrop();
                    self.studio_dirty = false;
                    self.last_studio = Some(studio);
                }
                screen();
                gl.clear(Gl::DEPTH_BUFFER_BIT);
                backdrop();
                self.surface();
                gl.bind_texture(Gl::TEXTURE_2D, Some(&target.picture));
                gl.uniform1i(self.surface.uniforms.get("picture"), 0);
                gl.uniform2f(
                    self.surface.uniforms.get("texel"),
                    1. / w as f32,
                    1. / h as f32,
                );
                self.surface.float("ior", refraction);
                self.surface.float("frost", frost);
                self.surface.float("thickness", thickness);
                self.surface.float("dispersion", dispersion);
                mesh();
            }
            MaterialEffect::Flow {
                distortion,
                chromatic,
                settle,
                ..
            } => {
                let target = self.target.as_ref()?;
                gl.bind_framebuffer(Gl::FRAMEBUFFER, self.resources.framebuffer.as_ref());
                gl.viewport(0, 0, w, h);
                clear(self.paper);
                self.surface();
                // Keep the shared surface sampler complete without sampling the active target.
                gl.bind_texture(Gl::TEXTURE_2D, Some(&self.flow.as_ref()?.texture));
                self.surface.float("ior", 0.);
                mesh();
                screen();
                let flow = self.flow.as_mut()?;
                if dt > 0. && flow.field.energy > 0. {
                    advance_velocity_field(&mut flow.field, dt, settle);
                    flow.dirty = true;
                }
                let quad = &target.quad;
                quad.bind();
                gl.bind_texture(Gl::TEXTURE_2D, Some(&target.picture));
                gl.uniform1i(quad.uniforms.get("picture"), 0);
                gl.active_texture(Gl::TEXTURE1);
                gl.bind_texture(Gl::TEXTURE_2D, Some(&flow.texture));
                if flow.dirty {
                    gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_u8_array(
                        Gl::TEXTURE_2D,
                        0,
                        0,
                        0,
                        80,
                        60,
                        Gl::RGBA,
                        Gl::UNSIGNED_BYTE,
                        Some(&flow.field.texture),
                    )
                    .ok()?;
                    flow.dirty = false;
                }
                gl.uniform1i(quad.uniforms.get("field"), 1);
                quad.float("strength", distortion * 0.12);
                quad.float("chromatic", chromatic);
                quad.quad(0.5, 0.5);
                gl.active_texture(Gl::TEXTURE0);
            }
            MaterialEffect::Particle {
                size: diameter,
                spring,
                damping,
                ..
            } => {
                screen();
                clear(self.paper.map(|c| {
                    if c <= 0.0031308 {
                        12.92 * c
                    } else {
                        1.055 * c.powf(1. / 2.4) - 0.055
                    }
                }));
                self.surface();
                let points = self.points.as_mut()?;
                if dt > 0. && (points.spring.energy > 0. || points.pointer.is_some()) {
                    step_particle_spring(&mut points.spring, dt, spring, damping, points.pointer);
                    points.dirty = true;
                }
                if points.dirty {
                    points.scratch.copy_from(&points.spring.positions);
                    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&points.positions));
                    gl.buffer_sub_data_with_i32_and_array_buffer_view(
                        Gl::ARRAY_BUFFER,
                        0,
                        &points.scratch,
                    );
                    points.dirty = false;
                }
                self.surface.float("size", diameter * size.ratio);
                gl.enable(Gl::BLEND);
                gl.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
                gl.draw_arrays(Gl::POINTS, 0, self.count);
                gl.disable(Gl::BLEND);
            }
        }
        (!gl.is_context_lost()).then_some(())
    }
}
