use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut right = use_signal(|| false);
    let mut speed = use_signal(MarqueeSpeed::default);
    let mut deep = use_signal(|| false);
    let cards = [
        ("Make something useful", "Ideas into everyday tools"),
        ("Leave room to explore", "Small experiments welcome"),
        ("Share what you learn", "A good idea travels"),
        ("Find your own rhythm", "Steady is a good speed"),
    ].into_iter().map(|(title,note)| rsx! {
        div { style: "display:grid;gap:4px;padding:10px 16px;background:var(--card);border-radius:var(--r-card);font-size:14px;line-height:20px",
            strong { "{title}" }
            span { "{note}" }
        }
    }).collect::<Vec<_>>();
    let words = ["A little wonder", "Room to grow", "Ideas in motion"].into_iter().map(|word| rsx! {
        strong { style: "display:block;font-size:clamp(24px,4vw,48px);line-height:1.2", "{word}" }
    }).collect::<Vec<_>>();
    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0",
            div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:12px",
                button { id:"mq-direction", r#type:"button", onclick:move |_|right.toggle(), "Reverse direction" }
                label { r#for:"mq-pace", "Pace" }
                select { id:"mq-pace", onchange:move |event|speed.set(match event.value().as_str() {
                    "normal"=>MarqueeSpeed::Normal, "fast"=>MarqueeSpeed::Fast, _=>MarqueeSpeed::Slow,
                }),
                    option { value:"slow", "Slow" }
                    option { value:"normal", "Normal" }
                    option { value:"fast", "Fast" }
                }
            }
            Marquee { id:"mq-cards", label:"Ideas to carry with you", items:cards, speed:speed(),
                default_paused:true,
                direction:if right() {MarqueeDirection::Right} else {MarqueeDirection::Left}
            }
            div {
                button { id:"mq-depth", r#type:"button", onclick:move |_|deep.toggle(), "Change depth" }
            }
            Marquee { id:"mq-words", label:"Words with a little perspective", items:words,
                default_paused:true,
                pixels_per_second:32.0, presentation:MarqueePresentation::Depth, respond_to_scroll:true,
                depth:if deep() {1.0} else {0.65}
            }
        }
    }
}
