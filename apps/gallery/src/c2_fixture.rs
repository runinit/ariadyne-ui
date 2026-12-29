//! Deterministic opt-in C2 morph scaling and composition-menu fixture.
//!
//! Activated only with `--features c2-fixture` (and instrumented with `--features c2-metrics`).
//! Keeps telemetry controls as plain HTML `<button>` elements so they never attach `use_morph`
//! or skew mounted host counts.

use crate::parity;
use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

const INSTRUMENTED: bool = cfg!(feature = "c2-metrics");
const CTRL_STYLE: &str =
    "width:104px;height:44px;min-width:104px;padding:0 12px;box-sizing:border-box;";
const GRID_STYLE: &str = "padding:0 24px;display:grid;grid-template-columns:repeat(10,104px);gap:8px;box-sizing:border-box;";
const OFFSCREEN_GRID_STYLE: &str = "padding:0 24px 48px;display:grid;grid-template-columns:repeat(10,104px);gap:8px;box-sizing:border-box;";
const STATUS_STYLE: &str =
    "height:28px;line-height:28px;padding:0 24px;box-sizing:border-box;font-size:12px;margin:0;";

fn parse_usize_param(name: &str, default: usize) -> usize {
    parity::query(name)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default)
}

fn format_metrics_json(cycle: usize, mounted: bool, count: usize) -> String {
    #[cfg(feature = "c2-metrics")]
    let morph = ariadyne_ui::motion::metrics::snapshot_json();
    #[cfg(not(feature = "c2-metrics"))]
    let morph = "null".to_owned();

    format!(
        r#"{{"instrumented":{INSTRUMENTED},"cycle":{cycle},"mounted":{mounted},"count":{count},"morph":{morph}}}"#
    )
}

