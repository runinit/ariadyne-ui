//! The shadow and colour passes share geometry and placement uniforms.

use super::{SceneShape, SculptureMaterial, ShapeScenePalette, TONES};
use crate::{
    motion::{browser::dom::ElementExt, shapes},
    ui::{
        living_shader::gl,
        svg_extrude::{ExtrudedMesh, extrude_svg_path_d, shape_scene_extrude_options},
    },
};
use js_sys::{Float32Array, Uint16Array};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use web_sys::{
    HtmlCanvasElement, HtmlElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlFramebuffer,
    WebGlProgram, WebGlRenderbuffer, WebGlShader, WebGlTexture, WebGlUniformLocation,
    WebGlVertexArrayObject,
};

const MAP: i32 = 1024;
const PLACEMENTS: [([f32; 4], [f32; 3]); 6] = [
    ([-1.1, 0.8, 0.18, 1.2], [0.18, -0.28, -0.16]),
    ([1.04, 0.68, -0.12, 0.94], [-0.2, 0.32, 0.2]),
    ([-0.95, -1.14, 0.26, 0.9], [0.2, 0.3, 0.18]),
    ([1.12, -1.13, 0.38, 1.05], [-0.18, -0.28, -0.28]),
    ([-0.14, 1.72, -0.8, 0.34], [0.2, 0.3, 0.4]),
    ([0.08, -2.04, -0.5, 0.3], [-0.2, 0.2, -0.1]),
];

// Record allocations immediately so partial initialization also releases everything.
struct Resources {
    gl: Gl,
    canvas: HtmlCanvasElement,
    program: Option<(WebGlProgram, WebGlShader, WebGlShader)>,
    arrays: Vec<WebGlVertexArrayObject>,
    buffers: Vec<WebGlBuffer>,
    framebuffer: Option<WebGlFramebuffer>,
    depth: Option<WebGlTexture>,
    color: Option<WebGlRenderbuffer>,
}

impl Drop for Resources {
    fn drop(&mut self) {
        let gl = &self.gl;
        if !gl.is_context_lost() {
            gl.use_program(None);
            gl.bind_vertex_array(None);
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
            gl.delete_framebuffer(self.framebuffer.as_ref());
            gl.delete_renderbuffer(self.color.as_ref());
            gl.delete_texture(self.depth.as_ref());
            for array in &self.arrays {
                gl.delete_vertex_array(Some(array));
            }
            for buffer in &self.buffers {
                gl.delete_buffer(Some(buffer));
            }
            if let Some((program, vertex, fragment)) = &self.program {
                gl.delete_program(Some(program));
                gl.delete_shader(Some(vertex));
                gl.delete_shader(Some(fragment));
            }
        }
        gl::retire_if_detached(self.gl.clone(), self.canvas.clone());
    }
}

