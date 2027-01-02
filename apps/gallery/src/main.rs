//! Interactive specimen browser for components and isolated browser regression suites.
//!
//! `/?only=button&mode=dark` renders a single specimen in isolation for `just dev`,
//! gallery browser suites, and SSR hydration checks.

#[cfg(feature = "c2-fixture")]
mod c2_fixture;
#[cfg(feature = "hydration-fixture")]
mod hydration_app;
mod parity;
mod specimens;

use ariadyne_ui::AriadyneStyles;
#[cfg(any(feature = "all-specimens", feature = "specimen-select"))]
use ariadyne_ui::{
    theme::ThemeStorage,
    ui::{AppearanceProvider, ScrollbarProvider, TooltipProvider},
};
use dioxus::prelude::*;
use specimens::Specimen;

fn main() {
    #[cfg(feature = "hydration-fixture")]
    if web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.get_element_by_id("main"))
        .is_some_and(|root| root.has_attribute("data-ariadyne-hydrate"))
    {
        dioxus_web::launch::launch_cfg(
            hydration_app::HydrationApp,
            dioxus_web::Config::new().hydrate(true),
        );
        return;
    }

    // Before the first render, or everything would start with a transition out of the light theme.
    parity::set_mode(starts_dark());
    if parity::query("only").is_none() {
        parity::set_lang("en");
    }
    #[cfg(feature = "c2-fixture")]
    if let Some(seed) = parity::query("seed") {
        parity::set_seed(&seed);
    }
    dioxus::launch(App);
}

fn starts_dark() -> bool {
    parity::query("mode").as_deref() == Some("dark")
}

#[component]
fn App() -> Element {
    let only = use_hook(|| parity::query("only"));
    #[cfg(feature = "c2-fixture")]
    let fixture = use_hook(|| parity::query("fixture"));
    let mut dark = use_signal(starts_dark);
    let mut filter = use_signal(String::new);
    let mut selected = use_signal(|| {
        specimens::NAMES
            .first()
            .copied()
            .unwrap_or("button")
            .to_string()
    });

    #[cfg(feature = "c2-fixture")]
    if let Some(mode) =
        fixture.filter(|name| matches!(name.as_str(), "c2-morph" | "c2-composition-menu"))
    {
        return rsx! {
            AriadyneStyles {}
            c2_fixture::Fixture { mode }
        };
    }

    let content = rsx! {
        main { padding: "var(--s-8)",
            if let Some(name) = only {
                section { id: "{name}", Specimen { name: name.clone() } }
            } else {
                {
                    let query = filter().trim().to_ascii_lowercase();
                    let matching: Vec<&'static str> = specimens::NAMES
                        .iter()
                        .copied()
                        .filter(|name| query.is_empty() || name.contains(&query))
                        .collect();
                    let current = selected();
                    let active_name = if matching.iter().any(|&name| name == current) {
                        current
                    } else if let Some(&first) = matching.first() {
                        first.to_string()
                    } else {
                        String::new()
                    };
                    let mode_label = if dark() { "Dark mode" } else { "Light mode" };
                    let isolate_href = if dark() {
                        format!("?only={active_name}&mode=dark")
                    } else {
                        format!("?only={active_name}")
                    };
                    rsx! {
                        header {
                            style: "display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:var(--s-4);margin-bottom:var(--s-6);padding-bottom:var(--s-4);border-bottom:1px solid var(--v-border);",
                            div {
                                h1 { style: "margin:0;font-size:1.25rem;", "Cojeev UI Gallery" }
                                p { style: "margin:0;color:var(--v-text-2);font-size:0.875rem;",
                                    "{matching.len()} of {specimens::NAMES.len()} specimens"
                                }
                            }
                            div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3);",
                                label { r#for: "gallery-filter", class: "v-sr", "Filter specimens" }
                                input {
                                    id: "gallery-filter",
                                    r#type: "search",
                                    placeholder: "Filter specimens…",
                                    value: "{filter}",
                                    style: "padding:0.375rem 0.625rem;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text);",
                                    oninput: move |event| filter.set(event.value()),
                                }
                                button {
                                    r#type: "button",
                                    aria_pressed: if dark() { "true" } else { "false" },
                                    style: "padding:0.375rem 0.75rem;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-canvas);color:var(--v-text);cursor:pointer;",
                                    onclick: move |_| {
                                        dark.toggle();
                                        parity::set_mode(dark());
                                    },
                                    "Toggle theme ({mode_label})"
                                }
                            }
                        }
                        div {
                            style: "display:grid;grid-template-columns:minmax(12rem,15rem) minmax(0,1fr);gap:var(--s-6);align-items:start;",
                            nav {
                                aria_label: "Component specimens",
                                style: "max-height:78vh;overflow:auto;display:flex;flex-direction:column;gap:2px;padding-right:var(--s-2);",
                                for name in matching.iter().copied() {
                                    {
                                        let is_active = name == active_name;
                                        rsx! {
                                            button {
                                                key: "{name}",
                                                r#type: "button",
                                                aria_current: is_active.then_some("page"),
                                                style: if is_active {
                                                    "text-align:left;padding:0.3rem 0.5rem;border:1px solid var(--v-border);border-radius:var(--r-sm);background:var(--v-beige-2, var(--v-beige));color:var(--v-text);font-weight:600;cursor:pointer;"
                                                } else {
                                                    "text-align:left;padding:0.3rem 0.5rem;border:1px solid transparent;border-radius:var(--r-sm);background:transparent;color:var(--v-text);cursor:pointer;"
                                                },
                                                onclick: move |_| selected.set(name.to_string()),
                                                "{name}"
                                            }
                                        }
                                    }
                                }
                            }
                            if active_name.is_empty() {
                                p { "No matching specimens." }
                            } else {
                                section { key: "{active_name}", id: "{active_name}",
                                    div {
                                        style: "display:flex;align-items:baseline;justify-content:space-between;gap:var(--s-3);margin-bottom:var(--s-4);",
                                        h2 { style: "margin:0;", "{active_name}" }
                                        a { href: "{isolate_href}", "Open isolated (?only={active_name})" }
                                    }
                                    Specimen { name: active_name.clone() }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    #[cfg(any(feature = "all-specimens", feature = "specimen-select"))]
    {
        rsx! {
            AriadyneStyles {}
            AppearanceProvider {
                storage: ThemeStorage::None,
                TooltipProvider {
                    ScrollbarProvider {
                        {content}
                    }
                }
            }
        }
    }
    #[cfg(not(any(feature = "all-specimens", feature = "specimen-select")))]
    {
        rsx! {
            AriadyneStyles {}
            {content}
        }
    }
}
