use super::*;

#[component]
fn TestHost(config: EmbedConfig) -> Element {
    rsx! {
        AppearanceProvider {
            storage: ThemeStorage::None,
            TooltipProvider { ScrollbarProvider { {examples::render(&config)} } }
        }
    }
}

fn find_relative_anchor_hrefs(html: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == b'<'
            && bytes[i + 1].eq_ignore_ascii_case(&b'a')
            && bytes[i + 2].is_ascii_whitespace()
            && let Some(end) = html[i..].find('>')
        {
            let tag = &html[i..i + end];
            let mut rest = tag;
            while let Some(pos) = rest.find("href=\"") {
                let after = &rest[pos + 6..];
                if let Some(q) = after.find('"') {
                    let href = &after[..q];
                    let safe = href.is_empty()
                        || href.starts_with('#')
                        || href.starts_with("http://")
                        || href.starts_with("https://")
                        || href.starts_with("mailto:")
                        || (tag.contains(r#" download="weekly-notes.txt""#)
                            && href.starts_with("data:text/plain;charset=utf-8,"));
                    if !safe {
                        bad.push(href.to_owned());
                    }
                    rest = &after[q + 1..];
                } else {
                    break;
                }
            }
            i += end + 1;
            continue;
        }
        i += 1;
    }
    bad
}

fn check(config: EmbedConfig) {
    let query = config.query();
    assert_eq!(EmbedConfig::parse(&query).0, config);
    let mut dom = VirtualDom::new_with_props(TestHost, TestHostProps { config });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        !html.trim().is_empty() && !html.contains("Unknown example"),
        "{query}"
    );
    let bad_hrefs = find_relative_anchor_hrefs(&html);
    assert!(
        bad_hrefs.is_empty(),
        "embed specimen `{query}` emitted bare relative anchor href(s) that would 404 inside /embed/: {bad_hrefs:?}"
    );
}

#[test]
fn all_late_examples_and_widgets() -> Result<(), serde_json::Error> {
    let inventory: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(include_str!("../../../docs/inventory.json"))?;
    let mut count = 0;
    for (name, entry) in inventory {
        if entry["phase"].as_u64().unwrap_or_default() < 3
            || name == "separator"
            || routing::is_host_inline_late(&name)
        {
            continue;
        }
        for compact in [false, true] {
            check(EmbedConfig {
                name: name.clone(),
                compact,
                ..Default::default()
            });
            count += 1;
        }
    }
    assert_eq!(count, 240);
    for widget in [
        "hero-assembly",
        "shape-playground",
        "pigment",
        "atmosphere",
        "workflow-dashboard-chart",
    ] {
        check(EmbedConfig {
            widget: Some(widget.into()),
            ..Default::default()
        });
    }
    Ok(())
}

#[test]
fn anchor_href_guard_allows_safe_and_rejects_relative() {
    let safe_html = concat!(
        r#"<link rel="stylesheet" href="assets/embed.css">"#,
        r##"<a href="#section">Hash</a>"##,
        r#"<a href="https://example.com/docs">Ext</a>"#,
        r#"<a href="mailto:test@example.com">Mail</a>"#,
        r#"<a href="data:text/plain;charset=utf-8,Notes" download="weekly-notes.txt">Notes</a>"#,
    );
    assert!(find_relative_anchor_hrefs(safe_html).is_empty());

    let bad_html = concat!(
        r#"<a href="tabs">Tabs</a>"#,
        r#"<a class="link" href="avatar">Avatar</a>"#,
        r#"<a href="../button">Relative</a>"#,
        r#"<a href="data:text/html,bad" download="weekly-notes.txt">HTML</a>"#,
        r#"<a href="data:text/plain;charset=utf-8,Notes">Missing download</a>"#,
    );
    assert_eq!(
        find_relative_anchor_hrefs(bad_html),
        vec![
            "tabs",
            "avatar",
            "../button",
            "data:text/html,bad",
            "data:text/plain;charset=utf-8,Notes"
        ]
    );
}

#[test]
fn query_round_trip() {
    let cfg = EmbedConfig {
        name: "a?&+= %☀".into(),
        variant: "stacked".into(),
        size: "sm".into(),
        radius: Some(ariadyne_ui::ui::ControlRadius::Round),
        tone: "blue".into(),
        appearance: "editor".into(),
        secondary: "x".into(),
        revision: 42,
        compact: true,
        widget: None,
    };
    assert_eq!(
        EmbedConfig::parse(&format!("?{}&mode=dark", cfg.query())),
        (cfg, Some("dark".into()))
    );
}

