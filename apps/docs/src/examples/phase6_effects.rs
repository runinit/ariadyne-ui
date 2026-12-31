//! Live effect and gallery guides and copyable Dioxus examples.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, ScrollExpand, ScrollOrganism, ShapeArtwork,
    ShapeArtworkTone, SignatureShape,
};
use dioxus::prelude::*;
pub(super) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    Some(match name {
        "accordion-gallery" => &ComponentGuide {
            name: "accordion-gallery",
            description: "A selected image panel opens to reveal its label, story and action.",
            variants: &["horizontal", "vertical"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use stable panel ids and concise titles. Choose a vertical layout when horizontal room is limited.",
            ],
            accessibility: &[
                "Use descriptive headings and alt text. Keep panel buttons accessible by touch and keyboard.",
            ],
            related: &["carousel", "accordion"],
            rust_exports: &[
                "AccordionGallery",
                "AccordionGalleryItem",
                "AccordionGalleryOrientation",
            ],
            artwork_shape: "daisy-12",
        },
        "click-spark" => &ComponentGuide {
            name: "click-spark",
            description: "A short burst of marks follows a click or keyboard activation.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Sparks",
                options: &["10.0", "24.0"],
            }],
            usage: &[
                "Wrap a single action and adjust count to change the burst. Handle activation on the button itself.",
            ],
            accessibility: &[
                "Keep the focus ring and give keyboard users confirmation even when motion is off.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["ClickSpark", "ReferenceFieldTone"],
            artwork_shape: "clover-soft",
        },
        "contours-background" => &ComponentGuide {
            name: "contours-background",
            description: "Nested organic contour lines with generous space between islands.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["ContoursBackground"],
            artwork_shape: "cloud-3",
        },
        "dither-dissolve" => &ComponentGuide {
            name: "dither-dissolve",
            description: "A pattern of ordered dots reveals the next scene.",
            variants: &["pink", "olive", "blue", "yellow"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass two equally sized scenes as first and second. Change active to reveal the other scene and use duration to set the transition time in milliseconds.",
            ],
            accessibility: &[
                "Keep the toggle outside the changing layers. The outgoing scene becomes inert and reduced motion settles on the selected scene.",
            ],
            related: &["presence", "pixel-swap"],
            rust_exports: &["DitherDissolve", "ReferenceFieldTone"],
            artwork_shape: "pebble-soft",
        },
        "dots-background" => &ComponentGuide {
            name: "dots-background",
            description: "An evenly spaced field of fine points for quiet, familiar structure.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["DotsBackground"],
            artwork_shape: "crescent",
        },
        "elastic-mesh" => &ComponentGuide {
            name: "elastic-mesh",
            description: "A triangulated printed sheet stretches toward the pointer and springs home.",
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["pink", "blue", "olive", "yellow"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Pace",
                    options: &["1.0", "0.5", "1.5"],
                },
            ],
            usage: &[
                "Move across the sheet and leave the panel to let the mesh settle. Use the built-in texture or pass a local image in src.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["ElasticMesh", "ReferenceFieldTone"],
            artwork_shape: "flower-5",
        },
        "folds-background" => &ComponentGuide {
            name: "folds-background",
            description: "Quiet faceted planes inspired by folded paper, without busy linework.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["FoldsBackground"],
            artwork_shape: "daisy-12",
        },
        "ghost-cursor" => &ComponentGuide {
            name: "ghost-cursor",
            description: "A translucent ink impression follows a local pointer with soft inertia.",
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["pink", "blue", "olive", "yellow"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Pace",
                    options: &["1.0", "0.5", "1.5"],
                },
            ],
            usage: &[
                "Move over the panel to leave a fading impression. Choose a contrasting tone and keep the native cursor visible.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["GhostCursor", "ReferenceFieldTone"],
            artwork_shape: "clover-soft",
        },
        "grain-dissolve" => &ComponentGuide {
            name: "grain-dissolve",
            description: "A layer of grain softens the transition between two scenes.",
            variants: &["pink", "olive", "blue", "yellow"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass two equally sized scenes as first and second. Change active to reveal the other scene and use duration to set the transition time in milliseconds.",
            ],
            accessibility: &[
                "Keep the toggle outside the changing layers. The outgoing scene becomes inert and reduced motion settles on the selected scene.",
            ],
            related: &["presence", "pixel-swap"],
            rust_exports: &["GrainDissolve", "ReferenceFieldTone"],
            artwork_shape: "cloud-3",
        },
        "grid-background" => &ComponentGuide {
            name: "grid-background",
            description: "Hairline rules that give canvases and working surfaces a gentle rhythm.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["GridBackground"],
            artwork_shape: "pebble-soft",
        },
        "guided-pointer" => &ComponentGuide {
            name: "guided-pointer",
            description: "An illustrated pointer moves between story waypoints, with a small arrival or hold cue.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Glyph",
                options: &["arrow", "hand"],
            }],
            usage: &[
                "Place the pointer inside a positioned container. Use unique ids and coordinates from zero to one, then update active_id to advance.",
            ],
            accessibility: &[
                "The illustrated pointer cannot receive input. Provide real controls and announce each step in text.",
            ],
            related: &["writing-caret", "presence"],
            rust_exports: &["GuidedPointer", "GuidedPointerPoint", "GuidedPointerGlyph"],
            artwork_shape: "crescent",
        },
        "image-masking" => &ComponentGuide {
            name: "image-masking",
            description: "Images are framed by original Cojeev silhouettes using CSS masks or SVG clip paths.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Shape",
                    options: &["daisy12", "clover-soft", "pebble-soft"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Method",
                    options: &["mask", "clip"],
                },
            ],
            usage: &[
                "Choose a signature silhouette and compare the CSS mask with an SVG clip path. Keep the focal point near the center.",
            ],
            accessibility: &[
                "Describe the visible image in alt text. Put any essential caption outside the cropped area.",
            ],
            related: &["shape", "presence"],
            rust_exports: &["ImageMasking", "SignatureShape", "ImageMaskingMethod"],
            artwork_shape: "flower-5",
        },
        "image-trail" => &ComponentGuide {
            name: "image-trail",
            description: "Distance-triggered image impressions follow the pointer and fade away.",
            variants: &["pink", "olive", "blue", "yellow"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass local URLs in images. Move across the panel to leave a trail of prints spaced by pointer travel.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["ImageTrail", "ReferenceFieldTone"],
            artwork_shape: "daisy-12",
        },
        "infinite-spiral" => &ComponentGuide {
            name: "infinite-spiral",
            description: "Helical image cards recycle through depth with explicit previous, next and pause controls.",
            variants: &["up", "down"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give every card a stable id and an image. Set direction to change how cards move through depth.",
            ],
            accessibility: &[
                "Keep the previous, next and pause controls available. Provide alt text for each image.",
            ],
            related: &["carousel", "accordion"],
            rust_exports: &[
                "InfiniteSpiral",
                "InfiniteSpiralItem",
                "InfiniteSpiralDirection",
            ],
            artwork_shape: "clover-soft",
        },
        "magic-rings" => &ComponentGuide {
            name: "magic-rings",
            description: "Open concentric rings expand in Cojeev colors and respond to pointer position.",
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Pace",
                options: &["1.0", "0.5", "1.5"],
            }],
            usage: &[
                "Move across the panel to shift the rings. Use a low speed for a closing accent and keep the pause control nearby.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["MagicRings", "ReferenceFieldTone"],
            artwork_shape: "cloud-3",
        },
        "marquee" => &ComponentGuide {
            name: "marquee",
            description: "A measured moving list with optional perspective and a rhythm that follows scrolling.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "tone",
                    label: "Approach",
                    options: &["default", "depth", "scroll", "outline"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Direction",
                    options: &["left", "right"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Speed",
                    options: &["slow", "normal", "fast"],
                },
            ],
            usage: &[
                "Pass a vector of noninteractive elements as items. Try perspective, scroll-responsive motion or outlined titles with any direction and speed.",
            ],
            accessibility: &[
                "Give the list a label and retain the pause control. Decorative copies stay out of the accessibility tree.",
            ],
            related: &["text-ribbon", "scroll-area", "text-reveal"],
            rust_exports: &[
                "Marquee",
                "MarqueeDirection",
                "MarqueePresentation",
                "MarqueeSpeed",
            ],
            artwork_shape: "pebble-soft",
        },
        "meta-balls" => &ComponentGuide {
            name: "meta-balls",
            description: "Moving scalar-field bodies merge and separate through liquid contours.",
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["pink", "blue", "olive", "yellow"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Pace",
                    options: &["1.0", "0.5", "1.5"],
                },
            ],
            usage: &[
                "Choose a tone for the merging contours. Pause at any point to compare the silhouettes at different panel heights.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["MetaBalls", "ReferenceFieldTone"],
            artwork_shape: "crescent",
        },
        "orbit-images" => &ComponentGuide {
            name: "orbit-images",
            description: "An orbit of supplied images frames stationary content.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Place a short title in the center and supply OrbitImage values for the moving ring. Set reverse to change direction.",
            ],
            accessibility: &[
                "Keep the center readable when motion stops. Use empty alt text for purely decorative images and provide a pause control.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["OrbitImages", "OrbitImage"],
            artwork_shape: "flower-5",
        },
        "pebbles-background" => &ComponentGuide {
            name: "pebbles-background",
            description: "Sparse, softly irregular pebble outlines distributed across the surface.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["PebblesBackground"],
            artwork_shape: "daisy-12",
        },
        "pixel-swap" => &ComponentGuide {
            name: "pixel-swap",
            description: "A staggered tile mask exchanges two compositions without duplicating their interactive content.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass two equally sized scenes as first and second. Change active to reveal the other scene and use duration to set the transition time in milliseconds.",
            ],
            accessibility: &[
                "Keep the toggle outside the changing layers. The outgoing scene becomes inert and reduced motion settles on the selected scene.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["PixelSwap"],
            artwork_shape: "clover-soft",
        },
        "ripple-distortion" => &ComponentGuide {
            name: "ripple-distortion",
            description: "Pointer impulses send expanding waves through a textured print.",
            variants: &["pink", "olive", "blue", "yellow"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Move over the first image in the list to send waves across it. Keep readable content outside the distorted print.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["RippleDistortion", "ReferenceFieldTone"],
            artwork_shape: "cloud-3",
        },
        "scroll-expand" => &ComponentGuide {
            name: "scroll-expand",
            description: "A framed composition opens as native scroll or controlled progress advances.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Initial scale",
                options: &["0.65", "0.4", "0.85"],
            }],
            usage: &[
                "Omit progress to follow document scrolling or supply a fraction from zero to one. Set start_scale to control the initial size.",
            ],
            accessibility: &[
                "Keep all content legible at the smallest scale and provide a keyboard control for the expanded view.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["ScrollExpand"],
            artwork_shape: "pebble-soft",
        },
        "scroll-organism" => &ComponentGuide {
            name: "scroll-organism",
            description: "A softly stretching companion driven by native document scrolling.",
            variants: &[],
            sizes: &["88.0", "120.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Shape",
                options: &["daisy12", "clover-soft", "pebble-soft"],
            }],
            usage: &[
                "Place the organism at the edge of a scrolling story. Adjust travel to leave room for the shape to stretch.",
            ],
            accessibility: &[
                "The shape ignores pointer input and is hidden from screen readers. Keep progress information in the document text.",
            ],
            related: &["shape", "shape-scene", "presence"],
            rust_exports: &["ScrollOrganism", "SignatureShape"],
            artwork_shape: "crescent",
        },
        "sculpture-orbit" => &ComponentGuide {
            name: "sculpture-orbit",
            description: "A shared sculpture viewer with pointer rotation, touch-friendly navigation and complete keyboard controls.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Shape",
                options: &["daisy12", "clover-soft", "pebble-soft"],
            }],
            usage: &[
                "Pass a render callback that reads turn, pitch and zoom from SculptureOrbitState. Pause any automatic spin while interacting is true.",
            ],
            accessibility: &[
                "Label the focusable viewport. Keep the arrow keys, zoom controls and reset button available alongside dragging.",
            ],
            related: &[
                "glyph-sculpture",
                "dither-sculpture",
                "ink-sculpture",
                "slider",
            ],
            rust_exports: &[
                "SculptureOrbit",
                "SculptureOrbitState",
                "ShapeArtwork",
                "SignatureShape",
            ],
            artwork_shape: "flower-5",
        },
        "shape-artwork" => &ComponentGuide {
            name: "shape-artwork",
            description: "An original SVG silhouette with a cast shadow and a rotated rear outline. The same vector layers power its live preview and standalone SVG export.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Shape",
                    options: &["daisy12", "clover-soft", "pebble-soft"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Fill",
                    options: &["yes", "no"],
                },
            ],
            usage: &[
                "Choose a signature shape and switch filled off to draw its outline. Rotate the artwork independently of its shadow.",
            ],
            accessibility: &[
                "The SVG is decorative by default. Supply a label when it conveys meaning.",
            ],
            related: &["shape", "code-block", "slider", "toggle-group"],
            rust_exports: &["ShapeArtwork", "SignatureShape"],
            artwork_shape: "daisy-12",
        },
        "sprouts-background" => &ComponentGuide {
            name: "sprouts-background",
            description: "Small paired leaves and seed-like marks with plenty of open space.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["SproutsBackground"],
            artwork_shape: "clover-soft",
        },
        "strands" => &ComponentGuide {
            name: "strands",
            description: "A bundle of colored ribbons moves through a bounded sine field.",
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Pace",
                options: &["1.0", "0.5", "1.5"],
            }],
            usage: &[
                "Use one ribbon field as a section accent. Slow the pace for a quieter background and reserve its height before mounting.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["Strands", "ReferenceFieldTone"],
            artwork_shape: "cloud-3",
        },
        "sunwash-background" => &ComponentGuide {
            name: "sunwash-background",
            description: "Broad, soft pools of color that leave the content in focus.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["SunwashBackground"],
            artwork_shape: "pebble-soft",
        },
        "swarm-cursor" => &ComponentGuide {
            name: "swarm-cursor",
            description: "A local flock of colored seeds follows the pointer and scatters on activation.",
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Pace",
                options: &["1.0", "0.5", "1.5"],
            }],
            usage: &[
                "Move within the panel to gather the seeds, then press to scatter them. Keep this effect local to a playground.",
            ],
            accessibility: &[
                "Keep essential information outside the canvas. Preserve native scrolling and offer a pause button alongside reduced motion.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["SwarmCursor", "ReferenceFieldTone"],
            artwork_shape: "crescent",
        },
        "target-cursor" => &ComponentGuide {
            name: "target-cursor",
            description: "Local corner brackets follow real controls on hover and keyboard focus.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Instant tracking",
                options: &["no", "yes"],
            }],
            usage: &[
                "Wrap a local group of buttons or links. Set paused to move the brackets immediately between targets.",
            ],
            accessibility: &[
                "Keep native focus indicators visible. Tab between controls and activate a choice with Enter or Space.",
            ],
            related: &["shape-artwork", "presence", "adjuster"],
            rust_exports: &["TargetCursor"],
            artwork_shape: "flower-5",
        },
        "wave-wipe" => &ComponentGuide {
            name: "wave-wipe",
            description: "An organic wave rises across one scene to reveal the next scene.",
            variants: &["pink", "olive", "blue", "yellow"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass two equally sized scenes as first and second. Change active to reveal the other scene and use duration to set the transition time in milliseconds.",
            ],
            accessibility: &[
                "Keep the toggle outside the changing layers. The outgoing scene becomes inert and reduced motion settles on the selected scene.",
            ],
            related: &["presence", "pixel-swap"],
            rust_exports: &["WaveWipe", "ReferenceFieldTone"],
            artwork_shape: "daisy-12",
        },
        "weave-background" => &ComponentGuide {
            name: "weave-background",
            description: "Interlaced thread-like strokes with visible over-and-under crossings.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give the parent a height and isolate its stacking context. Tune spacing in pixels and opacity from zero to one.",
            ],
            accessibility: &[
                "The pattern ignores pointer input and stays hidden from screen readers. Check text contrast in both themes.",
            ],
            related: &["pattern-background", "preview"],
            rust_exports: &["WeaveBackground"],
            artwork_shape: "clover-soft",
        },

        _ => return None,
    })
}

