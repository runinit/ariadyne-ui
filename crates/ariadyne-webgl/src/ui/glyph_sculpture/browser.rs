use super::*;
use crate::motion::browser::{
    dom::{self, ElementExt},
    priority,
};
use crate::ui::sculpture_core::SculptureGrid;
use std::cell::{Cell, OnceCell, RefCell};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{
    Blob, CanvasRenderingContext2d, Element as WebElement, Event, HtmlCanvasElement, ImageBitmap,
    PointerEvent, Window,
};

fn context(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    crate::ui::living_shader::gl::context_2d_readback(canvas)
}

/// Import a local GLB, SVG, PNG or JPEG. Images become sampled luminance reliefs.
pub async fn load_sculpture_file(file: &Blob) -> Result<SculptureGeometry, String> {
    if file.size() <= 0. || file.size() > SCULPTURE_MAX_FILE_BYTES as f64 {
        return Err(SIZE_ERROR.into());
    }
    let buffer = file
        .array_buffer()
        .await
        .map_err(|_| "The file could not be read.")?;
    if let Some(mesh) = parse_asset(&js_sys::Uint8Array::new(&buffer).to_vec())? {
        return Ok(mesh);
    }
    let bitmap = dom::window()
        .and_then(|window| window.create_image_bitmap_with_blob(file).ok())
        .ok_or("This browser cannot import images. Use a GLB or SVG instead.")?
        .await
        .and_then(|value| value.dyn_into::<ImageBitmap>())
        .map_err(|_| "The image could not be decoded. Try another PNG or JPEG.")?;
    let result = sample_image(&bitmap);
    bitmap.close();
    result
}

fn sample_image(bitmap: &ImageBitmap) -> Result<SculptureGeometry, String> {
    let canvas = dom::document()
        .and_then(|doc| doc.create_element("canvas").ok())
        .and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok())
        .ok_or(IMAGE_ERROR)?;
    let (w, h) = (bitmap.width().min(144), bitmap.height().min(144));
    canvas.set_width(w);
    canvas.set_height(h);
    let pixels = context(&canvas).and_then(|ctx| {
        ctx.draw_image_with_image_bitmap_and_dw_and_dh(bitmap, 0., 0., w.into(), h.into())
            .ok()?;
        ctx.get_image_data(0., 0., w.into(), h.into()).ok()
    });
    canvas.set_width(1);
    canvas.set_height(1);
    let data = pixels.ok_or(IMAGE_ERROR)?.data();
    let mut mesh = sculpture_from_pixels(w as usize, h as usize, &data.0, 0.22)?;
    let aspect = (bitmap.width() as f64 / bitmap.height() as f64) / (w as f64 / h as f64);
    for point in mesh.positions.as_mut_slice().as_chunks_mut::<3>().0 {
        point[0] = (point[0] as f64 * aspect.min(1.)) as f32;
        point[1] = (point[1] as f64 / aspect.max(1.)) as f32;
    }
    sculpture_geometry(&SculptureGeometryInput {
        normals: None,
        ..mesh.into()
    })
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Configuration {
    pub(super) options: SurfaceOptions,
    pub(super) view: View,
    pub(super) run: bool,
    pub(super) visible: bool,
    pub(super) pointer: bool,
    pub(super) speed: f64,
}

pub(super) fn use_canvas(
    mesh: Memo<Result<Rc<SculptureGeometry>, String>>,
    mut renderer: Signal<&'static str>,
    config: Configuration,
    tone: GlyphTone,
) -> Callback<MountedEvent> {
    let mut canvas = use_signal(|| None::<HtmlCanvasElement>);
    let mut runtime = use_hook(|| CopyValue::new(None::<Runtime>));
    let report = use_callback(move |name: &'static str| {
        if renderer.try_read().is_ok_and(|r| *r != name) {
            let _ = renderer.try_write().map(|mut r| *r = name);
        }
    });
    use_effect(use_reactive((&config, &tone), move |(config, _)| {
        let (Some(canvas), Ok(mesh)) = (canvas(), mesh()) else {
            runtime.set(None);
            return;
        };
        if let Some(active) = runtime.peek().as_ref()
            && Rc::ptr_eq(&active.driver.mesh, &mesh)
            && active.driver.canvas == canvas
        {
            active.driver.configure(config);
            return;
        }
        runtime.set(None);
        let next = Runtime::new(canvas, mesh, config, report);
        report.call(if next.is_some() {
            "pending"
        } else {
            "fallback"
        });
        runtime.set(next);
    }));
    use_callback(move |event: MountedEvent| {
        if let Some(el) = event.data().downcast::<WebElement>() {
            let _ = canvas
                .try_write()
                .map(|mut slot| *slot = el.clone().dyn_into().ok());
        }
    })
}

struct Runtime {
    _resume: priority::DecorativeResumeGuard,
    _visibility: dom::VisibilityChangeGuard,
    _listeners: Vec<dom::Listener>,
    _resize: Option<dom::Resizes>,
    _theme: dom::ThemeObserver,
    driver: Rc<Driver>,
}

