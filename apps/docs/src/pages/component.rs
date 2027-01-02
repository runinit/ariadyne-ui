//! Component guides and summaries for ports without an interactive guide.

use crate::{
    code_panel::CodePanel,
    examples,
    inventory::{
        ComponentStatus, GIT_REV, display_title, find_entry, github_source_url, phase_label,
    },
    pages::not_found::NotFound,
    preview::ComponentPreview,
    route::{Route, route_href, route_slot},
};
use ariadyne_ui::{
    Slot,
    ui::{
        Alert, AlertBody, AlertDescription, AlertPresentation, AlertTitle, AlertVariant,
        AnimatedIcon, ArticleHeadingItem, ArticleHeadings, Badge, BadgeSize, BadgeVariant,
        BodySecondary, Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
        BreadcrumbSeparator, Button, ButtonSize, ButtonVariant, Card, CardVariant, IconSize,
        LivingLink, LivingLinkDirection, LivingLinkTreatment, ReadingTrail, ReadingTrailItem,
        Separator, ShapeArtwork, ShapeArtworkTone, SignatureShape, Table, TableBody, TableCell,
        TableContainer, TableHead, TableHeader, TableRow, Tabs, TabsContent, TabsList, TabsTrigger,
        TabsVariant, icons,
    },
};
use dioxus::prelude::*;

struct DocsArtworkPiece {
    role: &'static str,
    name: SignatureShape,
    tone: ShapeArtworkTone,
    rotation: i32,
    x: i32,
    y: i32,
    size: i32,
    delay: f32,
    echo: bool,
}

struct DocsArtworkModel {
    layout: &'static str,
    seed: u32,
    pieces: [DocsArtworkPiece; 3],
}

type ArtworkLayout = (&'static str, [(i32, i32, i32); 3]);

const ARTWORK_LAYOUTS: &[ArtworkLayout] = &[
    ("orbit", [(12, 8, 84), (56, 42, 46), (-8, -10, 34)]),
    ("lean", [(2, 12, 92), (60, 34, 42), (2, -12, 32)]),
    ("sprout", [(20, 2, 78), (55, 45, 43), (-12, 18, 37)]),
    ("constellation", [(15, 7, 72), (58, 23, 48), (4, 58, 31)]),
];

const HERO_SHAPES: &[SignatureShape] = &[
    SignatureShape::Daisy12,
    SignatureShape::Petal7,
    SignatureShape::Aster9,
    SignatureShape::Sunburst24,
    SignatureShape::CloverSoft,
    SignatureShape::Cushion,
];

const COMPANION_SHAPES: &[SignatureShape] = &[
    SignatureShape::PebbleSoft,
    SignatureShape::PebbleTall,
    SignatureShape::Cloud3,
    SignatureShape::RibbonSoft,
    SignatureShape::SeedWing,
];

const SPARK_SHAPES: &[SignatureShape] = &[
    SignatureShape::Sunburst24,
    SignatureShape::CloverSoft,
    SignatureShape::Aster9,
    SignatureShape::Petal7,
];

const ARTWORK_TONES: &[ShapeArtworkTone] = &[
    ShapeArtworkTone::Pink,
    ShapeArtworkTone::Olive,
    ShapeArtworkTone::Blue,
    ShapeArtworkTone::Yellow,
];

fn hash_artwork_seed(value: &str) -> u32 {
    let mut hash: u32 = 2_166_136_261;
    for unit in value.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(16_777_619);
    }
    if hash == 0 { 1 } else { hash }
}

fn next_unit(state: &mut u32) -> f64 {
    *state = state.wrapping_add(0x6d2b_79f5);
    let mut value = *state;
    value = (value ^ (value >> 15)).wrapping_mul(value | 1);
    value ^= value.wrapping_add((value ^ (value >> 7)).wrapping_mul(value | 61));
    f64::from(value ^ (value >> 14)) / 4_294_967_296.0
}

