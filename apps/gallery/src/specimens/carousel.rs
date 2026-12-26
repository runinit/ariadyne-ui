use ariadyne_ui::ui::*;
use dioxus::prelude::*;

struct Slide {
    title: &'static str,
    note: &'static str,
    tone: &'static str,
}

const SLIDES: &[Slide] = &[
    Slide {
        title: "Make space",
        note: "A little breathing room changes the shape of a day.",
        tone: "pink",
    },
    Slide {
        title: "Follow a thread",
        note: "One useful connection is worth keeping close.",
        tone: "blue",
    },
    Slide {
        title: "Keep the useful bits",
        note: "Keep what makes a difference and return to it.",
        tone: "yellow",
    },
    Slide {
        title: "Try something small",
        note: "A first version is a place to start, not finish.",
        tone: "olive",
    },
];

#[component]
pub fn Specimen() -> Element {
    let mut presentation = use_signal(|| CarouselPresentation::Shelf);
    let mut index = use_signal(|| 0usize);

    let slide_style = move || match presentation() {
        CarouselPresentation::Story => {
            "width:min(calc(var(--carousel-viewport-width, 320px) - 16px), 480px)"
        }
        _ => "width:236px",
    };

    rsx! {
        div { style: "display:grid;gap:16px;width:100%;max-width:720px;min-width:0",
            div { style: "display:flex;flex-wrap:wrap;gap:8px;align-items:center",
                Button {
                    id: "pres-shelf",
                    size: ButtonSize::Sm,
                    variant: if presentation() == CarouselPresentation::Shelf {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(CarouselPresentation::Shelf),
                    "Shelf"
                }
                Button {
                    id: "pres-story",
                    size: ButtonSize::Sm,
                    variant: if presentation() == CarouselPresentation::Story {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(CarouselPresentation::Story),
                    "Story"
                }
                Button {
                    id: "pres-index",
                    size: ButtonSize::Sm,
                    variant: if presentation() == CarouselPresentation::Index {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(CarouselPresentation::Index),
                    "Index"
                }
                span {
                    id: "carousel-status",
                    style: "margin-inline-start:auto;font-size:var(--fs-meta);color:var(--v-text-2);font-variant-numeric:tabular-nums",
                    {format!("Slide {} of {}", index() + 1, SLIDES.len())}
                }
            }

            section { style: "display:grid;gap:6px;min-width:0",
                p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    "With organic scrollbar"
                }
                Carousel {
                    id: "carousel-scroll",
                    aria_label: "Field notes",
                    presentation: Some(presentation()),
                    on_index_change: move |next| index.set(next),
                    CarouselContent {
                        scrollbar: true,
                        aria_label: "Field note slides",
                        for (i, slide) in SLIDES.iter().enumerate() {
                            CarouselItem {
                                key: "{slide.title}",
                                aria_label: format!("{} of {}: {}", i + 1, SLIDES.len(), slide.title),
                                style: slide_style(),
                                Card {
                                    style: format!(
                                        "height:100%;padding:14px 16px;display:grid;gap:6px;align-content:start;border-top:3px solid var(--v-{})",
                                        slide.tone
                                    ),
                                    span { style: "font-size:var(--fs-caps);color:var(--v-text-2)",
                                        "0{i + 1}"
                                    }
                                    h3 { style: "margin:0;font-size:var(--fs-body);font-weight:var(--fw-medium);color:var(--v-text)",
                                        "{slide.title}"
                                    }
                                    p { style: "margin:0;font-size:var(--fs-small);line-height:1.45;color:var(--v-text-2)",
                                        "{slide.note}"
                                    }
                                }
                            }
                        }
                    }
                    CarouselNavigation {
                        CarouselDots {}
                        CarouselPrevious {}
                        CarouselNext {}
                    }
                }
            }

            section { style: "display:grid;gap:6px;min-width:0",
                p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    "Standard native track"
                }
                Carousel {
                    id: "carousel-basic",
                    aria_label: "Quick picks",
                    CarouselContent {
                        for (i, slide) in SLIDES.iter().enumerate() {
                            CarouselItem {
                                key: "{slide.title}",
                                aria_label: format!("{} of {}: {}", i + 1, SLIDES.len(), slide.title),
                                style: "width:210px",
                                Card {
                                    style: "padding:12px 14px;display:grid;gap:4px",
                                    h3 { style: "margin:0;font-size:var(--fs-control);font-weight:var(--fw-medium);color:var(--v-text)",
                                        "{slide.title}"
                                    }
                                    p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                                        "Card {i + 1}"
                                    }
                                }
                            }
                        }
                    }
                    CarouselNavigation {
                        CarouselDots {}
                        CarouselPrevious {}
                        CarouselNext {}
                    }
                }
            }
        }
    }
}
