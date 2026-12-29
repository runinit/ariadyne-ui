//! Pre-render the hydration fixture into the staged gallery HTML.

#[path = "../hydration_app.rs"]
mod hydration_app;
#[path = "../specimens"]
mod specimens {
    pub mod button;
    pub mod login_block;
    pub mod select;
}

use dioxus::prelude::VirtualDom;
use dioxus_fullstack_core::HydrationContext;
use std::{env, error::Error, fs, path::PathBuf};

fn render() -> String {
    let mut dom = VirtualDom::new(hydration_app::HydrationApp);
    dom.rebuild_in_place();
    dioxus_ssr::pre_render(&dom)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let input = PathBuf::from(args.next().ok_or("expected index.html [output.html]")?);
    let output = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| input.clone());
    let page = fs::read_to_string(input)?;
    let (head, tail) = page
        .split_once(r#"<div id="main"></div>"#)
        .ok_or("missing empty #main")?;
    let (body, end) = tail.split_once("</body>").ok_or("missing </body>")?;
    let html = render();
    assert_eq!(html, render(), "non-deterministic hydration markup");

    // Dioxus already encodes the data as base64 and expects a queue even without streaming.
    let data = HydrationContext::default().serialized().data;
    let page = format!(
        r#"{head}<div id="main" data-ariadyne-hydrate="true">{html}</div>{body}<script>window.initial_dioxus_hydration_data="{data}";window.initial_dioxus_hydration_debug_types=[];window.initial_dioxus_hydration_debug_locations=[];window.hydrate_queue=[];</script></body>{end}"#
    );
    let temp = output.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, page)?;
    fs::rename(temp, output)?;
    Ok(())
}
