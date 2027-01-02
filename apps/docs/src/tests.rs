//! Unit and SSR smoke tests for the documentation site.

mod displayed;

use crate::{
    examples,
    inventory::{
        ComponentStatus, all_entries, block_count, done_count, extension_count, ported_count,
        total_count,
    },
    preview::PreviewConfig,
    route::Route,
    search::{DocsSearchContext, search_catalog},
    theme::{DocsThemeContext, read_initial_mode},
};
use ariadyne_ui::ui::ScrollbarProvider;
use dioxus::{
    history::{MemoryHistory, provide_history_context},
    prelude::*,
};
use std::rc::Rc;

#[derive(Props, Clone, PartialEq)]
struct ExampleHostProps {
    name: String,
    compact: bool,
}

#[component]
fn ExampleHost(props: ExampleHostProps) -> Element {
    let initial_mode = use_hook(read_initial_mode);
    let theme_mode = use_signal(|| initial_mode);
    let search = DocsSearchContext::new();
    use_context_provider(|| DocsThemeContext { mode: theme_mode });
    use_context_provider(|| search);

    let Some(guide) = examples::guide(&props.name) else {
        panic!("missing guide for {}", props.name);
    };
    let config = PreviewConfig::from_guide(guide);
    rsx! {
        ariadyne_ui::ui::AppearanceProvider {
            ariadyne_ui::ui::TooltipProvider {
                ScrollbarProvider { scrollbar_size: 4.0,
                    {examples::render_example(&props.name, &config, props.compact)}
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct RouteHostProps {
    path: String,
}

#[component]
fn RouteHost(props: RouteHostProps) -> Element {
    let initial_mode = use_hook(read_initial_mode);
    let theme_mode = use_signal(|| initial_mode);
    let search = DocsSearchContext::new();
    use_context_provider(|| DocsThemeContext { mode: theme_mode });
    use_context_provider(|| search);

    let path = props.path.clone();
    use_hook(|| {
        provide_history_context(Rc::new(MemoryHistory::with_initial_path(path)));
    });
    rsx! {
        ariadyne_ui::ui::AppearanceProvider {
            ariadyne_ui::ui::TooltipProvider {
                ScrollbarProvider { scrollbar_size: 4.0, Router::<Route> {} }
            }
        }
    }
}

fn render_route(path: &str) -> String {
    let mut dom = VirtualDom::new_with_props(
        RouteHost,
        RouteHostProps {
            path: path.to_string(),
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn inventory_counts_match_all_ported() {
    assert_eq!(ported_count(), 172);
    assert_eq!(extension_count(), 29);
    assert_eq!(block_count(), 8);
    assert_eq!(total_count(), 201);
    assert_eq!(done_count(), 201);
    assert_eq!(
        all_entries()
            .iter()
            .filter(|entry| entry.status == ComponentStatus::Done)
            .count(),
        201
    );
}

#[test]
fn every_component_has_complete_guide_code_and_ssr_example() {
    let mut inline = 0;
    let mut registered_count = 0;
    for &entry in all_entries() {
        let Some(guide) = examples::guide(entry.name) else {
            panic!("missing guide for {}", entry.name);
        };
        assert_eq!(guide.name, entry.name);
        registered_count += 1;
        assert!(
            !guide.description.trim().is_empty(),
            "empty description for {}",
            entry.name
        );
        assert!(
            !guide.usage.is_empty() && guide.usage.iter().all(|item| !item.trim().is_empty()),
            "empty usage list for {}",
            entry.name
        );
        assert!(
            !guide.accessibility.is_empty()
                && guide
                    .accessibility
                    .iter()
                    .all(|item| !item.trim().is_empty()),
            "empty accessibility list for {}",
            entry.name
        );
        assert!(
            !guide.rust_exports.is_empty()
                && guide
                    .rust_exports
                    .iter()
                    .all(|item| !item.trim().is_empty()),
            "empty rust_exports for {}",
            entry.name
        );

        let config = PreviewConfig::from_guide(guide);
        let code = examples::example_code(entry.name, &config);
        assert!(
            !code.trim().is_empty(),
            "empty example_code for {}",
            entry.name
        );

        let direct = entry.phase < 3
            || matches!(
                entry.name,
                "separator"
                    | "alert-dialog"
                    | "date-picker"
                    | "dialog"
                    | "drawer"
                    | "hover-card"
                    | "linear-modal"
                    | "motion-drawer"
                    | "sheet"
                    | "scroll-expand"
                    | "scroll-organism"
            );
        inline += usize::from(direct);
        for compact in [false, true] {
            let mut dom = VirtualDom::new_with_props(
                ExampleHost,
                ExampleHostProps {
                    name: entry.name.to_string(),
                    compact,
                },
            );
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            if direct {
                assert!(!html.contains("<iframe"), "{}", entry.name);
            } else if compact {
                assert!(
                    !html.contains("<iframe")
                        && html.contains(r#"data-embed-state="deferred""#)
                        && html.contains(&format!(r#"data-embed-name="{}""#, entry.name))
                        && html.contains("docs-embed-activate"),
                    "{}",
                    entry.name
                );
            } else {
                assert!(
                    html.contains("<iframe")
                        && html.contains("docs-embed-frame")
                        && html.contains(&format!("name={}&", entry.name)),
                    "{}",
                    entry.name
                );
            }
            assert!(
                !html.trim().is_empty()
                    && !html.contains("example is coming soon")
                    && !html.contains("No live example registered")
                    && !html.contains("Example unavailable"),
                "empty or placeholder SSR render for {} (compact={compact})",
                entry.name
            );
        }
    }
    assert_eq!(inline, 81);
    assert_eq!(registered_count, 201);
}

#[test]
fn calendar_snippets_and_inline_picker_keep_the_selected_mode_when_empty() {
    let guide = examples::guide("date-picker").expect("date picker guide");
    for (mode, selection) in [
        ("single", "Single(None)"),
        ("range", "Range(None)"),
        ("multiple", "Multiple(vec![])"),
    ] {
        let mut config = PreviewConfig::from_guide(guide);
        config.secondary = mode.to_owned();
        let prop = format!("default_selection: CalendarSelection::{selection}");
        for name in ["calendar", "date-picker"] {
            let code = examples::example_code(name, &config);
            assert!(code.contains(&prop), "{name} missing {prop}");
        }
        let mut dom = VirtualDom::new_with_props(
            |config: PreviewConfig| examples::render_example("date-picker", &config, false),
            config,
        );
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(&format!(r#"data-selection-mode="{mode}""#)));
    }
}

#[test]
fn initial_embed_height_reserves_measured_heights() {
    assert_eq!(
        examples::initial_embed_height("organism-assembly", None, None, false, false),
        574
    );
    assert_eq!(
        examples::initial_embed_height("organism-assembly", None, None, true, false),
        580
    );
    for (variant, expected) in [
        ("profile", 602),
        ("side-panel", 674),
        ("dock", 508),
        ("chat", 676),
        ("focus", 596),
        ("invite", 686),
        ("unknown", 580),
    ] {
        assert_eq!(
            examples::initial_embed_height("organism-assembly", Some(variant), None, true, false),
            expected,
            "organism-assembly compact variant `{variant}`"
        );
    }
    assert_eq!(
        examples::initial_embed_height("organism-composition", None, None, false, false),
        502
    );
    assert_eq!(
        examples::initial_embed_height("organism-composition", None, None, true, false),
        500
    );
    for (variant, expected) in [
        ("profile", 502),
        ("side-panel", 574),
        ("dock", 310),
        ("chat", 576),
        ("focus", 496),
        ("invite", 586),
        ("dashboard", 574),
        ("unknown", 500),
    ] {
        assert_eq!(
            examples::initial_embed_height(
                "organism-composition",
                Some(variant),
                None,
                true,
                false
            ),
            expected,
            "organism-composition compact variant `{variant}`"
        );
    }
    assert_eq!(
        examples::initial_embed_height("dialog", None, None, false, true),
        360
    );
    assert_eq!(
        examples::initial_embed_height("dialog", None, None, true, true),
        180
    );
    assert_eq!(
        examples::initial_embed_height("bar-chart", None, None, false, false),
        360
    );
    assert_eq!(
        examples::initial_embed_height("bar-chart", None, None, true, false),
        180
    );
    assert_eq!(
        examples::initial_embed_height("hero-assembly", None, Some("hero-assembly"), false, false),
        520
    );
    assert_eq!(
        examples::initial_embed_height(
            "shape-playground",
            None,
            Some("shape-playground"),
            false,
            false
        ),
        760
    );
    assert_eq!(
        examples::initial_embed_height("button", None, None, false, false),
        240
    );
    assert_eq!(
        examples::initial_embed_height("button", None, None, true, false),
        180
    );
}

#[test]
fn top_level_routes_render_via_ssr() {
    let landing = render_route("/");
    assert!(
        landing.contains("Good things"),
        "landing missing hero title"
    );
    assert!(landing.contains("widget=shape-playground"));
    assert!(landing.contains("docs-atmosphere"));
    assert!(!landing.contains("widget=atmosphere"));
    assert!(landing.contains("201"), "landing missing live count");

    let getting_started = render_route("/getting-started");
    assert!(
        getting_started.contains("Make something yours."),
        "getting-started missing heading"
    );
    assert!(
        getting_started.contains("AriadyneStyles"),
        "getting-started missing AriadyneStyles snippet"
    );
    assert!(
        getting_started.contains(r#"data-slot="theme-scope""#)
            && getting_started.contains("Rosé Pine")
            && getting_started.contains("Botanical (custom)"),
        "getting-started missing ThemeScope cards"
    );
    assert!(
        !getting_started.contains("#faf5eb") && !getting_started.contains("#20262b"),
        "getting-started must not keep hardcoded inline preview hexes"
    );

    let catalog = render_route("/docs");
    assert!(
        catalog.contains("201 / 201 live"),
        "catalog missing live badge"
    );
    assert!(catalog.contains("Button"), "catalog missing Button");
    for expected in [
        "Meter",
        "Applied Filters",
        "Saved View Picker",
        "Records Workspace",
        "Code Comparison",
        "Virtual Table",
    ] {
        assert!(catalog.contains(expected), "catalog missing {expected}");
    }

    for slug in [
        "button",
        "dialog",
        "meter",
        "applied-filters",
        "saved-view-picker",
        "records-workspace",
        "virtual-table",
    ] {
        let path = format!("/docs/{slug}");
        let page = render_route(&path);
        assert!(
            page.contains(&format!(r#"data-example="{slug}""#)),
            "{path} missing its example"
        );
        assert!(
            page.contains("docs-preview"),
            "{path} missing preview studio"
        );
        assert!(page.contains("Rust API"), "{path} missing Rust API section");
    }
    let saved_view_page = render_route("/docs/saved-view-picker");
    assert!(
        saved_view_page.contains("ariadyne_ui::blocks"),
        "block page missing ariadyne_ui::blocks module path"
    );
}

#[test]
fn search_ranks_exact_matches_first() {
    for slug in [
        "button",
        "input",
        "multi-select",
        "meter",
        "applied-filters",
        "saved-view-picker",
        "records-workspace",
        "virtual-table",
    ] {
        let hits = search_catalog(slug);
        assert!(!hits.is_empty(), "expected hits for {slug}");
        assert_eq!(hits[0].entry.name, slug, "exact match should rank first");
    }

    let by_export = search_catalog("CapacityInspector");
    assert_eq!(
        by_export.first().map(|hit| hit.entry.name),
        Some("capacity-inspector"),
        "export search should find Ariadyne blocks"
    );

    let empty = search_catalog("");
    assert!(!empty.is_empty());

    let none = search_catalog("zzzz-no-such-component");
    assert!(none.is_empty());
}

#[test]
fn docs_chrome_dogfoods_ariadyne_ui_components() {
    let landing = render_route("/");
    for slot in [
        r#"data-slot="card""#,
        r#"data-slot="living-link""#,
        r#"data-slot="separator""#,
        r#"data-slot="animated-icon""#,
        r#"data-slot="motion-drawer""#,
        r#"data-slot="semantic-bloom""#,
        r#"data-slot="dock""#,
        r#"data-slot="agent-state""#,
        r#"data-slot="pattern-background""#,
    ] {
        assert!(landing.contains(slot), "landing missing {slot}");
    }

    let getting_started = render_route("/getting-started");
    for slot in [
        r#"data-slot="label-stats""#,
        r#"data-slot="alert""#,
        r#"data-slot="card""#,
        r#"data-slot="separator""#,
    ] {
        assert!(
            getting_started.contains(slot),
            "getting-started missing {slot}"
        );
    }

    let catalog = render_route("/docs");
    for slot in [
        r#"data-slot="sidebar""#,
        r#"data-slot="sidebar-header""#,
        r#"data-slot="sidebar-trigger""#,
        r#"data-slot="sidebar-menu-button""#,
        r#"data-slot="collapsible""#,
        r#"data-slot="card""#,
        r#"data-slot="button-group""#,
        r#"data-slot="item-adornment""#,
    ] {
        assert!(catalog.contains(slot), "catalog missing {slot}");
    }

    let button_page = render_route("/docs/button");
    for slot in [
        r#"data-slot="card""#,
        r#"data-slot="select-trigger""#,
        r#"data-slot="tabs""#,
        r#"data-slot="code-block""#,
        r#"data-slot="copy-button""#,
        r#"data-slot="table""#,
        r#"data-slot="kbd""#,
        r#"data-slot="shape-artwork""#,
        r#"data-slot="article-headings""#,
        r#"data-slot="label""#,
        r#"data-slot="living-link""#,
        r#"data-slot="breadcrumb""#,
        r#"data-slot="reading-trail""#,
        r#"data-slot="theme-scope""#,
    ] {
        assert!(button_page.contains(slot), "button page missing {slot}");
    }

    let appearance_page = render_route("/docs/appearance");
    for expected in [
        r#"data-slot="theme-scope""#,
        "ThemeScope",
        "ThemeSpec",
        "rose_pine_theme",
    ] {
        assert!(
            appearance_page.contains(expected),
            "appearance page missing {expected}"
        );
    }
    let appearance_guide = examples::guide("appearance").expect("missing appearance guide");
    let appearance_code =
        examples::example_code("appearance", &PreviewConfig::from_guide(appearance_guide));
    for expected in [
        "ThemeScope",
        "ThemeSpec",
        "Rgb::parse_hex",
        "rose_pine_theme",
        "ROSE_PINE_ATTRIBUTION",
    ] {
        assert!(
            appearance_code.contains(expected),
            "appearance code snippet missing {expected}"
        );
    }
    for removed in ["AppearanceSettings", "PaletteName", "ChartRingColor"] {
        assert!(
            !appearance_page.contains(removed),
            "appearance page kept stale export {removed}"
        );
    }

    let chart_page = render_route("/docs/chart");
    assert!(chart_page.contains("ChartRingRole"));
    assert!(!chart_page.contains("ChartRingColor"));

    let dialog_page = render_route("/docs/dialog");
    assert!(
        dialog_page.contains(r#"data-slot="dialog-trigger""#)
            && !dialog_page.contains("docs-embed-frame"),
        "dialog page should render inline without docs-embed-frame"
    );
    for slot in [
        r#"data-slot="card""#,
        r#"data-slot="tabs""#,
        r#"data-slot="code-block""#,
        r#"data-slot="table""#,
    ] {
        assert!(dialog_page.contains(slot), "dialog page missing {slot}");
    }

    let select_page = render_route("/docs/select");
    assert!(
        select_page.contains("docs-embed-frame") && select_page.contains("name=select"),
        "select page should remain embedded via docs-embed-frame"
    );
}

#[test]
fn select_guide_declares_variants_with_distinct_code_snippets() {
    let guide = examples::guide("select").expect("select guide");
    assert_eq!(guide.variants, &["field", "action", "rich"]);
    let mut snippets = std::collections::BTreeSet::new();
    for &variant in guide.variants {
        let config = PreviewConfig::from_guide(guide).with_variant(variant);
        let code = examples::example_code("select", &config);
        assert!(
            !code.trim().is_empty(),
            "empty select code for variant `{variant}`"
        );
        assert!(
            snippets.insert(code),
            "duplicate select code for variant `{variant}`"
        );
    }
    assert_eq!(snippets.len(), 3);
}

#[test]
fn tree_guide_declares_variants_with_distinct_code_snippets() {
    let guide = examples::guide("tree").expect("tree guide");
    assert_eq!(
        guide.variants,
        &[
            "branch-ledger",
            "loading-branch",
            "empty-branch",
            "failed-branch"
        ]
    );
    let mut snippets = std::collections::BTreeSet::new();
    for &variant in guide.variants {
        let config = PreviewConfig::from_guide(guide).with_variant(variant);
        let code = examples::example_code("tree", &config);
        assert!(
            !code.trim().is_empty(),
            "empty tree code for variant `{variant}`"
        );
        assert!(
            snippets.insert(code),
            "duplicate tree code for variant `{variant}`"
        );
    }
    assert_eq!(snippets.len(), 4);
}

#[test]
fn chart_guides_declare_shared_variants_and_chart_mode_control() {
    for slug in [
        "area-chart",
        "bar-chart",
        "line-chart",
        "pie-chart",
        "radar-chart",
        "radial-chart",
    ] {
        let guide = examples::guide(slug).unwrap_or_else(|| panic!("missing guide for `{slug}`"));
        assert_eq!(
            guide.variants,
            &["analysis", "brief", "ledger"],
            "unexpected variants for `{slug}`"
        );
        assert!(
            guide
                .extra_controls
                .iter()
                .any(|ctrl| ctrl.label == "Chart mode"),
            "missing `Chart mode` extra control for `{slug}`"
        );
    }
}

#[test]
fn workflows_route_renders_all_eight_reference_workflows_via_ssr() {
    let html = render_route("/workflows");
    for expected in [
        r#"data-testid="wf-presentation-bar""#,
        r#"data-testid="wf-theme-scope""#,
        r#"data-slot="theme-scope""#,
        r#"data-testid="wf-theme-paper""#,
        r#"data-testid="wf-theme-tide""#,
        r#"data-testid="wf-theme-grove""#,
        r#"data-testid="wf-theme-clay""#,
        r#"data-testid="wf-theme-orchid""#,
        r#"data-testid="wf-theme-graphite""#,
        r#"data-testid="wf-theme-rose-pine""#,
        r#"data-testid="wf-theme-rose-pine-moon""#,
        r#"data-testid="wf-theme-custom""#,
        r#"data-testid="wf-density-compact""#,
        r#"data-testid="wf-motion-reduced""#,
        r#"data-testid="wf-surface-cut-toggle""#,
        "Atelier (custom)",
        ariadyne_ui::theme::ROSE_PINE_ATTRIBUTION,
        r#"data-testid="dashboard-rows-table""#,
        r#"data-testid="dashboard-live-tick""#,
        "widget=workflow-dashboard-chart",
        r#"data-testid="order-price-tick""#,
        r#"data-testid="order-price-input-0""#,
        r#"data-testid="login-email""#,
        r#"data-testid="login-password""#,
        r#"data-testid="login-reveal-toggle""#,
        r#"data-testid="msf-step-indicator""#,
        r#"data-testid="msf-name""#,
        r#"data-testid="wf-tab-watchlist""#,
        r#"data-testid="watchlist-viewport""#,
        r#"data-morph-isolate="""#,
        r#"aria-rowcount="10000""#,
        r#"data-testid="watchlist-batch-tick""#,
        r#"data-testid="watchlist-stream-toggle""#,
        r#"data-testid="watchlist-order-price""#,
        r#"data-testid="wf-tab-resources""#,
        r#"data-slot="saved-view-picker""#,
        r#"id="resource-view""#,
        r#"data-slot="applied-filters""#,
        "Operations at capacity",
        r#"data-slot="records-workspace""#,
        r#"data-slot="bulk-action-bar""#,
        r#"id="resource-bulk-bar""#,
        r#"id="wf-dashboard-bulk-bar""#,
        r#"data-slot="capacity-inspector""#,
        r#"aria-valuetext="72 of 100 GB""#,
        r#"id="resource-limit""#,
        r#"data-testid="wf-tab-feedback""#,
        r#"data-slot="color-swatch-picker""#,
        r#"data-slot="color-swatch""#,
        r#"data-slot="color-field""#,
        r#"id="feedback-hex""#,
        r#"data-slot="color-contrast""#,
        r#"data-slot="rating""#,
        r#"aria-label="How was your pickup?""#,
        "Northline Coffee",
        r#"data-testid="wf-tab-releases""#,
        r#"data-slot="code-comparison""#,
        r#"data-slot="annotated-text""#,
        r#"data-slot="activity-calendar""#,
        r#"data-date="2026-06-28""#,
        r#"data-slot="border-beam""#,
        r#"data-slot="circuit-board""#,
        r#"aria-label="Inputs to Release 1.8.0""#,
        "cache_seconds = 300",
    ] {
        assert!(
            html.contains(expected),
            "/workflows SSR render missing {expected}"
        );
    }
}

#[test]
fn text_demo_snippets_follow_the_selected_treatment() {
    for (name, option, token) in [
        ("article-headings", "deliberate", "let deliberate = true"),
        ("caret-swap", "memory", "A place to remember."),
        ("falling-text", "gentle", "gravity: 500.0"),
        ("particle-text", "fine", "density: 3.0"),
        ("particle-text", "fine", "particle_size: 1.0"),
        ("typography-vortex", "focused", "rings: 4.0"),
        ("warp-text", "gentle", "strength: 7.0"),
        ("word-stream", "calm", "drift: 3.0"),
        ("zoom-words", "wide", "zoom: 1.15"),
    ] {
        let guide = examples::guide(name).unwrap();
        assert!(guide.variants.contains(&option), "{name}");
        let config = PreviewConfig::from_guide(guide);
        let selected = examples::example_code(name, &config.with_variant(option));
        assert_ne!(selected, examples::example_code(name, &config), "{name}");
        assert!(selected.contains(token), "{name}: {selected}");
    }
}

#[test]
fn opening_examples_show_the_documented_composition() {
    for (name, token) in [
        ("separator", "SeparatorOrientation::Vertical"),
        ("collapsible", "CollapsibleAppearance::Inline"),
        ("message", "variant: MessageVariant::Me"),
    ] {
        let config = PreviewConfig::from_guide(examples::guide(name).unwrap());
        let code = examples::example_code(name, &config);
        assert!(code.contains(token), "{name}: {code}");
    }
}

#[test]
fn phase_11e_routes_source_explorer_and_search_aliases() {
    let layout_page = render_route("/docs/layout");
    for expected in [
        r#"data-example="layout""#,
        r#"data-slot="stack""#,
        "docs-install-card",
        "docs-source-explorer",
        "crates/ariadyne-primitives/src/ui/layout.rs",
    ] {
        assert!(
            layout_page.contains(expected),
            "/docs/layout missing {expected}"
        );
    }

    let button_page = render_route("/docs/button");
    for expected in [
        "docs-install-card",
        "docs-source-explorer",
        "https://github.com/runinit/ariadyne-ui/blob/",
        "crates/ariadyne-primitives/src/ui/button.rs",
        r#"features = [&#34;primitives&#34;]"#,
    ] {
        assert!(
            button_page.contains(expected),
            "/docs/button missing {expected}"
        );
    }

    let hooks_page = render_route("/hooks");
    for expected in [
        "use_media_query",
        "use_clipboard",
        "use_press_hold",
        "use_scroll_lock",
    ] {
        assert!(hooks_page.contains(expected), "/hooks missing {expected}");
    }

    let recipes_page = render_route("/recipes");
    for expected in [
        "Login",
        "Sidenav",
        "Headers",
        "Footers",
        "FAQ",
        "Integrations",
        "docs-recipe-card",
    ] {
        assert!(
            recipes_page.contains(expected),
            "/recipes missing {expected}"
        );
    }

    for (alias, target) in [
        ("DirectionProvider", "direction"),
        ("TextareaComposer", "textarea"),
        ("use_scroll_lock", "dialog"),
        ("CopyButton", "code-block"),
        ("RadioGroup", "radio-group"),
        ("Combobox", "combobox"),
        ("Stack", "layout"),
        ("Inline", "layout"),
        ("Container", "layout"),
    ] {
        let hits = search_catalog(alias);
        assert_eq!(
            hits.first().map(|h| h.entry.name),
            Some(target),
            "alias `{alias}` should rank `{target}` first, got {:?}",
            hits.iter()
                .take(3)
                .map(|h| h.entry.name)
                .collect::<Vec<_>>()
        );
    }
    assert!(
        search_catalog("Grid")
            .iter()
            .take(3)
            .any(|h| h.entry.name == "layout"),
        "alias `Grid` should include `layout` in top 3 hits"
    );
}

#[test]
fn phase_11f_wave1_routes_and_search_aliases() {
    let studio = render_route("/theme-studio");
    for expected in [
        "Theme Studio",
        "Diagnostics",
        "Generated CSS",
        "Portable JSON",
        r#"data-slot="theme-scope""#,
    ] {
        assert!(
            studio.contains(expected),
            "/theme-studio missing {expected}"
        );
    }

    for (slug, marker) in [
        ("toolbar", r#"data-slot="toolbar""#),
        ("bottom-nav", r#"data-slot="bottom-nav""#),
        ("hold-button", r#"data-slot="hold-button""#),
    ] {
        let html = render_route(&format!("/docs/{slug}"));
        assert!(html.contains(marker), "/docs/{slug} missing {marker}");
    }

    for (query, target) in [
        ("Toolbar", "toolbar"),
        ("BottomNav", "bottom-nav"),
        ("HoldButton", "hold-button"),
    ] {
        assert_eq!(
            search_catalog(query).first().map(|h| h.entry.name),
            Some(target),
            "alias `{query}` should rank `{target}` first"
        );
    }
}

#[test]
fn phase_11f_wave2_routes_and_search_aliases() {
    let grid_page = render_route("/docs/editable-grid");
    for expected in [
        r#"data-example="editable-grid""#,
        r#"data-slot="editable-grid""#,
        r#"data-slot="editable-grid-viewport""#,
        r#"data-testid="editable-grid-showcase""#,
        "docs-install-card",
        "docs-source-explorer",
        "crates/ariadyne-grid/src/ui/editable_grid.rs",
        r#"features = [&#34;grid&#34;]"#,
        "Primitives + ariadyne-grid.css",
    ] {
        assert!(
            grid_page.contains(expected),
            "/docs/editable-grid missing {expected}"
        );
    }

    let editor = render_route("/workflow-editor");
    for expected in [
        r#"data-slot="workflow-editor""#,
        r#"data-testid="workflow-editor-root""#,
        r#"data-testid="wf-ed-canvas""#,
        r#"data-testid="wf-ed-add-trigger""#,
        r#"data-testid="wf-ed-connect-submit""#,
        r#"data-testid="wf-ed-snapshot-export""#,
        r#"data-testid="wf-ed-live-status""#,
        r#"role="status""#,
        r#"aria-live="polite""#,
        r#"data-testid="wf-ed-metrics""#,
    ] {
        assert!(
            editor.contains(expected),
            "/workflow-editor missing {expected}"
        );
    }

    for query in [
        "EditableDataGrid",
        "data grid",
        "spreadsheet",
        "cell editing",
    ] {
        assert_eq!(
            search_catalog(query).first().map(|h| h.entry.name),
            Some("editable-grid"),
            "alias `{query}` should rank `editable-grid` first"
        );
    }

    let wf_doc_page = render_route("/docs/workflow-editor");
    for expected in [
        r#"data-example="workflow-editor""#,
        r#"data-slot="workflow-editor""#,
        r#"data-slot="workflow-editor-canvas""#,
        "docs-install-card",
        "docs-source-explorer",
        "crates/ariadyne-workflow-editor/src/ui/workflow_editor.rs",
        r#"features = [&#34;workflow-editor&#34;]"#,
        "Primitives + ariadyne-workflow-editor.css",
    ] {
        assert!(
            wf_doc_page.contains(expected),
            "/docs/workflow-editor missing {expected}"
        );
    }

    for query in [
        "WorkflowEditor",
        "workflow editor",
        "graph builder",
        "node editor",
    ] {
        assert_eq!(
            search_catalog(query).first().map(|h| h.entry.name),
            Some("workflow-editor"),
            "alias `{query}` should rank `workflow-editor` first"
        );
    }
}

#[test]
fn docs_layout_wraps_all_routes_except_landing_with_grouped_nav_and_width_modes() {
    let landing = render_route("/");
    assert!(landing.contains("story-page launch-home"));
    assert!(landing.contains(r#"class="story-header""#));
    assert!(landing.contains(r#"class="story-footer""#));
    assert!(!landing.contains(r#"id="docs-navigation""#));

    for (route, expected_width) in [
        ("/getting-started", "reading"),
        ("/hooks", "reading"),
        ("/docs", "reading"),
        ("/docs/button", "reading"),
        ("/workflows", "wide"),
        ("/workflow-editor", "wide"),
        ("/theme-studio", "wide"),
        ("/recipes", "wide"),
    ] {
        let html = render_route(route);
        assert!(
            html.contains(r#"id="docs-navigation""#)
                && html.contains(r#"data-slot="sidebar""#)
                && html.contains(r#"data-slot="sidebar-group-label""#)
                && html.contains(r#"id="docs-main""#),
            "{route} must render inside DocsLayout with grouped sidebar"
        );
        assert!(
            !html.contains(r#"class="story-header""#) && !html.contains(r#"class="story-footer""#),
            "{route} must not render redundant SiteHeader/SiteFooter"
        );
        assert!(
            html.contains(&format!(r#"data-docs-width="{expected_width}""#)),
            "{route} expected data-docs-width=\"{expected_width}\""
        );
        for group_label in ["Guide", "Studios &#38; Workspaces", "Library"] {
            assert!(
                html.contains(group_label),
                "{route} missing sidebar group label `{group_label}` (snippet: {:?})",
                html.find("Studios")
                    .map(|i| &html[i..html.len().min(i + 40)])
            );
        }
    }

    let studio = render_route("/theme-studio");
    for slot in [
        r#"data-slot="slider""#,
        r#"data-slot="tabs""#,
        r#"data-slot="button-group""#,
        r#"data-slot="select-trigger""#,
        r#"data-slot="pattern-background""#,
        r#"data-slot="shape-artwork""#,
        r#"data-slot="breadcrumb""#,
    ] {
        assert!(studio.contains(slot), "/theme-studio missing {slot}");
    }

    let workflows = render_route("/workflows");
    for slot in [
        r#"data-slot="toolbar""#,
        r#"data-slot="button-group""#,
        r#"data-slot="pattern-background""#,
        r#"data-slot="shape-artwork""#,
        r#"data-testid="wf-active-scope-readout""#,
    ] {
        assert!(workflows.contains(slot), "/workflows missing {slot}");
    }

    let recipes = render_route("/recipes");
    for slot in [
        r#"data-slot="toolbar""#,
        r#"data-slot="button-group""#,
        r#"data-slot="pattern-background""#,
        r#"data-slot="shape-artwork""#,
    ] {
        assert!(recipes.contains(slot), "/recipes missing {slot}");
    }

    for route in ["/hooks", "/getting-started"] {
        let html = render_route(route);
        for slot in [
            r#"data-slot="reading-trail""#,
            r#"data-slot="pattern-background""#,
            r#"data-slot="shape-artwork""#,
            r#"data-slot="breadcrumb""#,
        ] {
            assert!(html.contains(slot), "{route} missing {slot}");
        }
    }
}
