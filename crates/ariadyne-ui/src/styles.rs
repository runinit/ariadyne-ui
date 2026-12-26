use dioxus::prelude::*;

// `dx` also links active stylesheets from the page's head, so nothing is ever drawn without them.
// Under the default `full` feature, a single combined bundle is emitted (100% parity-identical
// single `<link>`). Under partial feature sets (`core`, `overlays`, `charts`, `effects`, `webgl`),
// only the stylesheets for enabled Cargo features are bundled and linked.
#[cfg(feature = "full")]
const BUNDLE: Asset = asset!(
    "/assets/ariadyne.css",
    AssetOptions::css().with_static_head(true)
);

#[cfg(all(not(feature = "full"), feature = "core"))]
const CORE_BUNDLE: Asset = asset!(
    "/assets/ariadyne-core.css",
    AssetOptions::css().with_static_head(true)
);
#[cfg(all(not(feature = "full"), feature = "overlays"))]
const OVERLAYS_BUNDLE: Asset = asset!(
    "/assets/ariadyne-overlays.css",
    AssetOptions::css().with_static_head(true)
);
#[cfg(all(not(feature = "full"), feature = "charts"))]
const CHARTS_BUNDLE: Asset = asset!(
    "/assets/ariadyne-charts.css",
    AssetOptions::css().with_static_head(true)
);
#[cfg(all(not(feature = "full"), feature = "effects"))]
const EFFECTS_BUNDLE: Asset = asset!(
    "/assets/ariadyne-effects.css",
    AssetOptions::css().with_static_head(true)
);
#[cfg(all(not(feature = "full"), feature = "webgl"))]
const WEBGL_BUNDLE: Asset = asset!(
    "/assets/ariadyne-webgl.css",
    AssetOptions::css().with_static_head(true)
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

/// Loads the library stylesheet(s) for enabled Cargo features and its two fonts. Render it once,
/// near the root.
///
/// Dark mode follows `data-mode="dark"` on the document element.
#[doc(alias = "CojeevStyles")]
#[component]
pub fn AriadyneStyles() -> Element {
    #[cfg(feature = "full")]
    {
        rsx! {
            document::Stylesheet { href: BUNDLE }
        }
    }
    #[cfg(not(feature = "full"))]
    {
        rsx! {
            if cfg!(feature = "core") {
                {
                    #[cfg(feature = "core")]
                    {
                        rsx! { document::Stylesheet { href: CORE_BUNDLE } }
                    }
                    #[cfg(not(feature = "core"))]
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