fn reference_field_tone(value: &str) -> &'static str {
    reference_field_tone_for(value, "Pink")
}

fn reference_field_tone_for(value: &str, default: &'static str) -> &'static str {
    match value {
        "pink" => "Pink",
        "blue" => "Blue",
        "olive" => "Olive",
        "yellow" => "Yellow",
        _ => default,
    }
}

fn sparks(value: &str) -> f64 {
    match value {
        "24.0" => 24.0,
        _ => 10.0,
    }
}

fn height(value: &str) -> f64 {
    match value {
        "320.0" => 320.0,
        _ => 240.0,
    }
}

fn pace(value: &str) -> f64 {
    match value {
        "0.5" => 0.5,
        "1.5" => 1.5,
        _ => 1.0,
    }
}

fn accordion_gallery_orientation(value: &str) -> &'static str {
    match value {
        "vertical" => "Vertical",
        _ => "Horizontal",
    }
}

fn infinite_spiral_direction(value: &str) -> &'static str {
    match value {
        "down" => "Down",
        _ => "Up",
    }
}

fn signature_shape(value: &str) -> &'static str {
    match value {
        "clover-soft" => "CloverSoft",
        "pebble-soft" => "PebbleSoft",
        _ => "Daisy12",
    }
}

fn image_masking_method(value: &str) -> &'static str {
    match value {
        "clip" => "Clip",
        _ => "Mask",
    }
}

