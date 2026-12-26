use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn d(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).unwrap_or(CalendarDate { year, month, day })
}

fn trigger_attrs(id: &'static str, label: &'static str) -> Vec<Attribute> {
    vec![
        Attribute::new("id", id, None, false),
        Attribute::new("aria-label", label, None, false),
        Attribute::new("style", "width:100%", None, false),
    ]
}

#[component]
pub fn Specimen() -> Element {
    let month = d(2026, 9, 1);
    let today = d(2026, 9, 10);
    let unavailable = vec![DateMatcher::Date(d(2026, 9, 20))];

    let mut single = use_signal(|| Some(d(2026, 9, 12)));
    let mut empty = use_signal(|| None::<CalendarDate>);
    let mut range = use_signal(|| {
        Some(DateRange::new(
            Some(d(2026, 9, 21)),
            Some(d(2026, 9, 24)),
        ))
    });
    let mut multiple = use_signal(|| vec![d(2026, 9, 8), d(2026, 9, 15)]);
    let mut editorial = use_signal(|| Some(d(2026, 9, 18)));

    let base_cal = DatePickerCalendarProps {
        default_month: Some(month),
        today: Some(today),
        disabled: unavailable,
        show_week_number: false,
        ..Default::default()
    };

    rsx! {
        div { style: "display:grid;gap:14px;width:100%;max-width:360px",
            DatePicker {
                id: "dp-single",
                style: "width:100%",
                date: Some(single.into()),
                on_date_change: move |next| single.set(next),
                calendar_props: base_cal.clone(),
                trigger_attributes: trigger_attrs("trigger-single", "Appointment day"),
            }
            DatePicker {
                id: "dp-empty",
                style: "width:100%",
                date: Some(empty.into()),
                on_date_change: move |next| empty.set(next),
                placeholder: "Choose a reflection date".to_string(),
                calendar_props: base_cal.clone(),
                trigger_attributes: trigger_attrs("trigger-empty", "Reflection date"),
            }
            DatePicker {
                id: "dp-range",
                mode: CalendarMode::Range,
                style: "width:100%",
                range: Some(range.into()),
                on_range_change: move |next| range.set(next),
                placeholder: "Choose dates for a break".to_string(),
                calendar_props: DatePickerCalendarProps {
                    min: Some(1),
                    max: Some(14),
                    exclude_disabled: true,
                    reset_on_select: true,
                    ..base_cal.clone()
                },
                trigger_attributes: trigger_attrs("trigger-range", "Time away"),
            }
            DatePicker {
                id: "dp-multiple",
                mode: CalendarMode::Multiple,
                style: "width:100%",
                dates: Some(multiple.into()),
                on_dates_change: move |next| multiple.set(next),
                placeholder: "Choose your focus days".to_string(),
                calendar_props: DatePickerCalendarProps {
                    max: Some(5),
                    ..base_cal.clone()
                },
                trigger_attributes: trigger_attrs("trigger-multiple", "Focus days"),
            }
            DatePicker {
                id: "dp-editorial",
                appearance: FieldAppearance::Editorial,
                style: "width:100%",
                date: Some(editorial.into()),
                on_date_change: move |next| editorial.set(next),
                calendar_props: base_cal.clone(),
                trigger_attributes: trigger_attrs("trigger-editorial", "Editorial date"),
            }
            DatePicker {
                id: "dp-disabled",
                disabled: true,
                style: "width:100%",
                default_date: d(2026, 9, 12),
                calendar_props: base_cal,
                trigger_attributes: trigger_attrs("trigger-disabled", "Locked date"),
            }
        }
    }
}