/// Deterministic opt-in C2 morph scaling and composition-menu fixture.
#[component]
pub fn Fixture(
    /// Fixture mode (`"c2-morph"` or `"c2-composition-menu"`).
    mode: String,
) -> Element {
    let (count, visible_end) = use_hook(|| {
        let count = parse_usize_param("count", 10).clamp(1, 5000);
        let visible_cap = parse_usize_param("visible", 100).clamp(1, count);
        (count, count.min(visible_cap))
    });
    let mut mounted = use_signal(|| true);
    let mut cycle = use_signal(|| 0_usize);
    let mut metrics_json = use_signal(String::new);
    let mut seq = use_signal(|| 0_usize);
    let mut reset_seq = use_signal(|| 0_usize);
    let mut schedule = use_signal(|| "Daily".to_owned());
    let mut sort = use_signal(|| "Title");

    let is_mounted = mounted();
    let cycle_val = cycle();
    let mounted_attr = if is_mounted { "true" } else { "false" };
    let instrumented_attr = if INSTRUMENTED { "true" } else { "false" };

    let on_snapshot = move |_| {
        let cycle_now = *cycle.peek();
        let mounted_now = *mounted.peek();
        let next_seq = *seq.peek() + 1;
        metrics_json.set(format_metrics_json(cycle_now, mounted_now, count));
        seq.set(next_seq);
    };
    let on_reset = move |_| {
        #[cfg(feature = "c2-metrics")]
        ariadyne_ui::motion::metrics::reset();
        let next_reset = *reset_seq.peek() + 1;
        reset_seq.set(next_reset);
    };
    let on_unmount = move |_| {
        mounted.set(false);
    };
    let on_mount = move |_| {
        let next_cycle = *cycle.peek() + 1;
        cycle.set(next_cycle);
        mounted.set(true);
    };

    if mode.as_str() == "c2-composition-menu" {
        return rsx! {
            div {
                style: "position:fixed;inset:0;overflow:auto;background:var(--v-bg,#fff);padding:24px;box-sizing:border-box;",
                div {
                    id: "c2-status",
                    "data-c2-mode": "c2-composition-menu",
                    "data-c2-count": "{count}",
                    "data-c2-visible-target": "{visible_end}",
                    "data-c2-mounted": mounted_attr,
                    "data-c2-cycle": "{cycle_val}",
                    "data-c2-instrumented": instrumented_attr,
                    style: STATUS_STYLE,
                    "C2 composition-menu fixture · cycle={cycle_val} · mounted={is_mounted}"
                }
                button {
                    id: "c2-btn-snapshot",
                    r#type: "button",
                    hidden: true,
                    onclick: on_snapshot,
                    "snapshot"
                }
                button {
                    id: "c2-btn-reset",
                    r#type: "button",
                    hidden: true,
                    onclick: on_reset,
                    "reset"
                }
                button {
                    id: "c2-btn-unmount",
                    r#type: "button",
                    hidden: true,
                    onclick: on_unmount,
                    "unmount"
                }
                button {
                    id: "c2-btn-mount",
                    r#type: "button",
                    hidden: true,
                    onclick: on_mount,
                    "mount"
                }
                pre {
                    id: "c2-metrics-json",
                    hidden: true,
                    "data-seq": "{seq}",
                    "data-reset-seq": "{reset_seq}",
                    "{metrics_json}"
                }
                if is_mounted {
                    div {
                        style: "display:flex;flex-direction:column;gap:24px;max-width:640px;",
                        OrganismComposition {
                            key: "{cycle_val}-org",
                            kind: OrganismKind::Profile,
                            assembled: true,
                            particle_count: 64,
                            duration_seconds: 300.0,
                        }
                        div {
                            style: "display:grid;gap:var(--s-2);width:100%;max-width:320px;",
                            Label { r#for: "c2-comp-select", "Review rhythm" }
                            Select {
                                key: "{cycle_val}-select",
                                value: Some(schedule()),
                                on_value_change: move |next| schedule.set(next),
                                SelectTrigger {
                                    id: "c2-comp-select",
                                    aria_label: "Review rhythm",
                                    style: "width:100%;",
                                    SelectValue { "{schedule}" }
                                }
                                SelectContent {
                                    SelectGroup {
                                        SelectLabel { "Reflection schedule" }
                                        SelectItem { value: "Daily", show_indicator: true, "Daily" }
                                        SelectItem { value: "Weekly", show_indicator: true, "Weekly" }
                                        SelectItem { value: "Monthly", disabled: true, show_indicator: true, "Monthly · unavailable" }
                                        SelectItem { value: "Off", show_indicator: true, "Off" }
                                    }
                                }
                            }
                        }
                        div {
                            style: "display:flex;align-items:center;gap:12px;",
                            DropdownMenu {
                                key: "{cycle_val}-dropdown",
                                DropdownMenuTrigger {
                                    id: "c2-comp-dropdown",
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    chevron: true,
                                    "Sort notes"
                                }
                                DropdownMenuContent {
                                    aria_label: "Sort notes",
                                    for order in ["Title", "Last edited", "Created", "Word count"] {
                                        DropdownMenuItem {
                                            key: "{order}",
                                            text_value: order,
                                            on_select: move |_| sort.set(order),
                                            "{order}"
                                        }
                                    }
                                }
                            }
                            output { id: "c2-comp-sort-output", "Sorted by {sort}" }
                        }
                    }
                }
            }
        };
    }

    rsx! {
        div {
            style: "position:fixed;inset:0;overflow:auto;background:var(--v-bg,#fff);margin:0;padding:0;",
            div {
                id: "c2-status",
                "data-c2-mode": "c2-morph",
                "data-c2-count": "{count}",
                "data-c2-visible-target": "{visible_end}",
                "data-c2-mounted": mounted_attr,
                "data-c2-cycle": "{cycle_val}",
                "data-c2-instrumented": instrumented_attr,
                style: STATUS_STYLE,
                "C2 morph fixture · count={count} · visible={visible_end} · cycle={cycle_val} · mounted={is_mounted}"
            }
            button {
                id: "c2-btn-snapshot",
                r#type: "button",
                hidden: true,
                onclick: on_snapshot,
                "snapshot"
            }
            button {
                id: "c2-btn-reset",
                r#type: "button",
                hidden: true,
                onclick: on_reset,
                "reset"
            }
            button {
                id: "c2-btn-unmount",
                r#type: "button",
                hidden: true,
                onclick: on_unmount,
                "unmount"
            }
            button {
                id: "c2-btn-mount",
                r#type: "button",
                hidden: true,
                onclick: on_mount,
                "mount"
            }
            pre {
                id: "c2-metrics-json",
                hidden: true,
                "data-seq": "{seq}",
                "data-reset-seq": "{reset_seq}",
                "{metrics_json}"
            }
            if is_mounted {
                div {
                    id: "c2-zone-a",
                    style: "padding:12px 24px;height:212px;box-sizing:border-box;",
                    Button {
                        key: "{cycle_val}-0",
                        id: "c2-ctrl-0",
                        "data-c2-ctrl": "0",
                        "data-c2-zone": "visible",
                        style: CTRL_STYLE,
                        "Btn 0"
                    }
                }
                div {
                    id: "c2-zone-b",
                    style: GRID_STYLE,
                    for i in 1..visible_end {
                        Button {
                            key: "{cycle_val}-{i}",
                            id: "c2-ctrl-{i}",
                            "data-c2-ctrl": "{i}",
                            "data-c2-zone": "visible",
                            style: CTRL_STYLE,
                            "Btn {i}"
                        }
                    }
                }
                if count > visible_end {
                    div {
                        id: "c2-offscreen-spacer",
                        style: "height:300px;flex-shrink:0;",
                    }
                    div {
                        id: "c2-zone-c",
                        style: OFFSCREEN_GRID_STYLE,
                        for i in visible_end..count {
                            Button {
                                key: "{cycle_val}-{i}",
                                id: "c2-ctrl-{i}",
                                "data-c2-ctrl": "{i}",
                                "data-c2-zone": "offscreen",
                                style: CTRL_STYLE,
                                "Btn {i}"
                            }
                        }
                    }
                }
            }
        }
    }
}