fn guided_pointer_glyph(value: &str) -> &'static str {
    match value {
        "hand" => "Hand",
        _ => "Arrow",
    }
}

fn marquee_direction(value: &str) -> &'static str {
    match value {
        "right" => "Right",
        _ => "Left",
    }
}

fn marquee_speed(value: &str) -> &'static str {
    match value {
        "normal" => "Normal",
        "fast" => "Fast",
        _ => "Slow",
    }
}

fn initial_scale(value: &str) -> f64 {
    match value {
        "0.4" => 0.4,
        "0.85" => 0.85,
        _ => 0.65,
    }
}

fn size(value: &str) -> f64 {
    match value {
        "120.0" => 120.0,
        _ => 88.0,
    }
}

fn fill(value: &str) -> bool {
    value != "no"
}

fn instant_tracking(value: &str) -> bool {
    value == "yes"
}

pub(super) fn code(name: &str, config: &PreviewConfig) -> String {
    let example = match name {
        "contours-background"
        | "dots-background"
        | "folds-background"
        | "grid-background"
        | "pebbles-background"
        | "sprouts-background"
        | "sunwash-background"
        | "weave-background" => {
            let (component, title, description) = match name {
                "contours-background" => (
                    "ContoursBackground",
                    "Contours",
                    "Quiet contour lines make space for ideas to take shape.",
                ),
                "dots-background" => (
                    "DotsBackground",
                    "Dots",
                    "A light rhythm of dots leaves your notes in focus.",
                ),
                "folds-background" => (
                    "FoldsBackground",
                    "Folds",
                    "Subtle paper folds add depth without getting in the way.",
                ),
                "grid-background" => (
                    "GridBackground",
                    "Grid",
                    "Fine rules give everyday work a little structure.",
                ),
                "pebbles-background" => (
                    "PebblesBackground",
                    "Pebbles",
                    "Scattered organic outlines keep the surface gently irregular.",
                ),
                "sprouts-background" => (
                    "SproutsBackground",
                    "Sprouts",
                    "Small botanical marks give new thoughts room to grow.",
                ),
                "sunwash-background" => (
                    "SunwashBackground",
                    "Sunwash",
                    "A broad wash of light sits quietly behind your work.",
                ),
                "weave-background" => (
                    "WeaveBackground",
                    "Weave",
                    "Softly woven lines bring a little texture to the page.",
                ),
                _ => return String::new(),
            };
            return format!(
                r##"use std::sync::atomic::{{AtomicUsize, Ordering}};

use ariadyne_ui::ui::{{
    BodySecondary, Button, ButtonSize, {component}, Icon, IconSize, Label, Meta, Slider,
    SliderOutput, SliderRange, SliderRow, SliderWrapper, Title, icons,
}};
use dioxus::prelude::*;

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

#[component]
fn SubtleBackgroundDemo() -> Element {{
    let mut spacing = use_signal(|| 24.0_f64);
    let mut strength = use_signal(|| 16.0_f64);
    let mut notes = use_signal(|| 0_usize);
    let id = use_hook(|| format!("sb-{{}}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let spacing_id = format!("{{id}}-spacing");
    let strength_id = format!("{{id}}-strength");
    let noun = if notes() == 1 {{ "note" }} else {{ "notes" }};

    rsx! {{
        div {{ style: "display: grid; gap: 24px; width: 100%; min-width: 0;",
            section {{
                aria_label: "{title} background sample",
                style: "position: relative; isolation: isolate; overflow: hidden; min-height: 280px; display: grid; align-content: center; padding: clamp(20px, 5vw, 36px); border: 1px solid var(--v-border); border-radius: var(--r-card-sm); background: var(--v-paper);",
                {component} {{ spacing: spacing(), opacity: strength() / 100.0 }}
                div {{ style: "position: relative; z-index: 1; display: grid; justify-items: start; gap: 12px; max-width: 360px; min-width: 0;",
                    Title {{ style: "margin: 0;", "Room for your next thought." }}
                    BodySecondary {{ style: "margin: 0; color: var(--v-text-2);", "{description}" }}
                    Button {{
                        size: ButtonSize::Sm,
                        onclick: move |_| notes.set(notes() + 1),
                        Icon {{ icon: icons::PLUS, size: IconSize::Sm, "aria-hidden": "true" }}
                        "Add a note"
                    }}
                    Meta {{
                        role: "status",
                        aria_live: "polite",
                        style: "display: block; min-height: 20px; color: var(--v-text-2);",
                        "{{notes()}} {{noun}} added."
                    }}
                }}
            }}
            div {{ style: "display: flex; flex-wrap: wrap; gap: 24px;",
                SliderWrapper {{ style: "flex: 1 1 200px; max-width: 360px; min-width: 0;",
                    SliderRow {{
                        Label {{ id: "{{spacing_id}}", "Pattern spacing" }}
                        SliderOutput {{ "{{spacing() as i64}} px" }}
                    }}
                    Slider {{
                        aria_labelledby: "{{spacing_id}}",
                        value: vec![spacing()],
                        range: SliderRange::new(8.0, 80.0).with_step(4.0),
                        on_value_change: move |v: Vec<f64>| {{
                            if let Some(&x) = v.first() {{ spacing.set(x); }}
                        }},
                    }}
                }}
                SliderWrapper {{ style: "flex: 1 1 200px; max-width: 360px; min-width: 0;",
                    SliderRow {{
                        Label {{ id: "{{strength_id}}", "Pattern strength" }}
                        SliderOutput {{ "{{strength() as i64}}%" }}
                    }}
                    Slider {{
                        aria_labelledby: "{{strength_id}}",
                        value: vec![strength()],
                        range: SliderRange::new(0.0, 40.0).with_step(1.0),
                        on_value_change: move |v: Vec<f64>| {{
                            if let Some(&x) = v.first() {{ strength.set(x); }}
                        }},
                    }}
                }}
            }}
        }}
    }}
}}"##
            );
        }
        "click-spark" => {
            format!(
                r##"let mut count = use_signal(|| 0_u32);
    rsx! {{
        div {{ class: "embed-spark-stage",
            ClickSpark {{ height: 260.0, count: {appearance}, tone: ReferenceFieldTone::{tone},
                div {{ style: "display:grid;place-items:center;min-height:260px;gap:var(--s-2)",
                    Button {{ onclick: move |_| count += 1, "Make a small mark" }}
                }}
            }}
        }}
        span {{ class: "embed-status", role: "status",
            if count() == 0 {{ "Click, tap, or focus the button and press Enter." }} else if count() == 1 {{ "1 mark made in this demo." }} else {{ "{{count}} marks made in this demo." }}
        }}
    }}"##,
                appearance = sparks(&config.appearance),
                tone = reference_field_tone(&config.tone),
            )
        }
        "elastic-mesh" | "ghost-cursor" | "magic-rings" | "meta-balls" | "strands"
        | "swarm-cursor" => {
            let component = match name {
                "elastic-mesh" => "ElasticMesh",
                "ghost-cursor" => "GhostCursor",
                "magic-rings" => "MagicRings",
                "meta-balls" => "MetaBalls",
                "strands" => "Strands",
                "swarm-cursor" => "SwarmCursor",
                _ => return String::new(),
            };
            format!(
                r##"let mut paused = use_signal(|| false);
rsx! {{
    {component} {{ height: {size:?}, speed: {appearance:?}, tone: ReferenceFieldTone::{tone}, paused: paused(), }}
    Button {{ onclick: move |_| paused.toggle(), if paused() {{ "Resume" }} else {{ "Pause" }} }}
}}"##,
                tone = reference_field_tone(&config.tone),
                size = height(&config.size),
                appearance = pace(&config.appearance)
            )
        }
        "image-trail" | "ripple-distortion" => {
            let (component, instruction) = match name {
                "image-trail" => (
                    "ImageTrail",
                    "Move across the field to leave a trail of shape studies. Tap to place one impression.",
                ),
                "ripple-distortion" => (
                    "RippleDistortion",
                    "Move or tap the print to send a ripple through it. The image itself bends as the wave travels.",
                ),
                _ => return String::new(),
            };
            let tone = reference_field_tone_for(&config.variant, "Pink");
            return format!(
                r##"use ariadyne_ui::ui::{{Button, {component}, ReferenceFieldTone, SignatureShape}};
use dioxus::prelude::*;

fn encode_uri_component(input: &str) -> String {{
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {{
        let unreserved = b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')');
        if unreserved {{
            out.push(b as char);
        }} else {{
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }}
    }}
    out
}}

fn studio_images() -> Vec<String> {{
    const FILLS: [&str; 4] = ["#F5B8DB", "#9AAB63", "#B6CAEB", "#F5D867"];
    SignatureShape::ALL.iter().take(6).enumerate().map(|(i, shape)| {{
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 150"><rect width="120" height="150" fill="{{}}"/><path transform="translate(10 25)" d="{{}}" fill="#FBF4E6" stroke="#111" stroke-width=".7"/></svg>"#,
            FILLS[i % 4],
            shape.path(),
        );
        format!("data:image/svg+xml,{{}}", encode_uri_component(&svg))
    }}).collect()
}}

#[component]
fn ImageFieldDemo() -> Element {{
    let mut paused = use_signal(|| false);
    let images = studio_images();
    rsx! {{
        div {{ style: "width: 100%; min-width: 0; display: grid; gap: 20px;",
            {component} {{ height: 320.0, tone: ReferenceFieldTone::{tone}, paused: paused(), images }}
            div {{ style: "display: flex; gap: 16px; flex-wrap: wrap; align-items: center;",
                Button {{
                    aria_pressed: if paused() {{ "true" }} else {{ "false" }},
                    onclick: move |_| paused.toggle(),
                    if paused() {{ "Resume effect" }} else {{ "Pause effect" }}
                }}
                p {{ style: "margin: 0; flex: 1 1 200px; color: var(--v-text-2); font-size: 14px;",
                    "{instruction}"
                }}
            }}
        }}
    }}
}}"##
            );
        }
        "dither-dissolve" | "grain-dissolve" | "wave-wipe" => {
            let (component, default_tone) = match name {
                "dither-dissolve" => ("DitherDissolve", "Olive"),
                "grain-dissolve" => ("GrainDissolve", "Pink"),
                "wave-wipe" => ("WaveWipe", "Blue"),
                _ => return String::new(),
            };
            let tone = reference_field_tone_for(&config.variant, default_tone);
            return format!(
                r##"use ariadyne_ui::ui::{{
    Button, ButtonVariant, {component}, ReferenceFieldTone, ShapeArtwork, ShapeArtworkTone,
    SignatureShape,
}};
use dioxus::prelude::*;

#[component]
fn GalleryScene(second: bool) -> Element {{
    let (bg, shape, tone, heading, subtitle) = if second {{
        ("var(--v-blue)", SignatureShape::CloverSoft, ShapeArtworkTone::Olive, "A little more possibility.", "One thought, taking shape.")
    }} else {{
        ("var(--v-pink)", SignatureShape::Daisy12, ShapeArtworkTone::Yellow, "A seed of an idea.", "Begin with something small.")
    }};
    rsx! {{
        div {{ style: "min-height: 330px; display: grid; align-content: center; justify-items: center; gap: 16px; padding: 28px; background: {{bg}}; color: var(--v-on-accent); text-align: center;",
            ShapeArtwork {{ name: shape, tone, width: "150", height: "150" }}
            strong {{ style: "font-family: var(--font-display); font-size: 30px; line-height: 1.15;", "{{heading}}" }}
            p {{ style: "margin: 0; font-size: 14px;", "{{subtitle}}" }}
        }}
    }}
}}

#[component]
fn TransitionStudyDemo() -> Element {{
    let mut active = use_signal(|| false);
    let mut paused = use_signal(|| false);
    rsx! {{
        div {{ style: "display: grid; gap: 18px; width: 100%; min-width: 0;",
            {component} {{
                tone: ReferenceFieldTone::{tone},
                active,
                paused: paused(),
                first: rsx! {{ GalleryScene {{ second: false }} }},
                second: rsx! {{ GalleryScene {{ second: true }} }},
            }}
            div {{ style: "display: flex; flex-wrap: wrap; gap: 12px;",
                Button {{
                    aria_pressed: if active() {{ "true" }} else {{ "false" }},
                    onclick: move |_| active.toggle(),
                    "Change scene"
                }}
                Button {{
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if paused() {{ "true" }} else {{ "false" }},
                    onclick: move |_| paused.toggle(),
                    if paused() {{ "Enable transition" }} else {{ "Use still transitions" }}
                }}
            }}
            p {{ style: "margin: 0; font-size: 14px; color: var(--v-text-2);",
                "Change direction during the transition. Still mode completes the selected scene immediately."
            }}
        }}
    }}
}}"##
            );
        }
        "pixel-swap" => {
            return r##"use ariadyne_ui::ui::{Button, PixelSwap, ShapeArtwork, ShapeArtworkTone, SignatureShape};
use dioxus::prelude::*;

#[component]
fn PixelSwapDemo() -> Element {
    let mut active = use_signal(|| false);
    rsx! {
        div { style: "display: grid; gap: 20px; width: 100%; min-width: 0;",
            PixelSwap {
                active,
                first: rsx! {
                    div { style: "display: grid; place-items: center; padding: 32px; min-height: 320px; background: var(--v-pink); color: var(--v-on-accent);",
                        ShapeArtwork { name: SignatureShape::Daisy12, tone: ShapeArtworkTone::Yellow, width: "180", height: "180" }
                        strong { "A seed of an idea." }
                    }
                },
                second: rsx! {
                    div { style: "display: grid; place-items: center; padding: 32px; min-height: 320px; background: var(--v-blue); color: var(--v-on-accent);",
                        ShapeArtwork { name: SignatureShape::CloverSoft, tone: ShapeArtworkTone::Olive, width: "180", height: "180" }
                        strong { "Something taking shape." }
                    }
                },
            }
            Button {
                aria_pressed: if active() { "true" } else { "false" },
                onclick: move |_| active.toggle(),
                "Swap the study"
            }
        }
    }
}"##
                .to_string();
        }
        "accordion-gallery" => {
            let orientation = accordion_gallery_orientation(&config.variant);
            return format!(
                r##"use ariadyne_ui::ui::{{AccordionGallery, AccordionGalleryItem, AccordionGalleryOrientation, SignatureShape}};
use dioxus::prelude::*;

fn encode_uri_component(input: &str) -> String {{
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {{
        let unreserved = b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')');
        if unreserved {{
            out.push(b as char);
        }} else {{
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }}
    }}
    out
}}

fn gallery_items() -> Vec<AccordionGalleryItem> {{
    const FILLS: [&str; 4] = ["#F5B8DB", "#9AAB63", "#B6CAEB", "#F5D867"];
    const TITLES: [&str; 4] = ["Begin", "Gather", "Remember", "Grow"];
    const DESCRIPTIONS: [&str; 4] = [
        "Every useful thing begins with a little room to explore.",
        "Bring the pieces together and find the next useful step.",
        "Keep the things that matter close enough to return to.",
        "Let a small idea become a dependable daily practice.",
    ];
    SignatureShape::ALL.iter().take(4).enumerate().map(|(i, shape)| {{
        let name = shape.name();
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400"><rect width="300" height="400" fill="{{}}"/><path transform="translate(40 90) scale(2.2)" d="{{}}" fill="#FBF4E6" stroke="#111" stroke-width=".45"/></svg>"#,
            FILLS[i % 4],
            shape.path(),
        );
        AccordionGalleryItem {{
            id: name.into(),
            src: format!("data:image/svg+xml,{{}}", encode_uri_component(&svg)),
            alt: format!("{{}} in a printed color field", name.replace('-', " ")),
            title: TITLES[i].into(),
            description: Some(DESCRIPTIONS[i].into()),
            href: None,
        }}
    }}).collect()
}}

