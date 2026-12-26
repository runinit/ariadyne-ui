//! Intersection and motion preferences come from the shared motion hook.

use super::{SceneShape, SculptureMaterial, ShapeScenePalette, State, gpu::Engine};
use crate::motion::{Mount, browser::dom, use_behaviour, use_motion_visibility};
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
    scene: Scene,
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
    failed: Cell<bool>,
    dirty_size: Cell<bool>,
    dirty_theme: Cell<bool>,
    painted: Cell<bool>,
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
        self.engine.take();
        self.canvas.remove();
    }

    fn fallback(&self) {
        if !self.failed.get() {
            self.release();
            self.report.call(State::Fallback);
        }
    }

    fn visible(&self) -> bool {
        !self.failed.get() && self.options.get().visible && !dom::hidden()
    }

    fn request(self: &Rc<Self>) {
        if !self.visible() || self.frame.get().is_some() {
            return;
        }
        if !self.options.get().moving {
            self.draw(0.);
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
            None => self.fallback(),
            Some(false) => self.cancel(),
            Some(true) => {
                if !self.painted.replace(true) {
                    self.report.call(State::Webgl);
                }
                if options.moving {
                    self.request();
                }
            }
        }
    }

    fn paint(&self, options: Options) -> Option<bool> {
        let mut current = self.engine.borrow_mut();
        if self.dirty_size.replace(false) {
            let rect = self.host.get_bounding_client_rect();
            if rect.width() <= 0. || rect.height() <= 0. {
                self.dirty_size.set(true);
                return Some(false);
            }
            let ratio = dom::window()?.device_pixel_ratio().min(1.5);
            self.canvas.set_width((rect.width() * ratio).max(1.) as u32);
            self.canvas
                .set_height((rect.height() * ratio).max(1.) as u32);
        }
        if current.is_none() {
            let surface = self
                .host
                .query_selector("[data-slot='shape-scene-surface']")
                .ok()??;
            surface.append_child(&self.canvas).ok()?;
            *current = Some(Engine::new(&self.canvas, &self.scene.pieces)?);
        }
        let engine = current.as_mut()?;
        if self.dirty_theme.replace(false) {
            engine.repaint(&self.host, self.scene.palette);
        }
        let clock = if options.quiet {
            0.
        } else {
            self.elapsed.get() as f32
        };
        engine.draw(self.scene.material, self.tilt.get(), clock, options.moving)?;
        Some(true)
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
        let (x, y) = dom::position(&event);
        self.target.set([
            (((y - rect.top()) / rect.height() * 2. - 1.).clamp(-1., 1.) * 0.1) as f32,
            (((x - rect.left()) / rect.width() * 2. - 1.).clamp(-1., 1.) * 0.16) as f32,
        ]);
        self.request();
    }
}

struct Handle {
    stage: Rc<Stage>,
    _listeners: Vec<dom::Listener>,
    _resize: Option<dom::Resizes>,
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
            scene,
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
            failed: Cell::default(),
            dirty_theme: Cell::new(true),
            dirty_size: Cell::new(true),
            painted: Cell::default(),
        });
        let lost = stage.clone();
        let visible = stage.clone();
        let pointer = stage.clone();
        let leave = stage.clone();
        let theme = stage.clone();
        let mut listeners = vec![
            dom::listen_active(&stage.canvas, "webglcontextlost", move |event: Event| {
                event.prevent_default();
                lost.fallback();
            }),
            dom::listen(&document, "visibilitychange", move |_: Event| {
                visible.cancel();
                visible.request();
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
            dom::listen(&window, "cojeev:appearancechange", move |_: Event| {
                theme.dirty_theme.set(true);
                theme.request();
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
        let size = stage.clone();
        let resize = dom::Resizes::new(move |_| {
            size.dirty_size.set(true);
            size.request();
        });
        if let Some(observer) = &resize {
            observer.observe(&stage.host);
        }
        stage.request();
        Some(Self {
            stage,
            _listeners: listeners,
            _resize: resize,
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
    let ready = owner.read().as_ref().is_none_or(|h| h.stage.scene == scene);
    use_effect(use_reactive((&scene, &options), move |(scene, options)| {
        let Some(host) = host() else { return };
        let Ok(mut current) = owner.try_write() else {
            return;
        };
        if let Some(handle) = current.as_ref()
            && handle.stage.host == host
            && handle.stage.scene == scene
        {
            let stage = &handle.stage;
            stage.cancel();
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
