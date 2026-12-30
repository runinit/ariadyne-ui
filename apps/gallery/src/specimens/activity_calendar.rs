use ariadyne_ui::ui::{ActivityCalendar, CalendarDate};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let june = CalendarDate {
        year: 2026,
        month: 6,
        day: 1,
    };
    let reviews = vec![
        2u32, 5, 7, 4, 3, 0, 0, 1, 3, 8, 6, 4, 2, 0, 3, 6, 9, 8, 5, 0, 1, 4, 2, 6, 7, 3, 0, 0,
    ];
    let archive = reviews
        .iter()
        .copied()
        .cycle()
        .take(181)
        .collect::<Vec<_>>();
    rsx! {
        div { style: "display:grid;grid-template-columns:minmax(0,1fr);justify-items:start;width:100%;min-width:0;gap:1rem",
            ActivityCalendar { label: "Design reviews", start: june, counts: reviews }
            ActivityCalendar { label: "Archive updates", start: june.add_days(2), counts: archive }
            ActivityCalendar { label: "Field notes", start: june, counts: Vec::<u32>::new() }
        }
    }
}