#[component]
fn AccordionGalleryDemo() -> Element {{
    let items = gallery_items();
    rsx! {{
        AccordionGallery {{ items, orientation: AccordionGalleryOrientation::{orientation} }}
    }}
}}"##
            );
        }
        "infinite-spiral" => {
            let direction = infinite_spiral_direction(&config.variant);
            return format!(
                r##"use ariadyne_ui::ui::{{
    Button, ButtonVariant, InfiniteSpiral, InfiniteSpiralDirection, InfiniteSpiralItem,
    SignatureShape,
}};
use dioxus::prelude::*;

fn encode_uri_component(input: &str) -> String {{
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {{
        let unreserved = b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')');
        if unreserved {{
            out.push(b as char);
        }} else {{
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }}
    }}
    out
}}

fn gallery_studies() -> Vec<InfiniteSpiralItem> {{
    const FILLS: [&str; 4] = ["#F5B8DB", "#9AAB63", "#B6CAEB", "#F5D867"];
    const TITLES: [&str; 6] = ["Begin", "Gather", "Remember", "Grow", "Connect", "Return"];
    SignatureShape::ALL.iter().take(6).enumerate().map(|(i, shape)| {{
        let name = shape.name();
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400"><rect width="300" height="400" fill="{{}}"/><path transform="translate(40 90) scale(2.2)" d="{{}}" fill="#FBF4E6" stroke="#111" stroke-width=".45"/></svg>"#,
            FILLS[i % 4],
            shape.path(),
        );
        InfiniteSpiralItem {{
            id: name.into(),
            src: format!("data:image/svg+xml,{{}}", encode_uri_component(&svg)),
            alt: format!("{{}} in a printed color field", name.replace('-', " ")),
            title: Some(TITLES[i].into()),
            href: None,
        }}
    }}).collect()
}}