#[test]
fn query_handles_malformed_inputs_without_panicking() {
    let (parsed, mode) =
        EmbedConfig::parse("?name=bad%ZZ%2&revision=abc&compact=maybe&radius=unknown&mode=sepia");
    assert_eq!(parsed.name, "");
    assert_eq!(parsed.revision, 0);
    assert!(!parsed.compact);
    assert_eq!(parsed.radius, None);
    assert_eq!(mode, None);

    let (invalid_utf8, mode2) = EmbedConfig::parse("?name=%ff&widget=x%2&variant=ok");
    assert_eq!(invalid_utf8.name, "");
    assert_eq!(invalid_utf8.widget, None);
    assert_eq!(invalid_utf8.variant, "ok");
    assert_eq!(mode2, None);
}

#[test]
fn host_inline_late_examples_are_not_duplicated_in_embed() {
    for &name in routing::INLINE_VIEWPORT_OVERLAYS
        .iter()
        .chain(routing::INLINE_SCROLL_LINKED.iter())
    {
        for compact in [false, true] {
            let config = EmbedConfig {
                name: name.into(),
                compact,
                ..Default::default()
            };
            let mut dom = VirtualDom::new_with_props(TestHost, TestHostProps { config });
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            assert!(
                html.contains("Unknown example"),
                "host-inline slug `{name}` (compact={compact}) must not remain registered in docs-embed"
            );
        }
    }
}

#[test]
fn child_request_order_and_route_generation() {
    let config = |name: &str, variant: &str, revision: u32| EmbedConfig {
        name: name.into(),
        variant: variant.into(),
        revision,
        ..Default::default()
    };
    let initial = initial_request_from(config("organism-composition", "profile", 0));
    assert_eq!((initial.id, initial.route), (0, 0));
    assert!(!should_accept(&initial, 0, 0));
    assert!(should_accept(&initial, 1, 0));

    let first = AppliedRequest {
        id: 1,
        route: 0,
        config: initial.config.clone(),
    };
    assert!(!should_accept(&first, 1, 0), "duplicate request id");
    assert!(
        !should_accept(&first, 1, 1),
        "same id must not advance route"
    );
    assert!(should_accept(&first, 2, 0));
    assert!(should_accept(&first, 2, 1));

    let variant_edit = AppliedRequest {
        id: 2,
        route: 0,
        config: config("organism-composition", "chat", 0),
    };
    assert_eq!(
        specimen_key(&first),
        specimen_key(&variant_edit),
        "variant/theme edit must preserve the keyed demo state"
    );

    let b = AppliedRequest {
        id: 3,
        route: 1,
        config: config("organism-assembly", "profile", 0),
    };
    let back = AppliedRequest {
        id: 4,
        route: 2,
        config: config("organism-composition", "profile", 0),
    };
    assert!(
        !should_accept(&b, 4, 0),
        "new id with regressed route ignored"
    );
    assert_ne!(specimen_key(&first), specimen_key(&b));
    assert_ne!(specimen_key(&b), specimen_key(&back));
    assert_ne!(
        specimen_key(&first),
        specimen_key(&back),
        "fast ABA must rekey from the route generation"
    );
    assert!(!should_accept(&back, 3, 1), "old request id ignored");

    let reset = AppliedRequest {
        id: 5,
        route: 2,
        config: config("organism-composition", "profile", 1),
    };
    assert_ne!(specimen_key(&back), specimen_key(&reset));
}

#[test]
fn appearance_showcase_renders_theme_scopes_and_rose_pine() {
    let config = EmbedConfig {
        name: "appearance".into(),
        ..Default::default()
    };
    let mut dom = VirtualDom::new_with_props(TestHost, TestHostProps { config });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for expected in [
        r#"data-testid="theme-scope-showcase""#,
        r#"data-testid="scope-outer""#,
        r#"data-testid="scope-inner""#,
        r#"data-testid="outer-paper""#,
        r#"data-testid="outer-rose-pine""#,
        r#"data-testid="outer-mode-toggle""#,
        r#"data-testid="outer-surface-sample""#,
        r#"data-testid="inner-tide""#,
        r#"data-testid="inner-custom""#,
        r#"data-testid="inner-rose-pine-moon""#,
        r#"data-testid="inner-density-standard""#,
        r#"data-testid="inner-density-compact""#,
        r#"data-testid="inner-motion-inherit""#,
        r#"data-testid="inner-motion-reduced""#,
        r#"data-testid="scope-retained-input""#,
        r#"data-testid="scope-popover-trigger""#,
        r#"data-testid="scope-chart""#,
        r#"data-slot="theme-scope""#,
        ariadyne_ui::theme::ROSE_PINE_ATTRIBUTION,
    ] {
        assert!(
            html.contains(expected),
            "appearance showcase missing {expected}"
        );
    }
}

