use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
fn DirectionBadge(id: &'static str) -> Element {
    let dir = use_direction();
    rsx! {
        span { id, class: "v-meta", "data-dir": dir.as_str(), "{dir.as_str()}" }
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut rtl = use_signal(|| true);
    let current = if rtl() {
        TextDirection::Rtl
    } else {
        TextDirection::Ltr
    };

    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0;max-width:460px",
            div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:10px",
                Button {
                    id: "dir-toggle",
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| rtl.toggle(),
                    if rtl() { "Direction: right to left" } else { "Direction: left to right" }
                }
                span { class: "v-meta", "Root: " DirectionBadge { id: "ctx-root" } }
            }
            Direction { id: "dir-interactive", dir: current,
                Card { size: CardSize::Sm,
                    CardHeader { style: "margin-bottom:6px",
                        CardTitle {
                            if rtl() { "مساحة للأفكار" } else { "Room for ideas" }
                        }
                        DirectionBadge { id: "ctx-interactive" }
                    }
                    CardContent {
                        CardDescription {
                            if rtl() { "كل خطوة صغيرة تصنع فرقاً." } else { "Every small step makes a difference." }
                        }
                    }
                    CardFooter { style: "margin-top:12px",
                        Button { id: "dir-action",
                            Icon { icon: if rtl() { icons::ARROW_LEFT } else { icons::ARROW_RIGHT } }
                            if rtl() { "متابعة" } else { "Continue" }
                        }
                    }
                }
            }
            Direction { id: "dir-default",
                Card { variant: CardVariant::Cream, size: CardSize::Sm,
                    CardHeader { style: "margin-bottom:4px",
                        CardTitle { "Default RTL" }
                        DirectionBadge { id: "ctx-default" }
                    }
                    CardContent {
                        CardDescription { "Omitting dir applies right-to-left alignment and context." }
                    }
                }
            }
            DirectionProvider { dir: TextDirection::Rtl,
                div { style: "display:flex;flex-wrap:wrap;gap:12px;align-items:center",
                    span { class: "v-meta", "Provider: " DirectionBadge { id: "ctx-outer" } }
                    DirectionProvider { dir: TextDirection::Ltr,
                        span { class: "v-meta", "Nested: " DirectionBadge { id: "ctx-nested" } }
                    }
                }
            }
        }
    }
}
