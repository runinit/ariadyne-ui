//! Server-rendered markup contract for `DatePicker`, `DatePickerTrigger`, and `DatePickerContent`.

use crate::common;

use ariadyne_ui::{Controlled, Slot, ui::*};
use common::*;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

fn d(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).unwrap_or(CalendarDate { year, month, day })
}

#[test]
fn closed_single_picker_renders_root_trigger_and_placeholder() {
    let html = render(|| {
        rsx! {
            DatePicker {
                id: "dp",
                placeholder: "Choose a day".to_string(),
                trigger_attributes: attributes!(button {
                    id: "dp-trigger",
                    aria_label: "Appointment day",
                }),
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="date-picker""#,
            r#"data-selection-mode="single""#,
            r#"data-part="root""#,
            r#"data-datepicker="""#,
            "v-menuhost",
            r#"id="dp""#,
            r#"data-slot="date-picker-trigger""#,
            r#"data-part="trigger""#,
            "v-select",
            r#"id="dp-trigger""#,
            r#"aria-label="Appointment day""#,
            r#"aria-haspopup="dialog""#,
            r#"aria-expanded="false""#,
            r#"data-state="closed""#,
            r#"data-value="""#,
            "Choose a day",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-slot="date-picker-content""#,
            r#"role="dialog""#,
            "Choose one day",
        ],
    );
}

#[test]
fn open_single_picker_renders_dialog_scroll_area_calendar_and_footer() {
    let html = render(|| {
        rsx! {
            DatePicker {
                default_open: true,
                default_selection: CalendarSelection::Single(Some(d(2026, 9, 12))),
                calendar_props: DatePickerCalendarProps {
                    default_month: Some(d(2026, 9, 1)),
                    today: Some(d(2026, 9, 10)),
                    show_week_number: false,
                    ..Default::default()
                },
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-expanded="true""#,
            r#"data-state="open""#,
            "12 Sept 2026",
            r#"data-slot="date-picker-content""#,
            r#"data-part="content""#,
            r#"role="dialog""#,
            "v-popover",
            "v-datepicker__scroll",
            "--radix-popover-content-available-height",
            r#"aria-label="Choose dates""#,
            r#"data-slot="scroll-area""#,
            r#"data-slot="calendar""#,
            "v-datepicker__footer",
            "Clear dates",
            "Choose one day",
        ],
    );
}

#[test]
fn range_and_multiple_modes_render_summaries_and_footer_controls() {
    let range_html = render(|| {
        rsx! {
            DatePicker {
                default_open: true,
                default_selection: DateRange::new(Some(d(2026, 9, 29)), Some(d(2026, 10, 3))).into(),
                calendar_props: DatePickerCalendarProps {
                    default_month: Some(d(2026, 9, 1)),
                    today: Some(d(2026, 9, 10)),
                    ..Default::default()
                },
            }
        }
    });
    assert_has(
        &range_html,
        &[
            r#"data-selection-mode="range""#,
            "29 Sept 2026 – 3 Oct 2026",
            "Choose a start and end",
            "Clear dates",
        ],
    );

    let multiple_html = render(|| {
        rsx! {
            DatePicker {
                default_open: true,
                default_selection: CalendarSelection::Multiple(vec![d(2026, 9, 8), d(2026, 9, 15)]),
                done_label: "Apply".to_string(),
                clear_label: "Reset".to_string(),
                calendar_props: DatePickerCalendarProps {
                    default_month: Some(d(2026, 9, 1)),
                    today: Some(d(2026, 9, 10)),
                    min: Some(1),
                    ..Default::default()
                },
            }
        }
    });
    assert_has(
        &multiple_html,
        &[
            r#"data-selection-mode="multiple""#,
            "2 days selected",
            "Reset",
            "Apply",
            r#"disabled=true"#,
        ],
    );
    assert_lacks(
        &multiple_html,
        &["Choose one day", "Choose a start and end"],
    );
}

#[test]
fn disabled_picker_stays_closed_even_with_default_open() {
    let html = render(|| {
        rsx! {
            DatePicker {
                disabled: true,
                default_open: true,
                default_selection: CalendarSelection::Single(Some(d(2026, 9, 12))),
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-expanded="false""#,
            r#"data-state="closed""#,
            "disabled=true",
        ],
    );
    assert_lacks(
        &html,
        &[r#"data-slot="date-picker-content""#, r#"role="dialog""#],
    );
}

#[test]
fn disabling_closes_an_open_picker_until_explicitly_reopened() {
    fn flush(dom: &mut VirtualDom) {
        // The close effect runs after the render that disabled the trigger.
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }

    type Controls = (Signal<bool>, Signal<Controlled<bool>>, Signal<Vec<bool>>);
    let mut dom = VirtualDom::new(|| {
        let disabled = use_signal(|| false);
        let open = use_signal(Controlled::<bool>::uncontrolled);
        let mut changes = use_signal(Vec::<bool>::new);
        provide_context((disabled, open, changes));
        rsx! {
            DatePicker {
                disabled,
                open: open(),
                default_open: true,
                on_open_change: move |next| changes.write().push(next),
            }
        }
    });
    dom.rebuild_in_place();
    flush(&mut dom);
    let (mut disabled, mut open, changes) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
    assert_has(&dioxus_ssr::render(&dom), &[r#"aria-expanded="true""#]);

    dom.in_runtime(|| disabled.set(true));
    flush(&mut dom);
    assert_has(
        &dioxus_ssr::render(&dom),
        &[r#"aria-expanded="false""#, "disabled=true"],
    );
    dom.in_runtime(|| assert_eq!(changes.peek().as_slice(), &[false]));

    dom.in_runtime(|| disabled.set(false));
    flush(&mut dom);
    assert_has(&dioxus_ssr::render(&dom), &[r#"aria-expanded="false""#]);
    dom.in_runtime(|| open.set(Controlled::Value(true)));
    flush(&mut dom);
    assert_has(&dioxus_ssr::render(&dom), &[r#"aria-expanded="true""#]);
    dom.in_runtime(|| assert_eq!(changes.peek().as_slice(), &[false]));
}

#[test]
fn appearance_radius_and_caller_overrides_apply() {
    let html = render(|| {
        rsx! {
            DatePicker {
                appearance: FieldAppearance::Editorial,
                radius: ControlRadius::Soft,
                class: "custom-root",
                style: "width:320px",
                trigger_attributes: attributes!(button {
                    class: "custom-trigger",
                }),
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-appearance="editorial""#,
            r#"data-motion="off""#,
            "--v-control-radius:8px",
            "width:320px",
            "custom-root",
            "v-menuhost",
            "custom-trigger",
            "v-select",
        ],
    );
}

#[test]
fn standalone_trigger_and_content_support_as_child_and_overrides() {
    let html = render(|| {
        rsx! {
            Popover { default_open: true,
                DatePickerTrigger {
                    appearance: FieldAppearance::Contour,
                    radius: ControlRadius::Pill,
                    r#as: |slot: Slot| rsx! { a { href: "#pick", ..slot.attributes, {slot.children} } },
                    "Pick"
                }
                DatePickerContent {
                    class: "custom-content",
                    "aria-label": "Custom calendar",
                    "Body"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r##"href="#pick""##,
            r#"data-slot="date-picker-trigger""#,
            r#"data-appearance="contour""#,
            "--v-control-radius:999px",
            r#"data-slot="date-picker-content""#,
            "v-popover",
            "custom-content",
            r#"aria-label="Custom calendar""#,
            "Body",
        ],
    );
    assert_lacks(&html, &[r#"data-motion="off""#]);
}
