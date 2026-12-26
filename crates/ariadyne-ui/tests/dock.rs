//! Server-rendered markup contract for `Dock`.

mod common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

fn sample_items() -> Vec<DockItem> {
    vec![
        DockItem {
            value: "today".to_string(),
            label: "Today".to_string(),
            icon: rsx! { span { "T" } },
            disabled: false,
            badge: None,
            on_select: None,
        },
        DockItem {
            value: "work".to_string(),
            label: "Work".to_string(),
            icon: rsx! { span { "W" } },
            disabled: false,
            badge: Some(rsx! { "3" }),
            on_select: None,
        },
        DockItem {
            value: "paused".to_string(),
            label: "Paused".to_string(),
            icon: rsx! { span { "P" } },
            disabled: true,
            badge: None,
            on_select: None,
        },
    ]
}

#[test]
fn dock_defaults_to_glass_and_clamps_size_controls() {
    let html = render(|| {
        rsx! {
            Dock {
                items: sample_items(),
                default_value: Some("work".to_string()),
                item_size: 500.0,
                magnification: f64::NAN,
                "aria-label": "Workspace launcher",
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="dock""#,
            r#"data-variant="glass""#,
            r#"data-motion="on""#,
            r#"aria-label="Workspace launcher""#,
            "--dock-item-size:72px",
            "--dock-magnification:1.65",
            "--dock-reserved-lift:66px",
            r#"data-part="glass-lens""#,
            r#"aria-pressed="true""#,
            r#"aria-label="Work""#,
            r#"aria-label="Paused""#,
            "disabled",
            r#"data-part="badge""#,
            "3",
            r#"data-active="true""#,
            r#"data-slot="scroll-area""#,
            "v-dock__scroll",
            r#"tabindex="-1""#,
        ],
    );
    assert_eq!(html.matches(r#"data-part="active-indicator""#).count(), 3);
    assert_eq!(html.matches(r#"data-active="true""#).count(), 1);
    assert_lacks(
        &html,
        &[
            r#"data-active="false""#,
            r#"data-engaged="false""#,
            r#"role="region""#,
            r#"aria-label="Scrollable content""#,
        ],
    );
}

#[test]
fn dock_variants_render_distinct_supporting_structures_and_labels() {
    fn render_glass() -> Element {
        rsx! { Dock { items: sample_items(), variant: DockVariant::Glass } }
    }
    fn render_shelf() -> Element {
        rsx! { Dock { items: sample_items(), variant: DockVariant::Shelf } }
    }
    fn render_rail() -> Element {
        rsx! { Dock { items: sample_items(), variant: DockVariant::Rail } }
    }

    for (app, part, orientation, is_shelf) in [
        (
            render_glass as fn() -> Element,
            r#"data-part="glass-lens""#,
            "horizontal",
            false,
        ),
        (
            render_shelf as fn() -> Element,
            r#"data-part="shelf-plane""#,
            "horizontal",
            true,
        ),
        (
            render_rail as fn() -> Element,
            r#"data-part="rail-spine""#,
            "vertical",
            false,
        ),
    ] {
        let html = render(app);
        assert_has(
            &html,
            &[
                part,
                r#"role="toolbar""#,
                &format!(r#"aria-orientation="{orientation}""#),
                r#"aria-label="Dock""#,
            ],
        );
        assert_eq!(html.matches(r#"data-part="label""#).count(), 3);
        if is_shelf {
            assert_has(&html, &[r#"data-part="shelf-edge""#]);
        }
    }
}

#[test]
fn dock_omits_default_aria_label_when_labelledby_is_given_and_merges_overrides() {
    let html = render(|| {
        rsx! {
            Dock {
                items: sample_items(),
                id: "my-dock",
                class: "extra-dock",
                "aria-labelledby": "dock-heading",
                dir: "rtl",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="my-dock""#,
            "v-dock",
            "extra-dock",
            r#"aria-labelledby="dock-heading""#,
            r#"dir="rtl""#,
        ],
    );
    assert_lacks(&html, &[r#"aria-label="Dock""#]);
}
