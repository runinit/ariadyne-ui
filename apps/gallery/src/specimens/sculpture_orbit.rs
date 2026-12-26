use ariadyne_ui::ui::{Button, ButtonVariant, SculptureOrbit, SculptureOrbitState};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut disabled = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            SculptureOrbit {
                disabled: disabled(),
                render: move |state: SculptureOrbitState| {
                    let SculptureOrbitState { turn, pitch, zoom, .. } = state;
                    let degrees = |angle: f64| (angle + 0.5).floor() as i32;
                    let readout = format!("Turn {}° · Tilt {}° · {}%", degrees(turn), degrees(pitch), (zoom * 100.0).round());
                    rsx! {
                        div { style: "display:grid;place-items:center;height:260px;background:var(--v-beige);user-select:none",
                            div {
                                "aria-hidden": "true",
                                width: "112px",
                                height: "112px",
                                border: "3px solid var(--v-text)",
                                border_radius: "50% 12% 12%",
                                background: "var(--v-pink)",
                                box_shadow: "10px 10px 0 var(--v-text)",
                                transform: "perspective(420px) rotateX({pitch}deg) rotateY({turn}deg) scale({zoom})",
                            }
                            span { style: "font-variant-numeric:tabular-nums", "{readout}" }
                        }
                    }
                },
            }
            Button {
                id: "toggle-orbit", variant: ButtonVariant::Secondary,
                onclick: move |_| disabled.toggle(),
                if disabled() { "Enable orbit" } else { "Disable orbit" }
            }
        }
    }
}
