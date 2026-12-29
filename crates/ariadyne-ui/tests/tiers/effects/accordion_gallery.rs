//! Server-rendered selection, disclosure semantics and caller attributes for AccordionGallery.

use crate::common;

use ariadyne_ui::ui::{AccordionGallery, AccordionGalleryItem, AccordionGalleryOrientation};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn items() -> Vec<AccordionGalleryItem> {
    [("a", "First"), ("b", "Second")]
        .into_iter()
        .map(|(id, title)| AccordionGalleryItem {
            id: id.into(),
            src: format!("/{id}.svg"),
            alt: format!("{title} study"),
            title: title.into(),
            description: Some(format!("{title} story")),
            href: Some(format!("/{id}")),
        })
        .collect()
}

#[test]
fn invalid_controlled_index_keeps_one_story_open() {
    let app = || rsx! { AccordionGallery { items: items(), selected_index: 99 } };
    let html = render(app);
    let second_render = render(app);
    assert_eq!(html.matches(r#"aria-expanded="true""#).count(), 1);
    assert_eq!(html.matches(" hidden=true").count(), 1, "{html}");
    assert_eq!(html.matches(r#"data-selected="true""#).count(), 1);
    assert_eq!(html.matches(r#"type="button""#).count(), 2);
    assert_has(
        &html,
        &[
            r#"data-slot="accordion-gallery""#,
            r#"data-motion="off""#,
            r#"data-orientation="horizontal""#,
            r#"data-selected="false""#,
            r#"aria-expanded="false""#,
            r#"alt="First study""#,
            ">01</span>",
            ">02</span>",
        ],
    );
    let panels: Vec<_> = html.split("<section").skip(1).collect();
    assert_eq!(panels.len(), 2);
    assert_has(panels[1], &[r#"aria-expanded="true""#, "Second story"]);
    assert_lacks(panels[1], &[" hidden="]);
    for panel in panels {
        let controls = panel.split_once("aria-controls=\"").unwrap().1;
        let target = controls.split_once('"').unwrap().0;
        assert!(panel.contains(&format!("id=\"{target}\"")));
        assert!(second_render.contains(&format!("aria-controls=\"{target}\"")));
    }
}

#[test]
fn empty_gallery_has_no_fake_selection() {
    let html = render(|| rsx! { AccordionGallery { items: Vec::<AccordionGalleryItem>::new() } });
    assert_has(&html, &["No gallery items."]);
    assert_lacks(&html, &["aria-expanded", "data-selected", "<button"]);
}

#[test]
fn vertical_gallery_merges_attributes_and_labels_links() {
    let html = render(|| {
        rsx! {
            AccordionGallery {
                items: items(),
                orientation: AccordionGalleryOrientation::Vertical,
                id: "studies",
                class: "custom",
                style: "max-width:600px",
                aria_label: "Studies",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="studies""#,
            r#"class="v-accordion-gallery custom""#,
            "max-width:600px",
            r#"aria-label="Studies""#,
            r#"data-orientation="vertical""#,
            r#"href="/a""#,
            "Explore First",
            r#"<span aria-hidden="true"> ↗</span>"#,
        ],
    );
}
