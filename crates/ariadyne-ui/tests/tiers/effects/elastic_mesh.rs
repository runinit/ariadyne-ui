//! SSR markup tests for `ElasticMesh`.

use ariadyne_ui::ui::{ElasticMesh, ReferenceFieldTone};
use dioxus::prelude::*;

fn render(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(
        |props: WrapperProps| props.child,
        WrapperProps { child: element },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[derive(Props, Clone, PartialEq)]
struct WrapperProps {
    child: Element,
}

#[test]
fn elastic_mesh_default_markup() {
    let html = render(rsx! { ElasticMesh {} });
    assert!(html.contains("v-elastic-mesh"));
    assert!(html.contains("data-slot=\"elastic-mesh\""));
    assert!(html.contains("data-tone=\"pink\""));
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("<canvas"));
}

#[test]
fn elastic_mesh_paused_tone_and_height_clamping() {
    let html = render(rsx! {
        ElasticMesh {
            paused: true,
            tone: ReferenceFieldTone::Blue,
            height: 50.0,
            id: "mesh-field",
            class: "custom-mesh",
        }
    });
    assert!(html.contains("data-running=\"false\""));
    assert!(html.contains("data-tone=\"blue\""));
    assert!(html.contains("120px"));
    assert!(html.contains("id=\"mesh-field\""));
    assert!(html.contains("custom-mesh"));
}

#[test]
fn elastic_mesh_clamps_max_height() {
    let html = render(rsx! {
        ElasticMesh { height: 2400.0 }
    });
    assert!(html.contains("1000px"));
}
