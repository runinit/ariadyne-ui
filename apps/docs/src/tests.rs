//! Unit and SSR smoke tests for the documentation site.

use crate::{
    examples,
    inventory::{ComponentStatus, all_entries, done_count, total_count},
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
    assert_eq!(total_count(), 172);
    assert_eq!(done_count(), 172);
    assert_eq!(
        all_entries()
            .iter()
            .filter(|entry| entry.status == ComponentStatus::Done)
            .count(),
        172
    );
}

#[test]
fn every_registered_guide_has_complete_code_and_ssr_example() {
    let mut registered_count = 0;
    for entry in all_entries() {
        let Some(guide) = examples::guide(entry.name) else {
            continue;
        };
        registered_count += 1;
        assert!(
            !guide.description.trim().is_empty(),
            "empty description for {}",
            entry.name
        );
        assert!(
            !guide.usage.is_empty(),
            "empty usage list for {}",
            entry.name
        );
        assert!(
            !guide.accessibility.is_empty(),
            "empty accessibility list for {}",
            entry.name
        );
        assert!(
            !guide.rust_exports.is_empty(),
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
            assert!(
                !html.trim().is_empty(),
                "empty SSR render for {} (compact={compact})",
                entry.name
            );
        }
    }
    assert_eq!(registered_count, 42);
}

#[test]
fn top_level_routes_render_via_ssr() {
    let landing = render_route("/");
    assert!(
        landing.contains("Good things"),
        "landing missing hero title"
    );
    assert!(landing.contains(r#"data-slot="shape-scene""#));
    assert!(landing.contains(r#"data-slot="pigment-field""#));
    assert!(landing.contains("172"), "landing missing live count");

    let getting_started = render_route("/getting-started");
    assert!(
        getting_started.contains("Make something yours."),
        "getting-started missing heading"
    );
    assert!(
        getting_started.contains("AriadyneStyles"),
        "getting-started missing AriadyneStyles snippet"
    );

    let catalog = render_route("/docs");
    assert!(
        catalog.contains("172 / 172 live"),
        "catalog missing live badge"
    );
    assert!(catalog.contains("Button"), "catalog missing Button");

    let button_page = render_route("/docs/button");
    assert!(
        button_page.contains("docs-preview"),
        "button page missing preview studio"
    );
    assert!(
        button_page.contains("Rust API"),
        "button page missing Rust API section"
    );

    let dialog_page = render_route("/docs/dialog");
    assert!(dialog_page.contains("Dialog"));
    assert!(dialog_page.contains("Interactive playground coming in Docs M5"));
    assert!(
        dialog_page.contains("Phase 3"),
        "dialog page missing Phase 3 badge"
    );
    assert!(
        dialog_page.contains("Back to catalog"),
        "dialog page missing back link"
    );
}

#[test]
fn search_ranks_exact_matches_first() {
    for slug in ["button", "input", "multi-select"] {
        let hits = search_catalog(slug);
        assert!(!hits.is_empty(), "expected hits for {slug}");
        assert_eq!(hits[0].entry.name, slug, "exact match should rank first");
    }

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
        r#"data-slot="button-group""#,
        r#"data-slot="living-link""#,
        r#"data-slot="separator""#,
        r#"data-slot="animated-icon""#,
        r#"data-slot="progress""#,
        r#"data-slot="dock""#,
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
        r#"data-slot="switch""#,
        r#"data-slot="table""#,
        r#"data-slot="kbd""#,
        r#"data-slot="shape-artwork""#,
        r#"data-slot="article-headings""#,
        r#"data-slot="label""#,
        r#"data-slot="living-link""#,
        r#"data-slot="breadcrumb""#,
        r#"data-slot="reading-trail""#,
    ] {
        assert!(button_page.contains(slot), "button page missing {slot}");
    }

    let dialog_page = render_route("/docs/dialog");
    for slot in [r#"data-slot="card""#, r#"data-slot="alert""#] {
        assert!(dialog_page.contains(slot), "dialog page missing {slot}");
    }
}

#[test]
fn split_dispatch_covers_the_remaining_inventory() {
    use examples::{ExampleChunk::*, chunk_for};
    for (chunk, expected) in [
        (Overlays, 18),
        (ContentA, 20),
        (ContentB, 19),
        (ChartsTools, 30),
        (Effects, 32),
        (WebGl, 11),
    ] {
        assert_eq!(
            all_entries()
                .iter()
                .filter(|e| chunk_for(e.name) == Some(chunk))
                .count(),
            expected,
            "{chunk:?}"
        );
    }
    assert_eq!(chunk_for("invite-card"), Some(ContentA));
    assert_eq!(chunk_for("item"), Some(ContentB));
    assert_eq!(chunk_for("separator"), None);
    assert_eq!(chunk_for("unknown"), None);
}

#[test]
fn split_examples_render_synchronously_on_native() {
    // Once a guide lands, the full and compact SSR test above exercises it.
    const SLUGS: &[&str] = &[
        "dialog",
        "invite-card",
        "item",
        "chart",
        "strands",
        "shape-scene",
    ];
    fn split_host() -> Element {
        let Some(guide) = examples::guide("button") else {
            panic!("missing button guide");
        };
        let config = PreviewConfig::from_guide(guide);
        rsx! {
            for slug in SLUGS.iter().filter(|name| examples::guide(name).is_none()) {
                {examples::render_example(slug, &config, false)}
            }
        }
    }
    let mut dom = VirtualDom::new(split_host);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for slug in SLUGS.iter().filter(|name| examples::guide(name).is_none()) {
        assert!(
            html.contains(&format!("The {slug} example is coming soon.")),
            "{slug}: {html}"
        );
    }
}
