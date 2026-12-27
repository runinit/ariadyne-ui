//! Live effect and gallery guides and copyable Dioxus examples.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, ScrollExpand, ScrollOrganism, SignatureShape,
};
use dioxus::prelude::*;
pub(super) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    Some(match name {
        "accordion-gallery" => &ComponentGuide {
            name: "accordion-gallery",
            description: "A selected image panel opens to reveal its label, story and action.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Orientation",
                options: &["horizontal", "vertical"],
            }],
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
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Duration (ms)",
                options: &["900.0", "450.0", "1400.0"],
            }],
            usage: &[
                "Pass two equally sized scenes as first and second. Change active to reveal the other scene and use duration to set the transition time in milliseconds.",
            ],
            accessibility: &[
                "Keep the toggle outside the changing layers. The outgoing scene becomes inert and reduced motion settles on the selected scene.",
            ],
            related: &["presence", "pixel-swap"],
            rust_exports: &["DitherDissolve"],
            artwork_shape: "pebble-soft",
        },
        "dots-background" => &ComponentGuide {
            name: "dots-background",
            description: "An evenly spaced field of fine points for quiet, familiar structure.",
            variants: &[],
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Duration (ms)",
                options: &["900.0", "450.0", "1400.0"],
            }],
            usage: &[
                "Pass two equally sized scenes as first and second. Change active to reveal the other scene and use duration to set the transition time in milliseconds.",
            ],
            accessibility: &[
                "Keep the toggle outside the changing layers. The outgoing scene becomes inert and reduced motion settles on the selected scene.",
            ],
            related: &["presence", "pixel-swap"],
            rust_exports: &["GrainDissolve"],
            artwork_shape: "cloud-3",
        },
        "grid-background" => &ComponentGuide {
            name: "grid-background",
            description: "Hairline rules that give canvases and working surfaces a gentle rhythm.",
            variants: &[],
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Pace",
                options: &["1.0", "0.5", "1.5"],
            }],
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
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Direction",
                options: &["up", "down"],
            }],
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
                "Pass a vector of noninteractive elements as items. Choose a direction and pace for the measured list.",
            ],
            accessibility: &[
                "Give the list a label and retain the pause control. Decorative copies stay out of the accessibility tree.",
            ],
            related: &["text-ribbon", "scroll-area", "text-reveal"],
            rust_exports: &["Marquee", "MarqueeDirection", "MarqueeSpeed"],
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
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Reverse",
                options: &["no", "yes"],
            }],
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
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Duration (ms)",
                options: &["900.0", "450.0", "1400.0"],
            }],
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
            variants: &[],
            sizes: &["240.0", "320.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Pace",
                options: &["1.0", "0.5", "1.5"],
            }],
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
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Duration (ms)",
                options: &["900.0", "450.0", "1400.0"],
            }],
            usage: &[
                "Pass two equally sized scenes as first and second. Change active to reveal the other scene and use duration to set the transition time in milliseconds.",
            ],
            accessibility: &[
                "Keep the toggle outside the changing layers. The outgoing scene becomes inert and reduced motion settles on the selected scene.",
            ],
            related: &["presence", "pixel-swap"],
            rust_exports: &["WaveWipe"],
            artwork_shape: "daisy-12",
        },
        "weave-background" => &ComponentGuide {
            name: "weave-background",
            description: "Interlaced thread-like strokes with visible over-and-under crossings.",
            variants: &[],
            sizes: &["24.0", "16.0", "40.0"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Opacity",
                options: &["0.18", "0.08", "0.32"],
            }],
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

fn spacing(value: &str) -> f64 {
    match value {
        "16.0" => 16.0,
        "40.0" => 40.0,
        _ => 24.0,
    }
}

fn opacity(value: &str) -> f64 {
    match value {
        "0.08" => 0.08,
        "0.32" => 0.32,
        _ => 0.18,
    }
}

