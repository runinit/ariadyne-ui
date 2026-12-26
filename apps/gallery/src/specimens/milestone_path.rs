use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, Meta, Milestone, MilestoneAction, MilestoneDuration,
    MilestonePath, MilestonePresentation, MilestoneTravel,
};
use dioxus::prelude::*;

fn build_items(
    current: usize,
    failed: bool,
    retry: Callback<()>,
    include_nested: bool,
) -> Vec<Milestone> {
    struct Def {
        id: &'static str,
        title: &'static str,
        ms: f64,
        detail: Option<&'static str>,
        nested: bool,
    }
    let defs = [
        Def {
            id: "m-0",
            title: "Plan",
            ms: 252_000.0,
            detail: Some("Two notes kept."),
            nested: false,
        },
        Def {
            id: "m-1",
            title: "Build",
            ms: 1_105_000.0,
            detail: None,
            nested: include_nested,
        },
        Def {
            id: "m-2",
            title: "Ship",
            ms: 538_000.0,
            detail: None,
            nested: false,
        },
    ];

    defs.into_iter()
        .enumerate()
        .map(|(index, def)| {
            let steps = if def.nested {
                vec![if index < current {
                    Milestone::complete("m-1-0", rsx! { "Draft" })
                } else if index == current && !failed {
                    Milestone::current("m-1-0", rsx! { "Draft" })
                } else {
                    Milestone::upcoming("m-1-0", rsx! { "Draft" })
                }]
            } else {
                Vec::new()
            };

            let mut item = if index < current {
                let mut m = Milestone::complete(def.id, rsx! { "{def.title}" });
                m.duration = Some(MilestoneDuration::Frozen { elapsed_ms: def.ms });
                m
            } else if index > current {
                Milestone::upcoming(def.id, rsx! { "{def.title}" })
            } else if failed {
                let mut m = Milestone::needs(
                    def.id,
                    rsx! { "{def.title}" },
                    MilestoneAction {
                        label: "Try again".to_string(),
                        on_action: retry,
                    },
                );
                m.meta = Some(rsx! { "Could not save draft." });
                m.duration = Some(MilestoneDuration::Frozen {
                    elapsed_ms: 83_000.0,
                });
                m
            } else {
                let mut m = Milestone::current(def.id, rsx! { "{def.title}" });
                m.duration = None;
                m
            };
            item.details = def.detail.map(|text| rsx! { "{text}" });
            item.steps = steps;
            item
        })
        .collect()
}

#[component]
pub fn Specimen() -> Element {
    let mut current = use_signal(|| 1usize);
    let mut failed = use_signal(|| false);
    let mut travel = use_signal(|| MilestoneTravel::Seed);
    let mut presentation = use_signal(|| Some(MilestonePresentation::Journey));
    let mut selected = use_signal(|| None::<String>);

    let retry = use_callback(move |()| {
        failed.set(false);
    });
    let on_select = use_callback(move |id: String| {
        selected.set(Some(id));
    });

    let items = use_memo(move || build_items(current(), failed(), retry, true));
    let done = current().min(3);
    let sel_text = selected().map_or_else(String::new, |id| format!(" · Selected: {id}"));
    let status_text = format!("{done} of 3 completed{sel_text}");

    let complete_label = if current() >= 3 { "Restart" } else { "Complete" };

    rsx! {
        div { class: "v-milestone-example", style: "gap: 12px;",
            div { class: "v-milestone-example__actions", style: "gap: 8px;",
                Button {
                    id: "mp-travel-seed",
                    size: ButtonSize::Sm,
                    variant: if travel() == MilestoneTravel::Seed { ButtonVariant::Default } else { ButtonVariant::Outline },
                    onclick: move |_| travel.set(MilestoneTravel::Seed),
                    "Seed"
                }
                Button {
                    id: "mp-travel-droplet",
                    size: ButtonSize::Sm,
                    variant: if travel() == MilestoneTravel::Droplet { ButtonVariant::Default } else { ButtonVariant::Outline },
                    onclick: move |_| travel.set(MilestoneTravel::Droplet),
                    "Droplet"
                }
                Button {
                    id: "mp-travel-division",
                    size: ButtonSize::Sm,
                    variant: if travel() == MilestoneTravel::Division { ButtonVariant::Default } else { ButtonVariant::Outline },
                    onclick: move |_| travel.set(MilestoneTravel::Division),
                    "Division"
                }
                Button {
                    id: "mp-pres-journey",
                    size: ButtonSize::Sm,
                    variant: if presentation() == Some(MilestonePresentation::Journey) { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| presentation.set(Some(MilestonePresentation::Journey)),
                    "Journey"
                }
                Button {
                    id: "mp-pres-sequence",
                    size: ButtonSize::Sm,
                    variant: if presentation() == Some(MilestonePresentation::Sequence) { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| presentation.set(Some(MilestonePresentation::Sequence)),
                    "Sequence"
                }
                Button {
                    id: "mp-pres-review",
                    size: ButtonSize::Sm,
                    variant: if presentation() == Some(MilestonePresentation::Review) { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| presentation.set(Some(MilestonePresentation::Review)),
                    "Review"
                }
            }
            MilestonePath {
                id: "mp-main",
                presentation,
                travel,
                items,
                on_milestone_select: on_select,
            }
            div { class: "v-milestone-example__actions", style: "gap: 8px;",
                Button {
                    id: "mp-complete",
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        let next = current();
                        failed.set(false);
                        current.set(if next >= 3 { 0 } else { next + 1 });
                    },
                    "{complete_label}"
                }
                Button {
                    id: "mp-fail",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    disabled: current() >= 3 || failed(),
                    onclick: move |_| failed.set(true),
                    "Fail"
                }
                Button {
                    id: "mp-reset",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        failed.set(false);
                        current.set(1);
                        selected.set(None);
                    },
                    "Reset"
                }
                Meta { id: "mp-status", role: "status", "{status_text}" }
            }
        }
    }
}
