use dioxus::prelude::*;

// `dx` also links active stylesheets from the page's head, so nothing is ever drawn without them.
// Under the default `full` feature, a single combined bundle is emitted (100% parity-identical
// single `<link>`). Under partial feature sets,
// only the stylesheets for enabled Cargo features are bundled and linked.
#[cfg(all(feature = "full", not(feature = "embedded-styles")))]
const BUNDLE: Asset = asset!(
    "/assets/ariadyne.css",
    AssetOptions::css().with_static_head(true)
);
#[cfg(all(feature = "full", feature = "embedded-styles"))]
const BUNDLE: Asset = asset!(
    "/assets/ariadyne-embedded.css",
    AssetOptions::css().with_static_head(true)
);

// `primitives` stays in static `<head>` so base tokens and button/control rules are ready before
// first paint. Higher tier bundles (`organisms` -> `overlays` -> `charts` -> `effects` -> `webgl`)
// are mounted exclusively by `AriadyneStyles` in strict dependency order (avoiding alphabetical
// static-head ordering).
#[cfg(all(
    not(feature = "full"),
    feature = "primitives",
    not(feature = "embedded-styles")
))]
const PRIMITIVES_BUNDLE: Asset = asset!(
    "/assets/ariadyne-primitives.css",
    AssetOptions::css().with_static_head(true)
);
#[cfg(all(
    not(feature = "full"),
    feature = "primitives",
    feature = "embedded-styles"
))]
const PRIMITIVES_BUNDLE: Asset = asset!(
    "/assets/ariadyne-primitives-embedded.css",
    AssetOptions::css().with_static_head(true)
);
#[cfg(all(not(feature = "full"), feature = "organisms"))]
const ORGANISMS_BUNDLE: Asset = asset!("/assets/ariadyne-organisms.css", AssetOptions::css());
#[cfg(all(not(feature = "full"), feature = "overlays"))]
const OVERLAYS_BUNDLE: Asset = asset!("/assets/ariadyne-overlays.css", AssetOptions::css());
#[cfg(all(not(feature = "full"), feature = "charts"))]
const CHARTS_BUNDLE: Asset = asset!("/assets/ariadyne-charts.css", AssetOptions::css());
#[cfg(all(not(feature = "full"), feature = "effects"))]
const EFFECTS_BUNDLE: Asset = asset!("/assets/ariadyne-effects.css", AssetOptions::css());
#[cfg(all(not(feature = "full"), feature = "webgl"))]
const WEBGL_BUNDLE: Asset = asset!("/assets/ariadyne-webgl.css", AssetOptions::css());
#[cfg(all(feature = "grid", not(feature = "embedded-styles")))]
const GRID_BUNDLE: Asset = asset!("/assets/ariadyne-grid.css", AssetOptions::css());
#[cfg(all(feature = "grid", feature = "embedded-styles"))]
const GRID_BUNDLE: Asset = asset!("/assets/ariadyne-grid-embedded.css", AssetOptions::css());
#[cfg(all(feature = "workflow-editor", not(feature = "embedded-styles")))]
const WORKFLOW_EDITOR_BUNDLE: Asset =
    asset!("/assets/ariadyne-workflow-editor.css", AssetOptions::css());
#[cfg(all(feature = "workflow-editor", feature = "embedded-styles"))]
const WORKFLOW_EDITOR_BUNDLE: Asset = asset!(
    "/assets/ariadyne-workflow-editor-embedded.css",
    AssetOptions::css()
);

// The bundle names these files, so they keep their names. Nothing in Rust refers to them.
#[used]
static DM_SANS: Asset = asset!(
    "/assets/fonts/dm-sans-variable.woff2",
    AssetOptions::builder().with_hash_suffix(false)
);
#[used]
static BRICOLAGE: Asset = asset!(
    "/assets/fonts/bricolage-grotesque-variable.woff2",
    AssetOptions::builder().with_hash_suffix(false)
);

