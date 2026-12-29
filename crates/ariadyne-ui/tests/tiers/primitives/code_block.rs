//! Server-rendered markup contract for CodeBlock and CopyButton.
use crate::common;

use ariadyne_ui::{
    Slot,
    ui::{CodeBlock, CodeBlockVariant, CopyButton},
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

const SOURCE: &str = "\nconst label = \"<Cojeev & you>\";\n\treturn label;\n";

fn code_text(html: &str) -> String {
    let (_, code) = html
        .split_once("<code>")
        .unwrap_or_else(|| panic!("missing code in {html}"));
    let (body, _) = code
        .split_once("</code>")
        .unwrap_or_else(|| panic!("unclosed code in {html}"));
    body.split('<')
        .map(|part| part.split_once('>').map_or(part, |(_, text)| text))
        .collect::<String>()
        .replace("&#60;", "<")
        .replace("&#62;", ">")
        .replace("&#34;", "\"")
        .replace("&#39;", "'")
        .replace("&#38;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x22;", "\"")
        .replace("&amp;", "&")
}

#[test]
fn one_named_keyboard_viewport_preserves_source() {
    let html = render(|| rsx! {CodeBlock {code: SOURCE, title: "greeting.ts", language: "ts"}});
    assert_eq!(
        html.matches("data-slot=\"scroll-area-viewport\"").count(),
        1
    );
    assert_has(
        &html,
        &[
            "role=\"region\"",
            "aria-label=\"greeting.ts source code\"",
            "tabindex=\"0\"",
            "<pre><code>",
            "token keyword",
            "token string",
            "data-slot=\"copy-button\"",
            ">Copy</button>",
        ],
    );
    assert_lacks(
        &html,
        &["<Cojeev", "<pre tabindex", "data-wrap=", "data-embedded="],
    );
    assert_eq!(code_text(&html), SOURCE);
}

#[test]
fn embedded_source_has_no_duplicate_chrome() {
    let html =
        render(|| rsx! {CodeBlock {code: SOURCE, embedded: true,title:"Example",language:"tsx"}});
    assert_has(
        &html,
        &[
            "data-embedded=\"true\"",
            "data-slot=\"code-block-caption\"",
            "aria-label=\"Example source code\"",
            "role=\"region\"",
            "TSX",
            "3 lines",
        ],
    );
    assert_lacks(&html, &["code-block-header", "copy-control"]);
    assert_eq!(code_text(&html), SOURCE);
}

#[test]
fn empty_wrapped_source_accepts_figure_attributes() {
    let html = render(
        || rsx! {CodeBlock {code:"",wrap:true,copy_label:"Copy command",id:"install",class:"consumer-code"}},
    );
    assert_has(
        &html,
        &[
            "<figure",
            "id=\"install\"",
            "v-code-block consumer-code",
            "data-wrap=\"true\"",
            "aria-label=\"Source code\"",
            "Copy command",
            "role=\"status\"",
            "aria-live=\"polite\"",
            "data-copy-state=\"idle\"",
        ],
    );
    assert_eq!(code_text(&html), "");
}

#[test]
fn install_command_keeps_window_marks_and_prompt_out_of_source() {
    const COMMAND: &str =
        "npx shadcn@latest add \"https://example.com/r/button.json\"\n# café & <notes>";
    let html = render(
        || rsx! { CodeBlock {code:COMMAND, variant: CodeBlockVariant::Terminal, copy_label:"Copy command",class:"docs-command"} },
    );
    assert_has(
        &html,
        &[
            "data-variant=\"terminal\"",
            "data-slot=\"code-block-title\"",
            ">Terminal</span>",
            "aria-label=\"Terminal command\"",
        ],
    );
    for slot in ["terminal-prompt", "terminal-window-marks"] {
        assert!(
            html.split('<')
                .any(|tag| tag.contains(slot) && tag.contains("aria-hidden=\"true\""))
        );
    }
    assert_eq!(html.matches("<button").count(), 1);
    assert_eq!(code_text(&html), COMMAND);
}

#[test]
fn copy_action_preserves_name_and_description() {
    let html = render(
        || rsx! { CopyButton {code:"npx example", "aria-describedby":"help", disabled:true, "Copy command"} },
    );
    assert_has(
        &html,
        &[
            "data-slot=\"copy-button\"",
            "Copy command",
            "aria-describedby=\"help copy-status-",
            "aria-disabled=\"true\"",
            "data-state=\"disabled\"",
        ],
    );
    assert!(
        html.split('<')
            .any(|tag| tag.contains("data-icon-name=\"copy\"")
                && tag.contains("aria-hidden=\"true\""))
    );
    assert_eq!(html.matches("data-icon-name=\"copy\"").count(), 1);
}

#[test]
fn slotted_link_includes_the_icon_and_text() {
    let html = render(
        || rsx! {CopyButton {code:"echo hi",class:"custom-copy",r#as: |slot:Slot|rsx!{a {href:"#copy",..slot.attributes,{slot.children}}}, "Copy command"}},
    );
    assert_has(
        &html,
        &[
            "<a ",
            "custom-copy",
            "href=\"#copy\"",
            "data-slot=\"copy-button\"",
            "Copy command",
        ],
    );
    assert_eq!(html.matches("data-icon-name=\"copy\"").count(), 1);
    assert_lacks(&html, &["<button"]);
}

#[test]
fn unknown_and_oversized_sources_are_plain_text() {
    let html = render(|| rsx! {CodeBlock {code: "const n = 1;",language:"other"}});
    assert_lacks(&html, &["token keyword"]);
    assert_eq!(code_text(&html), "const n = 1;");
    let html =
        render(|| rsx! {CodeBlock {code: format!("const {}", "😀".repeat(49_998)),language:"js"}});
    assert_lacks(&html, &["token keyword"]);
    assert_eq!(code_text(&html).encode_utf16().count(), 100_002);
}

#[test]
fn copy_button_forces_native_type_button() {
    let html = render(|| {
        rsx! {
            CopyButton { code: "echo hi", r#type: "submit", "Copy" }
        }
    });
    assert_has(&html, &[r#"type="button""#]);
    assert_lacks(&html, &[r#"type="submit""#]);
}
