//! Expandable section with interruptible height motion and optional appearances.
//!
//! Exports [`Collapsible`], [`CollapsibleContent`], [`CollapsibleIndicator`],
//! [`CollapsibleTrigger`], and [`CollapsibleAppearance`].
//!
//! Per D5, this module uses `Controlled` rather than wrapping
//! `dioxus_primitives::collapsible::Collapsible`, which emits `data-open` instead of Radix's
//! `data-state="open"|"closed"`, drops closed content immediately without exit retention for the
//! height animation, and lacks `inert` / `aria-hidden` synchronization on closed descendants.

use super::{Icon, icons};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{BROWSER, use_choreography, use_disclosure_height},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

#[derive(Clone, Copy)]
struct CollapsibleContext {
    content_id: Signal<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

/// Optional layout composition for a [`Collapsible`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CollapsibleAppearance {
    /// Quiet detail framed by top and bottom hairlines.
    Inline,
    /// Bordered card suited for a short preparation list.
    Checklist,
    /// Bordered card with a tinted header for labelled metadata.
    Inspector,
}

impl CollapsibleAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::Checklist => "checklist",
            Self::Inspector => "inspector",
        }
    }
}

/// Root container coordinating a [`CollapsibleTrigger`] and [`CollapsibleContent`].
#[component]
pub fn Collapsible(
    /// Controlled open state.
    #[props(default, into)]
    open: crate::Controlled<bool>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the collapsible opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Disables toggling via the trigger.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Optional composition (`inline`, `checklist`, or `inspector`). Omit for the default style.
    appearance: Option<CollapsibleAppearance>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let timing = use_choreography();
    let (open, set_open) =
        crate::controlled::use_controlled_state(open, default_open, on_open_change);
    let default_id = crate::id::use_instance_id("cojeev-collapsible");
    let content_id = use_signal(move || default_id.clone());

    use_context_provider(|| CollapsibleContext {
        content_id,
        open,
        set_open,
        disabled,
    });

    let is_open = open();
    let is_disabled = disabled();
    let quiet = timing().quiet;
    let base = attributes!(div {
        class: "v-collapsible",
        "data-slot": "collapsible",
        "data-part": "root",
        "data-state": state_str(is_open),
        "data-disabled": is_disabled.then_some("true"),
        "data-appearance": appearance.map(CollapsibleAppearance::as_str),
        "data-motion-quiet": quiet.then_some("true"),
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Button that toggles its sibling [`CollapsibleContent`].
///
/// Standard triggers append [`CollapsibleIndicator`] unless `indicator` is supplied. When using
/// `r#as`, supply a single caller-owned button element and its contents; no extra sibling is added.
#[component]
pub fn CollapsibleTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Optional replacement for the default [`CollapsibleIndicator`]. Ignored when `r#as` is set.
    indicator: Option<Element>,
    /// Runs before toggling. Prevent the default action to keep the current state.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let controls = is_open.then(|| (ctx.content_id)());

    let on_click = use_callback(move |event: MouseEvent| {
        if *ctx.disabled.peek() {
            return;
        }
        if let Some(handler) = onclick {
            handler.call(event.clone());
        }
        if super::event_helpers::is_mouse_default_prevented(&event) {
            return;
        }
        let next = !*ctx.open.peek();
        ctx.set_open.call(next);
    });

    let base = attributes!(button {
        r#type: "button",
        "data-slot": "collapsible-trigger",
        "data-part": "trigger",
        "data-state": state_str(is_open),
        "data-disabled": is_disabled.then_some("true"),
        disabled: is_disabled,
        "aria-expanded": if is_open { "true" } else { "false" },
        "aria-controls": controls,
        onclick: on_click,
    });
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! {
            button { ..merged,
                {children}
                if let Some(indicator) = indicator {
                    {indicator}
                } else {
                    CollapsibleIndicator {}
                }
            }
        },
    }
}

/// Panel revealed and hidden by [`CollapsibleTrigger`].
///
/// Keeps closed content mounted briefly during the exit height animation when motion is enabled,
/// while marking closed descendants `inert` and `aria-hidden="true"`.
#[component]
pub fn CollapsibleContent(
    /// Optional element ID overriding the generated ID referenced by `aria-controls`.
    id: ReadSignal<Option<String>>,
    /// Keeps the content mounted and visible to the height driver even when closed.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<CollapsibleContext>();
    let timing = use_choreography();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let default_id = use_hook(|| ctx.content_id.peek().clone());
    let content_id = use_memo(move || id().unwrap_or_else(|| default_id.clone()));

    use_effect(move || {
        let next = content_id();
        if *ctx.content_id.peek() != next {
            ctx.content_id.set(next);
        }
    });

    let mut retained = use_signal(|| is_open);
    let on_exit_complete = use_callback(move |()| {
        if !*ctx.open.peek() && *retained.peek() {
            retained.set(false);
        }
    });
    let mount = use_disclosure_height(Some(on_exit_complete));

    use_effect(move || {
        let open = (ctx.open)();
        let quiet = timing().quiet;
        if open {
            if !*retained.peek() {
                retained.set(true);
            }
        } else if (quiet || !BROWSER) && *retained.peek() {
            retained.set(false);
        }
    });

    let present = is_open || retained() || force_mount;
    let base = attributes!(div {
        id: content_id(),
        class: "v-collapsible__body",
        "data-slot": "collapsible-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-disabled": is_disabled.then_some("true"),
        hidden: !present,
        onmounted: mount,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            if present {
                div { "data-disclosure-inner": "true",
                    {children}
                }
            }
        }
    }
}

/// Directional chevron rendered inside a standard [`CollapsibleTrigger`].
#[component]
pub fn CollapsibleIndicator(
    #[props(extends = GlobalAttributes, extends = svg)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(svg {
        "data-slot": "collapsible-indicator",
        "data-part": "indicator",
        "aria-hidden": "true",
        class: "v-chev",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        Icon {
            icon: icons::CHEVRON_DOWN,
            attributes: merged,
        }
    }
}
