//! Interactive editor for [`BentoGrid`] layouts with templates, swapping, seam resizing,
//! undo/redo history, top-layer edit feedback, and Rust/Dioxus RSX layout export.
//!
//! Exports [`BentoBuilder`] and [`BentoBuilderValue`]. Reuses the layout engine helpers from
//! [`super::bento_grid`].

use super::{
    BENTO_TEMPLATES, BentoGrid, BentoLayout, BentoSide, BentoTemplate, BentoTile, BentoVariant,
    Button, ButtonShape, ButtonSize, ButtonVariant, Icon, Input, NativeSelect, ScrollArea,
    ScrollAreaVariant, ScrollBar, ScrollOrientation, default_bento_content, export_bento,
    generate_bento, icons, resize_bento_seam, swap_bento_tiles, validate_bento,
};
use crate::{attributes::merge, motion::use_top_layer};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use web_sys::HtmlElement;
#[cfg(target_arch = "wasm32")]
use {
    crate::motion::{
        BROWSER,
        browser::dom::{self, Listener},
    },
    std::collections::HashMap,
    wasm_bindgen::JsCast,
    web_sys::{FocusOptions, HtmlElement},
};

static NEXT_BENTO_BUILDER_ID: AtomicUsize = AtomicUsize::new(1);

const ALL_SIDES: [BentoSide; 4] = [
    BentoSide::Left,
    BentoSide::Right,
    BentoSide::Top,
    BentoSide::Bottom,
];

fn side_name(side: BentoSide) -> &'static str {
    match side {
        BentoSide::Left => "left",
        BentoSide::Right => "right",
        BentoSide::Top => "top",
        BentoSide::Bottom => "bottom",
    }
}

#[cfg(target_arch = "wasm32")]
fn side_index(side: BentoSide) -> usize {
    match side {
        BentoSide::Left => 0,
        BentoSide::Right => 1,
        BentoSide::Top => 2,
        BentoSide::Bottom => 3,
    }
}

fn side_is_vertical(side: BentoSide) -> bool {
    matches!(side, BentoSide::Left | BentoSide::Right)
}

fn default_bento_layout() -> BentoLayout {
    let content = default_bento_content();
    let refs: Vec<(&str, &str)> = content
        .iter()
        .map(|(id, label)| (id.as_str(), label.as_str()))
        .collect();
    generate_bento(6, 4, 17, &refs, BentoTemplate::Editorial).unwrap_or_else(|_| BentoLayout {
        columns: 6,
        rows: 4,
        seed: 17,
        tiles: Vec::new(),
    })
}

fn tile_content_refs(tiles: &[BentoTile]) -> Vec<(&str, &str)> {
    tiles
        .iter()
        .map(|tile| (tile.id.as_str(), tile.label.as_str()))
        .collect()
}

fn viewport_size() -> (f64, f64) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            let width = window
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1280.0);
            let height = window
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(720.0);
            return (width, height);
        }
    }
    (1280.0, 720.0)
}

fn feedback_position(x: f64, y: f64, viewport_width: f64, viewport_height: f64) -> (f64, f64) {
    let left = (x + 16.0).min(viewport_width - 268.0).max(12.0);
    let top = (y + 16.0).min(viewport_height - 156.0).max(12.0);
    (left, top)
}

fn reshape_seed(seed: i64) -> i64 {
    let next = (seed as u32)
        .wrapping_mul(1_664_525)
        .wrapping_add(1_013_904_223);
    i64::from(next)
}

fn randomize_seed(seed: i64) -> i64 {
    i64::from((seed as u32).wrapping_add(1))
}

fn tile_hint_text(coarse_pointer: bool) -> &'static str {
    if coarse_pointer {
        "Tap to select \u{00b7} Swap below"
    } else {
        "Drag to swap"
    }
}

#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn allows_tile_drag_swap(pointer_type: &str) -> bool {
    pointer_type != "touch"
}

/// Snapshot emitted by [`BentoBuilder`] after every completed edit or history change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BentoBuilderValue {
    /// Current validated rectangular partition.
    pub layout: BentoLayout,
    /// Selected visual treatment.
    pub variant: BentoVariant,
    /// Active template name (`Editorial`, `Dashboard`, `Gallery`, or `Showcase`).
    pub template: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HistoryEntry {
    layout: BentoLayout,
    variant: BentoVariant,
    template: BentoTemplate,
}

