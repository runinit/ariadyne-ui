use dioxus::prelude::*;

const BUNDLE: Asset = asset!("/assets/cojeev.css");
const DM_SANS: Asset = asset!("/assets/fonts/dm-sans-variable.woff2");
const BRICOLAGE: Asset = asset!("/assets/fonts/bricolage-grotesque-variable.woff2");

/// Loads the library stylesheet and its two fonts. Render it once, near the root.
///
/// Dark mode follows `data-mode="dark"` on the document element.
#[component]
pub fn CojeevStyles() -> Element {
    // Asset URLs are hashed at build time, so the bundle cannot name the font files itself.
    let fonts = format!(
        r#"@font-face{{font-family:"DM Sans";src:url("{DM_SANS}") format("woff2");font-weight:100 1000;font-display:swap}}
@font-face{{font-family:"Bricolage Grotesque";src:url("{BRICOLAGE}") format("woff2");font-weight:200 800;font-stretch:75% 100%;font-display:swap}}"#
    );
    rsx! {
        document::Style { {fonts} }
        document::Stylesheet { href: BUNDLE }
    }
}