fn pick_slice<T: Copy>(values: &[T], state: &mut u32) -> T {
    let len = values.len();
    let idx = ((next_unit(state) * len as f64) as usize).min(len - 1);
    values[idx]
}

fn docs_artwork_model(component: &str, hero_tone: ShapeArtworkTone) -> DocsArtworkModel {
    let trimmed = component.trim().to_ascii_lowercase();
    let key = if trimmed.is_empty() {
        "ariadyne"
    } else {
        trimmed.as_str()
    };
    let seed = hash_artwork_seed(key);
    let mut rng = seed;
    let (layout, geometry) = pick_slice(ARTWORK_LAYOUTS, &mut rng);
    let pools: [&[SignatureShape]; 3] = [HERO_SHAPES, COMPANION_SHAPES, SPARK_SHAPES];
    let roles = ["hero", "companion", "spark"];
    let other_tones: Vec<ShapeArtworkTone> = ARTWORK_TONES
        .iter()
        .copied()
        .filter(|&tone| tone != hero_tone)
        .collect();

    let mut build_piece = |index: usize| {
        let name = pick_slice(pools[index], &mut rng);
        // Consume one draw matching upstream's morphTo selection so rotations/delays stay aligned.
        let _ = next_unit(&mut rng);
        let tone = if index == 0 {
            hero_tone
        } else {
            pick_slice(&other_tones, &mut rng)
        };
        let rotation = (-40.0 + 80.0 * next_unit(&mut rng)).round() as i32;
        let _duration = (7.0 + 8.0 * next_unit(&mut rng)).round() as i32;
        let delay = (index as f64 * 0.55 + next_unit(&mut rng) * 0.8) as f32;
        let echo = index == 0 || (index == 1 && next_unit(&mut rng) > 0.55);
        let (x, y, size) = geometry[index];
        DocsArtworkPiece {
            role: roles[index],
            name,
            tone,
            rotation,
            x,
            y,
            size,
            delay: (delay * 100.0).round() / 100.0,
            echo,
        }
    };

    DocsArtworkModel {
        layout,
        seed,
        pieces: [build_piece(0), build_piece(1), build_piece(2)],
    }
}