impl Resources {
    fn shadow_map(&mut self) -> Option<()> {
        let gl = &self.gl;
        self.framebuffer = Some(gl.create_framebuffer()?);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, self.framebuffer.as_ref());
        self.depth = Some(gl.create_texture()?);
        gl.bind_texture(Gl::TEXTURE_2D, self.depth.as_ref());
        for key in [Gl::TEXTURE_MIN_FILTER, Gl::TEXTURE_MAG_FILTER] {
            gl.tex_parameteri(Gl::TEXTURE_2D, key, Gl::NEAREST as i32);
        }
        for key in [Gl::TEXTURE_WRAP_S, Gl::TEXTURE_WRAP_T] {
            gl.tex_parameteri(Gl::TEXTURE_2D, key, Gl::CLAMP_TO_EDGE as i32);
        }
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            Gl::DEPTH_COMPONENT24 as i32,
            MAP,
            MAP,
            0,
            Gl::DEPTH_COMPONENT,
            Gl::UNSIGNED_INT,
            None,
        )
        .ok()?;
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::DEPTH_ATTACHMENT,
            Gl::TEXTURE_2D,
            self.depth.as_ref(),
            0,
        );
        self.color = Some(gl.create_renderbuffer()?);
        gl.bind_renderbuffer(Gl::RENDERBUFFER, self.color.as_ref());
        gl.renderbuffer_storage(Gl::RENDERBUFFER, Gl::RGBA8, MAP, MAP);
        gl.framebuffer_renderbuffer(
            Gl::FRAMEBUFFER,
            Gl::COLOR_ATTACHMENT0,
            Gl::RENDERBUFFER,
            self.color.as_ref(),
        );
        (gl.check_framebuffer_status(Gl::FRAMEBUFFER) == Gl::FRAMEBUFFER_COMPLETE).then_some(())
    }

    fn upload(&mut self, mesh: &ExtrudedMesh) -> Option<i32> {
        let gl = &self.gl;
        let program = &self.program.as_ref()?.0;
        self.arrays.push(gl.create_vertex_array()?);
        gl.bind_vertex_array(self.arrays.last());
        for (name, data) in [("position", &mesh.positions), ("normal", &mesh.normals)] {
            let index = u32::try_from(gl.get_attrib_location(program, name)).ok()?;
            self.buffers.push(gl.create_buffer()?);
            gl.bind_buffer(Gl::ARRAY_BUFFER, self.buffers.last());
            gl.buffer_data_with_array_buffer_view(
                Gl::ARRAY_BUFFER,
                &Float32Array::from(&data[..]),
                Gl::STATIC_DRAW,
            );
            gl.enable_vertex_attrib_array(index);
            gl.vertex_attrib_pointer_with_i32(index, 3, Gl::FLOAT, false, 0, 0);
        }
        self.buffers.push(gl.create_buffer()?);
        gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, self.buffers.last());
        gl.buffer_data_with_array_buffer_view(
            Gl::ELEMENT_ARRAY_BUFFER,
            &Uint16Array::from(&mesh.indices[..]),
            Gl::STATIC_DRAW,
        );
        i32::try_from(mesh.indices.len()).ok()
    }
}

thread_local! {
    static MESH_CACHE: RefCell<HashMap<SceneShape, Rc<ExtrudedMesh>>> = RefCell::default();
}

fn cached_mesh(piece: SceneShape) -> Option<Rc<ExtrudedMesh>> {
    if let Some(cached) = MESH_CACHE.with(|cache| cache.borrow().get(&piece).cloned()) {
        return Some(cached);
    }
    let path = shapes::find(piece.as_str())?.path();
    let mesh = Rc::new(extrude_svg_path_d(&path, &shape_scene_extrude_options()).ok()?);
    MESH_CACHE.with(|cache| {
        cache.borrow_mut().insert(piece, Rc::clone(&mesh));
    });
    Some(mesh)
}

pub(super) enum DrawOutcome {
    Drawn,
    ContextLost,
}

pub(super) struct Engine {
    resources: Resources,
    uniforms: HashMap<&'static str, WebGlUniformLocation>,
    counts: Vec<i32>,
    probe: gl::ColorProbe,
    colors: [[f32; 3]; 4],
}

impl Engine {
    pub(super) fn new(canvas: &HtmlCanvasElement, pieces: &[SceneShape]) -> Option<Self> {
        let mut resources = Resources {
            gl: gl::create_context(canvas, true, true, true)?,
            canvas: canvas.clone(),
            program: None,
            arrays: Vec::new(),
            buffers: Vec::new(),
            framebuffer: None,
            depth: None,
            color: None,
        };
        resources.shadow_map()?;
        let gl = &resources.gl;
        resources.program = Some(
            gl::compile_program(gl, include_str!("scene.vert"), include_str!("scene.frag")).ok()?,
        );
        let program = &resources.program.as_ref()?.0;
        gl.use_program(Some(program));
        gl.enable(Gl::DEPTH_TEST);
        gl.clear_color(0., 0., 0., 0.);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        let uniforms = [
            "placement",
            "angles",
            "tilt",
            "extent",
            "depthPass",
            "catcher",
            "color",
            "clockTime",
            "finish",
            "shadowMap",
        ]
        .into_iter()
        .map(|name| Some((name, gl.get_uniform_location(program, name)?)))
        .collect::<Option<HashMap<_, _>>>()?;
        gl.uniform1i(uniforms.get("shadowMap"), 0);
        let mut counts = Vec::new();
        for &piece in pieces {
            let mesh = cached_mesh(piece)?;
            counts.push(resources.upload(&mesh)?);
        }
        resources.upload(&ExtrudedMesh {
            positions: vec![
                -12., -12., -1.35, 12., -12., -1.35, 12., 12., -1.35, -12., 12., -1.35,
            ],
            normals: [0., 0., 1.].repeat(4),
            indices: vec![0, 1, 2, 0, 2, 3],
        })?;
        Some(Self {
            resources,
            uniforms,
            counts,
            probe: gl::ColorProbe::new()?,
            colors: [[0.; 3]; 4],
        })
    }