fn reference_field_tone(value: &str) -> &'static str {
    match value {
        "blue" => "Blue",
        "olive" => "Olive",
        "yellow" => "Yellow",
        _ => "Pink",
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

fn duration_ms(value: &str) -> f64 {
    match value {
        "450.0" => 450.0,
        "1400.0" => 1400.0,
        _ => 900.0,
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

fn reverse(value: &str) -> bool {
    value == "yes"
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
            let component = match name {
                "contours-background" => "ContoursBackground",
                "dots-background" => "DotsBackground",
                "folds-background" => "FoldsBackground",
                "grid-background" => "GridBackground",
                "pebbles-background" => "PebblesBackground",
                "sprouts-background" => "SproutsBackground",
                "sunwash-background" => "SunwashBackground",
                "weave-background" => "WeaveBackground",
                _ => return String::new(),
            };
            format!(
                r##"rsx! {{
    div {{ style: "position:relative;isolation:isolate;overflow:hidden;display:grid;place-items:center;height:210px;background:var(--v-paper)",
        {component} {{ spacing: {size:?}, opacity: {appearance:?} }}
        strong {{ style: "position:relative", "Field notes" }}
    }}
}}"##,
                size = spacing(&config.size),
                appearance = opacity(&config.appearance)
            )
        }
        "click-spark" => {
            format!(
                r##"let mut count = use_signal(|| 0_u32);
rsx! {{
    ClickSpark {{ height: 200.0, count: {appearance:?}, tone: ReferenceFieldTone::{tone},
        Button {{ onclick: move |_| count += 1, "Stamp a print" }}
    }}
    span {{ role: "status", "Prints stamped: {{count}}" }}
}}"##,
                tone = reference_field_tone(&config.tone),
                appearance = sparks(&config.appearance)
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
            let component = match name {
                "image-trail" => "ImageTrail",
                "ripple-distortion" => "RippleDistortion",
                _ => return String::new(),
            };
            format!(
                r##"let print = |color: &str| format!(
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='320'%3E%3Crect width='320' height='320' fill='{{color}}'/%3E%3Ccircle cx='160' cy='135' r='82' fill='ivory'/%3E%3Cpath d='M0 220Q130 125 320 230V320H0Z' fill='midnightblue'/%3E%3C/svg%3E"
);
let images = ["coral", "steelblue", "seagreen", "orchid"].map(print).to_vec();
let mut paused = use_signal(|| false);
rsx! {{
    {component} {{ height: {size:?}, speed: {appearance:?}, tone: ReferenceFieldTone::{tone}, paused: paused(), images, }}
    Button {{ onclick: move |_| paused.toggle(), if paused() {{ "Resume" }} else {{ "Pause" }} }}
}}"##,
                tone = reference_field_tone(&config.tone),
                size = height(&config.size),
                appearance = pace(&config.appearance)
            )
        }
        "dither-dissolve" | "grain-dissolve" | "wave-wipe" | "pixel-swap" => {
            let component = match name {
                "dither-dissolve" => "DitherDissolve",
                "grain-dissolve" => "GrainDissolve",
                "wave-wipe" => "WaveWipe",
                "pixel-swap" => "PixelSwap",
                _ => return String::new(),
            };
            format!(
                r##"let mut active = use_signal(|| false);
rsx! {{
    {component} {{
        active, duration: {appearance:?},
        first: rsx! {{ strong {{ style: "display:grid;place-items:center;height:180px;background:var(--v-beige)", "Daybreak" }} }},
        second: rsx! {{ strong {{ style: "display:grid;place-items:center;height:180px;background:var(--v-blue);color:var(--v-on-accent)", "Nightfall" }} }},
    }}
    Button {{ aria_pressed: active().to_string(), onclick: move |_| active.toggle(), "Night view" }}
}}"##,
                appearance = duration_ms(&config.appearance)
            )
        }
        "accordion-gallery" => {
            format!(
                r##"let print = |color: &str| format!(
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='320'%3E%3Crect width='320' height='320' fill='{{color}}'/%3E%3Ccircle cx='160' cy='135' r='82' fill='ivory'/%3E%3Cpath d='M0 220Q130 125 320 230V320H0Z' fill='midnightblue'/%3E%3C/svg%3E"
);
let items = ["coral", "steelblue", "seagreen", "orchid"].into_iter().map(|color| AccordionGalleryItem {{
    id: color.into(), src: print(color),
    alt: format!("Ivory sun over a ridge against a {{color}} sky"),
    title: color.into(), description: Some(format!("A {{color}} sky at dusk.")), href: None,
}}).collect::<Vec<_>>();
rsx! {{
    AccordionGallery {{ items, orientation: AccordionGalleryOrientation::{appearance}, style: "min-height:300px;height:390px" }}
}}"##,
                appearance = accordion_gallery_orientation(&config.appearance)
            )
        }
        "infinite-spiral" => {
            format!(
                r##"let print = |color: &str| format!(
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='320'%3E%3Crect width='320' height='320' fill='{{color}}'/%3E%3Ccircle cx='160' cy='135' r='82' fill='ivory'/%3E%3Cpath d='M0 220Q130 125 320 230V320H0Z' fill='midnightblue'/%3E%3C/svg%3E"
);
let items = ["coral", "steelblue", "seagreen", "orchid"].into_iter().map(|color| InfiniteSpiralItem {{
    id: color.into(), src: print(color),
    alt: format!("Ivory sun over a ridge against a {{color}} sky"),
    title: Some(color.into()), href: None,
}}).collect::<Vec<_>>();
rsx! {{
    InfiniteSpiral {{ items, direction: InfiniteSpiralDirection::{appearance} }}
}}"##,
                appearance = infinite_spiral_direction(&config.appearance)
            )
        }
        "orbit-images" => {
            format!(
                r##"let print = |color: &str| format!(
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='320'%3E%3Crect width='320' height='320' fill='{{color}}'/%3E%3Ccircle cx='160' cy='135' r='82' fill='ivory'/%3E%3Cpath d='M0 220Q130 125 320 230V320H0Z' fill='midnightblue'/%3E%3C/svg%3E"
);
let images = ["coral", "steelblue", "seagreen", "orchid"].into_iter().map(|color| OrbitImage {{
    src: print(color), alt: String::new(),
}}).collect::<Vec<_>>();
let mut paused = use_signal(|| false);
rsx! {{
    OrbitImages {{ images, paused, reverse: {appearance:?}, strong {{ "Four skies" }} }}
    Button {{ onclick: move |_| paused.toggle(), if paused() {{ "Resume" }} else {{ "Pause" }} }}
}}"##,
                appearance = reverse(&config.appearance)
            )
        }
        "image-masking" => {
            format!(
                r##"let print = |color: &str| format!(
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='320'%3E%3Crect width='320' height='320' fill='{{color}}'/%3E%3Ccircle cx='160' cy='135' r='82' fill='ivory'/%3E%3Cpath d='M0 220Q130 125 320 230V320H0Z' fill='midnightblue'/%3E%3C/svg%3E"
);
rsx! {{
    ImageMasking {{ src: print("coral"), alt: "Ivory sun over a dark ridge at dusk",
        shape: SignatureShape::{appearance}, method: ImageMaskingMethod::{secondary}, style: "width:min(100%,240px);margin:auto",
    }}
}}"##,
                appearance = signature_shape(&config.appearance),
                secondary = image_masking_method(&config.secondary)
            )
        }
        "guided-pointer" => {
            format!(
                r##"let mut end = use_signal(|| false);
let points = vec![
    GuidedPointerPoint {{ id: "draft".into(), x: 0.22, y: 0.52, ..Default::default() }},
    GuidedPointerPoint {{ id: "print".into(), x: 0.75, y: 0.52, click: true, ..Default::default() }},
];
let step = if end() {{ "print" }} else {{ "draft" }};
rsx! {{
    div {{ style: "position:relative;display:grid;grid-template-columns:1fr 1fr;place-items:center;height:180px;background:var(--v-beige)",
        span {{ "Draft" }}
        span {{ "Print" }}
        GuidedPointer {{ points, glyph: GuidedPointerGlyph::{appearance}, active_id: Some(step.to_owned()) }}
    }}
    Button {{ onclick: move |_| end.toggle(), "Next step" }}
    span {{ role: "status", "Current step: {{step}}" }}
}}"##,
                appearance = guided_pointer_glyph(&config.appearance)
            )
        }
        "marquee" => {
            format!(
                r##"let items = ["Sketch", "Carve", "Ink", "Press", "Dry"].map(|word| {{
    rsx! {{ strong {{ style: "padding:1rem", "{{word}}" }} }}
}}).to_vec();
rsx! {{
    Marquee {{ items, label: "Printmaking steps", direction: MarqueeDirection::{appearance}, speed: MarqueeSpeed::{secondary} }}
}}"##,
                appearance = marquee_direction(&config.appearance),
                secondary = marquee_speed(&config.secondary)
            )
        }
        "scroll-expand" => {
            format!(
                r##"let mut manual = use_signal(|| false);
let mut progress = use_signal(|| 0.5_f64);
rsx! {{
    ScrollExpand {{
        start_scale: {appearance:?},
        progress: manual().then_some(progress()),
        strong {{ style: "display:grid;place-items:center;height:180px;border-radius:var(--r-card);background:var(--v-beige);color:var(--v-text)", "Open edition" }}
    }}
    Button {{ aria_pressed: if manual() {{ "true" }} else {{ "false" }}, onclick: move |_| manual.toggle(),
        if manual() {{ "Follow page scroll" }} else {{ "Manual progress" }}
    }}
}}"##,
                appearance = initial_scale(&config.appearance)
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
    ShapeArtwork {{ name: SignatureShape::{appearance}, filled: {secondary:?}, rotation: angle(), style: "width:min(100%,210px);margin:auto" }}
    Button {{ onclick: move |_| angle += 30.0, "Rotate 30°" }}
}}"##,
                appearance = signature_shape(&config.appearance),
                secondary = fill(&config.secondary)
            )
        }
        "target-cursor" => {
            format!(
                r##"let mut choice = use_signal(|| "Ink");
rsx! {{
    TargetCursor {{ paused: {appearance:?},
        div {{ style: "display:flex;flex-wrap:wrap;justify-content:center;gap:1.5rem;padding:2rem 1rem",
            for label in ["Ink", "Paper"] {{
                Button {{ key: "{{label}}", aria_pressed: (choice() == label).to_string(),
                    onclick: move |_| choice.set(label), "{{label}}" }}
            }}
        }}
    }}
    span {{ role: "status", "{{choice}} selected" }}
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
                div {{ style: "display:grid;place-items:center;height:180px",
                    ShapeArtwork {{ name: shape, style: "width:110px;transform:perspective(420px) rotateX({{pitch}}deg) rotateY({{turn}}deg) scale({{zoom}})" }}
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
    let mut manual = use_signal(|| false);
    let mut progress = use_signal(|| 0.5_f64);
    let pct = format!("{:.0}", progress() * 100.0);

    rsx! {
        div { style: "display:flex;flex-direction:column;align-items:center;gap:var(--s-4);width:100%;min-width:0;box-sizing:border-box;",
            ScrollExpand {
                start_scale,
                progress: manual().then_some(progress()),
                strong { style: "display:grid;place-items:center;height:180px;border-radius:var(--r-card);background:var(--v-beige);color:var(--v-text);padding-inline:var(--s-4);text-align:center;",
                    "Open edition"
                }
            }
            div { style: "display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:var(--s-3);",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_pressed: if manual() { "true" } else { "false" },
                    onclick: move |_| manual.toggle(),
                    if manual() { "Follow page scroll" } else { "Manual progress" }
                }
                if manual() {
                    label { style: "display:flex;align-items:center;gap:var(--s-3);font-size:var(--fs-meta);color:var(--v-text-2);flex-wrap:wrap;justify-content:center;",
                        "Expansion ({pct}%)"
                        input {
                            r#type: "range",
                            min: "0",
                            max: "1",
                            step: "0.05",
                            value: "{progress}",
                            style: "min-height:28px",
                            oninput: move |event| {
                                if let Ok(value) = event.value().parse::<f64>() {
                                    progress.set(value);
                                }
                            },
                        }
                    }
                }
            }
            p { role: "status", style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2);text-align:center;",
                if manual() { "Manual progress: {pct}%" } else { "Scroll this page to expand the frame." }
            }
        }
    }
}