struct Driver {
    window: Window,
    host: WebElement,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    mesh: Rc<SculptureGeometry>,
    report: Callback<&'static str>,
    config: Cell<Configuration>,
    raf: OnceCell<Closure<dyn FnMut(f64)>>,
    frame: Cell<Option<i32>>,
    lost: Cell<bool>,
    painted: Cell<bool>,
    adaptive_sampling: Cell<Option<bool>>,
    grid: Cell<SculptureGrid>,
    ratio: Cell<f64>,
    font_size: Cell<f64>,
    ink: RefCell<String>,
    last: Cell<f64>,
    elapsed: Cell<f64>,
    pointer: Cell<(f64, f64)>,
    tilt: Cell<(f64, f64)>,
}

impl Runtime {
    fn new(
        canvas: HtmlCanvasElement,
        mesh: Rc<SculptureGeometry>,
        config: Configuration,
        report: Callback<&'static str>,
    ) -> Option<Self> {
        let window = dom::window()?;
        let driver = Rc::new(Driver {
            window: window.clone(),
            host: canvas.parent_element()?,
            ctx: context(&canvas)?,
            canvas: canvas.clone(),
            mesh,
            report,
            config: Cell::new(config),
            raf: OnceCell::new(),
            frame: Cell::new(None),
            lost: Cell::new(false),
            painted: Cell::new(false),
            adaptive_sampling: Cell::new(None),
            grid: Cell::new(glyph_grid(1., 1., config.options.cell_size)),
            ratio: Cell::new(1.),
            font_size: Cell::new(0.),
            ink: RefCell::default(),
            last: Cell::new(0.),
            elapsed: Cell::new(0.),
            pointer: Cell::default(),
            tilt: Cell::default(),
        });
        let weak = Rc::downgrade(&driver);
        driver.raf.get_or_init(|| {
            Closure::new(move |now: f64| {
                if let Some(driver) = weak.upgrade() {
                    driver.draw(now);
                }
            })
        });
        let d = driver.clone();
        let resize = dom::Resizes::new(move |_| d.resize());
        if let Some(observer) = &resize {
            observer.observe(&driver.host);
        }
        let d = driver.clone();
        let theme = dom::ThemeObserver::new(&driver.host, move || d.repaint());
        let hover = dom::media("(any-hover: hover) and (any-pointer: fine)");
        let d = driver.clone();
        let pointer = dom::listen(&window, "pointermove", move |event: PointerEvent| {
            let config = d.config.get();
            if !config.run
                || !config.pointer
                || event.pointer_type() == "touch"
                || !hover.as_ref().is_some_and(|query| query.matches())
            {
                return;
            }
            let rect = d.host.get_bounding_client_rect();
            if rect.width() <= 0. || rect.height() <= 0. {
                return;
            }
            let (x, y) = dom::position(&event);
            let x = (x - rect.left()) / rect.width();
            let y = (y - rect.top()) / rect.height();
            d.pointer
                .set(if (0.0..=1.).contains(&x) && (0.0..=1.).contains(&y) {
                    ((x * 2. - 1.) * 0.3, (y * 2. - 1.) * 0.2)
                } else {
                    (0., 0.)
                });
        });
        let d = driver.clone();
        let resized = dom::listen(&window, "resize", move |_: Event| d.resize());
        let d = driver.clone();
        let visibility = dom::on_visibility_change(move || {
            d.cancel();
            d.request();
        });
        let d = driver.clone();
        let lost = dom::listen_active(&canvas, "contextlost", move |event: Event| {
            event.prevent_default();
            d.lost.set(true);
            d.cancel();
            d.report.call("fallback");
        });
        let d = driver.clone();
        let restored = dom::listen(&canvas, "contextrestored", move |_: Event| {
            d.lost.set(false);
            d.painted.set(false);
            d.resize();
        });
        let resume_driver = driver.clone();
        let resume = priority::on_decorative_resume(move || {
            resume_driver.last.set(0.);
            resume_driver.request();
        });
        driver.resize();
        Some(Self {
            _resume: resume,
            _visibility: visibility,
            _listeners: vec![pointer, resized, lost, restored],
            _resize: resize,
            _theme: theme,
            driver,
        })
    }
}

impl Driver {
    fn configure(&self, config: Configuration) {
        let prev = self.config.replace(config);
        if !config.pointer || !config.run {
            self.pointer.set((0., 0.));
        }
        self.cancel();
        let grid_changed = prev.options.kind != config.options.kind
            || (prev.options.cell_size - config.options.cell_size).abs() > f64::EPSILON
            || (prev.options.grain_size - config.options.grain_size).abs() > f64::EPSILON;
        if grid_changed || !self.painted.get() {
            self.resize();
        } else {
            self.request();
        }
    }

    fn cancel(&self) {
        if let Some(id) = self.frame.take() {
            let _ = self.window.cancel_animation_frame(id);
        }
        self.last.set(0.);
    }

