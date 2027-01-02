//! Intersection and motion preferences come from the shared motion hook.

use super::{
    SceneShape, SculptureMaterial, ShapeScenePalette, State,
    gpu::{DrawOutcome, Engine},
};
use crate::motion::{
    Mount,
    browser::{dom, priority},
    use_behaviour, use_motion_visibility,
};
use dioxus::prelude::*;
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Event, HtmlCanvasElement, HtmlElement, MediaQueryList, PointerEvent};

#[derive(Clone, PartialEq)]
struct Scene {
    pieces: Vec<SceneShape>,
    palette: ShapeScenePalette,
    material: SculptureMaterial,
}

#[derive(Clone, Copy, PartialEq)]
struct Options {
    visible: bool,
    quiet: bool,
    moving: bool,
    interactive: bool,
}

struct Stage {
    pieces: Vec<SceneShape>,
    palette: Cell<ShapeScenePalette>,
    material: Cell<SculptureMaterial>,
    host: HtmlElement,
    canvas: HtmlCanvasElement,
    engine: RefCell<Option<Engine>>,
    options: Cell<Options>,
    report: Callback<State>,
    hover: Option<MediaQueryList>,
    target: Cell<[f32; 2]>,
    tilt: Cell<[f32; 2]>,
    frame: Cell<Option<i32>>,
    callback: OnceCell<Closure<dyn FnMut(f64)>>,
    previous: Cell<f64>,
    elapsed: Cell<f64>,
    lost: Cell<bool>,
    failed: Cell<bool>,
    dirty_size: Cell<bool>,
    dirty_theme: Cell<bool>,
    painted: Cell<bool>,
}

enum Paint {
    Drawn,
    Skipped,
    Lost,
    Failed,
}

impl Stage {
    fn cancel(&self) {
        if let Some(id) = self.frame.take()
            && let Some(window) = dom::window()
        {
            let _ = window.cancel_animation_frame(id);
        }
        self.previous.set(0.);
    }

    fn release(&self) {
        self.failed.set(true);
        self.cancel();
        self.canvas.remove();
        self.engine.take();
    }

    fn fallback(&self) {
        if !self.failed.get() {
            self.release();
            self.report.call(State::Fallback);
        }
    }

    fn lose(&self) {
        if self.failed.get() || self.lost.replace(true) {
            return;
        }
        self.cancel();
        // Keep the canvas attached so `webglcontextrestored` fires on it.
        self.engine.take();
        self.painted.set(false);
        self.dirty_size.set(true);
        self.dirty_theme.set(true);
        self.report.call(State::Fallback);
    }

    fn restore(self: &Rc<Self>) {
        if self.failed.get() {
            return;
        }
        self.lost.set(false);
        self.painted.set(false);
        self.dirty_size.set(true);
        self.dirty_theme.set(true);
        self.request();
    }

    fn visible(&self) -> bool {
        !self.failed.get()
            && !self.lost.get()
            && self.options.get().visible
            && !priority::decorative_yielded()
            && !dom::hidden()
    }

    fn request(self: &Rc<Self>) {
        if !self.visible() || self.frame.get().is_some() {
            return;
        }
        let callback = self.callback.get_or_init(|| {
            let weak = Rc::downgrade(self);
            Closure::new(move |time: f64| {
                if let Some(stage) = weak.upgrade() {
                    stage.frame.set(None);
                    stage.draw(time);
                }
            })
        });
        self.frame.set(dom::window().and_then(|window| {
            window
                .request_animation_frame(callback.as_ref().unchecked_ref())
                .ok()
        }));
        if self.frame.get().is_none() {
            self.fallback();
        }
    }

    fn draw(self: &Rc<Self>, time: f64) {
        if !self.visible() {
            self.previous.set(0.);
            return;
        }
        let options = self.options.get();
        let last = self.previous.replace(time);
        let delta = if last > 0. {
            ((time - last) / 1000.).min(0.05)
        } else {
            0.
        };
        let damping = if options.moving {
            self.elapsed.set(self.elapsed.get() + delta);
            1. - (-delta.max(1. / 60.) * 18.).exp() as f32
        } else {
            1.
        };
        let mut tilt = self.tilt.get();
        for (axis, target) in tilt.iter_mut().zip(self.target.get()) {
            *axis += (target - *axis) * damping;
        }
        self.tilt.set(tilt);
        match self.paint(options) {
            Paint::Failed => self.fallback(),
            Paint::Lost => self.lose(),
            Paint::Skipped => self.cancel(),
            Paint::Drawn => {
                if !self.painted.replace(true) {
                    self.report.call(State::Webgl);
                }
                if options.moving {
                    self.request();
                }
            }
        }
    }

