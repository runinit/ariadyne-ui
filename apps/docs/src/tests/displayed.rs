//! Generate one module per distinct Code tab sample for the WASM check.

use std::{collections::BTreeSet, env, fs, path::PathBuf};

use crate::{
    examples::{self, ComponentGuide},
    inventory::all_entries,
    preview::PreviewConfig,
};
use ariadyne_ui::ui::ControlRadius;

fn samples(guide: &ComponentGuide) -> BTreeSet<String> {
    let default = PreviewConfig::from_guide(guide);
    let mut sources = BTreeSet::new();
    let mut add = |config: &PreviewConfig| {
        let code = examples::example_code(guide.name, config);
        assert!(
            !code.trim().is_empty(),
            "empty {} sample for {config:?}",
            guide.name
        );
        sources.insert(code);
    };
    add(&default);
    for variant in guide.variants {
        add(&default.with_variant(variant));
    }
    for size in guide.sizes {
        add(&PreviewConfig {
            size: (*size).into(),
            ..default.clone()
        });
    }
    for control in guide.extra_controls {
        assert!(matches!(control.key, "appearance" | "tone" | "secondary"));
        for option in control.options {
            add(&default.with_extra(control.key, option));
        }
    }
    if guide.configurable_radius {
        use ControlRadius::{Pill, Round, Soft, Square};
        for radius in [None, Some(Square), Some(Soft), Some(Round), Some(Pill)] {
            add(&PreviewConfig {
                radius,
                ..default.clone()
            });
        }
    }
    sources
}

fn module(source: String) -> String {
    if source.lines().any(|line| {
        line.starts_with("#[component]")
            || line.starts_with("fn example(")
            || line.starts_with("pub fn Example(")
    }) {
        return source;
    }
    // Respect explicit import lists. A fallback glob would mask missing names.
    let mut imports = String::new();
    for (prefix, fallback) in [
        ("use ariadyne_ui::", "use ariadyne_ui::ui::*;\n"),
        ("use dioxus::", "use dioxus::prelude::*;\n"),
    ] {
        if !source
            .lines()
            .any(|line| line.trim_start().starts_with(prefix))
        {
            imports.push_str(fallback);
        }
    }
    format!("{imports}fn example() -> dioxus::prelude::Element {{\n{source}\n}}\n")
}

#[test]
fn fragments_keep_explicit_import_lists() {
    let empty = module("use ariadyne_ui::ui::Button;\nrsx! { Button {} }".into());
    assert!(!empty.contains("use ariadyne_ui::ui::*;"));
    assert!(empty.contains("use dioxus::prelude::*;"));
}

#[test]
fn quantity_fragment_uses_the_public_slot_type() {
    let guide = examples::guide("input-group").unwrap();
    let config = PreviewConfig::from_guide(guide).with_variant("quantity");
    let quantity = examples::example_code(guide.name, &config);
    assert!(samples(guide).contains(&quantity));
    assert!(quantity.contains("ariadyne_ui::Slot"));
}

#[test]
#[ignore = "run through just check-displayed-snippets"]
fn export() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(env::var("SNIPPET_OUTPUT")?);
    let filter = env::var("SNIPPET_ROUTES")?;
    let mut routes: BTreeSet<_> = filter.split_whitespace().collect();
    if routes.is_empty() {
        routes.extend(all_entries().iter().map(|entry| entry.name));
    }
    let mut count = 0;
    let mut index = String::from(
        "#![allow(dead_code, missing_docs, unused_imports, unused_mut, unused_variables)]\n",
    );
    for route in &routes {
        let guide = examples::guide(route).unwrap_or_else(|| panic!("unknown route {route}"));
        assert_eq!(guide.name, *route);
        for (i, source) in samples(guide).into_iter().enumerate() {
            let name = format!("sample_{}_{i}", route.replace('-', "_"));
            fs::write(dir.join(format!("{name}.rs")), module(source))?;
            index.push_str(&format!("mod {name};\n"));
            count += 1;
        }
    }
    assert!(count > 0);
    fs::write(dir.join("lib.rs"), index)?;
    eprintln!(
        "Checking {count} distinct Code tab samples across {} pages",
        routes.len()
    );
    Ok(())
}
