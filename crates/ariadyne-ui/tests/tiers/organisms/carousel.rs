//! Server-rendered markup contract for `Carousel`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn carousel_renders_region_slides_and_controls() {
    let html = render(|| {
        rsx! {
            Carousel {
                id: "my-carousel",
                class: "extra-root",
                aria_label: "Field notes",
                presentation: Some(CarouselPresentation::Shelf),
                CarouselContent {
                    class: "extra-track",
                    CarouselItem { aria_label: "1 of 2: First", "First" }
                    CarouselItem { aria_label: "2 of 2: Second", "Second" }
                }
                CarouselNavigation {
                    class: "extra-nav",
                    CarouselDots {
                        class: "extra-dots",
                        CarouselDot { index: 0, class: "extra-dot" }
                        CarouselDot { index: 1 }
                    }
                    CarouselPrevious { disabled: false, class: "extra-prev" }
                    CarouselNext { disabled: false, class: "extra-next" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="carousel""#,
            r#"data-part="root""#,
            r#"data-carousel="""#,
            r#"data-presentation="shelf""#,
            r#"role="region""#,
            r#"aria-roledescription="carousel""#,
            r#"aria-label="Field notes""#,
            r#"id="my-carousel""#,
            "v-carousel extra-root",
            r#"data-slot="carousel-content""#,
            r#"data-part="viewport""#,
            "v-carousel__track extra-track",
            r#"tabindex="0""#,
            r#"data-slot="carousel-item""#,
            r#"data-carousel-item="""#,
            r#"data-part="item""#,
            r#"aria-roledescription="slide""#,
            r#"aria-label="1 of 2: First""#,
            r#"data-slot="carousel-navigation""#,
            "v-carousel__nav extra-nav",
            r#"data-slot="carousel-dots""#,
            r#"data-flow="off""#,
            "v-carousel__dots extra-dots",
            r#"aria-label="Tiles""#,
            r#"data-slot="carousel-dot""#,
            r#"data-part="indicator""#,
            r#"data-stable-hit="""#,
            r#"data-morph="none""#,
            r#"aria-label="Tile 1""#,
            r#"aria-current="true""#,
            "v-carousel__dot extra-dot",
            "v-carousel__dot-mark",
            r#"data-slot="carousel-previous""#,
            r#"aria-label="Previous slide""#,
            "extra-prev",
            r#"data-slot="carousel-next""#,
            r#"aria-label="Next slide""#,
            "extra-next",
            "disabled",
        ],
    );
    assert_lacks(&html, &[r#"data-motion="off""#]);
}

#[test]
fn carousel_scrollbar_wraps_scroll_area_and_items() {
    let html = render(|| {
        rsx! {
            Carousel {
                dir: "rtl",
                presentation: Some(CarouselPresentation::Index),
                CarouselContent {
                    scrollbar: true,
                    aria_label: "Custom slides",
                    role: "listbox",
                    class: "custom-vp",
                    CarouselItem { "One" }
                    CarouselItem { "Two" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-presentation="index""#,
            r#"data-slot="scroll-area""#,
            r#"data-scrollbar-variant="organic""#,
            r#"dir="rtl""#,
            "v-scroll -plain v-carousel-scroll",
            "--h:none",
            "v-scroll__viewport v-carousel__viewport custom-vp",
            r#"data-slot="carousel-content""#,
            r#"role="listbox""#,
            r#"aria-label="Custom slides""#,
            r#"data-carousel-items="""#,
            r#"class="v-carousel__items""#,
        ],
    );
}

#[test]
fn carousel_and_scroll_area_inherit_direction_from_the_provider() {
    let html = render(|| {
        rsx! {
            DirectionProvider { dir: Direction::Rtl,
                Carousel {
                    CarouselContent { scrollbar: true, CarouselItem { "One" } }
                }
            }
        }
    });

    for slot in [r#"data-slot="carousel""#, r#"data-slot="scroll-area""#] {
        assert!(
            html.split('>')
                .any(|tag| tag.contains(slot) && tag.contains(r#"dir="rtl""#)),
            "missing RTL direction on {slot} in {html}"
        );
    }
}

#[test]
fn carousel_scrollbar_defaults_role_and_label() {
    let html = render(|| {
        rsx! {
            Carousel {
                CarouselContent {
                    scrollbar: true,
                    CarouselItem { "One" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"role="group""#,
            r#"aria-label="Slides""#,
            r#"data-carousel-items="""#,
        ],
    );
}

#[test]
fn carousel_item_as_child_omits_data_slot() {
    let html = render(|| {
        rsx! {
            Carousel {
                CarouselContent {
                    CarouselItem {
                        r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                        "Article slide"
                    }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            "<article",
            r#"data-carousel-item="""#,
            r#"data-part="item""#,
            r#"role="group""#,
            r#"aria-roledescription="slide""#,
            "Article slide",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="carousel-item""#]);
}

#[test]
fn carousel_deck_and_story_presentation_and_use_carousel() {
    #[component]
    fn Probe() -> Element {
        let state = use_carousel();
        let pres = (state.presentation)()
            .map(CarouselPresentation::as_str)
            .unwrap_or("none");
        let cur = (state.current)();
        let cnt = (state.count)();
        rsx! { span { id: "probe", "{pres}:{cur}/{cnt}" } }
    }

    let html = render(|| {
        rsx! {
            Carousel {
                presentation: Some(CarouselPresentation::Story),
                Probe {}
                CarouselDeck {
                    id: "deck",
                    class: "extra-deck",
                    Card { "Top" }
                    Card { "Back" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-presentation="story""#,
            "story:0/0",
            r#"data-slot="carousel-deck""#,
            r#"id="deck""#,
            "v-deck extra-deck",
        ],
    );
}
