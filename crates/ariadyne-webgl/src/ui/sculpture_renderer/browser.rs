//! The stage owns one visible animation loop and one replaceable GPU engine.

use super::gpu::Engine;
use crate::motion::{
    Mount,
    browser::{dom, frame, priority},
    use_behaviour, use_motion_visibility,
};
use crate::ui::{
    MaterialEffect, SculptureRendererState as State, SculptureView,
    sculpture_core::{GlyphTone, SculptureGeometry, material_pixel_size},
};
use dioxus::prelude::*;
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Event, HtmlCanvasElement, HtmlElement, MediaQueryList, PointerEvent};

#[derive(Clone, Copy, PartialEq)]
struct Options {
    effect: MaterialEffect,
    tone: GlyphTone,
    view: SculptureView,
    speed: f64,
    visible: bool,
    quiet: bool,
    run: bool,
    respond: bool,
}

fn same_pipeline(a: MaterialEffect, b: MaterialEffect) -> bool {
    match (a, b) {
        (MaterialEffect::Particle { count: a, .. }, MaterialEffect::Particle { count: b, .. }) => {
            a == b
        }
        _ => std::mem::discriminant(&a) == std::mem::discriminant(&b),
    }
}

struct Stage {
    host: HtmlElement,
    canvas: HtmlCanvasElement,
    mesh: Rc<SculptureGeometry>,
    engine: RefCell<Option<Engine>>,
    options: Cell<Options>,
    report: Callback<State>,
    hover: Option<MediaQueryList>,
    pointer: Cell<Option<(f64, f64)>>,
    once_frame: RefCell<Option<frame::OnceHandle>>,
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

impl Stage {
    fn cancel(&self) {
        self.once_frame.borrow_mut().take();
        if let Some(id) = self.frame.take()
            && let Some(window) = dom::window()
        {
            let _ = window.cancel_animation_frame(id);
        }
        self.previous.set(0.);
    }

    fn fallback(&self) {
        self.cancel();
        self.failed.set(true);
        self.painted.set(false);
        self.engine.take();
        self.report.call(State::Fallback);
    }

    fn lose(&self) {
        if self.failed.get() || self.lost.replace(true) {
            return;
        }
        self.cancel();
        self.painted.set(false);
        self.engine.take();
        self.report.call(State::Fallback);
    }

