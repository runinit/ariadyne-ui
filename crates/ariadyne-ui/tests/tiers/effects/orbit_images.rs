//! Server-rendered markup contract for OrbitImages.

use crate::common;

use ariadyne_ui::ui::{OrbitImage, OrbitImages};
use dioxus::prelude::*;

#[test]
fn renders_a_still_orbit_around_center_content_and_caps_images() {
    let html = common::render(|| {
        let images = (0..13)
            .map(|i| OrbitImage {
                src: format!("/study-{i}.svg"),
                alt: format!("Study {i}"),
            })
            .collect::<Vec<_>>();
        rsx! {
            OrbitImages { images,
                strong { "Center content" }
            }
        }
    });
    assert!(html.contains(r#"data-slot="orbit-images""#), "{html}");
    assert!(html.contains(r#"data-running="false""#), "{html}");
    assert!(html.contains(r#"class="v-orbit-images__center""#), "{html}");
    assert!(html.contains("<strong>Center content</strong>"), "{html}");
    assert_eq!(html.matches("<img").count(), 12);
    assert_eq!(html.matches(r#"data-orbit-item="""#).count(), 12);
    assert_eq!(html.matches("v-orbit-images__image").count(), 12);
    assert!(html.contains(r#"src="/study-11.svg""#), "{html}");
    assert!(html.contains(r#"alt="Study 11""#), "{html}");
    assert!(!html.contains("/study-12.svg"), "{html}");
}

#[test]
fn merges_caller_attributes_on_the_host() {
    let html = common::render(|| {
        rsx! {
            OrbitImages {
                images: Vec::<OrbitImage>::new(),
                id: "studies",
                class: "extra",
                style: "height: 300px;",
                aria_label: "Studies",
                paused: true,
                reverse: true,
                duration: 12.0,
            }
        }
    });
    assert!(html.contains(r#"id="studies""#), "{html}");
    assert!(html.contains("v-orbit-images extra"), "{html}");
    assert!(html.contains("height: 300px;"), "{html}");
    assert!(html.contains(r#"aria-label="Studies""#), "{html}");
    assert!(html.contains(r#"data-running="false""#), "{html}");
    assert!(!html.contains("<img"), "{html}");
}