    fn paint(&self, options: Options) -> Paint {
        let mut current = self.engine.borrow_mut();
        if self.dirty_size.replace(false) {
            let rect = self.host.get_bounding_client_rect();
            if rect.width() <= 0. || rect.height() <= 0. {
                self.dirty_size.set(true);
                return Paint::Skipped;
            }
            let Some(window) = dom::window() else {
                return Paint::Failed;
            };
            let ratio = window.device_pixel_ratio().min(1.5);
            let size =
                crate::ui::living_shader::shader_resolution(rect.width(), rect.height(), ratio);
            if self.canvas.width() != size.width || self.canvas.height() != size.height {
                self.canvas.set_width(size.width);
                self.canvas.set_height(size.height);
            }
        }
        if current.is_none() {
            if !self.canvas.is_connected() {
                let Some(surface) = self
                    .host
                    .query_selector("[data-slot='shape-scene-surface']")
                    .ok()
                    .flatten()
                else {
                    return Paint::Failed;
                };
                if surface.append_child(&self.canvas).is_err() {
                    return Paint::Failed;
                }
            }
            let Some(engine) = Engine::new(&self.canvas, &self.pieces) else {
                return Paint::Failed;
            };
            *current = Some(engine);
        }
        let Some(engine) = current.as_mut() else {
            return Paint::Failed;
        };
        if self.dirty_theme.replace(false) {
            engine.repaint(&self.host, self.palette.get());
        }
        let clock = if options.quiet {
            0.
        } else {
            self.elapsed.get() as f32
        };
        match engine.draw(self.material.get(), self.tilt.get(), clock, options.moving) {
            DrawOutcome::Drawn => Paint::Drawn,
            DrawOutcome::ContextLost => Paint::Lost,
        }
    }

    fn reset(&self) {
        self.target.set([0.; 2]);
        self.tilt.set([0.; 2]);
    }

    fn pointer(self: &Rc<Self>, event: PointerEvent) {
        if !self.visible()
            || !self.options.get().interactive
            || event.pointer_type() == "touch"
            || !self.hover.as_ref().is_some_and(MediaQueryList::matches)
        {
            return;
        }
        let rect = self.host.get_bounding_client_rect();
        if rect.width() <= 0. || rect.height() <= 0. {
            return;
        }
        let (x, y) = dom::position(&event);
        self.target.set([
            (((y - rect.top()) / rect.height() * 2. - 1.).clamp(-1., 1.) * 0.1) as f32,
            (((x - rect.left()) / rect.width() * 2. - 1.).clamp(-1., 1.) * 0.16) as f32,
        ]);
        self.request();
    }
}

struct Handle {
    _resume: priority::DecorativeResumeGuard,
    _visibility: dom::VisibilityChangeGuard,
    stage: Rc<Stage>,
    _listeners: Vec<dom::Listener>,
    _resize: Option<dom::Resizes>,
    _theme: dom::ThemeObserver,
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.stage.release();
    }
}

