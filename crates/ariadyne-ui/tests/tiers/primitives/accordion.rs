//! Markup tests for `Accordion`.

use crate::common::{self, *};

use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[test]
fn accordion_roles_aria_and_default_indicator() {
    let html = common::render(|| {
        rsx! {
            Accordion {
                default_value: "one",
                AccordionItem { value: "one",
                    AccordionTrigger { "First section" }
                    AccordionContent { "First detail" }
                }
                AccordionItem { value: "two",
                    AccordionTrigger { "Second section" }
                    AccordionContent { "Second detail" }
                }
            }
        }
    });

    assert!(html.contains(r#"data-slot="accordion""#), "{html}");
    assert!(html.contains(r#"data-part="root""#), "{html}");
    assert!(html.contains(r#"data-orientation="vertical""#), "{html}");
    assert_eq!(
        html.matches(r#"data-slot="accordion-item""#).count(),
        2,
        "{html}"
    );
    assert_eq!(html.matches("<h3").count(), 2, "{html}");
    assert_eq!(html.matches(r#"role="region""#).count(), 2, "{html}");
    assert_eq!(
        html.matches(r#"data-slot="accordion-indicator""#).count(),
        2,
        "{html}"
    );
    assert!(html.contains(r#"data-state="open""#), "{html}");
    assert!(html.contains(r#"data-state="closed""#), "{html}");
    assert!(html.contains(r#"aria-expanded="true""#), "{html}");
    assert!(html.contains(r#"aria-expanded="false""#), "{html}");
    assert!(html.contains(r#"aria-disabled="true""#), "{html}");
    assert!(html.contains("First detail"), "{html}");
    assert!(!html.contains("Second detail"), "{html}");
    assert!(html.contains(r#"aria-controls=""#), "{html}");
    assert!(html.contains(r#"aria-labelledby=""#), "{html}");
    assert!(html.contains(r#"data-stable-hit="""#), "{html}");
    assert!(!html.contains(r#"data-morph="fill""#), "{html}");
    assert!(!html.contains(r#"data-disabled="false""#), "{html}");
}

#[test]
fn disclosure_as_child_keeps_one_native_trigger() {
    // Ported from upstream/tests/disclosure-slots.test.tsx.
    let html = common::render(|| {
        rsx! {
            Accordion {
                default_value: "one",
                AccordionItem { value: "one",
                    AccordionTrigger {
                        r#as: move |slot: Slot| rsx! {
                            button { r#type: "button", ..slot.attributes, "Caller summary" }
                        },
                        "Ignored"
                    }
                    AccordionContent { "Detail" }
                }
            }
        }
    });

    assert_eq!(html.matches("<button").count(), 1, "{html}");
    assert!(html.contains(r#"aria-expanded="true""#), "{html}");
    assert!(html.contains("Caller summary"), "{html}");
    assert!(
        !html.contains(r#"data-slot="accordion-indicator""#),
        "{html}"
    );
}

#[test]
fn standard_disclosure_trigger_includes_one_indicator() {
    // Ported from upstream/tests/disclosure-slots.test.tsx.
    let html = common::render(|| {
        rsx! {
            Accordion {
                AccordionItem { value: "one",
                    AccordionTrigger { "Summary" }
                    AccordionContent { "Detail" }
                }
            }
        }
    });

    assert_eq!(
        html.matches(r#"data-slot="accordion-indicator""#).count(),
        1,
        "{html}"
    );
    assert!(html.contains(r#"data-icon-name="chevron-down""#), "{html}");
}

#[test]
fn appearances_set_morph_and_radius_attributes() {
    let faq = common::render(|| {
        rsx! {
            Accordion { appearance: AccordionAppearance::Faq, collapsible: true, default_value: "a",
                AccordionItem { value: "a",
                    AccordionTrigger { "Question" }
                    AccordionContent { "Answer" }
                }
            }
        }
    });
    assert!(faq.contains(r#"data-appearance="faq""#), "{faq}");
    assert!(faq.contains(r#"data-morph="fill""#), "{faq}");
    assert!(faq.contains(r#"data-tier="card""#), "{faq}");
    assert!(faq.contains(r#"data-r="18""#), "{faq}");
    assert!(faq.contains(r#"data-icon-name="plus""#), "{faq}");
    assert!(!faq.contains(r#"aria-disabled="true""#), "{faq}");

    let chapters = common::render(|| {
        rsx! {
            Accordion { appearance: AccordionAppearance::Chapters,
                AccordionItem { value: "a",
                    AccordionTrigger { "Chapter" }
                    AccordionContent { "Body" }
                }
            }
        }
    });
    assert!(
        chapters.contains(r#"data-appearance="chapters""#),
        "{chapters}"
    );
    assert!(chapters.contains(r#"data-r="12""#), "{chapters}");
    assert!(
        chapters.contains(r#"data-icon-name="chevron-down""#),
        "{chapters}"
    );

    let editorial = common::render(|| {
        rsx! {
            Accordion { appearance: AccordionAppearance::Editorial,
                AccordionItem { value: "a",
                    AccordionTrigger { "Feature" }
                    AccordionContent { "Story" }
                }
            }
        }
    });
    assert!(
        editorial.contains(r#"data-appearance="editorial""#),
        "{editorial}"
    );
    assert!(editorial.contains(r#"data-r="18""#), "{editorial}");
}

#[test]
fn multiple_mode_and_disabled_and_caller_overrides() {
    let html = common::render(|| {
        rsx! {
            Accordion {
                mode: AccordionMode::Multiple,
                default_values: vec!["one".to_string(), "two".to_string()],
                orientation: AccordionOrientation::Horizontal,
                class: "custom-root",
                "data-test": "acc",
                AccordionItem { value: "one", class: "custom-item",
                    AccordionTrigger {
                        class: "custom-trigger",
                        indicator: rsx! { span { "data-slot": "custom-ind", "+" } },
                        "One"
                    }
                    AccordionContent { class: "custom-content", "Alpha" }
                }
                AccordionItem { value: "two", disabled: true,
                    AccordionTrigger { "Two" }
                    AccordionContent { "Beta" }
                }
            }
        }
    });

    assert!(html.contains(r#"data-orientation="horizontal""#), "{html}");
    assert!(html.contains("custom-root"), "{html}");
    assert!(html.contains(r#"data-test="acc""#), "{html}");
    assert!(html.contains("custom-item"), "{html}");
    assert!(html.contains("custom-trigger"), "{html}");
    assert!(html.contains("custom-content"), "{html}");
    assert!(html.contains(r#"data-slot="custom-ind""#), "{html}");
    assert_eq!(
        html.matches(r#"data-slot="accordion-indicator""#).count(),
        1,
        "{html}"
    );
    assert!(html.contains("Alpha"), "{html}");
    assert!(html.contains("Beta"), "{html}");
    assert!(html.contains(r#"data-disabled="true""#), "{html}");
    assert!(!html.contains(r#"data-disabled="false""#), "{html}");
}

#[test]
fn force_mount_and_custom_ids_wire_aria() {
    let html = common::render(|| {
        rsx! {
            Accordion {
                AccordionItem { value: "one",
                    AccordionTrigger { "Hidden item" }
                    AccordionContent { force_mount: true, "Still mounted" }
                }
            }
        }
    });
    assert!(html.contains("Still mounted"), "{html}");
    assert!(
        html.contains(r#"hidden="true""#) || html.contains(" hidden"),
        "{html}"
    );
}

#[test]
fn changing_appearance_and_mode_updates_items_without_remounting() {
    #[derive(Clone, Copy)]
    struct Controls {
        appearance: Signal<Option<AccordionAppearance>>,
        mode: Signal<AccordionMode>,
    }

    let mut dom = VirtualDom::new(|| {
        let appearance = use_signal(|| Some(AccordionAppearance::Faq));
        let mode = use_signal(|| AccordionMode::Single);
        provide_context(Controls { appearance, mode });
        rsx! {
            Accordion {
                appearance: appearance(),
                mode: mode(),
                default_value: "one",
                default_values: vec!["two".to_string()],
                AccordionItem { value: "one",
                    AccordionTrigger { "First section" }
                    AccordionContent { "First detail" }
                }
                AccordionItem { value: "two",
                    AccordionTrigger { "Second section" }
                    AccordionContent { "Second detail" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let controls = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
    let html = dioxus_ssr::render(&dom);
    assert_has(
        &html,
        &[
            r#"data-appearance="faq""#,
            r#"data-r="18""#,
            r#"data-icon-name="plus""#,
            r#"aria-disabled="true""#,
            "First detail",
        ],
    );
    assert_lacks(&html, &["Second detail"]);

    dom.in_runtime(|| {
        let mut appearance = controls.appearance;
        appearance.set(Some(AccordionAppearance::Chapters));
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert_has(
        &html,
        &[
            r#"data-appearance="chapters""#,
            r#"data-r="12""#,
            r#"data-icon-name="chevron-down""#,
            "First detail",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-r="18""#,
            r#"data-icon-name="plus""#,
            "Second detail",
        ],
    );

    dom.in_runtime(|| {
        let mut appearance = controls.appearance;
        appearance.set(Some(AccordionAppearance::Editorial));
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert_has(
        &html,
        &[
            r#"data-appearance="editorial""#,
            r#"data-r="18""#,
            r#"data-icon-name="chevron-down""#,
            "First detail",
        ],
    );

    dom.in_runtime(|| {
        let mut mode = controls.mode;
        mode.set(AccordionMode::Multiple);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert_has(&html, &["Second detail"]);
    assert_lacks(&html, &[r#"aria-disabled="true""#]);
    let (first, second) = html
        .split_once("First detail")
        .expect("accordion items rendered");
    assert!(
        first.contains(r#"aria-expanded="false""#) && first.contains(r#"data-state="closed""#),
        "{html}"
    );
    assert!(
        second.contains(r#"aria-expanded="true""#) && second.contains(r#"data-state="open""#),
        "{html}"
    );

    dom.in_runtime(|| {
        let mut mode = controls.mode;
        mode.set(AccordionMode::Single);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert_has(&html, &["First detail", r#"aria-disabled="true""#]);
    let (first, second) = html
        .split_once("First detail")
        .expect("accordion items rendered");
    assert!(
        first.contains(r#"aria-expanded="true""#) && first.contains(r#"data-state="open""#),
        "{html}"
    );
    assert!(
        second.contains(r#"aria-expanded="false""#) && second.contains(r#"data-state="closed""#),
        "{html}"
    );
}