fn has_static_head_link(_asset: &Asset) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let href = _asset.to_string();
        let filename = href.rsplit('/').next().unwrap_or(&href);
        if filename.is_empty() {
            return false;
        }
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return false;
        };
        let selector = format!(r#"link[rel="stylesheet"][href$="/{filename}"]"#);
        if doc.query_selector(&selector).ok().flatten().is_some() {
            return true;
        }
        let exact = format!(r#"link[rel="stylesheet"][href="{filename}"]"#);
        doc.query_selector(&exact).ok().flatten().is_some()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Scoped root container for embedding Ariadyne UI inside a host application without mutating
/// document-level styles or `:root` custom properties.
///
/// Renders `<div data-ariadyne-root="">` and forwards extra HTML attributes and event handlers.
/// Pair with the opt-in `embedded-styles` Cargo feature so tokens and base resets remain scoped
/// to `[data-ariadyne-root]`, `[data-slot="theme-scope"]`, and `[data-slot="toast"]`.
#[component]
pub fn AriadyneRoot(
    /// Additional attributes and event handlers forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
    /// Embedded subtree rendered inside the scoped root container.
    children: Element,
) -> Element {
    let base = vec![Attribute::new("data-ariadyne-root", "", None, false)];
    let merged = ariadyne_foundation::attributes::merge(vec![base, attributes]);
    rsx! {
        div { ..merged,
            {children}
        }
    }
}

fn render_base_styles() -> Element {
    #[cfg(feature = "full")]
    {
        let linked = use_hook(|| has_static_head_link(&BUNDLE));
        if linked {
            return rsx! {};
        }
        rsx! {
            document::Stylesheet { href: BUNDLE }
        }
    }
    #[cfg(not(feature = "full"))]
    {
        #[cfg(feature = "primitives")]
        let primitives_linked = use_hook(|| has_static_head_link(&PRIMITIVES_BUNDLE));
        rsx! {
            if cfg!(feature = "primitives") {
                {
                    #[cfg(feature = "primitives")]
                    {
                        if primitives_linked {
                            rsx! {}
                        } else {
                            rsx! { document::Stylesheet { href: PRIMITIVES_BUNDLE } }
                        }
                    }
                    #[cfg(not(feature = "primitives"))]
                    {
                        rsx! {}
                    }
                }
            }
            if cfg!(feature = "organisms") {
                {
                    #[cfg(feature = "organisms")]
                    {
                        rsx! { document::Stylesheet { href: ORGANISMS_BUNDLE } }
                    }
                    #[cfg(not(feature = "organisms"))]
                    {
                        rsx! {}
                    }
                }
            }
            if cfg!(feature = "overlays") {
                {
                    #[cfg(feature = "overlays")]
                    {
                        rsx! { document::Stylesheet { href: OVERLAYS_BUNDLE } }
                    }
                    #[cfg(not(feature = "overlays"))]
                    {
                        rsx! {}
                    }
                }
            }
            if cfg!(feature = "charts") {
                {
                    #[cfg(feature = "charts")]
                    {
                        rsx! { document::Stylesheet { href: CHARTS_BUNDLE } }
                    }
                    #[cfg(not(feature = "charts"))]
                    {
                        rsx! {}
                    }
                }
            }
            if cfg!(feature = "effects") {
                {
                    #[cfg(feature = "effects")]
                    {
                        rsx! { document::Stylesheet { href: EFFECTS_BUNDLE } }
                    }
                    #[cfg(not(feature = "effects"))]
                    {
                        rsx! {}
                    }
                }
            }
            if cfg!(feature = "webgl") {
                {
                    #[cfg(feature = "webgl")]
                    {
                        rsx! { document::Stylesheet { href: WEBGL_BUNDLE } }
                    }
                    #[cfg(not(feature = "webgl"))]
                    {
                        rsx! {}
                    }
                }
            }
        }
    }
}

/// Loads the library stylesheet(s) for enabled Cargo features and its two fonts. Render it once,
/// near the root.
///
/// Dark mode follows `data-mode="dark"` on the document element.
#[doc(alias = "CojeevStyles")]
#[component]
pub fn AriadyneStyles() -> Element {
    let base = render_base_styles();
    #[cfg(not(any(feature = "grid", feature = "workflow-editor")))]
    {
        base
    }
    #[cfg(all(feature = "grid", not(feature = "workflow-editor")))]
    {
        rsx! {
            {base}
            document::Stylesheet { href: GRID_BUNDLE }
        }
    }
    #[cfg(all(not(feature = "grid"), feature = "workflow-editor"))]
    {
        rsx! {
            {base}
            document::Stylesheet { href: WORKFLOW_EDITOR_BUNDLE }
        }
    }
    #[cfg(all(feature = "grid", feature = "workflow-editor"))]
    {
        rsx! {
            {base}
            document::Stylesheet { href: GRID_BUNDLE }
            document::Stylesheet { href: WORKFLOW_EDITOR_BUNDLE }
        }
    }
}
