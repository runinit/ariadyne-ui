//! Selectable source and copy feedback. Use Button's `r#as` slot for custom triggers.
//! The native button type is fixed to prevent accidental form submissions.

mod highlight;

use super::{
    AnimatedIcon, Button, ButtonShape, ButtonSize, ButtonVariant, ControlRadius, Icon, IconSize,
    Meta, PatternBackground, PatternBackgroundVariant, ScrollArea, ScrollAreaVariant, ScrollBar,
    ScrollOrientation, icons,
};
use crate::{
    attributes::{AsChild, merge},
    motion::{BROWSER, browser::clipboard, use_behaviour},
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Presentation of the source and its header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockVariant {
    /// Ordinary source text.
    #[default]
    Code,
    /// Window chrome and a decorative prompt outside the copied text.
    Terminal,
}

/// Outcome reported without disclosing clipboard contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyResult {
    /// The browser accepted the copy.
    Success,
    /// Neither clipboard mechanism succeeded.
    Failure,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Copying,
    Copied,
    Error,
}

/// Copies the exact source, announcing pending, success and manual-copy fallback states.
#[component]
pub fn CopyButton(
    code: String,
    on_copy_result: Option<EventHandler<CopyResult>>,
    #[props(default = ButtonSize::Sm)] size: ButtonSize,
    #[props(default = ButtonVariant::Ghost)] variant: ButtonVariant,
    shape: Option<ButtonShape>,
    radius: Option<ControlRadius>,
    #[props(default)] full_width: bool,
    #[props(default)] loading: ReadSignal<bool>,
    loading_indicator: Option<Element>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    let id = use_hook(|| format!("copy-status-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let mut trigger = use_hook(|| CopyValue::new(None));
    let mount = use_behaviour(move |el| trigger.set(Some(el)));
    let mut result = use_signal(|| None::<(String, State)>);
    let state = result
        .read()
        .as_ref()
        .filter(|(source, _)| source == &code)
        .map_or(State::Idle, |(_, state)| *state);
    let (name, icon, message) = match state {
        State::Idle => ("idle", icons::COPY, ""),
        State::Copying => ("copying", icons::LOADER_CIRCLE, "Copying to clipboard."),
        State::Copied => ("copied", icons::CHECK, "Copied to clipboard."),
        State::Error => (
            "error",
            icons::TRIANGLE_ALERT,
            "Copy unavailable. Select the text and copy it manually.",
        ),
    };
    let aria_disabled = attributes.iter().any(|attr| {
        attr.name == "aria-disabled"
            && match &attr.value {
                AttributeValue::Bool(value) => *value,
                AttributeValue::Text(value) => value == "true",
                _ => false,
            }
    });
    let click = use_callback(move |event: MouseEvent| {
        if aria_disabled {
            event.prevent_default();
            event.stop_propagation();
            return;
        }
        if let Some(handler) = onclick {
            handler.call(event.clone());
        }
        if !BROWSER
            || !event.default_action_enabled()
            || event
                .data()
                .downcast::<web_sys::Event>()
                .is_some_and(web_sys::Event::default_prevented)
            || matches!(&*result.peek(), Some((_, State::Copying)))
        {
            return;
        }
        let source = code.clone();
        let element = trigger.read().clone();
        result.set(Some((source.clone(), State::Copying)));
        spawn(async move {
            let copied = match element {
                Some(el) => clipboard::copy(&el, &source).await,
                None => false,
            };
            let _ = result.try_write().map(|mut r| {
                *r = Some((source, if copied { State::Copied } else { State::Error }));
            });
            if let Some(handler) = on_copy_result {
                handler.call(if copied {
                    CopyResult::Success
                } else {
                    CopyResult::Failure
                });
            }
        });
    });
    let described = attributes
        .iter()
        .find_map(|a| match &a.value {
            AttributeValue::Text(value) if a.name == "aria-describedby" && !value.is_empty() => {
                Some(format!("{value} {id}"))
            }
            _ => None,
        })
        .unwrap_or_else(|| id.clone());
    let busy = state == State::Copying;
    let mut attributes = attributes;
    let action = if r#as.is_none() {
        attributes.retain(|a| a.name != "type");
        attributes!(button {
            r#type: "button",
            "data-slot": "copy-button",
            aria_describedby: described,
            onmounted: mount,
        })
    } else {
        attributes!(button {
            "data-slot": "copy-button",
            aria_describedby: described,
            onmounted: mount,
        })
    };

    let action = merge(vec![attributes, action]);
    rsx! {
        span { "data-slot": "copy-control", class: "v-copy-control",
            Button {
                size, variant, shape, radius, full_width, loading: busy || loading(), loading_indicator, disabled,
                r#as, onclick: click, attributes: action,
                AnimatedIcon { icon, size: IconSize::Sm, "aria-hidden": "true" }
                {children.unwrap_or_else(|| rsx! { "Copy" })}
            }
            Meta { id, role: "status", aria_live: "polite", "data-copy-state": name, "{message}" }
        }
    }
}

/// A named keyboard-scrollable source region. Highlighting never injects HTML.
#[component]
pub fn CodeBlock(
    code: String,
    language: Option<String>,
    title: Option<String>,
    #[props(default)] wrap: bool,
    copy_label: Option<String>,
    on_copy_result: Option<EventHandler<CopyResult>>,
    #[props(default)] variant: CodeBlockVariant,
    /// Use the parent viewer's copy action.
    #[props(default)]
    embedded: bool,
    #[props(default = PatternBackgroundVariant::None)] pattern: PatternBackgroundVariant,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    let terminal = variant == CodeBlockVariant::Terminal;
    let base = attributes!(figure {
        class: "v-code-block", "data-slot": "code-block",
        "data-variant": if terminal {"terminal"} else {"code"},
        "data-wrap": wrap.then_some("true"),
        "data-embedded": embedded.then_some("true"),
    });
    let label = match title.as_deref() {
        t if terminal => format!("{} command", t.unwrap_or("Terminal")),
        Some(t) if !t.is_empty() => format!("{t} source code"),
        _ => "Source code".into(),
    };
    let caption = title
        .as_deref()
        .unwrap_or(if embedded { "Source" } else { "Terminal" });
    let lang = language.as_deref().unwrap_or_default();
    let lines = code.trim_end().split('\n').count();
    let highlighted = use_memo(use_reactive((&code, &language), |(source, lang)| {
        highlight::render(&source, lang.as_deref())
    }));
    rsx! {
        figure { ..merge(vec![base,attributes]),
            if pattern != PatternBackgroundVariant::None {
                PatternBackground { variant: pattern, opacity: 0.04, spacing: 24.0 }
            }
            if embedded {
                div { "data-slot": "code-block-caption",
                    span {
                        Icon { icon: icons::CODE, size: IconSize::Sm, "aria-hidden": "true" }
                        "{caption}"
                        span { {lang.to_uppercase()} }
                    }
                    span {
                        "{lines}"
                        " lines"
                    }
                }
            } else {
                figcaption { "data-slot": "code-block-header",
                    span { "data-slot": "code-block-label",
                        if terminal {
                            span { "data-slot": "terminal-window-marks", "aria-hidden": "true", i {} i {} i {} }
                            Icon { icon: icons::TERMINAL, size: IconSize::Sm, "aria-hidden": "true", feedback: false }
                        }
                        if terminal || title.as_ref().is_some_and(|t| !t.is_empty()) {
                            span { "data-slot": "code-block-title", "{caption}" }
                        }
                        if !lang.is_empty() {
                            Meta { "data-slot": "code-block-language", "{lang}" }
                        }
                    }
                    CopyButton { code, on_copy_result, {copy_label.unwrap_or_else(|| "Copy".into())} }
                }
            }
            ScrollArea {
                variant: ScrollAreaVariant::Plain, class: "v-code-block__scroll", "aria-label": label,
                viewport_wrapper: move |viewport| rsx! {
                    {viewport}
                    ScrollBar { orientation: ScrollOrientation::Horizontal }
                },
                pre {
                    if terminal { span { "data-slot": "terminal-prompt", "aria-hidden": "true", "$" } }
                    code { {highlighted()} }
                }
            }
        }
    }
}