    fn visible(&self) -> bool {
        !self.lost.get()
            && self.config.get().visible
            && !priority::decorative_yielded()
            && !dom::hidden()
    }

    fn request(&self) {
        if self.frame.get().is_none()
            && self.visible()
            && let Some(raf) = self.raf.get()
        {
            self.frame.set(
                self.window
                    .request_animation_frame(raf.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn resize(&self) {
        let rect = self.host.get_bounding_client_rect();
        let (w, h) = (rect.width().max(1.), rect.height().max(1.));
        let ratio = self
            .window
            .device_pixel_ratio()
            .min(2.)
            .min(2048. / w.max(h))
            .min((1_500_000. / (w * h)).sqrt());
        self.ratio.set(ratio);
        let width = (w * ratio).floor().max(1.) as u32;
        let height = (h * ratio).floor().max(1.) as u32;
        if self.canvas.width() != width || self.canvas.height() != height {
            self.canvas.set_width(width);
            self.canvas.set_height(height);
        }
        let o = self.config.get().options;
        self.grid.set(match o.kind {
            SurfaceKind::Glyph => glyph_grid(w, h, o.cell_size),
            SurfaceKind::Dither => {
                sculpture_grid(w, h, sculpture_number(Some(o.grain_size), 3., 1.5, 9.))
            }
            SurfaceKind::Ink => sculpture_grid(w, h, 1.5),
        });
        self.repaint();
    }

    fn repaint(&self) {
        self.ink.replace(self.host.computed("color"));
        self.request();
    }

    fn draw(&self, now: f64) {
        self.frame.set(None);
        if !self.visible() {
            self.last.set(0.);
            return;
        }
        let c = self.config.get();
        let last = self.last.get();
        if c.run && last != 0. && now - last < 32. {
            self.request();
            return;
        }
        let mut elapsed = self.elapsed.get();
        let (mut x, mut y) = self.tilt.get();
        if c.run {
            if last != 0. {
                elapsed += (now - last).min(70.) / 1000. * c.speed;
                self.elapsed.set(elapsed);
            }
            let (px, py) = self.pointer.get();
            x += (px - x) * 0.18;
            y += (py - y) * 0.18;
            self.tilt.set((x, y));
        }
        self.last.set(now);
        let frame = rasterize_sculpture(
            &self.mesh,
            self.grid.get(),
            c.view.yaw + (elapsed * 0.42).sin() * 0.4 + x,
            c.view.pitch + (elapsed * 0.31).sin() * 0.12 + y,
            c.view.zoom,
        );
        self.paint(&frame, c.options);
        if !self.painted.replace(true) {
            self.report.call("canvas2d");
        }
        if c.run {
            self.request();
        }
    }

    fn paint(&self, frame: &SculptureFrame, options: SurfaceOptions) {
        let adaptive = frame.sampling > 1.;
        if self.adaptive_sampling.replace(Some(adaptive)) != Some(adaptive) {
            self.canvas
                .attr("data-sampling", if adaptive { "adaptive" } else { "full" });
        }
        let g = frame.grid;
        let ratio = self.ratio.get();
        let ctx = &self.ctx;
        let _ = ctx.set_transform(ratio, 0., 0., ratio, 0., 0.);
        ctx.clear_rect(0., 0., g.width, g.height);
        ctx.set_fill_style_str(&self.ink.borrow());
        ctx.set_global_alpha(1.);
        if options.kind == SurfaceKind::Glyph {
            let chars = sculpture_characters(frame, options.glyph_set, options.edge_matching);
            let font_size = g.cell_height * 0.94;
            if (self.font_size.get() - font_size).abs() > 1e-6 {
                self.font_size.set(font_size);
                ctx.set_font(&format!(
                    "600 {font_size}px ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
                ));
                ctx.set_text_align("center");
                ctx.set_text_baseline("middle");
            }
            for (i, ch) in chars.into_iter().enumerate() {
                if ch != ' ' {
                    let _ = ctx.fill_text(
                        ch.encode_utf8(&mut [0; 4]),
                        ((i % g.columns) as f64 + 0.5) * g.cell_width,
                        ((i / g.columns) as f64 + 0.5) * g.cell_height,
                    );
                }
            }
        } else {
            ctx.begin_path();
            for (y, row) in options.marks(frame).chunks(g.columns).enumerate() {
                let mut x = 0;
                while x < row.len() {
                    if row[x] == 0 {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < row.len() && row[x] != 0 {
                        x += 1;
                    }
                    ctx.rect(
                        start as f64 * g.cell_width,
                        y as f64 * g.cell_height,
                        (x - start) as f64 * g.cell_width + 0.25,
                        g.cell_height + 0.25,
                    );
                }
            }
            ctx.fill();
        }
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.cancel();
        self.ctx.clear_rect(
            0.,
            0.,
            self.canvas.width().into(),
            self.canvas.height().into(),
        );
        self.canvas.set_width(1);
        self.canvas.set_height(1);
    }
}
