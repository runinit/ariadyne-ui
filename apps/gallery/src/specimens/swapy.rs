use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let initial = vec![
        "collect".to_string(),
        "connect".to_string(),
        "continue".to_string(),
    ];
    let mut order = use_signal(|| initial.clone());
    let mut variant = use_signal(|| SwapyVariant::Grid);
    let mut disabled = use_signal(|| false);
    let mut empty = use_signal(|| false);

    let items = if empty() {
        Vec::new()
    } else {
        vec![
            SwapyItem {
                id: "collect".into(),
                label: "Collect".into(),
                content: rsx! { "Gather notes and fragments." },
            },
            SwapyItem {
                id: "connect".into(),
                label: "Connect".into(),
                content: rsx! { "Group related ideas together." },
            },
            SwapyItem {
                id: "continue".into(),
                label: "Continue".into(),
                content: rsx! { "Build on what matters next." },
            },
        ]
    };

    rsx! {
        div { style: "display:grid;gap:16px;width:100%",
            div { style: "display:flex;flex-wrap:wrap;gap:8px",
                Button {
                    id: "mode-grid",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| variant.set(SwapyVariant::Grid),
                    "Grid"
                }
                Button {
                    id: "mode-list",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| variant.set(SwapyVariant::List),
                    "List"
                }
                Button {
                    id: "toggle-disabled",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| disabled.toggle(),
                    if disabled() { "Enable" } else { "Disable" }
                }
                Button {
                    id: "toggle-empty",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| empty.toggle(),
                    if empty() { "Show cards" } else { "Empty" }
                }
                Button {
                    id: "restore-order",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| order.set(initial.clone()),
                    "Restore"
                }
            }
            Swapy {
                id: "swapy-main",
                items,
                order: Some(order()),
                on_order_change: move |next| order.set(next),
                variant: variant(),
                disabled: disabled(),
            }
        }
    }
}