impl Handle {
    fn attach(
        host: HtmlElement,
        scene: Scene,
        options: Options,
        report: Callback<State>,
    ) -> Option<Self> {
        let window = dom::window()?;
        let document = dom::document()?;
        let canvas: HtmlCanvasElement = document.create_element("canvas").ok()?.dyn_into().ok()?;
        canvas
            .set_attribute("data-slot", "shape-scene-canvas")
            .ok()?;
        canvas.set_attribute("aria-hidden", "true").ok()?;
        let stage = Rc::new(Stage {
            pieces: scene.pieces,
            palette: Cell::new(scene.palette),
            material: Cell::new(scene.material),
            host,
            canvas,
            report,
            options: Cell::new(options),
            hover: window
                .match_media("(any-hover: hover) and (any-pointer: fine)")
                .ok()
                .flatten(),
            engine: RefCell::default(),
            target: Cell::default(),
            tilt: Cell::default(),
            frame: Cell::default(),
            callback: OnceCell::new(),
            previous: Cell::default(),
            elapsed: Cell::default(),
            lost: Cell::default(),
            failed: Cell::default(),
            dirty_theme: Cell::new(true),
            dirty_size: Cell::new(true),
            painted: Cell::default(),
        });
        let lost = stage.clone();
        let restored = stage.clone();
        let visible = stage.clone();
        let pointer = stage.clone();
        let leave = stage.clone();
        let theme_stage = stage.clone();
        let win_resize = stage.clone();
        let mut listeners = vec![
            dom::listen_active(&stage.canvas, "webglcontextlost", move |event: Event| {
                event.prevent_default();
                lost.lose();
            }),
            dom::listen(&stage.canvas, "webglcontextrestored", move |_: Event| {
                restored.restore();
            }),
            dom::listen(&stage.host, "pointermove", move |event: PointerEvent| {
                pointer.pointer(event)
            }),
            dom::listen(&stage.host, "pointerleave", move |event: PointerEvent| {
                if event.pointer_type() != "touch" && leave.options.get().interactive {
                    leave.target.set([0.; 2]);
                    leave.request();
                }
            }),
            dom::listen(&window, "resize", move |_: Event| {
                win_resize.dirty_size.set(true);
                win_resize.request();
            }),
        ];
        if let Some(hover) = &stage.hover {
            let input = stage.clone();
            listeners.push(dom::listen(hover, "change", move |_: Event| {
                if !input.hover.as_ref().is_some_and(MediaQueryList::matches) {
                    input.reset();
                    input.request();
                }
            }));
        }
        let theme = dom::ThemeObserver::new(&stage.host, move || {
            theme_stage.dirty_theme.set(true);
            theme_stage.request();
        });
        let size = stage.clone();
        let resize = dom::Resizes::new(move |_| {
            size.dirty_size.set(true);
            size.request();
        });
        if let Some(observer) = &resize {
            observer.observe(&stage.host);
        }
        let visibility = dom::on_visibility_change(move || {
            visible.cancel();
            visible.request();
        });
        let resume_stage = stage.clone();
        let resume = priority::on_decorative_resume(move || {
            resume_stage.previous.set(0.);
            resume_stage.request();
        });
        stage.request();
        Some(Self {
            _resume: resume,
            _visibility: visibility,
            stage,
            _listeners: listeners,
            _resize: resize,
            _theme: theme,
        })
    }
}

pub(super) fn use_scene(
    pieces: &[SceneShape],
    palette: ShapeScenePalette,
    material: SculptureMaterial,
    animate: bool,
    interactive: bool,
) -> (Mount, State) {
    let (visibility, stage) = use_motion_visibility();
    let stage = stage();
    let scene = Scene {
        pieces: pieces.to_vec(),
        palette,
        material,
    };
    let options = Options {
        visible: stage.in_view,
        quiet: !stage.enabled,
        moving: stage.enabled && animate,
        interactive: stage.enabled && interactive,
    };
    let mut status = use_signal(|| State::Pending);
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
    let ready = owner
        .read()
        .as_ref()
        .is_none_or(|h| h.stage.pieces == scene.pieces);
    use_effect(use_reactive((&scene, &options), move |(scene, options)| {
        let Some(host) = host() else { return };
        let Ok(mut current) = owner.try_write() else {
            return;
        };
        if let Some(handle) = current.as_ref()
            && handle.stage.host == host
            && handle.stage.pieces == scene.pieces
        {
            let stage = &handle.stage;
            stage.cancel();
            if stage.palette.replace(scene.palette) != scene.palette {
                stage.dirty_theme.set(true);
            }
            stage.material.set(scene.material);
            stage.options.set(options);
            if !options.interactive {
                stage.reset();
            }
            stage.request();
            return;
        }
        *current = None;
        report.call(State::Pending);
        *current = Handle::attach(host, scene, options, report);
        if current.is_none() {
            report.call(State::Fallback);
        }
    }));
    let state = status();
    (mount, if ready { state } else { State::Pending })
}