    pub(super) fn repaint(&mut self, host: &HtmlElement, palette: ShapeScenePalette) {
        self.colors = std::array::from_fn(|i| {
            let value = if palette == ShapeScenePalette::Cojeev {
                host.computed(TONES[i])
            } else {
                String::new()
            };
            self.probe.resolve_rgb(value.trim(), palette.colors()[i])
        });
    }

    pub(super) fn draw(
        &self,
        material: SculptureMaterial,
        tilt: [f32; 2],
        clock: f32,
        moving: bool,
    ) -> DrawOutcome {
        let r = &self.resources;
        let gl = &r.gl;
        let u = &self.uniforms;
        let (width, height) = (r.canvas.width() as i32, r.canvas.height() as i32);
        let aspect = width as f32 / height as f32;
        let half = 3.05_f32.max(3.05 / aspect);
        gl.uniform2f(u.get("extent"), half * aspect, half);
        gl.uniform2f(u.get("tilt"), tilt[0], tilt[1]);
        gl.uniform1f(u.get("clockTime"), clock);
        gl.uniform1i(u.get("catcher"), 0);
        for depth in [true, false] {
            gl.uniform1i(u.get("depthPass"), i32::from(depth));
            if depth {
                gl.bind_texture(Gl::TEXTURE_2D, None);
                gl.bind_framebuffer(Gl::FRAMEBUFFER, r.framebuffer.as_ref());
                gl.viewport(0, 0, MAP, MAP);
            } else {
                gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
                gl.bind_texture(Gl::TEXTURE_2D, r.depth.as_ref());
                gl.viewport(0, 0, width, height);
            }
            gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
            for (i, &count) in self.counts.iter().enumerate() {
                let (mut position, mut angles) = PLACEMENTS[i];
                if moving {
                    position[1] += (clock * 0.65 + i as f32 * 1.8).sin() * 0.07;
                    angles[2] += (clock * 0.4 + i as f32).sin() * 0.035;
                }
                if !depth {
                    let finish = match material {
                        SculptureMaterial::Grain => 0,
                        SculptureMaterial::Glazed => 1,
                        SculptureMaterial::Ripple => 2,
                        SculptureMaterial::Clay => 3,
                        SculptureMaterial::Mixed => (i % 4) as i32,
                    };
                    gl.uniform1i(u.get("finish"), finish);
                    gl.uniform3fv_with_f32_array(u.get("color"), &self.colors[i % 4]);
                }
                gl.uniform4fv_with_f32_array(u.get("placement"), &position);
                gl.uniform3fv_with_f32_array(u.get("angles"), &angles);
                gl.bind_vertex_array(r.arrays.get(i));
                gl.draw_elements_with_i32(Gl::TRIANGLES, count, Gl::UNSIGNED_SHORT, 0);
            }
        }
        gl.enable(Gl::BLEND);
        gl.uniform1i(u.get("catcher"), 1);
        gl.bind_vertex_array(r.arrays.last());
        gl.draw_elements_with_i32(Gl::TRIANGLES, 6, Gl::UNSIGNED_SHORT, 0);
        gl.disable(Gl::BLEND);
        if gl.is_context_lost() {
            DrawOutcome::ContextLost
        } else {
            DrawOutcome::Drawn
        }
    }
}