    fn restore(self: &Rc<Self>) {
        if self.failed.get() {
            return;
        }
        self.lost.set(false);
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
        if !self.options.get().run {
            if self.once_frame.borrow().is_some() {
                return;
            }
            let weak = Rc::downgrade(self);
            let handle = frame::once(move |_| {
                if let Some(stage) = weak.upgrade() {
                    stage.once_frame.borrow_mut().take();
                    stage.draw(0.);
                }
            });
            *self.once_frame.borrow_mut() = Some(handle);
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
        let last = self.previous.get();
        if options.run && last > 0. && time - last < 32. {
            self.request();
            return;
        }
        let seconds = if last > 0. {
            ((time - last) / 1000.).min(1. / 30.)
        } else {
            1. / 30.
        };
        let dt = if options.run {
            seconds * options.speed
        } else {
            0.
        };
        self.previous.set(time);
        self.elapsed.set(self.elapsed.get() + dt);
        if self.paint(seconds, dt).is_none() {
            self.fallback();
            return;
        }
        if !self.painted.replace(true) {
            self.report.call(State::Webgl);
        }
        if options.run {
            self.request();
        }
    }

    fn paint(&self, seconds: f64, dt: f64) -> Option<()> {
        let options = self.options.get();
        let mut current = self.engine.borrow_mut();
        if current.is_none() {
            *current = Some(Engine::new(&self.canvas, &self.mesh, options.effect)?);
            self.dirty_theme.set(true);
            self.dirty_size.set(true);
        }
        let engine = current.as_mut()?;
        if self.dirty_size.replace(false) {
            let bounds = self.host.get_bounding_client_rect();
            engine.resize(material_pixel_size(
                bounds.width(),
                bounds.height(),
                dom::window()?.device_pixel_ratio(),
            ))?;
        }
        if self.dirty_theme.replace(false) {
            engine.repaint(&self.host);
        }
        engine.draw(options.view, seconds, self.elapsed.get(), dt)
    }

    fn leave(&self) {
        self.pointer.set(None);
        if let Some(engine) = self.engine.borrow_mut().as_mut() {
            engine.leave();
        }
    }

    fn update(self: &Rc<Self>, next: Options) {
        let old = self.options.replace(next);
        self.cancel();
        if old.tone != next.tone {
            self.dirty_theme.set(true);
        }
        if !next.respond || !next.visible {
            self.leave();
        }
        if let Some(engine) = self.engine.borrow_mut().as_mut() {
            engine.configure(next.effect, next.quiet, next.run);
        }
        self.request();
    }

    fn pointer(&self, event: PointerEvent) {
        if !self.visible()
            || !self.options.get().respond
            || event.pointer_type() == "touch"
            || !self.hover.as_ref().is_some_and(MediaQueryList::matches)
        {
            return;
        }
        let rect = self.host.get_bounding_client_rect();
        let (x, y) = dom::position(&event);
        let x = (x - rect.left()) / rect.width();
        let y = 1. - (y - rect.top()) / rect.height();
        if !(0. ..=1.).contains(&x) || !(0. ..=1.).contains(&y) {
            self.leave();
            return;
        }
        if let Some(engine) = self.engine.borrow_mut().as_mut() {
            let (dx, dy) = self
                .pointer
                .replace(Some((x, y)))
                .map_or((0.025, 0.01), |(px, py)| (x - px, y - py));
            engine.pointer(x, y, dx, dy);
        }
    }

    fn resize(self: &Rc<Self>) {
        self.dirty_size.set(true);
        self.request();
    }

    fn repaint(self: &Rc<Self>) {
        self.dirty_theme.set(true);
        self.request();
    }
}

struct Handle {
    _resume: priority::DecorativeResumeGuard,
    stage: Rc<Stage>,
    _listeners: Vec<dom::Listener>,
    _visibility: dom::VisibilityChangeGuard,
    _resize: Option<dom::Resizes>,
    _theme: dom::ThemeObserver,
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.stage.failed.set(true);
        self.stage.cancel();
        self.stage.engine.take();
    }
}

impl Handle {
    fn attach(
        host: HtmlElement,
        mesh: Rc<SculptureGeometry>,
        options: Options,
        report: Callback<State>,
    ) -> Option<Self> {
        let canvas = host
            .query_selector("canvas[data-slot='material-canvas']")
            .ok()??
            .dyn_into()
            .ok()?;
        let window = dom::window()?;
        let stage = Rc::new(Stage {
            host,
            canvas,
            mesh,
            options: Cell::new(options),
            report,
            hover: window
                .match_media("(any-hover: hover) and (any-pointer: fine)")
                .ok()
                .flatten(),
            engine: RefCell::default(),
            pointer: Cell::default(),
            once_frame: RefCell::default(),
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
        let blur = stage.clone();
        let size = stage.clone();
        let listeners = vec![
            dom::listen_active(&stage.canvas, "webglcontextlost", move |event: Event| {
                event.prevent_default();
                lost.lose();
            }),
            dom::listen(&stage.canvas, "webglcontextrestored", move |_: Event| {
                restored.restore();
            }),
            dom::listen(&window, "pointermove", move |event: PointerEvent| {
                pointer.pointer(event)
            }),
            dom::listen(&window, "blur", move |_: Event| blur.leave()),
            dom::listen(&window, "resize", move |_: Event| size.resize()),
        ];
        let visibility = dom::on_visibility_change(move || {
            visible.cancel();
            visible.leave();
            visible.request();
        });
        let size = stage.clone();
        let resize = dom::Resizes::new(move |_| size.resize());
        if let Some(observer) = &resize {
            observer.observe(&stage.host);
        }
        let theme_stage = stage.clone();
        let theme = dom::ThemeObserver::new(&stage.host, move || theme_stage.repaint());
        let resume_stage = stage.clone();
        let resume = priority::on_decorative_resume(move || {
            resume_stage.previous.set(0.);
            resume_stage.request();
        });
        stage.request();
        Some(Self {
            _resume: resume,
            stage,
            _listeners: listeners,
            _visibility: visibility,
            _resize: resize,
            _theme: theme,
        })
    }
}

pub(in crate::ui) fn use_stage(
    mesh: Option<Rc<SculptureGeometry>>,
    effect: MaterialEffect,
    tone: GlyphTone,
    view: SculptureView,
    speed: f64,
    paused: bool,
    tracking: bool,
) -> (Mount, State, bool) {
    let (visibility, stage) = use_motion_visibility();
    let stage = stage();
    let run = stage.enabled && !paused && speed > 0.;
    let options = Options {
        effect,
        tone,
        view,
        speed,
        visible: stage.in_view,
        quiet: !stage.enabled,
        run,
        respond: run && tracking,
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
    // A frame belongs to one surface only, even before the replacement effect runs.
    let ready = owner.read().as_ref().is_none_or(|handle| {
        mesh.as_ref() == Some(&handle.stage.mesh)
            && same_pipeline(handle.stage.options.get().effect, effect)
    });
    use_effect(use_reactive((&mesh, &options), move |(mesh, options)| {
        let Some(host) = host() else { return };
        let Ok(mut current) = owner.try_write() else {
            return;
        };
        if let Some(handle) = current.as_ref()
            && handle.stage.host == host
            && mesh.as_ref() == Some(&handle.stage.mesh)
            && same_pipeline(handle.stage.options.get().effect, options.effect)
        {
            handle.stage.update(options);
            return;
        }
        *current = None;
        report.call(State::Pending);
        if let Some(mesh) = mesh {
            *current = Handle::attach(host, mesh, options, report);
            if current.is_none() {
                report.call(State::Fallback);
            }
        }
    }));
    let status = status();
    let status = if ready { status } else { State::Pending };
    (
        mount,
        status,
        status == State::Webgl && run && stage.in_view,
    )
}