#[component]
fn InfiniteSpiralDemo() -> Element {{
    let mut replaced = use_signal(|| false);
    let items = use_memo(move || {{
        let studies = gallery_studies();
        if replaced() {{
            studies.into_iter().rev().map(|mut item| {{
                item.id = format!("{{}}-replacement", item.id);
                item
            }}).collect::<Vec<_>>()
        }} else {{
            studies
        }}
    }});
    rsx! {{
        div {{ style: "display: grid; gap: 16px; width: 100%; min-width: 0;",
            InfiniteSpiral {{ items, direction: InfiniteSpiralDirection::{direction} }}
            Button {{
                variant: ButtonVariant::Secondary,
                aria_pressed: if replaced() {{ "true" }} else {{ "false" }},
                onclick: move |_| replaced.toggle(),
                "Replace images"
            }}
        }}
    }}
}}"##
            );
        }
        "orbit-images" => {
            return r##"use ariadyne_ui::ui::{Button, ButtonVariant, OrbitImage, OrbitImages, SignatureShape};
use dioxus::prelude::*;

fn encode_uri_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')');
        if unreserved {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

fn studio_images() -> Vec<OrbitImage> {
    const FILLS: [&str; 4] = ["#F5B8DB", "#9AAB63", "#B6CAEB", "#F5D867"];
    SignatureShape::ALL.iter().take(6).enumerate().map(|(i, shape)| {
        let name = shape.name();
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 150"><rect width="120" height="150" fill="{}"/><path transform="translate(10 25)" d="{}" fill="#FBF4E6" stroke="#111" stroke-width=".7"/></svg>"#,
            FILLS[i % 4],
            shape.path(),
        );
        OrbitImage {
            src: format!("data:image/svg+xml,{}", encode_uri_component(&svg)),
            alt: format!("{} shape study", name.replace('-', " ")),
        }
    }).collect()
}

