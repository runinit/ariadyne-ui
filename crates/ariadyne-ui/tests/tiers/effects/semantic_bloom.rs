//! Server-rendered SemanticBloom markup and caller overrides.

use crate::common;

use ariadyne_ui::ui::{SemanticBloom, SemanticBloomTone};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn readable_still_wordmark_and_decorative_layers() {
    let html = render(|| rsx! {SemanticBloom{text:"  Hello  \n world\t"}});
    assert_has(
        &html,
        &[
            "data-slot=\"semantic-bloom\"",
            "data-tone=\"signature\"",
            "data-renderer=\"still\"",
            "data-moving=\"false\"",
            "class=\"v-semantic-bloom\"",
            "--bloom-size:1",
            "--bloom-opacity:0.9",
            "<svg",
            "focusable=\"false\"",
            "<span data-slot=\"bloom-fallback\" aria-hidden=\"true\"",
            "<canvas aria-hidden=\"true\" data-slot=\"bloom-canvas\"",
            "data-slot=\"bloom-wordmark\">  <span data-bloom-word=\"true\">Hello</span>  \n <span data-bloom-word=\"true\">world</span>\t</div>",
        ],
    );
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 3);
    assert_lacks(&html, &["role=", "tabindex=", "data-active="]);
}

#[test]
fn filter_matches_canvas_and_clamps_effects() {
    let html = render(|| rsx! {SemanticBloom{softness:55.,edge_texture:-1.} SemanticBloom{}});
    assert_has(
        &html,
        &[
            "<defs>",
            "<filter",
            "x=\"-20%\"",
            "y=\"-20%\"",
            "width=\"140%\"",
            "height=\"140%\"",
            "color-interpolation-filters=\"sRGB\"",
            "<feGaussianBlur",
            "<feGaussianBlur in=\"SourceGraphic\" stdDeviation=20 result=\"blur\"",
            "<feGaussianBlur in=\"SourceGraphic\" stdDeviation=12 result=\"blur\"",
            "result=\"blur\"",
            "<feColorMatrix",
            "values=\"1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 19 -9\"",
            "result=\"goo\"",
            "<feTurbulence",
            "type=\"fractalNoise\"",
            "baseFrequency=\"0.01\"",
            "numOctaves=\"3\"",
            "<feDisplacementMap",
            "in2=\"noise\"",
            "<feDisplacementMap in=\"goo\" in2=\"noise\" scale=0 xChannelSelector=\"R\"",
            "<feDisplacementMap in=\"goo\" in2=\"noise\" scale=20 xChannelSelector=\"R\"",
            "xChannelSelector=\"R\"",
            "yChannelSelector=\"G\"",
            "<feComposite",
            "operator=\"atop\"",
            ">Cojeev</span>",
        ],
    );
    let ids: Vec<_> = html
        .split("id=\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    for id in ids {
        assert_has(
            &html,
            &[&format!(
                "filter:url(#{id}) contrast(150%) brightness(100%)"
            )],
        );
    }
}

#[test]
fn palettes_and_numeric_bounds() {
    let html = render(|| {
        rsx! {
            SemanticBloom{tone:SemanticBloomTone::Memory,size:0.1,opacity:5.}
            SemanticBloom{tone:SemanticBloomTone::Together,size:5.,opacity:-1.}
            SemanticBloom{tone:SemanticBloomTone::Ink,size:f64::INFINITY,opacity:f64::NAN}
        }
    });
    assert_has(
        &html,
        &[
            "data-tone=\"memory\"",
            "data-tone=\"together\"",
            "data-tone=\"ink\"",
            "--bloom-size:0.55",
            "--bloom-size:1.6",
            "--bloom-opacity:1",
            "--bloom-opacity:0;",
            "--bloom-opacity:0.9",
        ],
    );
    assert_lacks(&html, &["NaN", "inf"]);
}

#[test]
fn caller_overrides_and_styles_survive() {
    let html = render(
        || rsx! {SemanticBloom{id:"mark",class:"extra",style:"color: red;",aria_label:"Identity","data-tone":"custom"}},
    );
    assert_has(
        &html,
        &[
            "id=\"mark\"",
            "class=\"v-semantic-bloom extra\"",
            "aria-label=\"Identity\"",
            "--bloom-size:1",
            "color: red;",
            "data-tone=\"custom\"",
        ],
    );
    assert_lacks(&html, &["data-tone=\"signature\""]);
}
