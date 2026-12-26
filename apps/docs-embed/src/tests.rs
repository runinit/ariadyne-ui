use super::*;

#[component]
fn TestHost(config: EmbedConfig) -> Element {
    rsx! {AppearanceProvider { TooltipProvider { ScrollbarProvider { {examples::render(&config)} }}}}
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
}

#[test]
fn all_late_examples_and_widgets() -> Result<(), serde_json::Error> {
    let inventory: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(include_str!("../../../docs/inventory.json"))?;
    let mut count = 0;
    for (name, entry) in inventory {
        if entry["phase"].as_u64().unwrap_or_default() < 3 || name == "separator" {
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
    assert_eq!(count, 260);
    for widget in ["shape-playground", "pigment", "atmosphere"] {
        check(EmbedConfig {
            widget: Some(widget.into()),
            ..Default::default()
        });
    }
    Ok(())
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