#[component]
fn OrbitImagesDemo() -> Element {
    let mut paused = use_signal(|| false);
    let mut reverse = use_signal(|| false);
    let mut replaced = use_signal(|| false);
    let images = use_memo(move || {
        let mut images = studio_images();
        if replaced() { images.reverse(); }
        images
    });
    rsx! {
        div { style: "width: 100%; min-width: 0; display: grid; gap: 20px;",
            OrbitImages { images, paused, reverse,
                span { style: "font-family: var(--font-display); font-size: 30px; line-height: 1.1;",
                    "A family"
                    br {}
                    "of forms."
                }
            }
            div { style: "display: flex; gap: 12px; flex-wrap: wrap;",
                Button {
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume orbit" } else { "Pause orbit" }
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if reverse() { "true" } else { "false" },
                    onclick: move |_| reverse.toggle(),
                    "Reverse direction"
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if replaced() { "true" } else { "false" },
                    onclick: move |_| replaced.toggle(),
                    "Replace images"
                }
            }
        }
    }
}"##
                .to_string();
        }
        "image-masking" => {
            format!(
                r##"let print = |color: &str| format!(
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='320'%3E%3Crect width='320' height='320' fill='{{color}}'/%3E%3Ccircle cx='160' cy='135' r='82' fill='ivory'/%3E%3Cpath d='M0 220Q130 125 320 230V320H0Z' fill='midnightblue'/%3E%3C/svg%3E"
);
rsx! {{
    ImageMasking {{ src: print("coral"), alt: "Ivory sun over a dark ridge at dusk",
        shape: SignatureShape::{appearance}, method: ImageMaskingMethod::{secondary}, caption: rsx! {{ "A study in sky and silhouette." }},
    }}
}}"##,
                appearance = signature_shape(&config.appearance),
                secondary = image_masking_method(&config.secondary)
            )
        }
        "guided-pointer" => {
            format!(
                r##"let mut step = use_signal(|| 0_usize);
    let mut replay = use_signal(|| 0_u64);
    let points = vec![
        GuidedPointerPoint {{
            id: "notice".into(),
            x: 0.16,
            y: 0.19,
            ..Default::default()
        }},
        GuidedPointerPoint {{
            id: "choose".into(),
            x: 0.79,
            y: 0.5,
            click: true,
            ..Default::default()
        }},
        GuidedPointerPoint {{
            id: "hold".into(),
            x: 0.45,
            y: 0.82,
            pressed: true,
            ..Default::default()
        }},
    ];
    let labels = ["Notice an idea", "Choose a direction", "Stay with it"];
    let current = step();
    let label = labels[current];
    let moment = current + 1;
    let id = points[current].id.clone();
    rsx! {{
        div {{ style: "display:grid;gap:16px;width:100%;min-width:0",
            div {{ style: "position:relative;height:320px;border-radius:28px;background:var(--v-beige);overflow:hidden",
                div {{ style: "position:absolute;top:22px;left:20px;padding:12px 16px;border-radius:19px;background:var(--v-canvas);max-width:70%;font-size:14px", "Notice an idea" small {{ style: "display:block", "Make a little room." }} }}
                div {{ style: "position:absolute;top:123px;right:24px;padding:12px 16px;border-radius:19px;background:var(--v-pink);color:var(--v-on-accent);max-width:70%;font-size:14px", "Choose a direction" small {{ style: "display:block", "One useful next step." }} }}
                div {{ style: "position:absolute;bottom:24px;left:28%;padding:12px 16px;border-radius:19px;background:var(--v-canvas);max-width:70%;font-size:14px", "Stay with it" small {{ style: "display:block", "A moment to consider." }} }}
                GuidedPointer {{ points, glyph: GuidedPointerGlyph::{appearance}, active_id: Some(id), replay_key: replay() }}
            }}
            div {{ class: "embed-actions",
                Button {{ variant: ButtonVariant::Secondary, disabled: current == 0, onclick: move |_| step -= 1, "Previous" }}
                Button {{ disabled: current == 2, onclick: move |_| step += 1, "Next moment" }}
                Button {{ variant: ButtonVariant::Secondary, onclick: move |_| replay += 1, "Replay cue" }}
            }}
            p {{ role: "status", "{{label}} · moment {{moment}} of 3" }}
            p {{ "An illustrated pointer; the story cards are a preview." }}
        }}
    }}"##,
                appearance = guided_pointer_glyph(&config.appearance),
            )
        }
        "marquee" => {
            format!(
                r##"use wasm_bindgen::JsCast;
    let approach = {approach:?};
    let direction = MarqueeDirection::{direction};
    let speed = MarqueeSpeed::{speed};
    let mut depth = use_signal(|| 0.65_f64);
    let mut scroll = use_signal(|| None::<web_sys::HtmlElement>);
    let scroll_target: ReadSignal<Option<web_sys::HtmlElement>> = scroll.into();
    let follows_scroll = approach == "scroll";
    let outlined = approach == "outline";
    let presentation = if approach == "depth" {{
        MarqueePresentation::Depth
    }} else {{
        MarqueePresentation::Flat
    }};
    let title_style = if outlined {{
        "font-family:var(--font-display);font-size:clamp(16px,4vw,32px);color:transparent;-webkit-text-stroke:1px var(--v-text)"
    }} else {{
        "font-family:var(--font-display);font-size:clamp(16px,4vw,32px)"
    }};
    let item_title = if approach == "default" {{
        "font-size:16px"
    }} else {{
        title_style
    }};
    let opposite = if direction == MarqueeDirection::Left {{
        MarqueeDirection::Right
    }} else {{
        MarqueeDirection::Left
    }};
    let topics = [
        (
            "Make something useful",
            "Ideas into everyday tools",
            ShapeName::Star8,
            "var(--v-blue)",
        ),
        (
            "Leave room to explore",
            "Small experiments welcome",
            ShapeName::Blob4,
            "var(--v-olive)",
        ),
        (
            "Share what you learn",
            "A good idea travels",
            ShapeName::Star4,
            "var(--v-pink)",
        ),
        (
            "Find your own rhythm",
            "Steady is a good speed",
            ShapeName::Circle,
            "var(--v-yellow)",
        ),
    ];
    let items = topics.into_iter().map(|(title, note, shape, tone)| rsx! {{
        div {{ style: "display:flex;align-items:center;gap:clamp(8px,2vw,16px);padding:16px clamp(8px,2.5vw,20px)",
            Shape {{ name: shape, style: "width:clamp(32px,8vw,48px);height:clamp(32px,8vw,48px);flex:none;--c:{{tone}}" }}
            div {{ style: "display:grid;gap:4px;min-width:0",
                strong {{ style: item_title, "{{title}}" }}
                span {{ style: "font-size:14px;color:var(--v-text-2)", "{{note}}" }}
            }}
        }}
    }}).collect();
    let depth_pct = format!("{{:.0}}", depth() * 100.0);
    rsx! {{
        div {{ style: "display:grid;gap:24px;width:100%;min-width:0",
            if presentation == MarqueePresentation::Depth {{
                label {{ "Depth · {{depth_pct}}%"
                    input {{ r#type: "range", min: "0", max: "1", step: "0.05", value: "{{depth}}",
                        aria_label: "Marquee depth", style: "display:block;width:100%;accent-color:var(--v-pink)",
                        oninput: move |event| {{
                            if let Ok(value) = event.value().parse::<f64>() {{ depth.set(value); }}
                        }},
                    }}
                }}
            }}
            Marquee {{ items, label: "Ideas to carry with you", direction, speed, presentation,
                depth: depth(), respond_to_scroll: follows_scroll, scroll_target,
            }}
            if follows_scroll {{
                Marquee {{
                    items: ["Make space", "Take your time", "Keep exploring"].into_iter().map(|word| rsx! {{
                        span {{ style: "font-family:var(--font-display);font-size:28px;white-space:nowrap", "{{word}}" }}
                    }}).collect(),
                    label: "A second point of view", direction: opposite, speed,
                    respond_to_scroll: true, scroll_target,
                }}
                div {{
                    role: "region", tabindex: "0", aria_label: "Scroll to change the rhythm",
                    style: "height:200px;overflow:auto;overscroll-behavior:contain;box-sizing:border-box;padding:24px;border:1px solid var(--v-border);border-radius:var(--r-card);background:var(--v-paper)",
                    onmounted: move |event: MountedEvent| {{
                        let element = event.data().downcast::<web_sys::Element>().cloned();
                        scroll.set(element.and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()));
                    }},
                    for (title, note, _, _) in topics {{
                        p {{ style: "min-height:84px",
                            strong {{ "{{title}}" }}
                            br {{}}
                            "{{note}}"
                        }}
                    }}
                }}
            }}
        }}
    }}"##,
                approach = config.tone,
                direction = marquee_direction(&config.appearance),
                speed = marquee_speed(&config.secondary),
            )
        }
        "scroll-expand" => {
            format!(
                r##"let start_scale = {start_scale:?};
    let mut follow = use_signal(|| false);
    let mut progress = use_signal(|| 0.25_f64);
    let mut demo = use_signal(|| None::<web_sys::Element>);
    let pct = format!("{{:.0}}", progress() * 100.0);
    // Ease between manual and scroll positions without moving the document.
    let css = "@media (prefers-reduced-motion: no-preference) {{
        .docs-expand-example [data-slot='scroll-expand'][data-running='true'] > .v-scroll-expand__surface {{
            transition: transform 180ms ease-out, border-radius 180ms ease-out;
        }}
    }}";
    rsx! {{
        div {{ class: "docs-expand-example",
            style: "display:grid;gap:16px;width:100%;min-width:0",
            onmounted: move |event: MountedEvent| {{
                demo.set(event.data().downcast::<web_sys::Element>().cloned());
            }},
            style {{ "{{css}}" }}
            ScrollExpand {{ start_scale, progress: (!follow()).then_some(progress()),
                div {{ style: "min-height:clamp(400px,105vw,895px);display:grid;grid-template-rows:1fr auto;justify-items:center;align-items:center;gap:16px;padding:24px;background:var(--v-blue);color:var(--v-on-accent);text-align:center;box-sizing:border-box",
                    ShapeArtwork {{ name: SignatureShape::CloverSoft, tone: ShapeArtworkTone::Pink, style: "width:min(100%,760px)" }}
                    p {{ style: "font-family:var(--font-display);font-size:28px;margin:0", "A little more room." }}
                }}
            }}
            label {{
                if follow() {{ "Expansion · Page scrolling" }} else {{ "Expansion · {{pct}}%" }}
                input {{ r#type: "range", min: "0", max: "1", step: "0.01", value: "{{progress}}", disabled: follow(), aria_label: "Expansion progress", style: "display:block;width:100%;accent-color:var(--v-pink)", oninput: move |event| {{
                    if let Ok(value) = event.value().parse::<f64>() {{ progress.set(value); }}
                }} }}
            }}
            Button {{ variant: ButtonVariant::Secondary, aria_pressed: if follow() {{ "true" }} else {{ "false" }},
                onclick: move |_| {{
                    if follow()
                        && let Some(value) = demo()
                            .and_then(|el| el.query_selector("[data-slot='scroll-expand']").ok().flatten())
                            .and_then(|el| el.get_attribute("data-progress"))
                            .and_then(|value| value.parse::<f64>().ok())
                    {{
                        progress.set(value);
                    }}
                    follow.toggle();
                }},
                if follow() {{ "Use the progress control" }} else {{ "Follow page scrolling" }}
            }}
        }}
    }}"##,
                start_scale = initial_scale(&config.appearance),
            )
        }
        "scroll-organism" => {
            format!(
                r##"rsx! {{
    div {{ style: "position:relative;width:100%;min-height:240px;padding:var(--s-5);border-radius:var(--r-card);border:1px dashed var(--v-border);background:var(--v-paper);display:flex;align-items:flex-start;justify-content:space-between;gap:var(--s-4);box-sizing:border-box",
        span {{ "Scroll this page to move the shape." }}
        ScrollOrganism {{
            shape: SignatureShape::{appearance},
            size: {size:?},
            travel: 18.0,
            style: "position:sticky;top:32vh;right:auto;flex:none",
        }}
    }}
}}"##,
                appearance = signature_shape(&config.appearance),
                size = size(&config.size)
            )
        }
        "shape-artwork" => {
            format!(
                r##"let mut angle = use_signal(|| 0.0_f64);
rsx! {{
    ShapeArtwork {{ name: SignatureShape::{appearance}, filled: {secondary:?}, rotation: angle(), style: "width:min(100%,330px);margin:auto" }}
    div {{ style: "display:flex;justify-content:center;gap:var(--s-2)",
        Button {{ variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| angle += 30.0, "Rotate 30°" }}
    }}
}}"##,
                appearance = signature_shape(&config.appearance),
                secondary = fill(&config.secondary)
            )
        }
        "target-cursor" => {
            format!(
                r##"let mut choice = use_signal(|| "Shapes");
rsx! {{
    TargetCursor {{ paused: {appearance:?},
        div {{ style: "display:flex;flex-wrap:wrap;justify-content:center;gap:20px;padding:44px 0",
            for label in ["Shapes", "Typography", "Motion"] {{
                Button {{ key: "{{label}}",
                    variant: if choice() == label {{ ButtonVariant::Accent }} else {{ ButtonVariant::Secondary }},
                    aria_pressed: (choice() == label).to_string(),
                    onclick: move |_| choice.set(label), "{{label}}" }}
            }}
        }}
    }}
    span {{ role: "status", "{{choice}} selected. Hover or Tab between the buttons; press Enter to choose." }}
}}"##,
                appearance = instant_tracking(&config.appearance)
            )
        }
        "sculpture-orbit" => {
            format!(
                r##"let shape = SignatureShape::{appearance};
rsx! {{
    SculptureOrbit {{ label: "Rotate the paper cutout",
        render: move |view: SculptureOrbitState| {{
            let SculptureOrbitState {{ turn, pitch, zoom, .. }} = view;
            rsx! {{
                div {{ style: "display:grid;place-items:center;height:clamp(240px,50vw,400px)",
                    ShapeArtwork {{ name: shape, style: "width:min(70%,280px);transform:perspective(620px) rotateX({{pitch}}deg) rotateY({{turn}}deg) scale({{zoom}})" }}
                }}
            }}
        }},
    }}
}}"##,
                appearance = signature_shape(&config.appearance)
            )
        }

        _ => return String::new(),
    };
    let body = example.replace('\n', "\n    ");
    format!(
        "use ariadyne_ui::ui::*;\nuse dioxus::prelude::*;\n\nfn example() -> Element {{\n    {body}\n}}"
    )
}

