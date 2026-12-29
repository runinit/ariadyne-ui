//! Server-rendered markup contract of [`Tabs`].

use crate::common;

use ariadyne_ui::ui::{
    Direction, SurfaceStyle, Tabs, TabsActivationMode, TabsContent, TabsList, TabsOrientation,
    TabsTrigger, TabsVariant, ThemeScope,
};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_roles_aria_links_and_state_attributes() {
    let html = render(|| {
        rsx! {
            Tabs {
                default_value: "files".to_string(),
                variant: TabsVariant::Pills,
                class: "custom-root",
                TabsList {
                    "aria-label": "Views",
                    class: "custom-list",
                    TabsTrigger { value: "files".to_string(), class: "custom-tab", "Files" }
                    TabsTrigger { value: "notes".to_string(), "Notes" }
                    TabsTrigger { value: "locked".to_string(), disabled: true, "Locked" }
                }
                TabsContent { value: "files".to_string(), class: "custom-panel", "Files body" }
                TabsContent { value: "notes".to_string(), "Notes body" }
            }
        }
    });

    assert_lacks(
        &html,
        &[
            "data-surface-cut",
            "data-surface-role",
            r#"data-slot="surface-face""#,
        ],
    );
    assert_has(
        &html,
        &[
            r#"class="v-tabs-root custom-root""#,
            r#"dir="ltr""#,
            r#"data-slot="tabs""#,
            r#"data-tabs-appearance="pills""#,
            r#"data-orientation="horizontal""#,
            r#"role="tablist""#,
            r#"aria-orientation="horizontal""#,
            r#"aria-label="Views""#,
            r#"data-slot="tabs-list""#,
            r#"data-part="root""#,
            r#"data-flow-group="""#,
            r#"class="v-tabs -pills custom-list""#,
            r#"role="tab""#,
            r#"type="button""#,
            r#"data-slot="tabs-trigger""#,
            r#"data-part="trigger""#,
            r#"class="v-tab custom-tab""#,
            r#"aria-selected="true""#,
            r#"data-state="active""#,
            r#"aria-selected="false""#,
            r#"data-state="inactive""#,
            r#"data-disabled="true""#,
            r#"role="tabpanel""#,
            r#"data-slot="tabs-content""#,
            r#"data-part="content""#,
            r#"data-tabs-managed="true""#,
            r#"data-motion-surface="fade""#,
            r#"class="v-motion-surface custom-panel""#,
            "Files body",
        ],
    );
    assert_lacks(&html, &[r#"data-disabled="false""#, "Notes body"]);

    let active_controls = html
        .split("aria-controls=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("missing aria-controls");
    assert!(
        html.contains(&format!(r#"id="{active_controls}""#)),
        "active aria-controls must point at rendered panel id {active_controls}:\n{html}"
    );

    let active_trigger_id = html
        .split(r#"<button "#)
        .nth(1)
        .and_then(|btn| btn.split("id=\"").nth(1))
        .and_then(|rest| rest.split('"').next())
        .expect("missing trigger id");
    assert!(
        html.contains(&format!(r#"aria-labelledby="{active_trigger_id}""#)),
        "panel aria-labelledby must point at trigger id {active_trigger_id}:\n{html}"
    );
}

#[test]
fn supports_all_variants_vertical_rtl_and_force_mount() {
    fn render_variant(variant: TabsVariant) -> String {
        match variant {
            TabsVariant::Default => render(|| {
                rsx! {
                    Tabs { default_value: "a".to_string(), variant: TabsVariant::Default,
                        TabsList { TabsTrigger { value: "a".to_string(), "A" } }
                        TabsContent { value: "a".to_string(), "Panel A" }
                    }
                }
            }),
            TabsVariant::Pills => render(|| {
                rsx! {
                    Tabs { default_value: "a".to_string(), variant: TabsVariant::Pills,
                        TabsList { TabsTrigger { value: "a".to_string(), "A" } }
                        TabsContent { value: "a".to_string(), "Panel A" }
                    }
                }
            }),
            TabsVariant::Underline => render(|| {
                rsx! {
                    Tabs { default_value: "a".to_string(), variant: TabsVariant::Underline,
                        TabsList { TabsTrigger { value: "a".to_string(), "A" } }
                        TabsContent { value: "a".to_string(), "Panel A" }
                    }
                }
            }),
            TabsVariant::Lenses => render(|| {
                rsx! {
                    Tabs { default_value: "a".to_string(), variant: TabsVariant::Lenses,
                        TabsList { TabsTrigger { value: "a".to_string(), "A" } }
                        TabsContent { value: "a".to_string(), "Panel A" }
                    }
                }
            }),
            TabsVariant::Notebook => render(|| {
                rsx! {
                    Tabs { default_value: "a".to_string(), variant: TabsVariant::Notebook,
                        TabsList { TabsTrigger { value: "a".to_string(), "A" } }
                        TabsContent { value: "a".to_string(), "Panel A" }
                    }
                }
            }),
            TabsVariant::Rail => render(|| {
                rsx! {
                    Tabs { default_value: "a".to_string(), variant: TabsVariant::Rail,
                        TabsList { TabsTrigger { value: "a".to_string(), "A" } }
                        TabsContent { value: "a".to_string(), "Panel A" }
                    }
                }
            }),
        }
    }

    let cases = [
        (TabsVariant::Default, "default", "v-tabs -pills -default"),
        (TabsVariant::Pills, "pills", "v-tabs -pills"),
        (TabsVariant::Underline, "underline", "v-tabs -underline"),
        (TabsVariant::Lenses, "lenses", "v-tabs -lenses"),
        (TabsVariant::Notebook, "notebook", "v-tabs -notebook"),
        (TabsVariant::Rail, "rail", "v-tabs -rail"),
    ];
    for (variant, appearance, list_class) in cases {
        let html = render_variant(variant);
        assert_has(
            &html,
            &[
                &format!(r#"data-tabs-appearance="{appearance}""#),
                &format!(r#"class="{list_class}""#),
            ],
        );
    }

    let html = render(|| {
        rsx! {
            Tabs {
                default_value: "one".to_string(),
                variant: TabsVariant::Rail,
                orientation: TabsOrientation::Vertical,
                dir: Direction::Rtl,
                activation_mode: TabsActivationMode::Manual,
                TabsList {
                    roving_loop: false,
                    variant: TabsVariant::Underline,
                    TabsTrigger { value: "one".to_string(), "One" }
                    TabsTrigger { value: "two".to_string(), "Two" }
                }
                TabsContent { value: "one".to_string(), force_mount: true, "Forced one" }
                TabsContent { value: "two".to_string(), force_mount: true, "Forced two" }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"dir="rtl""#,
            r#"data-tabs-appearance="rail""#,
            r#"data-orientation="vertical""#,
            r#"aria-orientation="vertical""#,
            r#"class="v-tabs -underline""#,
            "Forced one",
            "Forced two",
        ],
    );
    assert_lacks(&html, &["data-tabs-managed", "data-motion-surface"]);
}

#[test]
fn rail_ssr_preserves_orientation_and_stylesheet_stacks_at_480px() {
    let default_rail = render(|| {
        rsx! {
            Tabs {
                default_value: "one".to_string(),
                variant: TabsVariant::Rail,
                TabsList { TabsTrigger { value: "one".to_string(), "One" } }
                TabsContent { value: "one".to_string(), "Panel one" }
            }
        }
    });
    assert_has(
        &default_rail,
        &[
            r#"data-tabs-appearance="rail""#,
            r#"data-orientation="horizontal""#,
            r#"aria-orientation="horizontal""#,
        ],
    );

    let vertical_rail = render(|| {
        rsx! {
            Tabs {
                default_value: "one".to_string(),
                variant: TabsVariant::Rail,
                orientation: TabsOrientation::Vertical,
                TabsList { TabsTrigger { value: "one".to_string(), "One" } }
                TabsContent { value: "one".to_string(), "Panel one" }
            }
        }
    });
    assert_has(
        &vertical_rail,
        &[
            r#"data-tabs-appearance="rail""#,
            r#"data-orientation="vertical""#,
            r#"aria-orientation="vertical""#,
        ],
    );

    let css = include_str!("../../../assets/ariadyne.css");
    assert!(
        css.contains("@media (max-width: 480px) {@scope (:root, [data-slot=\"theme-scope\"], [data-slot=\"toast\"]) {\n.v-tabs-root[data-tabs-appearance=\"rail\"] {\n    grid-template-columns: minmax(0, 1fr);\n    gap: var(--s-4);\n  }"),
        "tabs stylesheet must stack rail layout to one column at <=480px"
    );
    assert!(
        css.contains("[data-slot=\"tabs-list\"].-rail {\n    flex-direction: row;\n    align-items: center;\n    overflow-x: auto;"),
        "tabs stylesheet must switch rail list to horizontal scrolling row at <=480px"
    );
    assert!(
        css.contains(".v-tabs-root[data-tabs-appearance=\"rail\"] .v-tabs__story [data-slot=\"button\"] {\n    max-width: 100%;\n    white-space: normal;\n    text-align: center;\n  }"),
        "tabs stylesheet must allow wrapped rail story buttons at <=480px"
    );
}

#[test]
fn list_and_trigger_share_action_geometry_but_only_the_trigger_paints() {
    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Tabs { default_value: "a".to_string(), dir: Direction::Rtl,
                    TabsList { TabsTrigger { value: "a", "A" } }
                }
            }
        }
    });
    let (_, tabs) = html.split_once('>').unwrap();
    let (list, trigger) = tabs.split_once("<button").unwrap();
    for host in [list, trigger] {
        assert_has(
            host,
            &[
                r#"data-surface-role="action""#,
                r#"data-surface-cut="true""#,
                r#"data-morph="none""#,
                "--v-cut-se:32px",
            ],
        );
    }
    assert_lacks(list, &["surface-face"]);
    assert_has(
        trigger,
        &[r#"data-slot="surface-face""#, r#"aria-selected="true""#],
    );

    let local = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Tabs { surface: SurfaceStyle::soft(),
                    TabsList { TabsTrigger { value: "a", "A" } }
                }
            }
        }
    });
    assert_eq!(local.matches("--v-control-radius:8px").count(), 2);
    assert_lacks(&local, &["data-surface-cut", "surface-face"]);
}

#[test]
fn underline_keeps_its_bar_even_when_only_the_list_overrides_the_variant() {
    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                Tabs { variant: TabsVariant::Underline,
                    TabsList { TabsTrigger { value: "a", "A" } }
                }
                Tabs { variant: TabsVariant::Pills,
                    TabsList { variant: TabsVariant::Underline, TabsTrigger { value: "b", "B" } }
                }
            }
        }
    });
    assert_eq!(html.matches("v-tabs -underline").count(), 2);
    assert_lacks(
        &html,
        &["data-surface-cut", "data-surface-role", "surface-face"],
    );
}
