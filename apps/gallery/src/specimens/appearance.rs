use ariadyne_ui::ui::{AppearanceControls, AppearanceMenu, AppearanceProvider, ThemePreferences};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut settings = use_signal(ThemePreferences::default);

    rsx! {
        AppearanceProvider {
            div { style: "display:grid;gap:20px;max-width:420px;width:100%",
                div { style: "display:flex;align-items:center;gap:12px;flex-wrap:wrap",
                    AppearanceMenu { class: "menu-default" }
                    AppearanceMenu { compact: true, class: "menu-compact" }
                    AppearanceMenu { responsive: true, class: "menu-responsive" }
                }
                AppearanceControls {
                    id: "appearance-controls",
                    value: Some(settings()),
                    on_value_change: move |next| settings.set(next),
                }
            }
        }
    }
}
