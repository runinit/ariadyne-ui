use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

const AVATAR_IN: &str = "width:36px;height:36px;border-radius:var(--r-pill);background:var(--v-pink-soft);color:var(--v-text);display:grid;place-items:center;font-size:var(--fs-caps);font-weight:var(--fw-semibold)";
const AVATAR_ME: &str = "width:36px;height:36px;border-radius:var(--r-pill);background:var(--v-blue-soft);color:var(--v-text);display:grid;place-items:center;font-size:var(--fs-caps);font-weight:var(--fw-semibold)";
const BUBBLE_IN: &str = "padding:10px 14px;background:var(--card);border:1px solid var(--v-border);font-size:var(--fs-control);line-height:1.45";
const BUBBLE_ME: &str = "padding:10px 14px;background:var(--v-pink-soft);border:1px solid var(--v-border);font-size:var(--fs-control);line-height:1.45";
const TOGGLE_BTN: &str = "padding:8px 14px;min-height:44px;border-radius:var(--r-pill);background:var(--card);color:var(--v-text);border:1px solid var(--v-border);font-size:var(--fs-control);font-weight:var(--fw-semibold);cursor:pointer;justify-self:start";

#[component]
pub fn Specimen() -> Element {
    let mut is_me = use_signal(|| false);
    let live_variant = if is_me() {
        MessageVariant::Me
    } else {
        MessageVariant::Default
    };

    rsx! {
        div { style: "display:grid;gap:16px;width:100%;max-width:640px;min-width:0",
            Message { id: "msg-default",
                div { "data-slot": "avatar", style: AVATAR_IN, "SJ" }
                MessageContent {
                    div { class: "v-bubble", style: BUBBLE_IN, "I have grouped your notes into three themes." }
                    div { class: "v-bubble", style: BUBBLE_IN, "Want to review the summary next?" }
                    MessageDescription { "Cojeev · 09:41" }
                }
            }
            Message { id: "msg-me", variant: MessageVariant::Me,
                div { "data-slot": "avatar", style: AVATAR_ME, "You" }
                MessageContent {
                    div { class: "v-bubble", style: BUBBLE_ME, "Let’s start with the reading list." }
                    div { class: "v-bubble", style: BUBBLE_ME, "Keep the references together." }
                    MessageDescription { "You · 09:42" }
                }
            }
            Message {
                id: "msg-article",
                r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                svg {
                    "aria-hidden": "true",
                    width: "24",
                    height: "24",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    style: "color:var(--muted-foreground)",
                    circle { cx: "12", cy: "12", r: "9" }
                    path { d: "M12 8v4l3 2" }
                }
                MessageContent {
                    div { class: "v-bubble", style: BUBBLE_IN, "supercalifragilisticexpialidocious-reading-list-identifier-0123456789" }
                    MessageDescription {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        "Archive · 09:45"
                    }
                }
            }
            div { style: "display:grid;gap:10px;padding-top:8px;border-top:1px solid var(--v-border);min-width:0",
                button {
                    id: "msg-toggle",
                    r#type: "button",
                    style: TOGGLE_BTN,
                    onclick: move |_| is_me.toggle(),
                    if is_me() { "Switch to default" } else { "Switch to me" }
                }
                Message { id: "msg-live", variant: live_variant,
                    if is_me() {
                        div { "data-slot": "avatar", style: AVATAR_ME, "You" }
                    } else {
                        div { "data-slot": "avatar", style: AVATAR_IN, "SJ" }
                    }
                    MessageContent {
                        if is_me() {
                            div { class: "v-bubble", style: BUBBLE_ME, "Aligned to the trailing edge." }
                        } else {
                            div { class: "v-bubble", style: BUBBLE_IN, "Aligned to the leading edge." }
                        }
                        MessageDescription {
                            if is_me() { "You · 09:46" } else { "Cojeev · 09:46" }
                        }
                    }
                }
            }
        }
    }
}