/// Renders scroll-linked effect demos inline so they track native host document scrolling.
pub(super) fn render_inline(name: &str, config: &PreviewConfig, _compact: bool) -> Option<Element> {
    match name {
        "scroll-expand" => {
            let start_scale = initial_scale(&config.appearance);
            Some(rsx! { ScrollExpandExample { start_scale } })
        }
        "scroll-organism" => {
            let shape = match config.appearance.as_str() {
                "clover-soft" => SignatureShape::CloverSoft,
                "pebble-soft" => SignatureShape::PebbleSoft,
                _ => SignatureShape::Daisy12,
            };
            let organism_size = size(&config.size);
            Some(rsx! {
                div {
                    style: "position:relative;width:100%;min-height:240px;padding:var(--s-5);border-radius:var(--r-card);border:1px dashed var(--v-border);background:var(--v-paper);display:flex;align-items:flex-start;justify-content:space-between;gap:var(--s-4);box-sizing:border-box;",
                    span { style: "min-width:0;color:var(--v-text-2);font-size:var(--fs-small);",
                        "Scroll this page to move the shape."
                    }
                    ScrollOrganism {
                        shape,
                        size: organism_size,
                        travel: 18.0,
                        style: "position:sticky;top:32vh;right:auto;flex:none;",
                    }
                }
            })
        }
        _ => None,
    }
}

