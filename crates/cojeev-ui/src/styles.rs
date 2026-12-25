use dioxus::prelude::*;

// `dx` also links it from the page's head, so that nothing is ever drawn without it.
const BUNDLE: Asset = asset!(
    "/assets/cojeev.css",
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

/// Loads the library stylesheet and its two fonts. Render it once, near the root.
///
/// Dark mode follows `data-mode="dark"` on the document element.
#[component]
pub fn CojeevStyles() -> Element {
    rsx! {
        document::Stylesheet { href: BUNDLE }
    }
}
