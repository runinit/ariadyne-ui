use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut replay = use_signal(|| 0_u64);
    let mut completed = use_signal(|| 0_u64);
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            ArticleHeadings {
                id: "headings-main",
                items: vec![
                    ArticleHeadingItem {
                        id: "context".into(),
                        title: "Ideas worth keeping".into(),
                        meta: Some("Product notes · 6 min read".into()),
                        href: Some("#context".into()),
                    },
                    ArticleHeadingItem {
                        id: "finish".into(),
                        title: "Small promises".into(),
                        meta: None,
                        href: None,
                    },
                ],
                paused: paused(),
                replay_key: replay(),
                on_decode_complete: move |_| completed += 1,
            }
            div { style: "display:flex;gap:16px;flex-wrap:wrap",
                button {
                    id: "headings-pause",
                    r#type: "button",
                    "aria-pressed": "{paused}",
                    onclick: move |_| paused.toggle(),
                    if paused() {
                        "Allow motion"
                    } else {
                        "Keep headings still"
                    }
                }
                button {
                    id: "headings-replay",
                    r#type: "button",
                    "data-completions": "{completed}",
                    onclick: move |_| {
                        paused.set(false);
                        replay += 1;
                    },
                    "Replay decode"
                }
            }
            ArticleHeadings {
                label: "Notebook",
                heading_level: 3,
                size: ReferenceTextSize::Sm,
                paused: true,
                items: vec![
                    ArticleHeadingItem {
                        id: "space".into(),
                        title: "A 👩‍🚀 idea".into(),
                        meta: None,
                        href: None,
                    },
                ],
            }
            ArticleHeadings {
                label: "Features",
                heading_level: 4,
                size: ReferenceTextSize::Lg,
                duration: 1200.,
                stagger: 220.,
                scramble_length: 7.,
                tail_chance: 0.06,
                paused: paused(),
                replay_key: replay(),
                items: vec![
                    ArticleHeadingItem {
                        id: "open".into(),
                        title: "Open skies".into(),
                        meta: None,
                        href: None,
                    },
                ],
            }
        }
    }
}
