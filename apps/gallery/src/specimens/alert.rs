use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const TONES: &[(AlertVariant, IconData, &str)] = &[
    (AlertVariant::Default, icons::BELL, "Default"),
    (AlertVariant::Info, icons::INFO, "Info"),
    (AlertVariant::Ok, icons::CHECK, "Ok"),
    (AlertVariant::Warn, icons::TRIANGLE_ALERT, "Warn"),
    (AlertVariant::Danger, icons::OCTAGON_ALERT, "Danger"),
    (AlertVariant::Pink, icons::SPARKLES, "Pink"),
];

#[component]
pub fn Specimen() -> Element {
    let mut dismissed = use_signal(|| false);
    let tone_grid =
        "display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:8px;margin-bottom:10px";
    let pres_grid =
        "display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:10px";

    rsx! {
        div { style: tone_grid,
            for (variant , icon , title) in TONES.iter().copied() {
                Alert { variant, role: if variant == AlertVariant::Danger { "alert" } else { "status" },
                    AlertIcon {
                        Icon { icon }
                    }
                    AlertBody {
                        AlertTitle { "{title}" }
                    }
                }
            }
        }
        div { style: pres_grid,
            Alert {
                id: "alert-note",
                variant: AlertVariant::Info,
                presentation: AlertPresentation::Note,
                role: "status",
                AlertIcon {
                    Icon { icon: icons::INFO }
                }
                AlertBody {
                    AlertKicker { "Note" }
                    AlertTitle { "Quiet reminder" }
                    AlertDescription { "Local drafts stay on this device." }
                }
            }
            Alert {
                id: "alert-banner",
                variant: AlertVariant::Ok,
                presentation: AlertPresentation::Banner,
                role: "status",
                AlertIcon {
                    Icon { icon: icons::CHECK }
                }
                AlertBody {
                    AlertTitle { "Ready to share" }
                    AlertDescription { "All sections are checked." }
                    AlertActions {
                        Button { id: "banner-action", size: ButtonSize::Sm, variant: ButtonVariant::Outline, "Review" }
                    }
                }
            }
            if !dismissed() {
                Alert {
                    id: "alert-dispatch",
                    variant: AlertVariant::Warn,
                    presentation: AlertPresentation::Dispatch,
                    role: "status",
                    AlertIcon {
                        Icon { icon: icons::TRIANGLE_ALERT }
                    }
                    AlertBody {
                        AlertKicker { "Dispatch" }
                        AlertTitle { "Release ready" }
                        AlertDescription { "Confirm notes before publishing." }
                        AlertActions {
                            Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, "Open notes" }
                        }
                    }
                    AlertClose {
                        id: "dismiss-btn",
                        onclick: move |_| dismissed.set(true),
                        Icon { icon: icons::CLOSE }
                    }
                }
            } else {
                div {
                    id: "dismissed-state",
                    class: "v-message-example__restored",
                    p { "Dispatch dismissed." }
                    Button {
                        id: "restore-btn",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| dismissed.set(false),
                        "Show dispatch"
                    }
                }
            }
        }
    }
}
