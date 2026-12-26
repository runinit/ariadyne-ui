use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut light = use_signal(|| ThemeMode::Light);
    let mut dark = use_signal(|| ThemeMode::Dark);
    let mut icon_only = use_signal(|| ThemeMode::Light);
    let mut custom = use_signal(|| ThemeMode::Light);
    let mut responsive = use_signal(|| ThemeMode::Light);
    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center";
    rsx! {
        div { style: "display:grid;gap:16px;justify-items:start",
            div { style: row,
                ThemeToggle {
                    id: "toggle",
                    mode: light(),
                    on_mode_change: move |(next, _)| light.set(next),
                }
                ThemeToggle {
                    id: "dark-toggle",
                    mode: dark(),
                    on_mode_change: move |(next, _)| dark.set(next),
                }
                ThemeToggle {
                    id: "icon-only",
                    mode: icon_only(),
                    show_label: false,
                    on_mode_change: move |(next, _)| icon_only.set(next),
                }
            }
            div { style: row,
                ThemeToggle {
                    id: "custom-label",
                    mode: custom(),
                    label: rsx! { {if custom() == ThemeMode::Dark { "Night" } else { "Day" }} },
                    on_mode_change: move |(next, _)| custom.set(next),
                }
                ThemeToggle {
                    id: "responsive-toggle",
                    mode: responsive(),
                    responsive: true,
                    on_mode_change: move |(next, _)| responsive.set(next),
                }
                ThemeToggle {
                    id: "disabled-toggle",
                    mode: ThemeMode::Light,
                    disabled: true,
                    on_mode_change: move |_| {},
                }
                button {
                    id: "flip-mode",
                    r#type: "button",
                    onclick: move |_| {
                        light.set(if light() == ThemeMode::Dark {
                            ThemeMode::Light
                        } else {
                            ThemeMode::Dark
                        });
                    },
                    "Flip mode"
                }
            }
        }
    }
}
