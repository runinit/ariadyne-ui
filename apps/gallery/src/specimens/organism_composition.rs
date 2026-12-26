use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const KINDS: [(OrganismKind, &str); 7] = [
    (OrganismKind::Profile, "Profile"),
    (OrganismKind::SidePanel, "Panel"),
    (OrganismKind::Dock, "Dock"),
    (OrganismKind::Chat, "Chat"),
    (OrganismKind::Focus, "Focus"),
    (OrganismKind::Invite, "Invite"),
    (OrganismKind::Dashboard, "Board"),
];

#[component]
pub fn Specimen() -> Element {
    let mut kind = use_signal(|| OrganismKind::Profile);
    let mut assembled = use_signal(|| true);
    let mut particles = use_signal(|| 0_usize);

    let active_kind = kind();
    let is_assembled = assembled();
    let particle_count = particles();

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:440px;min-width:0;margin-inline:auto",
            div { style: "display:flex;align-items:center;gap:6px;flex-wrap:wrap",
                for (item_kind, label) in KINDS {
                    {
                        let is_active = active_kind == item_kind;
                        let id = format!("kind-{}", item_kind.as_str());
                        rsx! {
                            Button {
                                key: "{id}",
                                id,
                                variant: if is_active {
                                    ButtonVariant::Accent
                                } else {
                                    ButtonVariant::Secondary
                                },
                                size: ButtonSize::Sm,
                                "aria-pressed": if is_active { "true" } else { "false" },
                                onclick: move |_| kind.set(item_kind),
                                "{label}"
                            }
                        }
                    }
                }
                Button {
                    id: "toggle-assembled",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    style: "min-width:96px",
                    "aria-pressed": if !is_assembled { "true" } else { "false" },
                    onclick: move |_| assembled.toggle(),
                    if is_assembled { "Scatter" } else { "Assemble" }
                }
                Button {
                    id: "toggle-particles",
                    variant: if particle_count > 0 {
                        ButtonVariant::Accent
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    "aria-pressed": if particle_count > 0 { "true" } else { "false" },
                    onclick: move |_| {
                        let next = if particles() > 0 { 0 } else { 64 };
                        particles.set(next);
                    },
                    "Particles"
                }
            }

            OrganismComposition {
                kind: active_kind,
                assembled: is_assembled,
                particle_count,
                duration_seconds: 300.0,
                default_state: OrganismState {
                    focus_remaining_seconds: Some(123),
                    ..Default::default()
                },
            }
        }
    }
}