impl HistoryEntry {
    fn to_value(&self) -> BentoBuilderValue {
        BentoBuilderValue {
            layout: self.layout.clone(),
            variant: self.variant,
            template: self.template.as_str().to_string(),
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq)]
enum Gesture {
    Swap {
        id: String,
        pointer: i32,
        x: f64,
        y: f64,
    },
    Resize {
        id: String,
        side: BentoSide,
        pointer: i32,
    },
}

impl Gesture {
    fn kind(&self) -> &'static str {
        match self {
            Self::Swap { .. } => "swap",
            Self::Resize { .. } => "resize",
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn pointer_id(&self) -> i32 {
        match self {
            Self::Swap { pointer, .. } | Self::Resize { pointer, .. } => *pointer,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct EditFeedback {
    message: String,
    x: f64,
    y: f64,
}

#[cfg(target_arch = "wasm32")]
fn mounted_html_element(event: &MountedEvent) -> Option<HtmlElement> {
    event
        .data()
        .downcast::<web_sys::Element>()
        .and_then(|el| el.clone().dyn_into::<HtmlElement>().ok())
}

#[cfg(target_arch = "wasm32")]
fn focus_without_scroll(el: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = el.focus_with_options(&options);
}

#[cfg(target_arch = "wasm32")]
fn copy_text_to_clipboard(text: String, mut notice: Signal<String>) {
    let anchor = dom::document()
        .and_then(|d| d.active_element())
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
        .or_else(|| dom::document().and_then(|d| d.body()));
    spawn(async move {
        let ok = match anchor {
            Some(el) => crate::motion::browser::clipboard::copy(&el, &text).await,
            None => false,
        };
        let _ = notice.try_write().map(|mut msg| {
            *msg = if ok {
                "Layout copied with your content and chosen treatment.".to_string()
            } else {
                "Clipboard unavailable. Allow clipboard access and try again.".to_string()
            };
        });
    });
}

/// Interactive editor for [`BentoGrid`] layouts with templates, drag-to-swap, seam resizing,
/// undo/redo history, and code export.
#[component]
pub fn BentoBuilder(
    /// Optional starting layout. When omitted, generates the default 6×4 Editorial partition.
    #[props(default)]
    initial_layout: Option<BentoLayout>,
    /// Initial visual treatment; later changes update the treatment without replacing the edited layout.
    #[props(default)]
    initial_variant: ReadSignal<BentoVariant>,
    /// Called with the updated [`BentoBuilderValue`] after each completed edit or history change.
    #[props(default)]
    on_change: Option<EventHandler<BentoBuilderValue>>,
    /// Keydown handler forwarded alongside the builder's Escape cancellation handler.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Extra attributes forwarded to the root element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let uid = use_hook(|| {
        format!(
            "bento-builder-{}",
            NEXT_BENTO_BUILDER_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let initial_entry = use_hook(|| HistoryEntry {
        layout: initial_layout.unwrap_or_else(default_bento_layout),
        variant: *initial_variant.peek(),
        template: BentoTemplate::Editorial,
    });
    let initial_tile = initial_entry.layout.tiles.first();
    let mut history = use_signal(|| vec![initial_entry.clone()]);
    let mut cursor = use_signal(|| 0usize);
    let mut last_variant = use_hook(|| CopyValue::new(initial_entry.variant));

    let mut selected = use_signal(|| initial_tile.map(|t| t.id.clone()).unwrap_or_default());
    let mut label = use_signal(|| initial_tile.map(|t| t.label.clone()).unwrap_or_default());
    let mut target = use_signal(String::new);
    let mut notice = use_signal(|| {
        "Select a tile to edit. Drag onto another tile to swap their content.".to_string()
    });
    let mut gesture = use_signal(|| None::<Gesture>);
    let mut preview = use_signal(|| None::<BentoLayout>);
    let mut feedback = use_signal(|| None::<EditFeedback>);
    let coarse_pointer = use_signal(|| false);

    let mut gesture_ref = use_hook(|| CopyValue::new(None::<Gesture>));
    let mut preview_ref = use_hook(|| CopyValue::new(None::<BentoLayout>));
    let mut rejection_ref = use_hook(|| CopyValue::new(None::<String>));

    #[cfg(target_arch = "wasm32")]
    let mut board_el = use_signal(|| None::<HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut tile_els = use_hook(|| CopyValue::new(HashMap::<String, HtmlElement>::new()));
    #[cfg(target_arch = "wasm32")]
    let mut seam_els = use_hook(|| CopyValue::new([const { None::<HtmlElement> }; 4]));
    #[cfg(target_arch = "wasm32")]
    let mut resize_btn_els = use_hook(|| CopyValue::new([const { None::<HtmlElement> }; 8]));

    let mut feedback_el = use_signal(|| None::<HtmlElement>);
    let feedback_active = use_memo(move || feedback().is_some());
    use_top_layer(feedback_el.into(), feedback_active.into());

    // Sync external `initial_variant` prop changes without replacing the edited layout.
    use_effect(move || {
        let next_variant = initial_variant();
        if *last_variant.peek() == next_variant {
            return;
        }
        last_variant.set(next_variant);
        let cur = *cursor.peek();
        let mut next = history.peek()[cur].clone();
        next.variant = next_variant;
        history.with_mut(|entries| {
            entries.truncate(cur + 1);
            entries.push(next);
        });
        cursor.set(cur + 1);
    });

    // Notify caller whenever the committed history entry changes and is valid.
    use_effect(move || {
        let cur = cursor();
        let entry = history.read()[cur].clone();
        if validate_bento(&entry.layout).is_none()
            && let Some(on_change) = on_change
        {
            on_change.call(entry.to_value());
        }
    });

    // Track coarse/touch-primary pointers so tile hints match available gestures without SSR mismatch.
    #[cfg(target_arch = "wasm32")]
    let sync_coarse_pointer = use_callback(move |next: bool| {
        let mut coarse_pointer = coarse_pointer;
        if coarse_pointer.try_read().is_ok_and(|cur| *cur != next) {
            let _ = coarse_pointer.try_write().map(|mut cur| *cur = next);
        }
        if next
            && notice.try_read().is_ok_and(|cur| {
                cur.as_str()
                    == "Select a tile to edit. Drag onto another tile to swap their content."
            })
        {
            let _ = notice.try_write().map(|mut cur| {
                *cur =
                    "Select a tile to edit. Use Swap with below to swap tile content.".to_string();
            });
        }
    });
    #[cfg(target_arch = "wasm32")]
    let mut coarse_listener = use_hook(|| CopyValue::new(None::<Listener>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        coarse_listener.set(None);
        if !BROWSER {
            return;
        }
        let Some(query) = dom::media("(hover: none), (pointer: coarse)") else {
            return;
        };
        sync_coarse_pointer.call(query.matches());
        let listener = dom::listen(&query, "change", move |_: web_sys::Event| {
            let matches =
                dom::media("(hover: none), (pointer: coarse)").is_some_and(|m| m.matches());
            sync_coarse_pointer.call(matches);
        });
        coarse_listener.set(Some(listener));
    });
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        let _ = coarse_listener.try_write().map(|mut slot| *slot = None);
    });

    // Dismiss viewport-anchored edit feedback on any scroll or window resize.
    #[cfg(target_arch = "wasm32")]
    let mut dismiss_listeners =
        use_hook(|| CopyValue::new(None::<(Option<Listener>, Option<Listener>)>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        dismiss_listeners.set(None);
        if !BROWSER || !feedback_active() {
            return;
        }
        let scroll = dom::document().map(|doc| {
            dom::capture(&doc, "scroll", move |_: web_sys::Event| {
                let _ = feedback_el.try_write().map(|mut el| *el = None);
                let _ = feedback.try_write().map(|mut fb| *fb = None);
            })
        });
        let resize = dom::window().map(|win| {
            dom::listen(&win, "resize", move |_: web_sys::Event| {
                let _ = feedback_el.try_write().map(|mut el| *el = None);
                let _ = feedback.try_write().map(|mut fb| *fb = None);
            })
        });
        dismiss_listeners.set(Some((scroll, resize)));
    });

    let clear_feedback = use_callback(move |()| {
        rejection_ref.set(None);
        feedback_el.set(None);
        feedback.set(None);
    });

    let reject = use_callback(move |(message, x, y): (String, f64, f64)| {
        rejection_ref.set(Some(message.clone()));
        notice.set(message.clone());
        feedback.set(Some(EditFeedback { message, x, y }));
    });

    let end_gesture = use_callback(move |()| {
        gesture_ref.set(None);
        preview_ref.set(None);
        gesture.set(None);
        preview.set(None);
    });

    let cancel = use_callback(move |()| {
        end_gesture.call(());
        clear_feedback.call(());
    });

    let commit = use_callback(move |(next, message): (HistoryEntry, &'static str)| {
        if let Some(error) = validate_bento(&next.layout) {
            notice.set(error.to_string());
            return;
        }
        clear_feedback.call(());
        let cur = *cursor.peek();
        if history.peek()[cur] == next {
            notice.set(message.to_string());
            return;
        }
        history.with_mut(|entries| {
            entries.truncate(cur + 1);
            entries.push(next);
        });
        cursor.set(cur + 1);
        notice.set(message.to_string());
    });

    #[cfg(target_arch = "wasm32")]
    let select_tile = use_callback(move |id: String| {
        clear_feedback.call(());
        let cur = *cursor.peek();
        let next = history.peek()[cur]
            .layout
            .tiles
            .iter()
            .find(|t| t.id == id)
            .cloned();
        if let Some(tile) = next {
            selected.set(id);
            label.set(tile.label);
            target.set(String::new());
        }
    });

    let restore = use_callback(move |index: usize| {
        cancel.call(());
        let current_selected = selected.peek().clone();
        let restored = {
            let entries = history.peek();
            let tiles = &entries[index].layout.tiles;
            tiles
                .iter()
                .find(|t| t.id == current_selected)
                .or_else(|| tiles.first())
                .cloned()
        };
        cursor.set(index);
        if let Some(tile) = restored {
            selected.set(tile.id);
            label.set(tile.label);
        }
        notice.set("History restored.".to_string());
    });

    let compose = use_callback(
        move |(columns, rows, next_template, seed): (i32, i32, BentoTemplate, i64)| {
            let cur = *cursor.peek();
            let current = history.peek()[cur].clone();
            let refs = tile_content_refs(&current.layout.tiles);
            match generate_bento(columns, rows, seed, &refs, next_template) {
                Ok(layout) => commit.call((
                    HistoryEntry {
                        layout,
                        variant: current.variant,
                        template: next_template,
                    },
                    "Composition updated; all tile content retained.",
                )),
                Err(error) => notice.set(error.to_string()),
            }
        },
    );

    let resize_with_anchor = use_callback(
        move |(side, position, anchor): (BentoSide, i32, Option<HtmlElement>)| {
            let cur = *cursor.peek();
            let current = history.peek()[cur].clone();
            let sel = selected.peek().clone();
            let Some(tile) = current
                .layout
                .tiles
                .iter()
                .find(|t| t.id == sel)
                .or_else(|| current.layout.tiles.first())
            else {
                return;
            };
            let edit = resize_bento_seam(&current.layout, &tile.id, side, position);
            if let Some(error) = edit.error {
                let (x, y) = if let Some(el) = anchor {
                    #[cfg(target_arch = "wasm32")]
                    {
                        let rect = el.get_bounding_client_rect();
                        (rect.left() + rect.width() / 2.0, rect.bottom())
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = el;
                        (12.0, 12.0)
                    }
                } else {
                    (12.0, 12.0)
                };
                reject.call((error.to_string(), x, y));
            } else {
                commit.call((
                    HistoryEntry {
                        layout: edit.layout,
                        ..current
                    },
                    "Shared seam moved; neighbors resized together.",
                ));
            }
        },
    );

    #[cfg(target_arch = "wasm32")]
    let on_lost_capture = use_callback(move |pointer_id: i32| {
        if gesture_ref
            .peek()
            .as_ref()
            .is_some_and(|active| active.pointer_id() == pointer_id)
        {
            cancel.call(());
            notice.set("Drag cancelled. Layout unchanged.".to_string());
        }
    });

    // Listen directly for `lostpointercapture` on the mounted board element so stale drags cancel reliably.
    #[cfg(target_arch = "wasm32")]
    let mut lost_capture_listener = use_hook(|| CopyValue::new(None::<Listener>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        lost_capture_listener.set(None);
        if !BROWSER {
            return;
        }
        let Some(board) = board_el() else {
            return;
        };
        let listener = dom::listen(
            &board,
            "lostpointercapture",
            move |event: web_sys::PointerEvent| {
                on_lost_capture.call(event.pointer_id());
            },
        );
        lost_capture_listener.set(Some(listener));
    });

    let cur = cursor();
    let history_len = history.read().len();
    let value = history.read()[cur].clone();
    let layout = value.layout.clone();
    let variant = value.variant;
    let template = value.template;

    let mut root_base = attributes!(div {
        class: "v-bento-builder",
        onkeydown: move |event: KeyboardEvent| {
            if event.key() == Key::Escape {
                cancel.call(());
                notice.set("Edit cancelled.".to_string());
            }
        },
    });
    if let Some(handler) = onkeydown {
        root_base.extend(attributes!(div { onkeydown: handler }));
    }

    let mut tile_render_ctx = use_hook(|| CopyValue::new((Vec::<BentoTile>::new(), String::new())));

    let render_tile = use_callback(move |current: BentoTile| {
        let number = {
            let ctx = tile_render_ctx.peek();
            ctx.0
                .iter()
                .position(|t| t.id == current.id)
                .map_or(1, |idx| idx + 1)
        };
        // Read `selected` reactively so `BentoGrid` re-runs `render_tile` when selection changes
        // even though `layout`, `variant`, and the callback handle remain equal.
        let is_selected = {
            let sel = selected.read();
            let ctx = tile_render_ctx.peek();
            if ctx.0.iter().any(|t| t.id == *sel) {
                current.id == *sel
            } else {
                current.id == ctx.1
            }
        };
        let id_mount = current.id.clone();
        let id_click = current.id.clone();
        let id_down = current.id.clone();
        rsx! {
            button {
                r#type: "button",
                class: "v-bento-builder__tile",
                "aria-pressed": if is_selected { "true" } else { "false" },
                onmounted: move |event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(el) = mounted_html_element(&event) {
                        tile_els.with_mut(|map| {
                            map.insert(id_mount.clone(), el);
                        });
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = (event, &id_mount);
                },
                onclick: move |event: MouseEvent| {
                    // Pointer selection happens on press; its trailing click must not erase a rejected drop.
                    #[cfg(target_arch = "wasm32")]
                    if event
                        .data()
                        .downcast::<web_sys::MouseEvent>()
                        .is_some_and(|e| e.detail() == 0)
                    {
                        select_tile.call(id_click.clone());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = (event, &id_click);
                },
                onpointerdown: move |event: PointerEvent| {
                    #[cfg(target_arch = "wasm32")]
                    {
                        let data = event.data();
                        let Some(native) = data.downcast::<web_sys::PointerEvent>() else {
                            return;
                        };
                        if native.button() != 0 || !native.is_primary() || gesture_ref.peek().is_some() {
                            return;
                        }
                        let el = tile_els.peek().get(&id_down).cloned();
                        // Leave touch drags to scroll containers; tap selects and defers swapping to the Swap control.
                        if !allows_tile_drag_swap(&native.pointer_type()) {
                            if let Some(el) = el.as_ref() {
                                focus_without_scroll(el);
                            }
                            select_tile.call(id_down.clone());
                            return;
                        }
                        event.prevent_default();
                        let pointer_id = native.pointer_id();
                        let (x, y) = dom::position(native);
                        if let Some(el) = el.as_ref() {
                            focus_without_scroll(el);
                        }
                        select_tile.call(id_down.clone());
                        let next = Gesture::Swap {
                            id: id_down.clone(),
                            pointer: pointer_id,
                            x,
                            y,
                        };
                        gesture_ref.set(Some(next.clone()));
                        gesture.set(Some(next));
                        if let Some(el) = el {
                            let _ = el.set_pointer_capture(pointer_id);
                        }
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = (event, &id_down);
                },
                span { class: "v-bento__number", {format!("{number:02}")} }
                span { class: "v-bento__label", "{current.label}" }
                span { class: "v-bento-builder__tile-hint", {tile_hint_text(coarse_pointer())} }
            }
        }
    });

    let viewport_wrapper = use_callback(|viewport: Element| {
        rsx! {
            {viewport}
            ScrollBar { orientation: ScrollOrientation::Horizontal }
        }
    });

    if let Some(validation_error) = validate_bento(&layout) {
        let mut alert_base = root_base;
        alert_base.extend(attributes!(div { role: "alert" }));
        return rsx! {
            div { ..merge(vec![alert_base, attributes]),
                "{validation_error}"
            }
        };
    }

    let current_selected = selected();
    let Some(tile) = layout
        .tiles
        .iter()
        .find(|t| t.id == current_selected)
        .or_else(|| layout.tiles.first())
        .cloned()
    else {
        let mut alert_base = root_base;
        alert_base.extend(attributes!(div { role: "alert" }));
        return rsx! {
            div { ..merge(vec![alert_base, attributes]),
                "Tiles must cover the whole grid."
            }
        };
    };

    let current_preview = preview();
    let painted_tile = current_preview
        .as_ref()
        .and_then(|p| p.tiles.iter().find(|t| t.id == tile.id))
        .cloned()
        .unwrap_or_else(|| tile.clone());
    let board_layout = current_preview.unwrap_or_else(|| layout.clone());
    let dragging = gesture().map(|g| g.kind());
    let min_board_width = 560.max(layout.columns * 120);
    let active_tile_id = tile.id.clone();
    tile_render_ctx.set((layout.tiles.clone(), active_tile_id.clone()));

    root_base.extend(attributes!(div {
        "data-slot": "bento-builder",
    }));

    let current_label = label();
    let current_target = target();
    let current_notice = notice();
    let current_feedback = feedback();
    let cols_id = format!("{uid}-columns");
    let rows_id = format!("{uid}-rows");
    let label_id = format!("{uid}-label");
    let swap_id = format!("{uid}-swap");
    let tile_count = layout.tiles.len();
    let cell_count = layout.columns * layout.rows;
    let layout_for_copy = layout.clone();
    let layout_for_reshape = layout.clone();
    let template_for_rand = template;
    let cols_for_rand = layout.columns;
    let rows_for_rand = layout.rows;
    let seed_for_rand = layout.seed;

    let viewport_attrs = attributes!(div {
        "aria-label": "Bento editing workspace",
        style: "max-height: none; padding: 4px 4px 20px; height: auto;",
    });

    rsx! {
        div { ..merge(vec![root_base, attributes]),
            div { class: "v-bento-builder__heading",
                div {
                    span { class: "v-bento-builder__eyebrow", "A place for every idea" }
                    h3 { "Make the pieces yours." }
                }
                div { class: "v-bento-builder__actions",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: cur == 0,
                        onclick: move |_| restore.call(cur.saturating_sub(1)),
                        Icon { icon: icons::UNDO_2 }
                        "Undo"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: cur + 1 >= history_len,
                        onclick: move |_| restore.call((cur + 1).min(history_len.saturating_sub(1))),
                        Icon { icon: icons::REDO_2 }
                        "Redo"
                    }
                }
            }
            div { class: "v-bento-builder__templates", "aria-label": "Templates",
                for name in BENTO_TEMPLATES {
                    Button {
                        key: "{name.as_str()}",
                        shape: Some(ButtonShape::Card),
                        variant: if template == name { ButtonVariant::Accent } else { ButtonVariant::Outline },
                        "aria-pressed": if template == name { "true" } else { "false" },
                        onclick: {
                            let cols = layout.columns;
                            let rows = layout.rows;
                            let seed = layout.seed;
                            move |_| compose.call((cols, rows, name, seed))
                        },
                        "{name.as_str()}"
                    }
                }
            }
            div { class: "v-bento-builder__toolbar",
                div { class: "v-bento-builder__actions",
                    for mode in [BentoVariant::Classic, BentoVariant::Interlock] {
                        Button {
                            key: "{mode.as_str()}",
                            size: ButtonSize::Sm,
                            variant: if variant == mode { ButtonVariant::Default } else { ButtonVariant::Ghost },
                            "aria-pressed": if variant == mode { "true" } else { "false" },
                            onclick: move |_| {
                                let cur = *cursor.peek();
                                let current = history.peek()[cur].clone();
                                commit.call((
                                    HistoryEntry {
                                        variant: mode,
                                        ..current
                                    },
                                    "Layout updated.",
                                ));
                            },
                            if mode == BentoVariant::Classic { "Classic" } else { "Interlock" }
                        }
                    }
                }
                div { class: "v-bento-builder__actions",
                    if variant == BentoVariant::Interlock {
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| {
                                let mut next_layout = layout_for_reshape.clone();
                                next_layout.seed = reshape_seed(next_layout.seed);
                                commit.call((
                                    HistoryEntry {
                                        layout: next_layout,
                                        variant,
                                        template,
                                    },
                                    "Shared edges reshaped; tile content and positions retained.",
                                ));
                            },
                            "Reshape edges"
                        }
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            compose.call((
                                cols_for_rand,
                                rows_for_rand,
                                template_for_rand,
                                randomize_seed(seed_for_rand),
                            ));
                        },
                        Icon { icon: icons::SHUFFLE }
                        "Randomize"
                    }
                }
            }
            ScrollArea {
                variant: ScrollAreaVariant::Plain,
                class: "v-bento-builder__scroll",
                style: "--h: none;",
                viewport_wrapper: Some(viewport_wrapper),
                viewport_attributes: viewport_attrs,
                div {
                    class: "v-bento-builder__board",
                    style: "min-width: {min_board_width}px;",
                    "data-dragging": dragging,
                    onmounted: move |event: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        board_el.set(mounted_html_element(&event));
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = event;
                    },
                    onpointermove: move |event: PointerEvent| {
                        #[cfg(target_arch = "wasm32")]
                        {
                            let data = event.data();
                            let Some(native) = data.downcast::<web_sys::PointerEvent>() else {
                                return;
                            };
                            let Some(Gesture::Resize { id, side, pointer }) = gesture_ref.peek().clone() else {
                                return;
                            };
                            if pointer != native.pointer_id() {
                                return;
                            }
                            let Some(board) = board_el.peek().clone() else {
                                return;
                            };
                            let rect = board.get_bounding_client_rect();
                            let (client_x, client_y) = dom::position(native);
                            let cur = *cursor.peek();
                            let active_layout = history.peek()[cur].layout.clone();
                            let vertical = side_is_vertical(side);
                            let position = if vertical {
                                (((client_x - rect.left()) / rect.width()) * f64::from(active_layout.columns))
                                    .round() as i32
                            } else {
                                (((client_y - rect.top()) / rect.height()) * f64::from(active_layout.rows))
                                    .round() as i32
                            };
                            let edit = resize_bento_seam(&active_layout, &id, side, position);
                            if let Some(error) = edit.error {
                                reject.call((error.to_string(), client_x, client_y));
                                return;
                            }
                            if rejection_ref.peek().is_some() {
                                notice.set("Release to keep this size.".to_string());
                            }
                            clear_feedback.call(());
                            preview_ref.set(Some(edit.layout.clone()));
                            preview.set(Some(edit.layout));
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = event;
                    },
                    onpointerup: move |event: PointerEvent| {
                        #[cfg(target_arch = "wasm32")]
                        {
                            let data = event.data();
                            let Some(native) = data.downcast::<web_sys::PointerEvent>() else {
                                return;
                            };
                            let Some(active) = gesture_ref.peek().clone() else {
                                return;
                            };
                            if active.pointer_id() != native.pointer_id() {
                                return;
                            }
                            let (client_x, client_y) = dom::position(native);
                            let cur = *cursor.peek();
                            let current = history.peek()[cur].clone();
                            match active {
                                Gesture::Resize { .. } => {
                                    let rejection = rejection_ref.peek().clone();
                                    let next_preview = preview_ref.peek().clone();
                                    let changed = next_preview
                                        .as_ref()
                                        .is_some_and(|p| p != &current.layout);
                                    if changed && let Some(next_layout) = next_preview {
                                        commit.call((
                                            HistoryEntry {
                                                layout: next_layout,
                                                ..current
                                            },
                                            "Shared seam moved.",
                                        ));
                                    } else if rejection.is_none() {
                                        notice.set(
                                            "Size unchanged. Move a little further to snap to the next cell."
                                                .to_string(),
                                        );
                                    }
                                    if let Some(rejection) = rejection {
                                        let message = if changed {
                                            format!("{rejection} Last valid size kept.")
                                        } else {
                                            rejection
                                        };
                                        reject.call((message, client_x, client_y));
                                    }
                                }
                                Gesture::Swap { id, x, y, .. } => {
                                    let destination = dom::document()
                                        .and_then(|d| d.element_from_point(client_x as f32, client_y as f32))
                                        .and_then(|el| el.closest("[data-bento-tile]").ok().flatten());
                                    let dest_id = destination.as_ref().and_then(|el| {
                                        let inside_board = board_el
                                            .peek()
                                            .as_ref()
                                            .is_some_and(|board| board.contains(Some(el)));
                                        if inside_board {
                                            el.get_attribute("data-bento-tile")
                                        } else {
                                            None
                                        }
                                    });
                                    if let Some(destination_id) = dest_id
                                        && destination_id != id
                                    {
                                        commit.call((
                                            HistoryEntry {
                                                layout: swap_bento_tiles(
                                                    &current.layout,
                                                    &id,
                                                    &destination_id,
                                                ),
                                                ..current
                                            },
                                            "Tile contents swapped.",
                                        ));
                                    } else if (client_x - x).hypot(client_y - y) > 6.0 {
                                        reject.call((
                                            "Drop onto another tile to swap. Empty space and the outside of the canvas are not drop targets."
                                                .to_string(),
                                            client_x,
                                            client_y,
                                        ));
                                    }
                                }
                            }
                            end_gesture.call(());
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = event;
                    },
                    onpointercancel: move |event: PointerEvent| {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(native) = event.data().downcast::<web_sys::PointerEvent>()
                            && gesture_ref
                                .peek()
                                .as_ref()
                                .is_some_and(|active| active.pointer_id() == native.pointer_id())
                        {
                            cancel.call(());
                            notice.set("Drag cancelled. Layout unchanged.".to_string());
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = event;
                    },
                    BentoGrid {
                        layout: board_layout,
                        variant,
                        render_tile: Some(render_tile),
                    }
                    for side in ALL_SIDES.into_iter().filter(|side| match side {
                        BentoSide::Left => tile.x > 0,
                        BentoSide::Right => tile.x + tile.width < layout.columns,
                        BentoSide::Top => tile.y > 0,
                        BentoSide::Bottom => tile.y + tile.height < layout.rows,
                    }) {
                        {
                            let vertical = side_is_vertical(side);
                            let position = if vertical {
                                painted_tile.x
                                    + if side == BentoSide::Right {
                                        painted_tile.width
                                    } else {
                                        0
                                    }
                            } else {
                                painted_tile.y
                                    + if side == BentoSide::Bottom {
                                        painted_tile.height
                                    } else {
                                        0
                                    }
                            };
                            let left = (if vertical {
                                f64::from(position)
                            } else {
                                f64::from(painted_tile.x) + f64::from(painted_tile.width) / 2.0
                            } / f64::from(layout.columns))
                                * 100.0;
                            let top = (if vertical {
                                f64::from(painted_tile.y) + f64::from(painted_tile.height) / 2.0
                            } else {
                                f64::from(position)
                            } / f64::from(layout.rows))
                                * 100.0;
                            let tile_id_for_down = active_tile_id.clone();
                            let name = side_name(side);
                            #[cfg(target_arch = "wasm32")]
                            let idx = side_index(side);
                            rsx! {
                                button {
                                    key: "{name}",
                                    r#type: "button",
                                    "aria-label": "Resize {name} seam",
                                    class: "v-bento-builder__seam",
                                    "data-side": name,
                                    style: "left: {left}%; top: {top}%;",
                                    onmounted: move |event: MountedEvent| {
                                        #[cfg(target_arch = "wasm32")]
                                        if let Some(el) = mounted_html_element(&event) {
                                            seam_els.with_mut(|slots| slots[idx] = Some(el));
                                        }
                                        #[cfg(not(target_arch = "wasm32"))]
                                        let _ = event;
                                    },
                                    onpointerdown: move |event: PointerEvent| {
                                        #[cfg(target_arch = "wasm32")]
                                        {
                                            let data = event.data();
                                            let Some(native) = data.downcast::<web_sys::PointerEvent>() else {
                                                return;
                                            };
                                            if native.button() != 0 || !native.is_primary() || gesture_ref.peek().is_some() {
                                                return;
                                            }
                                            event.prevent_default();
                                            let pointer_id = native.pointer_id();
                                            let el = seam_els.peek()[idx].clone();
                                            if let Some(el) = el.as_ref() {
                                                focus_without_scroll(el);
                                            }
                                            select_tile.call(tile_id_for_down.clone());
                                            let next = Gesture::Resize {
                                                id: tile_id_for_down.clone(),
                                                side,
                                                pointer: pointer_id,
                                            };
                                            gesture_ref.set(Some(next.clone()));
                                            gesture.set(Some(next));
                                            notice.set(
                                                "Drag to the next cell to resize. Neighbors move together; Escape cancels."
                                                    .to_string(),
                                            );
                                            if let Some(el) = el {
                                                let _ = el.set_pointer_capture(pointer_id);
                                            }
                                        }
                                        #[cfg(not(target_arch = "wasm32"))]
                                        let _ = (event, &tile_id_for_down);
                                    },
                                    onkeydown: move |event: KeyboardEvent| {
                                        let delta = match event.key() {
                                            Key::ArrowRight | Key::ArrowDown => Some(1),
                                            Key::ArrowLeft | Key::ArrowUp => Some(-1),
                                            _ => None,
                                        };
                                        if let Some(delta) = delta {
                                            event.prevent_default();
                                            #[cfg(target_arch = "wasm32")]
                                            let anchor = seam_els.peek()[idx].clone();
                                            #[cfg(not(target_arch = "wasm32"))]
                                            let anchor = None::<HtmlElement>;
                                            resize_with_anchor.call((side, position + delta, anchor));
                                        }
                                    },
                                    span { "aria-hidden": "true", {if vertical { "\u{22ee}" } else { "\u{22ef}" }} }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "v-bento-builder__scroll-hint",
                "Scroll sideways to reach every tile. On touch screens, use Swap with to move content."
            }
            div { class: "v-bento-builder__controls",
                fieldset {
                    legend { "Canvas" }
                    div { class: "v-bento-builder__fields",
                        label { r#for: "{cols_id}",
                            span { "Columns" }
                            NativeSelect {
                                id: "{cols_id}",
                                "aria-label": "Columns",
                                value: "{layout.columns}",
                                onchange: {
                                    let rows = layout.rows;
                                    let seed = layout.seed;
                                    move |event: FormEvent| {
                                        if let Ok(next_cols) = event.value().parse::<i32>() {
                                            compose.call((next_cols, rows, template, seed));
                                        }
                                    }
                                },
                                for n in 2..=8 {
                                    option {
                                        key: "{n}",
                                        value: "{n}",
                                        selected: n == layout.columns,
                                        "{n}"
                                    }
                                }
                            }
                        }
                        label { r#for: "{rows_id}",
                            span { "Rows" }
                            NativeSelect {
                                id: "{rows_id}",
                                "aria-label": "Rows",
                                value: "{layout.rows}",
                                onchange: {
                                    let cols = layout.columns;
                                    let seed = layout.seed;
                                    move |event: FormEvent| {
                                        if let Ok(next_rows) = event.value().parse::<i32>() {
                                            compose.call((cols, next_rows, template, seed));
                                        }
                                    }
                                },
                                for n in 2..=8 {
                                    option {
                                        key: "{n}",
                                        value: "{n}",
                                        selected: n == layout.rows,
                                        "{n}"
                                    }
                                }
                            }
                        }
                    }
                    p {
                        {tile_count.to_string()}
                        " tiles \u{00b7} "
                        {cell_count.to_string()}
                        " cells. Dimensions recompose the canvas."
                    }
                }
                fieldset {
                    legend { "Selected tile" }
                    label { r#for: "{label_id}", "Tile label" }
                    Input {
                        id: "{label_id}",
                        maxlength: "180",
                        value: Some(current_label.clone()),
                        oninput: move |event: FormEvent| {
                            label.set(event.value());
                        },
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            let cur = *cursor.peek();
                            let current = history.peek()[cur].clone();
                            let sel = selected.peek().clone();
                            let next_label = label.peek().clone();
                            let active_id = current
                                .layout
                                .tiles
                                .iter()
                                .find(|t| t.id == sel)
                                .or_else(|| current.layout.tiles.first())
                                .map(|t| t.id.clone());
                            if let Some(active_id) = active_id {
                                let tiles = current
                                    .layout
                                    .tiles
                                    .into_iter()
                                    .map(|mut t| {
                                        if t.id == active_id {
                                            t.label = next_label.clone();
                                        }
                                        t
                                    })
                                    .collect();
                                commit.call((
                                    HistoryEntry {
                                        layout: BentoLayout {
                                            tiles,
                                            ..current.layout
                                        },
                                        ..current
                                    },
                                    "Label saved.",
                                ));
                            }
                        },
                        "Save label"
                    }
                }
                fieldset {
                    legend { "Move content" }
                    label { r#for: "{swap_id}", "Swap with" }
                    NativeSelect {
                        id: "{swap_id}",
                        value: "{current_target}",
                        onchange: move |event: FormEvent| {
                            target.set(event.value());
                        },
                        option { value: "", selected: current_target.is_empty(), "Choose a tile" }
                        for other in layout.tiles.iter().filter(|t| t.id != tile.id) {
                            option {
                                key: "{other.id}",
                                value: "{other.id}",
                                selected: current_target == other.id,
                                {
                                    if other.label.is_empty() {
                                        "Untitled tile"
                                    } else {
                                        other.label.as_str()
                                    }
                                }
                            }
                        }
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        disabled: current_target.is_empty(),
                        onclick: move |_| {
                            let dest = target.peek().clone();
                            if dest.is_empty() {
                                return;
                            }
                            let cur = *cursor.peek();
                            let current = history.peek()[cur].clone();
                            let sel = selected.peek().clone();
                            let active_id = current
                                .layout
                                .tiles
                                .iter()
                                .find(|t| t.id == sel)
                                .or_else(|| current.layout.tiles.first())
                                .map(|t| t.id.clone());
                            if let Some(active_id) = active_id {
                                commit.call((
                                    HistoryEntry {
                                        layout: swap_bento_tiles(&current.layout, &active_id, &dest),
                                        ..current
                                    },
                                    "Tile contents swapped.",
                                ));
                                target.set(String::new());
                            }
                        },
                        "Swap tiles"
                    }
                }
            }
            details { class: "v-bento-builder__resize",
                summary { "Resize shared seams" }
                p {
                    "Move a whole shared boundary by one cell. Neighbors grow or shrink together; outside edges stay fixed. Focus a canvas handle and use arrow keys, or use these buttons."
                }
                div { class: "v-bento-builder__actions",
                    for side in ALL_SIDES {
                        {
                            let position = match side {
                                BentoSide::Left => tile.x,
                                BentoSide::Right => tile.x + tile.width,
                                BentoSide::Top => tile.y,
                                BentoSide::Bottom => tile.y + tile.height,
                            };
                            let name = side_name(side);
                            #[cfg(target_arch = "wasm32")]
                            let idx = side_index(side) * 2;
                            rsx! {
                                div {
                                    key: "{name}",
                                    onmounted: move |event: MountedEvent| {
                                        #[cfg(target_arch = "wasm32")]
                                        if let Some(row) = mounted_html_element(&event) {
                                            let children = row.children();
                                            let back = children.item(1).and_then(|el| el.dyn_into::<HtmlElement>().ok());
                                            let fwd = children.item(2).and_then(|el| el.dyn_into::<HtmlElement>().ok());
                                            resize_btn_els.with_mut(|slots| {
                                                slots[idx] = back;
                                                slots[idx + 1] = fwd;
                                            });
                                        }
                                        #[cfg(not(target_arch = "wasm32"))]
                                        let _ = event;
                                    },
                                    span { "{name}" }
                                    Button {
                                        size: ButtonSize::Sm,
                                        variant: ButtonVariant::Outline,
                                        "aria-label": "Move {name} seam backward",
                                        onclick: move |_| {
                                            #[cfg(target_arch = "wasm32")]
                                            let anchor = resize_btn_els.peek()[idx].clone();
                                            #[cfg(not(target_arch = "wasm32"))]
                                            let anchor = None::<HtmlElement>;
                                            resize_with_anchor.call((side, position - 1, anchor));
                                        },
                                        "\u{2212}"
                                    }
                                    Button {
                                        size: ButtonSize::Sm,
                                        variant: ButtonVariant::Outline,
                                        "aria-label": "Move {name} seam forward",
                                        onclick: move |_| {
                                            #[cfg(target_arch = "wasm32")]
                                            let anchor = resize_btn_els.peek()[idx + 1].clone();
                                            #[cfg(not(target_arch = "wasm32"))]
                                            let anchor = None::<HtmlElement>;
                                            resize_with_anchor.call((side, position + 1, anchor));
                                        },
                                        "+"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "v-bento-builder__footer",
                p { role: "status", "{current_notice}" }
                Button {
                    variant: ButtonVariant::Accent,
                    onclick: move |_| {
                        match export_bento(&layout_for_copy, variant) {
                            Ok(text) => {
                                #[cfg(target_arch = "wasm32")]
                                copy_text_to_clipboard(text, notice);
                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    let _ = text;
                                    notice.set(
                                        "Clipboard unavailable. Allow clipboard access and try again."
                                            .to_string(),
                                    );
                                }
                            }
                            Err(error) => notice.set(error.to_string()),
                        }
                    },
                    Icon { icon: icons::COPY }
                    "Copy layout"
                }
            }
            if let Some(fb) = current_feedback {
                {
                    let (vw, vh) = viewport_size();
                    let (left, top) = feedback_position(fb.x, fb.y, vw, vh);
                    rsx! {
                        div {
                            popover: "manual",
                            "data-slot": "bento-edit-feedback",
                            class: "v-bento-builder__feedback",
                            "aria-hidden": "true",
                            style: "left: {left}px; top: {top}px;",
                            onmounted: move |event: MountedEvent| {
                                #[cfg(target_arch = "wasm32")]
                                feedback_el.set(mounted_html_element(&event));
                                #[cfg(not(target_arch = "wasm32"))]
                                let _ = event;
                            },
                            strong { "Movement limit" }
                            span { "{fb.message}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_position_clamps_to_viewport_bounds() {
        assert_eq!(
            feedback_position(100.0, 200.0, 1280.0, 720.0),
            (116.0, 216.0)
        );
        assert_eq!(feedback_position(-50.0, -20.0, 1280.0, 720.0), (12.0, 12.0));
        assert_eq!(
            feedback_position(1270.0, 710.0, 1280.0, 720.0),
            (1012.0, 564.0)
        );
        assert_eq!(
            feedback_position(380.0, 650.0, 390.0, 700.0),
            (122.0, 544.0)
        );
    }

    #[test]
    fn reshape_seed_matches_upstream_lcg_step() {
        // (Math.imul(17, 1664525) + 1013904223) >>> 0
        assert_eq!(reshape_seed(17), 1_042_201_148);
        assert_eq!(reshape_seed(0), 1_013_904_223);
        assert_eq!(randomize_seed(17), 18);
        assert_eq!(randomize_seed(i64::from(u32::MAX)), 0);
    }

    #[test]
    fn coarse_pointer_hint_and_drag_swap_guard() {
        assert_eq!(tile_hint_text(false), "Drag to swap");
        assert_eq!(tile_hint_text(true), "Tap to select \u{00b7} Swap below");
        assert!(!allows_tile_drag_swap("touch"));
        assert!(allows_tile_drag_swap("mouse"));
        assert!(allows_tile_drag_swap("pen"));
        assert!(allows_tile_drag_swap(""));
    }
}