#[component]
fn ScrollExpandExample(start_scale: f64) -> Element {
    let mut follow = use_signal(|| false);
    let mut progress = use_signal(|| 0.25_f64);
    let mut demo = use_signal(|| None::<web_sys::Element>);
    let pct = format!("{:.0}", progress() * 100.0);
    // Ease between manual and scroll positions without moving the document.
    let css = "@media (prefers-reduced-motion: no-preference) {
        .docs-expand-example [data-slot='scroll-expand'][data-running='true'] > .v-scroll-expand__surface {
            transition: transform 180ms ease-out, border-radius 180ms ease-out;
        }
    }";
    rsx! {
        div { class: "docs-expand-example",
            style: "display:grid;gap:16px;width:100%;min-width:0",
            onmounted: move |event: MountedEvent| {
                demo.set(event.data().downcast::<web_sys::Element>().cloned());
            },
            style { "{css}" }
            ScrollExpand { start_scale, progress: (!follow()).then_some(progress()),
                div { style: "min-height:clamp(400px,105vw,895px);display:grid;grid-template-rows:1fr auto;justify-items:center;align-items:center;gap:16px;padding:24px;background:var(--v-blue);color:var(--v-on-accent);text-align:center;box-sizing:border-box",
                    ShapeArtwork { name: SignatureShape::CloverSoft, tone: ShapeArtworkTone::Pink, style: "width:min(100%,760px)" }
                    p { style: "font-family:var(--font-display);font-size:28px;margin:0", "A little more room." }
                }
            }
            label {
                if follow() { "Expansion · Page scrolling" } else { "Expansion · {pct}%" }
                input { r#type: "range", min: "0", max: "1", step: "0.01", value: "{progress}", disabled: follow(), aria_label: "Expansion progress", style: "display:block;width:100%;accent-color:var(--v-pink)", oninput: move |event| {
                    if let Ok(value) = event.value().parse::<f64>() { progress.set(value); }
                } }
            }
            Button { variant: ButtonVariant::Secondary, aria_pressed: if follow() { "true" } else { "false" },
                onclick: move |_| {
                    if follow()
                        && let Some(value) = demo()
                            .and_then(|el| el.query_selector("[data-slot='scroll-expand']").ok().flatten())
                            .and_then(|el| el.get_attribute("data-progress"))
                            .and_then(|value| value.parse::<f64>().ok())
                    {
                        progress.set(value);
                    }
                    follow.toggle();
                },
                if follow() { "Use the progress control" } else { "Follow page scrolling" }
            }
        }
    }
}