#[test]
fn presentation_update_decouples_from_specimen_key() {
    let initial = initial_request_from(EmbedConfig {
        name: "appearance".into(),
        variant: "default".into(),
        ..Default::default()
    });
    let key_before = specimen_key(&initial);
    let pres = config::PreviewPresentation {
        version: config::PRESENTATION_VERSION,
        mode: ThemeMode::Dark,
        light_variant: "rose-pine-dawn".into(),
        dark_variant: "rose-pine-moon".into(),
        contrast: 75.0,
        density: ariadyne_ui::theme::Density::Compact,
        motion: ariadyne_ui::theme::MotionPolicy::Reduced,
    };
    let encoded = config::encode_presentation(&pres);
    let decoded = config::parse_presentation(&encoded);
    assert_eq!(decoded, Some(pres));
    assert_eq!(specimen_key(&initial), key_before);
}

#[test]
fn shape_playground_uses_shared_studio_without_inventory() {
    let config = EmbedConfig {
        widget: Some("shape-playground".into()),
        ..Default::default()
    };
    let mut dom = VirtualDom::new_with_props(TestHost, TestHostProps { config });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for expected in [
        "v-shape-studio",
        "Anything but square",
        "Download SVG",
        r#"data-slot="shape-artwork""#,
    ] {
        assert!(
            html.contains(expected),
            "shape-playground missing {expected}"
        );
    }
    assert!(
        !html.contains("Every silhouette"),
        "shape-playground must omit the 36-mask inventory"
    );
}

fn render_embed_html(config: EmbedConfig) -> String {
    let mut dom = VirtualDom::new_with_props(TestHost, TestHostProps { config });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn select_variants_render_action_and_rich_states() {
    let action_html = render_embed_html(EmbedConfig {
        name: "select".into(),
        variant: "action".into(),
        ..Default::default()
    });
    assert!(
        action_html.contains("Apply"),
        "select action variant missing Apply button"
    );

    let rich_html = render_embed_html(EmbedConfig {
        name: "select".into(),
        variant: "rich".into(),
        ..Default::default()
    });
    assert!(
        rich_html.contains("The choice comes with context"),
        "select rich variant missing rich intro copy (popup descriptions are verified open in browser)"
    );
}

#[test]
fn tree_variants_render_loading_empty_and_failed_states() {
    let loading_html = render_embed_html(EmbedConfig {
        name: "tree".into(),
        variant: "loading-branch".into(),
        ..Default::default()
    });
    assert!(
        loading_html.contains("Loading branch")
            && loading_html.contains("Waiting for this example to supply notes"),
        "tree loading-branch missing loading state copy"
    );

    let empty_html = render_embed_html(EmbedConfig {
        name: "tree".into(),
        variant: "empty-branch".into(),
        ..Default::default()
    });
    assert!(
        empty_html.contains("Empty branch") && empty_html.contains("Empty archive"),
        "tree empty-branch missing empty state copy"
    );

    let failed_html = render_embed_html(EmbedConfig {
        name: "tree".into(),
        variant: "failed-branch".into(),
        ..Default::default()
    });
    assert!(
        failed_html.contains("Failed branch") && failed_html.contains(r#"data-slot="tree-retry""#),
        "tree failed-branch missing error state or data-slot=\"tree-retry\""
    );
}

#[test]
fn bar_chart_renders_notes_ideas_and_dataset_select() {
    let html = render_embed_html(EmbedConfig {
        name: "bar-chart".into(),
        ..Default::default()
    });
    for expected in ["Notes", "Ideas", "v-chart-control", "Sample data"] {
        assert!(html.contains(expected), "bar-chart missing {expected}");
    }
}

#[test]
fn folds_background_renders_note_action_and_pattern_sliders() {
    let html = render_embed_html(EmbedConfig {
        name: "folds-background".into(),
        ..Default::default()
    });
    for expected in ["Add a note", "Pattern spacing", "Pattern strength"] {
        assert!(
            html.contains(expected),
            "folds-background missing {expected}"
        );
    }
}
