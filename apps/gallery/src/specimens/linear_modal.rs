use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const STUDY_IMAGE: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%20800%20600%22%3E%3Crect%20width%3D%22800%22%20height%3D%22600%22%20fill%3D%22%23aec9d1%22%2F%3E%3Cpath%20d%3D%22M0%20470Q180%20150%20370%20380T800%20290V600H0%22%20fill%3D%22%23a7b974%22%2F%3E%3Ccircle%20cx%3D%22500%22%20cy%3D%22210%22%20r%3D%22154%22%20fill%3D%22%23edacc6%22%2F%3E%3Ccircle%20cx%3D%22140%22%20cy%3D%2290%22%20r%3D%2290%22%20fill%3D%22%23f1d58d%22%2F%3E%3Cpath%20d%3D%22M50%20500Q270%2030%20710%20480M30%20550Q330%2090%20750%20530%22%20fill%3D%22none%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%223%22%2F%3E%3Cpath%20d%3D%22M500%20110v200M400%20210h200%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%222%22%2F%3E%3C%2Fsvg%3E";

#[component]
pub fn Specimen() -> Element {
    let mut variant = use_signal(|| LinearModalVariant::Card);
    let mut saved = use_signal(|| false);

    rsx! {
        div { style: "display:grid;gap:16px;justify-items:start;width:100%",
            div { style: "display:flex;flex-wrap:wrap;gap:8px;align-items:center",
                Button {
                    id: "variant-card",
                    size: ButtonSize::Sm,
                    variant: if variant() == LinearModalVariant::Card { ButtonVariant::Default } else { ButtonVariant::Secondary },
                    "aria-pressed": if variant() == LinearModalVariant::Card { "true" } else { "false" },
                    onclick: move |_| variant.set(LinearModalVariant::Card),
                    "Card"
                }
                Button {
                    id: "variant-compact",
                    size: ButtonSize::Sm,
                    variant: if variant() == LinearModalVariant::Compact { ButtonVariant::Default } else { ButtonVariant::Secondary },
                    "aria-pressed": if variant() == LinearModalVariant::Compact { "true" } else { "false" },
                    onclick: move |_| variant.set(LinearModalVariant::Compact),
                    "Compact"
                }
                Button {
                    id: "variant-centered",
                    size: ButtonSize::Sm,
                    variant: if variant() == LinearModalVariant::Centered { ButtonVariant::Default } else { ButtonVariant::Secondary },
                    "aria-pressed": if variant() == LinearModalVariant::Centered { "true" } else { "false" },
                    onclick: move |_| variant.set(LinearModalVariant::Centered),
                    "Centered"
                }
            }
            LinearModal {
                title: "Room for good ideas",
                eyebrow: "Notebook study ·01",
                description: "A quiet place to collect, connect and continue.",
                src: STUDY_IMAGE,
                alt: "Pink sun and olive hills crossed by fine ink contours",
                variant: variant(),
                p { "Some ideas arrive as fragments. Give them somewhere to land, and a small thread to follow back." }
                p { "One clear subject. Two fine lines. Enough space for the next thought." }
                div { style: "display:flex;gap:16px;align-items:center;flex-wrap:wrap;padding:12px 0",
                    Button {
                        id: "keep-study",
                        variant: ButtonVariant::Accent,
                        "aria-pressed": if saved() { "true" } else { "false" },
                        onclick: move |_| saved.set(!saved()),
                        Icon { icon: icons::BOOKMARK }
                        if saved() { "Remove study" } else { "Keep this study" }
                    }
                    span { role: "status",
                        if saved() { "Kept locally in this example." } else { "A local notebook study." }
                    }
                }
            }
            p { id: "study-status", role: "status", style: "margin:0;line-height:1.5;color:var(--v-text-2);font-size:var(--fs-control)",
                if saved() { "1 study kept. Your collection stays when you change the view." } else { "Open the study to keep it in this sample collection." }
            }
        }
    }
}