#[component]
pub(crate) fn Component(name: String) -> Element {
    let Some(entry) = find_entry(&name) else {
        return rsx! { NotFound { segments: vec!["docs".to_string(), name] } };
    };

    let title = display_title(entry.name);

    let Some(guide) = examples::guide(entry.name) else {
        return rsx! {
            article { class: "docs-article",
                Breadcrumb {
                    BreadcrumbList {
                        BreadcrumbItem {
                            BreadcrumbLink {
                                r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                                "Components"
                            }
                        }
                        BreadcrumbSeparator {}
                        BreadcrumbItem { BreadcrumbPage { "{title}" } }
                    }
                }
                header { class: "docs-intro",
                    div { class: "docs-title-row",
                        ariadyne_ui::ui::Display { "{title}" }
                        Badge { variant: BadgeVariant::Cream, "{phase_label(entry)}" }
                        Badge { variant: BadgeVariant::BlueSoft, "{entry.category}" }
                    }
                }
                Card { variant: CardVariant::Panel, class: "docs-upcoming-card",
                    Alert {
                        variant: AlertVariant::Info,
                        presentation: Some(AlertPresentation::Note),
                        AlertBody {
                            AlertTitle { "Ported in " code { "ariadyne-ui" } }
                            AlertDescription {
                                "Interactive playground coming in Docs M5."
                            }
                        }
                    }
                    div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2)",
                        Badge { variant: BadgeVariant::Default, "Wave {entry.wave}" }
                    }
                    if !entry.exports.is_empty() {
                        div {
                            h2 { style: "font-size:var(--fs-title);margin-bottom:var(--s-3)", "Exports" }
                            div { class: "docs-exports",
                                for sym in entry.exports {
                                    Badge { key: "{sym}", variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{sym}" }
                                }
                            }
                        }
                    }
                    if !entry.deps.is_empty() {
                        div {
                            h2 { style: "font-size:var(--fs-title);margin-bottom:var(--s-3)", "Dependencies" }
                            div { class: "docs-related",
                                for dep in entry.deps {
                                    {
                                        let dep_slug = dep.to_string();
                                        let dep_title = display_title(dep);
                                        let dep_live = find_entry(dep)
                                            .is_some_and(|e| e.status == ComponentStatus::Done);
                                        rsx! {
                                            Button {
                                                key: "{dep}",
                                                variant: if dep_live { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                                size: ButtonSize::Sm,
                                                r#as: move |slot: Slot| {
                                                    route_slot(Route::Component { name: dep_slug.clone() }, slot, None)
                                                },
                                                "{dep_title}"
                                                if dep_live {
                                                    AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div {
                        Button {
                            variant: ButtonVariant::Secondary,
                            r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                            AnimatedIcon { icon: icons::ARROW_LEFT, size: IconSize::Sm }
                            "Back to catalog"
                        }
                    }
                }
            }
        };
    };

    let imports_line = if guide.rust_exports.is_empty() {
        format!("use {}::*;", entry.module_path)
    } else {
        format!(
            "use {}::{{{}}};",
            entry.module_path,
            guide.rust_exports.join(", ")
        )
    };

    let toc_items = vec![
        ReadingTrailItem {
            id: "example-heading".to_string(),
            label: rsx! { "Try it" },
            description: None,
        },
        ReadingTrailItem {
            id: "usage-heading".to_string(),
            label: rsx! { "Usage" },
            description: None,
        },
        ReadingTrailItem {
            id: "api-heading".to_string(),
            label: rsx! { "Rust API" },
            description: None,
        },
        ReadingTrailItem {
            id: "accessibility-heading".to_string(),
            label: rsx! { "Accessibility" },
            description: None,
        },
        ReadingTrailItem {
            id: "states-heading".to_string(),
            label: rsx! { "States & motion" },
            description: None,
        },
        ReadingTrailItem {
            id: "related-heading".to_string(),
            label: rsx! { "Works well with" },
            description: None,
        },
    ];

    rsx! {
        div { class: "docs-page-grid",
            article { class: "docs-article",
                header { class: "docs-intro",
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                                    "Components"
                                }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbPage { "{title}" } }
                        }
                    }
                    div { class: "docs-title-row",
                        ariadyne_ui::ui::Display { "{title}" }
                        Badge { variant: BadgeVariant::PinkSoft, "{entry.category}" }
                    }
                    BodySecondary { "{guide.description}" }
                    span { class: "docs-intro-meta",
                        "Rust & Dioxus · {entry.module_path} · light & dark themes · reduced motion ready"
                    }
                    DocsIntroArtwork { seed: entry.name.to_string() }
                }

                section { class: "docs-section docs-example-section", aria_labelledby: "example-heading",
                    h2 { id: "example-heading", "Try it" }
                    ComponentPreview {
                        name: entry.name.to_string(),
                        guide,
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "usage-heading",
                    div { id:"usage-heading",
                        ArticleHeadings { heading_level:2, label:"Usage", items:vec![ArticleHeadingItem {
                            id:format!("usage-{name}"),title:format!("Using {title}"),meta:None,href:None
                        }] }
                    }
                    ul { class: "docs-guidance",
                        for note in guide.usage {
                            li { key: "{note}", "{note}" }
                        }
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "api-heading",
                    h2 { id: "api-heading", "Rust API" }
                    p {
                        "Import the exported components and configuration types directly from "
                        code { "{entry.module_path}" }
                        ". Every root forwards global and element attributes via "
                        code { "attributes::merge" }
                        ", chaining event listeners rather than overwriting them."
                    }
                    div { class: "docs-install-card",
                        h3 { "Install & setup" }
                        div { class: "docs-install-badges",
                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm,
                                {format!("features = [\"{}\"]", entry.feature)}
                            }
                            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm,
                                "{css_bundle_for_feature(entry.feature)}"
                            }
                        }
                        CodePanel {
                            label: "Cargo.toml".to_string(),
                            code: install_toml_snippet(entry.feature),
                        }
                        p { class: "docs-install-note",
                            strong { "Required setup: " }
                            "Mount "
                            code { "AriadyneStyles {{}}" }
                            if let Some(provider) = provider_hint(entry.name) {
                                " and wrap this component in "
                                code { "{provider}" }
                            }
                            "."
                        }
                        p { class: "docs-install-note",
                            strong { "Assets: " }
                            "plain CSS + bundled variable fonts (DM Sans & Bricolage Grotesque); zero JS build step."
                        }
                    }
                    SourceExplorer {
                        key: "{entry.name}",
                        source_file: entry.source_file.to_string(),
                        imports_line,
                    }
                    TableContainer {
                        Table { aria_label:"Rust API exports",
                            TableHeader { TableRow { TableHead { "Export" } TableHead { "Module" } } }
                            TableBody {
                                for sym in guide.rust_exports {
                                    TableRow { key:"{sym}", TableCell { code { "{sym}" } } TableCell { "{entry.module_path}" } }
                                }
                            }
                        }
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "accessibility-heading",
                    h2 { id: "accessibility-heading", "Accessibility" }
                    ul { class: "docs-guidance",
                        for note in guide.accessibility {
                            li { key: "{note}", "{note}" }
                        }
                    }
                }

                Separator { decorative: true, class: "docs-section-sep" }

                section { class: "docs-section", aria_labelledby: "states-heading",
                    h2 { id: "states-heading", "States & motion" }
                    p {
                        "Toggle light and dark themes from the sidebar or inside the preview toolbar, and adjust global flow presets or morph categories via the Motion sheet. When "
                        code { "prefers-reduced-motion: reduce" }
                        " or Motion Off is active, components settle immediately in their final state."
                    }
                    p {
                        "For conditional mounting and exit transitions, wrap keyed "
                        LivingLink {
                            href: route_href(&Route::Component { name: "presence".into() }),
                            direction: LivingLinkDirection::Forward,
                            treatment: LivingLinkTreatment::UnderlineStart,
                            onclick: move |e: MouseEvent| {
                                if e.modifiers().is_empty()
                                    && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                                {
                                    e.prevent_default();
                                    navigator().push(Route::Component { name: "presence".into() });
                                }
                            },
                            "MotionSurface"
                        }
                        " children inside "
                        code { "MotionPresence" }
                        "."
                    }
                }

                if !guide.related.is_empty() {
                    Separator { decorative: true, class: "docs-section-sep" }
                    nav { class: "docs-section", aria_labelledby: "related-heading",
                        h2 { id: "related-heading", "Works well with" }
                        div { class: "docs-related",
                            for &rel in guide.related {
                                {
                                    let rel_title = display_title(rel);
                                    let rel_slug = rel.to_string();
                                    let rel_done = find_entry(rel)
                                        .is_some_and(|e| e.status == ComponentStatus::Done);
                                    rsx! {
                                        Button {
                                            key: "{rel}",
                                            variant: if rel_done { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Default,
                                            r#as: move |slot: Slot| {
                                                route_slot(Route::Component { name: rel_slug.clone() }, slot, None)
                                            },
                                            "{rel_title}"
                                            if rel_done {
                                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                                            } else {
                                                Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "Soon" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            aside { class: "docs-contents",
                ReadingTrail { items: toc_items, offset: 64.0 }
            }
        }
    }
}

fn css_bundle_for_feature(feature: &str) -> &'static str {
    match feature {
        "primitives" => "ariadyne-primitives.css",
        "organisms" => "Primitives + ariadyne-organisms.css",
        "overlays" => "Primitives + ariadyne-overlays.css",
        "charts" => "Primitives + overlays + ariadyne-charts.css",
        "effects" => "Primitives + ariadyne-effects.css",
        "webgl" => "Primitives + overlays + effects + ariadyne-webgl.css",
        "grid" => "Primitives + ariadyne-grid.css",
        "workflow-editor" => "Primitives + ariadyne-workflow-editor.css",
        _ => "ariadyne.css",
    }
}

fn install_toml_snippet(feature: &str) -> String {
    if GIT_REV == "main" {
        format!(
            "ariadyne-ui = {{ git = \"https://github.com/runinit/ariadyne-ui\", branch = \"main\", default-features = false, features = [\"{feature}\"] }}"
        )
    } else {
        format!(
            "ariadyne-ui = {{ git = \"https://github.com/runinit/ariadyne-ui\", rev = \"{GIT_REV}\", default-features = false, features = [\"{feature}\"] }}"
        )
    }
}

fn provider_hint(slug: &str) -> Option<&'static str> {
    match slug {
        "tooltip" => Some("TooltipProvider"),
        "toast" => Some("ToastProvider"),
        "scroll-area" => Some("ScrollbarProvider"),
        "direction" => Some("DirectionProvider"),
        "appearance" => Some("ThemeScope"),
        _ => None,
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq, Eq)]
enum SourceLoadState {
    Idle,
    Loading,
    Loaded(String),
    Failed(String),
}

#[cfg(target_arch = "wasm32")]
async fn fetch_library_source(url: &str) -> Result<String, String> {
    let url_json = serde_json::to_string(url).map_err(|err| err.to_string())?;
    let script = format!(
        r#"try {{
            const res = await fetch({url_json});
            if (!res.ok) {{
                return {{ ok: false, error: `HTTP ${{res.status}}` }};
            }}
            const text = await res.text();
            const head = text.trimStart().slice(0, 16).toLowerCase();
            if (head.startsWith("<!doctype") || head.startsWith("<html")) {{
                return {{ ok: false, error: "Source file not served" }};
            }}
            return {{ ok: true, code: text }};
        }} catch (err) {{
            return {{ ok: false, error: String(err) }};
        }}"#
    );
    let value = document::eval(&script)
        .await
        .map_err(|err| err.to_string())?;
    if value.get("ok").and_then(serde_json::Value::as_bool) == Some(true) {
        value
            .get("code")
            .and_then(serde_json::Value::as_str)
            .map(ToOwned::to_owned)
            .ok_or_else(|| "Missing source payload".to_string())
    } else {
        let message = value
            .get("error")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("Source request failed");
        Err(message.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
fn request_library_source(
    fetch_url: &str,
    mut request_gen: Signal<u64>,
    mut source_state: Signal<SourceLoadState>,
) {
    let should_fetch = source_state
        .try_read()
        .is_ok_and(|state| matches!(*state, SourceLoadState::Idle | SourceLoadState::Failed(_)));
    if !should_fetch {
        return;
    }
    let next_gen = request_gen
        .try_read()
        .map(|cur| cur.wrapping_add(1))
        .unwrap_or(1);
    let _ = request_gen.try_write().map(|mut cur| *cur = next_gen);
    let _ = source_state
        .try_write()
        .map(|mut state| *state = SourceLoadState::Loading);
    let url = fetch_url.to_string();
    spawn(async move {
        let result = fetch_library_source(&url).await;
        let is_current = request_gen.try_read().is_ok_and(|cur| *cur == next_gen);
        if !is_current {
            return;
        }
        let _ = source_state.try_write().map(|mut state| {
            *state = match result {
                Ok(code) => SourceLoadState::Loaded(code),
                Err(err) => SourceLoadState::Failed(err),
            };
        });
    });
}

#[component]
fn SourceExplorer(source_file: String, imports_line: String) -> Element {
    let mut active_tab = use_signal(|| "imports".to_string());
    let github_url = github_source_url(&source_file);
    #[cfg(target_arch = "wasm32")]
    let source_state = use_signal(|| SourceLoadState::Idle);
    #[cfg(target_arch = "wasm32")]
    let request_gen = use_signal(|| 0u64);
    #[cfg(target_arch = "wasm32")]
    let fetch_url = {
        let prefix = router().prefix().unwrap_or_default();
        let trimmed_prefix = prefix.trim_end_matches('/');
        format!("{trimmed_prefix}/sources/{source_file}")
    };

    #[cfg(target_arch = "wasm32")]
    let source_panel = match source_state() {
        SourceLoadState::Idle => rsx! {
            p { class: "docs-source-status",
                "Select Library source to load the implementation from this site, or open it on GitHub."
            }
        },
        SourceLoadState::Loading => rsx! {
            p { class: "docs-source-status", role: "status",
                "Loading library source…"
            }
        },
        SourceLoadState::Loaded(code) => rsx! {
            CodePanel {
                label: source_file.clone(),
                code,
            }
        },
        SourceLoadState::Failed(err) => rsx! {
            div { class: "docs-source-fallback", role: "status",
                p {
                    "Unable to load bundled library source ({err}). "
                    a {
                        href: "{github_url}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "Open {source_file} on GitHub"
                    }
                    "."
                }
            }
        },
    };
    #[cfg(not(target_arch = "wasm32"))]
    let source_panel = rsx! {
        div { class: "docs-source-fallback",
            p { "Open in browser or GitHub to inspect library source." }
        }
    };

    rsx! {
        div { class: "docs-source-explorer",
            div { class: "docs-source-explorer-header",
                h3 { "Source explorer" }
                a {
                    class: "docs-source-github-link",
                    href: "{github_url}",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "View on GitHub"
                    AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                }
            }
            Tabs {
                value: active_tab,
                on_value_change: move |next: String| {
                    #[cfg(target_arch = "wasm32")]
                    let load_source = next == "source";
                    active_tab.set(next);
                    #[cfg(target_arch = "wasm32")]
                    if load_source {
                        request_library_source(&fetch_url, request_gen, source_state);
                    }
                },
                variant: TabsVariant::Pills,
                TabsList { aria_label: "Source view",
                    TabsTrigger { value: "imports", "Imports" }
                    TabsTrigger { value: "source", "Library source" }
                }
                TabsContent { value: "imports",
                    CodePanel {
                        label: source_file,
                        code: imports_line,
                    }
                }
                TabsContent { value: "source",
                    {source_panel}
                }
            }
        }
    }
}

#[component]
pub(crate) fn DocsIntroArtwork(
    seed: String,
    #[props(default = ShapeArtworkTone::Pink)] tone: ShapeArtworkTone,
) -> Element {
    let model = docs_artwork_model(&seed, tone);
    rsx! {
        div {
            class: "docs-intro-art docs-intro-artwork",
            "data-artwork-seed": "{model.seed}",
            "data-artwork-layout": model.layout,
            aria_hidden: "true",
            inert: true,
            for (index, piece) in model.pieces.iter().enumerate() {
                div {
                    key: "{piece.role}",
                    class: "docs-artwork-piece",
                    "data-artwork-role": piece.role,
                    style: format!(
                        "left:{}%;top:{}%;width:{}%;--docs-float-delay:{}s;--docs-float-drift:{}px",
                        piece.x,
                        piece.y,
                        piece.size,
                        piece.delay,
                        if index == 0 { 4 } else if index == 1 { 6 } else { 3 }
                    ),
                    ShapeArtwork {
                        name: piece.name,
                        tone: piece.tone,
                        rotation: f64::from(piece.rotation),
                        echo: piece.echo,
                        echo_angle: (18 + index * 7) as f64,
                        shadow: false,
                        ambient: false,
                    }
                }
            }
        }
    }
}
