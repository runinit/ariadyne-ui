//! Live documentation guides, interactive examples, and dynamic Rust/RSX snippets
//! for batch C (10 components: dropzone, questionnaire, breadcrumb, carousel, dock,
//! living-link, pagination, reading-trail, sidebar, scroll-area).

use super::{ComponentGuide, ExtraControl};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        Breadcrumb, BreadcrumbBack, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink,
        BreadcrumbList, BreadcrumbPage, BreadcrumbPresentation, BreadcrumbSeparator, Button,
        ButtonOpeningVariant, ButtonSize, ButtonType, ButtonVariant, Carousel, CarouselContent,
        CarouselDot, CarouselDots, CarouselItem, CarouselNavigation, CarouselNext,
        CarouselPresentation, CarouselPrevious, ControlRadius, Dock, DockItem, DockVariant,
        DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel,
        DropdownMenuTrigger, Dropzone, DropzoneFile, DropzoneRejection, DropzoneVariant,
        FieldAppearance, Icon, IconSize, Input, LivingLink, LivingLinkDirection, LivingLinkTone,
        LivingLinkTreatment, MotionDrawer, MotionDrawerSide, MotionDrawerVariant, Pagination,
        PaginationAppearance, Questionnaire, QuestionnaireOption, QuestionnaireOptionBody,
        QuestionnaireOptions, QuestionnairePresentation, QuestionnaireProgress,
        QuestionnaireQuestion, ReadingTrail, ReadingTrailItem, ReadingTrailPresentation,
        ScrollArea, ScrollAreaVariant, ScrollBar, ScrollOrientation, ScrollbarVariant,
        SelectorIndicator, SelectorShape, SelectorSize, SelectorTone, ShapeArtwork,
        ShapeArtworkTone, ShapeMorph, Sidebar, SidebarAppearance, SidebarContent, SidebarFooter,
        SidebarGroupLabel, SidebarHeader, SidebarMenuBadge, SidebarMenuButton, SidebarMenuLabel,
        SidebarTrigger, SignatureShape, icons,
    },
};
use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DEMO_SEQ: AtomicUsize = AtomicUsize::new(1);

fn next_demo_id(prefix: &str) -> String {
    let seq = NEXT_DEMO_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{seq}")
}

const DROPZONE_GUIDE: ComponentGuide = ComponentGuide {
    name: "dropzone",
    description: "Collects local files through drag and drop or a native file picker and reports the selection.",
    variants: &["default", "compact"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[
        ExtraControl {
            key: "appearance",
            label: "Mode",
            options: &["multiple", "single", "disabled"],
        },
        ExtraControl {
            key: "secondary",
            label: "Filter",
            options: &["any", "images-pdf"],
        },
    ],
    usage: &[
        "Wire on_files_selected and on_files_rejected to validate DropzoneFile metadata and connect your own storage or upload flow.",
        "Use multiple and accept to guide the file picker and max_size (in bytes) to reject oversized files with an accessible alert.",
        "DropzoneFile and DropzoneRejection carry plain metadata (name, size, file_type, last_modified) so callbacks compile natively as well as on wasm.",
    ],
    accessibility: &[
        "The drop surface acts as a button supporting Enter and Space to open the native file picker; pass a task-specific aria-label when needed.",
        "Keep the inline selection receipt enabled (show_receipt: true) or render equivalent status feedback naming the selected files.",
    ],
    related: &["attachment", "progress", "field"],
    rust_exports: &[
        "Dropzone",
        "DropzoneVariant",
        "DropzoneFile",
        "DropzoneRejection",
        "DropzoneRejectionCode",
    ],
    artwork_shape: "cloud-3",
};

const QUESTIONNAIRE_GUIDE: ComponentGuide = ComponentGuide {
    name: "questionnaire",
    description: "A guided brief: stacked questions, a focused journey, or a two-column worksheet with living choice marks and honest completion progress.",
    variants: &["stacked", "journey", "worksheet"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: true,
    extra_controls: &[
        ExtraControl {
            key: "tone",
            label: "Tone",
            options: &["pink", "blue", "olive", "yellow"],
        },
        ExtraControl {
            key: "appearance",
            label: "Shape",
            options: &["organic", "circle", "rounded", "pebble", "leaf", "flower"],
        },
        ExtraControl {
            key: "secondary",
            label: "Mark",
            options: &["auto", "dot", "check", "diamond", "flower"],
        },
    ],
    usage: &[
        "Group each prompt inside QuestionnaireQuestion with value-based QuestionnaireOption rows inside QuestionnaireOptions.",
        "Choose QuestionnairePresentation::Stacked, Journey, or Worksheet independently from SelectorShape, SelectorTone, SelectorSize, and SelectorIndicator.",
        "Radius overrides the question and option containers, not the organic selection glyph contour.",
        "Pass name on QuestionnaireOptions for native form values; QuestionnaireOptions listens to form reset events so uncontrolled defaults and controlled values stay authoritative.",
        "Store answers in a Dioxus Signal via on_value_change and feed your completion count into QuestionnaireProgress.",
    ],
    accessibility: &[
        "Provide a legend inside each QuestionnaireQuestion fieldset and label QuestionnaireOptions with aria_label or aria_labelledby.",
        "Keep option labels descriptive and pass extra input attributes via input_attributes when required.",
        "QuestionnaireProgress labels its inner progress bar \"Questions answered\" by default; override with label to localize or describe a different measure.",
    ],
    related: &["radio-group", "field"],
    rust_exports: &[
        "Questionnaire",
        "QuestionnairePresentation",
        "QuestionnaireProgress",
        "QuestionnaireQuestion",
        "QuestionnaireLabel",
        "QuestionnaireOptions",
        "QuestionnaireOption",
        "QuestionnaireOptionBody",
        "QuestionnaireWeekdays",
        "QuestionnaireWeekday",
        "SelectorShape",
        "SelectorTone",
        "SelectorSize",
        "SelectorIndicator",
        "ControlRadius",
    ],
    artwork_shape: "clover-soft",
};

const BREADCRUMB_GUIDE: ComponentGuide = ComponentGuide {
    name: "breadcrumb",
    description: "Find your place with a complete trail, a pocket-sized ancestor menu, or a connected directory path.",
    variants: &["trail", "pocket", "directory"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[ExtraControl {
        key: "appearance",
        label: "Separator",
        options: &["chevron", "slash"],
    }],
    usage: &[
        "Compose BreadcrumbList with BreadcrumbItem, BreadcrumbLink ancestors, and a trailing BreadcrumbPage.",
        "Use the r#as slot prop on BreadcrumbLink to integrate a Dioxus Router Link, and wire BreadcrumbBack when a separate parent action is useful.",
        "Set presentation to BreadcrumbPresentation::Trail, Pocket, or Directory; omit it to preserve the plain inline breadcrumb.",
        "In Directory mode, set --crumb-depth on each BreadcrumbItem and place BreadcrumbSeparator inside the indented step.",
    ],
    accessibility: &[
        "BreadcrumbPage marks the current location with aria-current=\"page\", and decorative separators are hidden from assistive technology.",
        "Give BreadcrumbBack a destination-specific aria_label; its hit target stays a stable 44px.",
    ],
    related: &["sidebar", "navigation-menu", "pagination"],
    rust_exports: &[
        "Breadcrumb",
        "BreadcrumbPresentation",
        "BreadcrumbList",
        "BreadcrumbItem",
        "BreadcrumbLink",
        "BreadcrumbPage",
        "BreadcrumbSeparator",
        "BreadcrumbEllipsis",
        "BreadcrumbBack",
    ],
    artwork_shape: "ribbon-soft",
};

const CAROUSEL_GUIDE: ComponentGuide = ComponentGuide {
    name: "carousel",
    description: "Browse a peeking shelf, a full reading spread, or a miniature index of ideas with native scrolling and an optional organic scrollbar.",
    variants: &["shelf", "story", "index"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Place CarouselItem slides inside CarouselContent and compose CarouselNavigation with CarouselDots, CarouselPrevious, and CarouselNext.",
        "Handle on_index_change to synchronize slide counts or related details with the active slide index.",
        "Set scrollbar: true on CarouselContent to wrap the scroll-snap viewport in ScrollArea with a horizontal organic ScrollBar.",
        "Switch between CarouselPresentation::Shelf, Story, and Index while keeping application state outside individual slides.",
    ],
    accessibility: &[
        "Give Carousel and CarouselContent descriptive aria_label values; Previous and Next automatically disable at the scroll boundaries.",
        "The viewport is keyboard-focusable and responds to Left/Right arrows (respecting writing direction), Home, and End.",
    ],
    related: &["scroll-area", "card", "pagination"],
    rust_exports: &[
        "Carousel",
        "CarouselPresentation",
        "CarouselState",
        "CarouselContent",
        "CarouselItem",
        "CarouselNavigation",
        "CarouselPrevious",
        "CarouselNext",
        "CarouselDots",
        "CarouselDot",
        "CarouselDeck",
        "use_carousel",
    ],
    artwork_shape: "pebble-soft",
};

const DOCK_GUIDE: ComponentGuide = ComponentGuide {
    name: "dock",
    description: "A compact workspace launcher with a magnifying glass bar, raised shelf, and labelled vertical rail.",
    variants: &["glass", "shelf", "rail"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: &[ExtraControl {
        key: "appearance",
        label: "Magnify",
        options: &["default", "subtle", "none"],
    }],
    usage: &[
        "Pass a Vec<DockItem> with stable value keys, readable labels, and icon Elements. Handle on_value_change or per-item on_select callbacks.",
        "Glass is a floating horizontal lens bar, Shelf lifts tiles above a perspective plane, and Rail is vertical with persistent labels.",
        "Use value with on_value_change for controlled selection or default_value for local state. item_size clamps to 32..=72px and magnification clamps to 1..=2.",
        "Rail deliberately softens proximity magnification to at most 1.12x so neighboring rows stay legible.",
    ],
    accessibility: &[
        "Provide a meaningful aria_label on Dock. Every item retains its readable label and disabled items are skipped by roving focus.",
        "Arrow keys move between enabled items respecting writing direction, Home/End jump to ends, and Enter/Space activate.",
        "Reduced motion and Motion Off remove magnification without removing labels, selection state, or touch interaction.",
    ],
    related: &["action-dock", "motion-drawer", "icon"],
    rust_exports: &["Dock", "DockVariant", "DockItem"],
    artwork_shape: "cushion",
};

const LIVING_LINK_GUIDE: ComponentGuide = ComponentGuide {
    name: "living-link",
    description: "A native link with a drawn ink contour, directional underline reveals, or an organic pigment wash.",
    variants: &[
        "contour",
        "underline-start",
        "underline-end",
        "underline-center",
        "wash-up",
        "wash-across",
    ],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[
        ExtraControl {
            key: "tone",
            label: "Tone",
            options: &["blue", "pink", "olive", "yellow"],
        },
        ExtraControl {
            key: "appearance",
            label: "Arrow",
            options: &["up-right", "forward"],
        },
        ExtraControl {
            key: "secondary",
            label: "State",
            options: &["enabled", "disabled"],
        },
    ],
    usage: &[
        "Pass href and standard anchor attributes; set direction to LivingLinkDirection::UpRight or Forward.",
        "Choose a reveal style with LivingLinkTreatment: Contour, UnderlineStart, UnderlineEnd, UnderlineCenter, WashUp, or WashAcross.",
        "Use LivingLinkTone (Blue, Pink, Olive, Yellow) for restrained pigment washes while keeping text in theme ink throughout.",
        "Set disabled: true to keep an announced, unavailable label with no href or tab stop.",
    ],
    accessibility: &[
        "Native anchor navigation, modifier clicks, and keyboard activation stay intact.",
        "Hover and keyboard focus share the same emphasis state; reduced motion keeps a still, readable underline.",
    ],
    related: &["button", "typography"],
    rust_exports: &[
        "LivingLink",
        "LivingLinkDirection",
        "LivingLinkTreatment",
        "LivingLinkTone",
    ],
    artwork_shape: "seed-wing",
};

const PAGINATION_GUIDE: ComponentGuide = ComponentGuide {
    name: "pagination",
    description: "Numbered page navigation with direct page links, chapter progress, and validated exact jump entry.",
    variants: &["pages", "chapter", "jump"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[ExtraControl {
        key: "secondary",
        label: "Total",
        options: &["12", "5", "24"],
    }],
    usage: &[
        "Pass total_pages and handle on_page_change to update displayed records. Pair with page for controlled state or default_page for local state.",
        "Switch appearance between PaginationAppearance::Pages (fixed seven-slot window), Chapter (padded progress bar), and Jump (exact numeric entry).",
        "Invalid Jump values display a visible inline status instruction instead of silently clamping.",
        "Compose PaginationContent, PaginationItem, PaginationLink, PaginationPrevious, PaginationNext, and PaginationEllipsis for custom layouts.",
    ],
    accessibility: &[
        "Built-in controls maintain 44px hit targets and announce the active page and total count via aria-current and aria-live=\"polite\".",
        "The seven-slot page window keeps Previous and Next from shifting horizontally as the current page moves.",
    ],
    related: &["data-table", "table", "carousel"],
    rust_exports: &[
        "Pagination",
        "PaginationAppearance",
        "PaginationContent",
        "PaginationItem",
        "PaginationLink",
        "PaginationPrevious",
        "PaginationNext",
        "PaginationEllipsis",
    ],
    artwork_shape: "scalloped-square",
};

const READING_TRAIL_GUIDE: ComponentGuide = ComponentGuide {
    name: "reading-trail",
    description: "Keep your place with a connected spine, an expandable bookmark, or a descriptive chapter overview following actual reading progress.",
    variants: &["spine", "bookmark", "overview"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass ReadingTrailItem entries with existing element IDs, readable labels, and optional description previews.",
        "Set scroll_root to the ID of a contained scroll panel, or omit it to track the document window; offset adjusts the active-section line.",
        "Choose ReadingTrailPresentation::Spine, Bookmark, or Overview. Duplicate and empty IDs are consolidated automatically.",
        "Bookmark provides previous/next chapter buttons and an expandable contents drawer that closes on Escape.",
    ],
    accessibility: &[
        "Links remain native anchors preserving modifier clicks and URL fragments; selected destinations receive focus.",
        "The active chapter exposes aria-current and progress stays accurate inside both document and panel scroll containers.",
    ],
    related: &["button", "typography"],
    rust_exports: &[
        "ReadingTrail",
        "ReadingTrailItem",
        "ReadingTrailPresentation",
        "ReadingTrailSection",
        "ReadingTrailState",
        "get_reading_trail_state",
    ],
    artwork_shape: "petal-7",
};

const SIDEBAR_GUIDE: ComponentGuide = ComponentGuide {
    name: "sidebar",
    description: "A paper folio, a compact index, a full-width drawer, or a classic dark rail to keep workspace navigation within reach.",
    variants: &["folio", "index", "drawer", "default"],
    sizes: &["default"],
    configurable_radius: false,
    extra_controls: &[ExtraControl {
        key: "appearance",
        label: "Initial",
        options: &["expanded", "collapsed"],
    }],
    usage: &[
        "Compose SidebarHeader, SidebarTrigger, SidebarContent, SidebarMenuButton, SidebarMenuLabel, SidebarMenuBadge, and SidebarFooter.",
        "Wrap siblings in SidebarProvider when sharing expanded/collapsed state across regions, and pick SidebarLayout::Container or Viewport.",
        "Set appearance to SidebarAppearance::Folio, Index, or Drawer; omit it for the legacy dark icon rail.",
        "Pass an explicit label prop on SidebarMenuButton so collapsed icon states retain their accessible name (Dioxus Element does not reflect text children).",
    ],
    accessibility: &[
        "Mark the active destination with is_active: true so aria-current=\"page\" is emitted on the link.",
        "SidebarTrigger maintains synchronized aria-expanded and descriptive expand/collapse labels automatically.",
    ],
    related: &["navigation-menu", "breadcrumb", "sheet"],
    rust_exports: &[
        "Sidebar",
        "SidebarProvider",
        "SidebarHeader",
        "SidebarTrigger",
        "SidebarContent",
        "SidebarGroupLabel",
        "SidebarMenuButton",
        "SidebarMenuLabel",
        "SidebarMenuBadge",
        "SidebarFooter",
        "SidebarLayout",
        "SidebarAppearance",
        "SidebarContext",
        "use_sidebar",
    ],
    artwork_shape: "pebble-tall",
};

const SCROLL_AREA_GUIDE: ComponentGuide = ComponentGuide {
    name: "scroll-area",
    description: "Contains overflowing content in a bounded viewport with organic, rounded, or minimal custom scrollbars.",
    variants: &["default", "ink", "plain"],
    sizes: &["default", "sm", "lg"],
    configurable_radius: false,
    extra_controls: &[
        ExtraControl {
            key: "appearance",
            label: "Thumb",
            options: &["organic", "rounded", "minimal"],
        },
        ExtraControl {
            key: "tone",
            label: "Color",
            options: &["default", "blue", "pink", "olive"],
        },
        ExtraControl {
            key: "secondary",
            label: "Axis",
            options: &["vertical", "horizontal", "both"],
        },
    ],
    usage: &[
        "Mount ScrollbarProvider once near your app root to share scrollbar_size, scrollbar_color, and scrollbar_variant defaults; local props still override them.",
        "Give ScrollArea an explicit height or width constraint so its inner viewport can overflow and scroll.",
        "Add a horizontal ScrollBar via viewport_wrapper when wide content scrolls horizontally.",
        "Use ElementScrollBar to attach a custom Cojeev rail to an existing native scrollable element, or PageScrollBar for document scrolling.",
    ],
    accessibility: &[
        "The viewport defaults to role=\"region\" and tabindex=\"0\" so overflowing content remains keyboard-scrollable.",
        "Provide a concise aria_label describing the scrollable region whenever the area stands independently.",
    ],
    related: &["resizable", "table", "message-scroller"],
    rust_exports: &[
        "ScrollArea",
        "ScrollAreaList",
        "ScrollAreaVariant",
        "ScrollBar",
        "ScrollbarProvider",
        "ScrollbarVariant",
        "ScrollbarAppearance",
        "ScrollAreaType",
        "ScrollOrientation",
        "Direction",
        "PageScrollBar",
        "ElementScrollBar",
    ],
    artwork_shape: "aster-9",
};

pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    match name {
        "dropzone" => Some(&DROPZONE_GUIDE),
        "questionnaire" => Some(&QUESTIONNAIRE_GUIDE),
        "breadcrumb" => Some(&BREADCRUMB_GUIDE),
        "carousel" => Some(&CAROUSEL_GUIDE),
        "dock" => Some(&DOCK_GUIDE),
        "living-link" => Some(&LIVING_LINK_GUIDE),
        "pagination" => Some(&PAGINATION_GUIDE),
        "reading-trail" => Some(&READING_TRAIL_GUIDE),
        "sidebar" => Some(&SIDEBAR_GUIDE),
        "scroll-area" => Some(&SCROLL_AREA_GUIDE),
        _ => None,
    }
}

pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    let cfg = config.clone();
    match name {
        "dropzone" => rsx! { DropzoneDemo { config: cfg, compact } },
        "questionnaire" => rsx! { QuestionnaireDemo { config: cfg, compact } },
        "breadcrumb" => rsx! { BreadcrumbDemo { config: cfg, compact } },
        "carousel" => rsx! { CarouselDemo { config: cfg, compact } },
        "dock" => rsx! { DockDemo { config: cfg, compact } },
        "living-link" => rsx! { LivingLinkDemo { config: cfg, compact } },
        "pagination" => rsx! { PaginationDemo { config: cfg, compact } },
        "reading-trail" => rsx! { ReadingTrailDemo { config: cfg, compact } },
        "sidebar" => rsx! { SidebarDemo { config: cfg, compact } },
        "scroll-area" => rsx! { ScrollAreaDemo { config: cfg, compact } },
        _ => rsx! {},
    }
}

pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "dropzone" => dropzone_code(config),
        "questionnaire" => questionnaire_code(config),
        "breadcrumb" => breadcrumb_code(config),
        "carousel" => carousel_code(config),
        "dock" => dock_code(config),
        "living-link" => living_link_code(config),
        "pagination" => pagination_code(config),
        "reading-trail" => reading_trail_code(config),
        "sidebar" => sidebar_code(config),
        "scroll-area" => scroll_area_code(config),
        _ => String::new(),
    }
}

// ---------------------------------------------------------------------------
// 1. Dropzone
// ---------------------------------------------------------------------------

fn dropzone_variant(value: &str) -> DropzoneVariant {
    match value {
        "compact" => DropzoneVariant::Compact,
        _ => DropzoneVariant::Default,
    }
}

#[component]
fn DropzoneDemo(config: PreviewConfig, compact: bool) -> Element {
    let mut receipt = use_signal(|| "No files selected yet.".to_string());
    let variant = dropzone_variant(&config.variant);
    let mode = config.extra("appearance");
    let multiple = mode != "single";
    let disabled = mode == "disabled";
    let filtered = config.extra("secondary") == "images-pdf";

    let accept = filtered.then(|| "image/*,.pdf,.txt".to_string());
    let max_size = filtered.then_some(1024 * 1024);

    let on_selected = Callback::new(move |files: Vec<DropzoneFile>| {
        if files.is_empty() {
            return;
        }
        let summary = if files.len() == 1 {
            format!("Accepted 1 file: {}", files[0].name)
        } else {
            format!("Accepted {} files.", files.len())
        };
        receipt.set(summary);
    });

    let on_rejected = Callback::new(move |rejections: Vec<DropzoneRejection>| {
        if let Some(first) = rejections.first() {
            receipt.set(format!("Rejected {}: {}", first.file.name, first.reason));
        }
    });

    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:100%;max-width:520px;min-width:0",
            Dropzone {
                variant,
                accept,
                max_size,
                multiple,
                disabled,
                on_files_selected: on_selected,
                on_files_rejected: on_rejected,
            }
            if !compact {
                p {
                    role: "status",
                    "aria-live": "polite",
                    style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    "{receipt}"
                }
            }
        }
    }
}

fn dropzone_code(config: &PreviewConfig) -> String {
    let variant = match config.variant.as_str() {
        "compact" => "DropzoneVariant::Compact",
        _ => "DropzoneVariant::Default",
    };
    let mode = config.extra("appearance");
    let filtered = config.extra("secondary") == "images-pdf";
    let mut props = vec![format!("    variant: {variant},")];
    if filtered {
        props.push("    accept: \"image/*,.pdf,.txt\",".to_string());
        props.push("    max_size: 1024 * 1024,".to_string());
    }
    if mode == "single" {
        props.push("    multiple: false,".to_string());
    }
    if mode == "disabled" {
        props.push("    disabled: true,".to_string());
    }
    props.push("    on_files_selected: move |files: Vec<DropzoneFile>| {".to_string());
    props.push("        status.set(format!(\"{} selected\", files.len()));".to_string());
    props.push("    },".to_string());
    format!(
        "use ariadyne_ui::ui::{{Dropzone, DropzoneFile, DropzoneVariant}};\n\nlet mut status = use_signal(String::new);\nrsx! {{\n    Dropzone {{\n{}\n    }}\n}}",
        props.join("\n")
    )
}

// ---------------------------------------------------------------------------
// 2. Questionnaire
// ---------------------------------------------------------------------------

fn quest_presentation(value: &str) -> QuestionnairePresentation {
    match value {
        "journey" => QuestionnairePresentation::Journey,
        "worksheet" => QuestionnairePresentation::Worksheet,
        _ => QuestionnairePresentation::Stacked,
    }
}

fn quest_tone(value: &str) -> SelectorTone {
    match value {
        "blue" => SelectorTone::Blue,
        "olive" => SelectorTone::Olive,
        "yellow" => SelectorTone::Yellow,
        _ => SelectorTone::Pink,
    }
}

fn quest_shape(value: &str) -> SelectorShape {
    match value {
        "circle" => SelectorShape::Circle,
        "rounded" => SelectorShape::Rounded,
        "pebble" => SelectorShape::Pebble,
        "leaf" => SelectorShape::Leaf,
        "flower" => SelectorShape::Flower,
        _ => SelectorShape::Organic,
    }
}

fn quest_size(value: &str) -> SelectorSize {
    match value {
        "sm" => SelectorSize::Sm,
        "lg" => SelectorSize::Lg,
        _ => SelectorSize::Default,
    }
}

fn quest_indicator(value: &str) -> SelectorIndicator {
    match value {
        "dot" => SelectorIndicator::Dot,
        "check" => SelectorIndicator::Check,
        "diamond" => SelectorIndicator::Diamond,
        "flower" => SelectorIndicator::Flower,
        _ => SelectorIndicator::Auto,
    }
}

#[component]
fn QuestionnaireDemo(config: PreviewConfig, compact: bool) -> Element {
    let base_id = use_hook(|| next_demo_id("demo-quest"));
    let mut ans0 = use_signal(|| None::<String>);
    let mut ans1 = use_signal(|| None::<String>);
    let mut compact_val = use_signal(|| Some("plan".to_string()));
    let mut step = use_signal(|| 0usize);
    let mut saved = use_signal(String::new);
    let mut focus_next = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    let mut heading0 = use_signal(|| None::<web_sys::HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mut heading1 = use_signal(|| None::<web_sys::HtmlElement>);

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let current = step();
        if !compact && *focus_next.peek() {
            let target = if current == 0 {
                heading0.peek().clone()
            } else {
                heading1.peek().clone()
            };
            if let Some(el) = target {
                let opts = web_sys::FocusOptions::new();
                opts.set_prevent_scroll(true);
                let _ = el.focus_with_options(&opts);
            }
            focus_next.set(false);
        }
    });

    let move_step = use_callback(move |next: usize| {
        focus_next.set(true);
        step.set(next);
    });

    let start_again = use_callback(move |()| {
        ans0.set(None);
        ans1.set(None);
        saved.set(String::new());
        move_step.call(0);
    });

    let save = use_callback(move |()| {
        let (Some(first_key), Some(second_key)) = (ans0(), ans1()) else {
            return;
        };
        let first = match first_key.as_str() {
            "try" => "A small experiment",
            "plan" => "A clear plan",
            _ => "A good question",
        };
        let rhythm = if second_key == "daily" {
            "Every day"
        } else {
            "Every week"
        };
        saved.set(format!("{first} · {rhythm}. Kept in this example only."));
    });

    let presentation = quest_presentation(&config.variant);
    let is_journey = presentation == QuestionnairePresentation::Journey;
    let tone = quest_tone(config.extra("tone"));
    let q1_tone = if tone == SelectorTone::Pink {
        SelectorTone::Blue
    } else {
        tone
    };
    let shape = quest_shape(config.extra("appearance"));
    let size = quest_size(&config.size);
    let indicator = quest_indicator(config.extra("secondary"));

    if compact {
        return rsx! {
            div { style: "width:100%;max-width:420px;min-width:0",
                Questionnaire {
                    presentation: Some(presentation),
                    radius: config.radius,
                    style: "gap:var(--s-3)",
                    QuestionnaireQuestion { style: "gap:var(--s-2);padding:var(--s-3)",
                        legend { style: "font-weight:var(--fw-semibold);margin-bottom:var(--s-1)",
                            "Where should we begin?"
                        }
                        QuestionnaireOptions {
                            name: Some(format!("{base_id}-compact")),
                            aria_label: "Where should we begin?",
                            selector_shape: shape,
                            selector_tone: tone,
                            selector_size: size,
                            selector_indicator: indicator,
                            value: compact_val,
                            on_value_change: move |next| compact_val.set(next),
                            QuestionnaireOption {
                                value: "plan",
                                QuestionnaireOptionBody {
                                    b { "Make a little room" }
                                }
                            }
                            QuestionnaireOption {
                                value: "try",
                                QuestionnaireOptionBody {
                                    b { "Try something small" }
                                }
                            }
                        }
                    }
                }
            }
        };
    }

    let completed = usize::from(ans0().is_some()) + usize::from(ans1().is_some());
    let remaining = 2 - completed;
    let noun = if completed == 1 {
        "question"
    } else {
        "questions"
    };
    let q0_hidden = is_journey && step() != 0;
    let q1_hidden = is_journey && step() != 1;
    let q0_id = format!("{base_id}-question-0");
    let q1_id = format!("{base_id}-question-1");
    let h0_id = format!("{base_id}-hint-0");
    let h1_id = format!("{base_id}-hint-1");
    let n0 = format!("{base_id}-answer-0");
    let n1 = format!("{base_id}-answer-1");
    let required_attr = vec![Attribute::new(
        "required",
        dioxus::core::AttributeValue::Bool(true),
        None,
        false,
    )];

    rsx! {
        form {
            class: "v-questionnaire-example",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                save.call(());
            },
            Questionnaire {
                presentation: Some(presentation),
                radius: config.radius,
                header { class: "v-questionnaire-example__intro",
                    span { class: "v-questionnaire-example__tab", aria_hidden: "true",
                        Icon { icon: icons::SPARKLES }
                    }
                    div {
                        p { "A small beginning" }
                        h3 { "Make room for your next idea." }
                    }
                }
                QuestionnaireProgress { value: completed as f64, total: 2.0 }
                div { class: "v-questionnaire-example__questions",
                    QuestionnaireQuestion {
                        hidden: q0_hidden.then_some(true),
                        inert: q0_hidden.then_some(true),
                        legend {
                            id: "{q0_id}",
                            tabindex: "-1",
                            onmounted: move |event: MountedEvent| {
                                #[cfg(target_arch = "wasm32")]
                                {
                                    use wasm_bindgen::JsCast;
                                    let el = event
                                        .data()
                                        .downcast::<web_sys::Element>()
                                        .and_then(|e| e.clone().dyn_into::<web_sys::HtmlElement>().ok());
                                    heading0.set(el);
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                let _ = event;
                            },
                            span { class: "v-questionnaire-example__heading",
                                span { class: "v-questionnaire-example__number", aria_hidden: "true", "01" }
                                span { class: "v-questionnaire-example__title", "Where should we begin?" }
                            }
                        }
                        p { class: "v-questionnaire-example__hint", id: "{h0_id}",
                            "Choose the way into your next idea."
                        }
                        QuestionnaireOptions {
                            name: Some(n0),
                            aria_labelledby: "{q0_id}",
                            aria_describedby: "{h0_id}",
                            selector_shape: shape,
                            selector_tone: tone,
                            selector_size: size,
                            selector_indicator: indicator,
                            value: ans0,
                            on_value_change: move |next| {
                                ans0.set(next);
                                saved.set(String::new());
                            },
                            QuestionnaireOption {
                                value: "plan",
                                input_attributes: required_attr.clone(),
                                QuestionnaireOptionBody {
                                    b { "Make a little room" }
                                    small { "A clear plan, with just enough structure." }
                                }
                            }
                            QuestionnaireOption {
                                value: "try",
                                input_attributes: required_attr.clone(),
                                QuestionnaireOptionBody {
                                    b { "Try something small" }
                                    small { "A small experiment, with room to change your mind." }
                                }
                            }
                            QuestionnaireOption {
                                value: "explore",
                                input_attributes: required_attr.clone(),
                                QuestionnaireOptionBody {
                                    b { "Follow a good question" }
                                    small { "Collect a few clues before deciding." }
                                }
                            }
                        }
                    }
                    QuestionnaireQuestion {
                        hidden: q1_hidden.then_some(true),
                        inert: q1_hidden.then_some(true),
                        legend {
                            id: "{q1_id}",
                            tabindex: "-1",
                            onmounted: move |event: MountedEvent| {
                                #[cfg(target_arch = "wasm32")]
                                {
                                    use wasm_bindgen::JsCast;
                                    let el = event
                                        .data()
                                        .downcast::<web_sys::Element>()
                                        .and_then(|e| e.clone().dyn_into::<web_sys::HtmlElement>().ok());
                                    heading1.set(el);
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                let _ = event;
                            },
                            span { class: "v-questionnaire-example__heading",
                                span { class: "v-questionnaire-example__number", aria_hidden: "true", "02" }
                                span { class: "v-questionnaire-example__title", "What rhythm feels right?" }
                            }
                        }
                        p { class: "v-questionnaire-example__hint", id: "{h1_id}",
                            "A little consistency leaves room to play."
                        }
                        QuestionnaireOptions {
                            name: Some(n1),
                            aria_labelledby: "{q1_id}",
                            aria_describedby: "{h1_id}",
                            selector_shape: shape,
                            selector_tone: q1_tone,
                            selector_size: size,
                            selector_indicator: indicator,
                            value: ans1,
                            on_value_change: move |next| {
                                ans1.set(next);
                                saved.set(String::new());
                            },
                            QuestionnaireOption {
                                value: "daily",
                                input_attributes: required_attr.clone(),
                                QuestionnaireOptionBody {
                                    b { "Every day" }
                                    small { "A small moment, woven into the day." }
                                }
                            }
                            QuestionnaireOption {
                                value: "weekly",
                                input_attributes: required_attr.clone(),
                                QuestionnaireOptionBody {
                                    b { "Every week" }
                                    small { "One unhurried session to go a little deeper." }
                                }
                            }
                            QuestionnaireOption {
                                value: "managed",
                                disabled: true,
                                input_attributes: required_attr,
                                QuestionnaireOptionBody {
                                    b { "Workspace schedule" }
                                    small { "Set by your team. Unavailable in this example." }
                                }
                            }
                        }
                    }
                }
                footer { class: "v-questionnaire-example__footer",
                    if is_journey {
                        Button {
                            variant: ButtonVariant::Ghost,
                            disabled: step() == 0,
                            onclick: move |_| move_step.call(step().saturating_sub(1)),
                            Icon { icon: icons::ARROW_LEFT, size: IconSize::Sm }
                            "Back"
                        }
                    }
                    if is_journey && step() == 0 {
                        Button {
                            variant: ButtonVariant::Secondary,
                            disabled: ans0().is_none(),
                            onclick: move |_| move_step.call(1),
                            "Next question"
                            Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                        }
                    } else {
                        Button {
                            variant: ButtonVariant::Accent,
                            r#type: ButtonType::Submit,
                            disabled: completed != 2,
                            "Save my plan"
                            Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        r#type: ButtonType::Reset,
                        onclick: move |_| start_again.call(()),
                        "Start again"
                    }
                }
                p { class: "v-questionnaire-example__result", role: "status",
                    if !saved().is_empty() {
                        "{saved}"
                    } else if completed == 2 {
                        "Your two answers are ready. Save a local summary when you’re happy."
                    } else {
                        "{remaining} {noun} left. You can change any answer."
                    }
                }
            }
        }
    }
}

fn radius_rust_expr(radius: Option<ControlRadius>) -> Option<&'static str> {
    match radius {
        None => None,
        Some(ControlRadius::Square) => Some("ControlRadius::Square"),
        Some(ControlRadius::Soft) => Some("ControlRadius::Soft"),
        Some(ControlRadius::Round) => Some("ControlRadius::Round"),
        Some(ControlRadius::Pill) => Some("ControlRadius::Pill"),
    }
}

fn questionnaire_code(config: &PreviewConfig) -> String {
    let pres = match config.variant.as_str() {
        "journey" => "QuestionnairePresentation::Journey",
        "worksheet" => "QuestionnairePresentation::Worksheet",
        _ => "QuestionnairePresentation::Stacked",
    };
    let tone = match config.extra("tone") {
        "blue" => "SelectorTone::Blue",
        "olive" => "SelectorTone::Olive",
        "yellow" => "SelectorTone::Yellow",
        _ => "SelectorTone::Pink",
    };
    let shape = match config.extra("appearance") {
        "circle" => "SelectorShape::Circle",
        "rounded" => "SelectorShape::Rounded",
        "pebble" => "SelectorShape::Pebble",
        "leaf" => "SelectorShape::Leaf",
        "flower" => "SelectorShape::Flower",
        _ => "SelectorShape::Organic",
    };
    let size = match config.size.as_str() {
        "sm" => "SelectorSize::Sm",
        "lg" => "SelectorSize::Lg",
        _ => "SelectorSize::Default",
    };
    let indicator = match config.extra("secondary") {
        "dot" => "SelectorIndicator::Dot",
        "check" => "SelectorIndicator::Check",
        "diamond" => "SelectorIndicator::Diamond",
        "flower" => "SelectorIndicator::Flower",
        _ => "SelectorIndicator::Auto",
    };
    let radius_line = radius_rust_expr(config.radius)
        .map(|r| format!("\n        radius: {r},"))
        .unwrap_or_default();

    format!(
        r#"let mut rhythm = use_signal(|| Some("daily".to_string()));
rsx! {{
    Questionnaire {{
        presentation: {pres},{radius_line}
        QuestionnaireProgress {{ value: 1.0, total: 2.0 }}
        QuestionnaireQuestion {{
            legend {{ "Working rhythm" }}
            QuestionnaireOptions {{
                aria_label: "Working rhythm",
                selector_shape: {shape},
                selector_tone: {tone},
                selector_size: {size},
                selector_indicator: {indicator},
                value: rhythm,
                on_value_change: move |next| rhythm.set(next),
                QuestionnaireOption {{
                    value: "daily",
                    QuestionnaireOptionBody {{
                        b {{ "Daily" }}
                        small {{ "Short morning note" }}
                    }}
                }}
                QuestionnaireOption {{
                    value: "weekly",
                    QuestionnaireOptionBody {{
                        b {{ "Weekly" }}
                        small {{ "Calm Friday summary" }}
                    }}
                }}
            }}
        }}
    }}
}}"#
    )
}

// ---------------------------------------------------------------------------
// 3. Breadcrumb
// ---------------------------------------------------------------------------

fn breadcrumb_presentation(value: &str) -> BreadcrumbPresentation {
    match value {
        "pocket" => BreadcrumbPresentation::Pocket,
        "directory" => BreadcrumbPresentation::Directory,
        _ => BreadcrumbPresentation::Trail,
    }
}

#[component]
fn BreadcrumbDemo(config: PreviewConfig, compact: bool) -> Element {
    const FOLDERS: &[&str] = &["Library", "Projects", "Field notes", "Garden journal"];
    let mut depth = use_signal(|| 3usize);
    let mut notice = use_signal(String::new);
    let presentation = breadcrumb_presentation(&config.variant);
    let use_slash = config.extra("appearance") == "slash";
    let current_depth = depth();
    let leaf = FOLDERS.get(current_depth).copied().unwrap_or("Library");
    let parent_idx = current_depth.saturating_sub(1);
    let parent_label = FOLDERS.get(parent_idx).copied().unwrap_or("Library");

    let mut move_to = move |idx: usize| {
        if idx != *depth.peek() {
            depth.set(idx);
            let target = FOLDERS.get(idx).copied().unwrap_or("Library");
            notice.set(format!("Opened {target} in this local folder preview."));
        }
    };

    let render_sep = || {
        if use_slash {
            rsx! {
                BreadcrumbSeparator {
                    r#as: move |slot: Slot| rsx! { span { ..slot.attributes, "/" } },
                }
            }
        } else {
            rsx! {
                BreadcrumbSeparator {
                    r#as: move |slot: Slot| rsx! {
                        span { ..slot.attributes,
                            Icon { icon: icons::CHEVRON_RIGHT, size: IconSize::Sm }
                        }
                    },
                }
            }
        }
    };

    let crumb_nav = rsx! {
        Breadcrumb { presentation: Some(presentation),
            if presentation == BreadcrumbPresentation::Pocket {
                BreadcrumbBack {
                    aria_label: format!("Go to {parent_label}"),
                    disabled: current_depth == 0,
                    onclick: move |_| move_to(parent_idx),
                }
            }
            BreadcrumbList {
                if presentation == BreadcrumbPresentation::Pocket && current_depth > 1 {
                    BreadcrumbItem {
                        DropdownMenu {
                            DropdownMenuTrigger {
                                r#as: move |slot: Slot| rsx! {
                                    button {
                                        r#type: "button",
                                        class: "v-btn -ghost v-breadcrumb-overflow",
                                        "data-slot": "button",
                                        aria_label: "Show ancestors",
                                        ..slot.attributes,
                                        BreadcrumbEllipsis {}
                                    }
                                },
                            }
                            DropdownMenuContent {
                                DropdownMenuLabel { "Earlier in this path" }
                                for (idx, name) in FOLDERS.iter().take(current_depth - 1).enumerate() {
                                    DropdownMenuItem {
                                        key: "{name}",
                                        text_value: *name,
                                        on_select: move |_| move_to(idx),
                                        "{name}"
                                    }
                                }
                            }
                        }
                    }
                    {render_sep()}
                }
                for (idx, name) in FOLDERS.iter().take(current_depth + 1).enumerate() {
                    if presentation != BreadcrumbPresentation::Pocket || idx + 1 >= current_depth {
                        BreadcrumbItem {
                            key: "{name}",
                            style: "--crumb-depth:{idx}",
                            if idx > 0 && (presentation != BreadcrumbPresentation::Pocket || idx == current_depth) {
                                {render_sep()}
                            }
                            if idx == current_depth {
                                BreadcrumbPage {
                                    Icon { icon: icons::FILE_TEXT, size: IconSize::Sm }
                                    "{name}"
                                }
                            } else {
                                BreadcrumbLink {
                                    r#as: move |slot: Slot| rsx! {
                                        a {
                                            href: "#demo-folder-{idx}",
                                            onclick: move |e: MouseEvent| {
                                                e.prevent_default();
                                                move_to(idx);
                                            },
                                            ..slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    "{name}"
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    if compact {
        return rsx! {
            div { style: "display:grid;gap:var(--s-2);width:100%;min-width:0",
                {crumb_nav}
            }
        };
    }

    rsx! {
        div { class: "v-breadcrumb-example",
            header { class: "v-breadcrumb-example__eyebrow",
                Icon { icon: icons::FOLDER, size: IconSize::Sm }
                span { "A place for every idea" }
            }
            {crumb_nav}
            section { class: "v-breadcrumb-example__document",
                div {
                    p { "Currently open" }
                    h3 { "{leaf}" }
                    p {
                        if current_depth == FOLDERS.len() - 1 {
                            "A few observations, gathered in one small place."
                        } else {
                            "Follow the path above to move through this collection."
                        }
                    }
                }
                span { class: "v-breadcrumb-example__folio", aria_hidden: "true",
                    "{current_depth + 1:02}"
                    span { "/ 04" }
                }
            }
            footer { class: "v-breadcrumb-example__footer",
                if presentation == BreadcrumbPresentation::Directory {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: current_depth == 0,
                        aria_label: format!("Go to {parent_label}"),
                        onclick: move |_| move_to(parent_idx),
                        Icon { icon: icons::ARROW_LEFT, size: IconSize::Sm }
                        "Parent folder"
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: current_depth == FOLDERS.len() - 1,
                    onclick: move |_| move_to(FOLDERS.len() - 1),
                    "Reset path"
                }
                p { role: "status",
                    if notice().is_empty() {
                        "Ancestor links navigate this local preview."
                    } else {
                        "{notice}"
                    }
                }
            }
        }
    }
}

fn breadcrumb_code(config: &PreviewConfig) -> String {
    let pres = match config.variant.as_str() {
        "pocket" => "BreadcrumbPresentation::Pocket",
        "directory" => "BreadcrumbPresentation::Directory",
        _ => "BreadcrumbPresentation::Trail",
    };
    let sep = if config.extra("appearance") == "slash" {
        r#"BreadcrumbSeparator { "/" }"#
    } else {
        "BreadcrumbSeparator {}"
    };

    if config.variant == "directory" {
        format!(
            r##"rsx! {{
    Breadcrumb {{ presentation: {pres},
        BreadcrumbList {{
            BreadcrumbItem {{ style: "--crumb-depth:0",
                BreadcrumbLink {{ href: "#library", "Library" }}
            }}
            BreadcrumbItem {{ style: "--crumb-depth:1",
                {sep}
                BreadcrumbLink {{ href: "#projects", "Projects" }}
            }}
            BreadcrumbItem {{ style: "--crumb-depth:2",
                {sep}
                BreadcrumbPage {{ "Garden journal" }}
            }}
        }}
    }}
}}"##
        )
    } else if config.variant == "pocket" {
        format!(
            r##"rsx! {{
    Breadcrumb {{ presentation: {pres},
        BreadcrumbBack {{ aria_label: "Go to Projects" }}
        BreadcrumbList {{
            BreadcrumbItem {{ BreadcrumbEllipsis {{}} }}
            {sep}
            BreadcrumbItem {{
                BreadcrumbLink {{ href: "#projects", "Projects" }}
            }}
            {sep}
            BreadcrumbItem {{
                BreadcrumbPage {{ "Garden journal" }}
            }}
        }}
    }}
}}"##
        )
    } else {
        format!(
            r##"rsx! {{
    Breadcrumb {{ presentation: {pres},
        BreadcrumbList {{
            BreadcrumbItem {{
                BreadcrumbLink {{ href: "#library", "Library" }}
            }}
            {sep}
            BreadcrumbItem {{
                BreadcrumbLink {{ href: "#projects", "Projects" }}
            }}
            {sep}
            BreadcrumbItem {{
                BreadcrumbPage {{ "Garden journal" }}
            }}
        }}
    }}
}}"##
        )
    }
}

// ---------------------------------------------------------------------------
// 4. Carousel
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
struct CarouselNote {
    title: &'static str,
    detail: &'static str,
    prompt: &'static str,
    shape: SignatureShape,
    alternate: SignatureShape,
    tone: ShapeArtworkTone,
    tone_css: &'static str,
}

const CAROUSEL_NOTES: &[CarouselNote] = &[
    CarouselNote {
        title: "Make space",
        detail: "A little breathing room can change the shape of a day.",
        prompt: "Leave one small part of the page empty. See what wants to arrive.",
        shape: SignatureShape::Cushion,
        alternate: SignatureShape::CloverSoft,
        tone: ShapeArtworkTone::Pink,
        tone_css: "pink",
    },
    CarouselNote {
        title: "Follow a thread",
        detail: "One useful connection is worth keeping close.",
        prompt: "Link a new thought to something you already know. Let the line lead somewhere.",
        shape: SignatureShape::RibbonSoft,
        alternate: SignatureShape::SeedWing,
        tone: ShapeArtworkTone::Blue,
        tone_css: "blue",
    },
    CarouselNote {
        title: "Keep the useful bits",
        detail: "Not everything needs to stay. Keep what makes a difference.",
        prompt: "Collect three details you might otherwise forget. Give each a reason to return.",
        shape: SignatureShape::ScallopedSquare,
        alternate: SignatureShape::Cushion,
        tone: ShapeArtworkTone::Yellow,
        tone_css: "yellow",
    },
    CarouselNote {
        title: "Try something small",
        detail: "A first version is a place to start, not a promise to finish.",
        prompt: "Choose a tiny experiment. Make it simple enough to try before tomorrow.",
        shape: SignatureShape::SeedWing,
        alternate: SignatureShape::Petal7,
        tone: ShapeArtworkTone::Olive,
        tone_css: "olive",
    },
];

fn carousel_presentation(value: &str) -> CarouselPresentation {
    match value {
        "story" => CarouselPresentation::Story,
        "index" => CarouselPresentation::Index,
        _ => CarouselPresentation::Shelf,
    }
}

#[component]
fn CarouselNoteCard(
    note: CarouselNote,
    index: usize,
    saved: bool,
    on_save: Callback<()>,
) -> Element {
    let mut engaged = use_signal(|| false);
    let current_shape = if engaged() {
        note.alternate
    } else {
        note.shape
    };
    let rotation = if engaged() { 8.0 } else { -6.0 };
    let button_label = if saved {
        format!("Unsave {}", note.title)
    } else {
        format!("Save {}", note.title)
    };
    rsx! {
        article {
            class: "v-carousel-note",
            "data-tone": note.tone_css,
            onpointerenter: move |e: PointerEvent| {
                if e.data().pointer_type() != "touch" {
                    engaged.set(true);
                }
            },
            onpointerleave: move |_| engaged.set(false),
            onfocusin: move |_| engaged.set(true),
            onfocusout: move |_| engaged.set(false),
            div { class: "v-carousel-note__art", aria_hidden: "true",
                span { class: "v-carousel-note__edition", "FIELD NOTE / 0{index + 1}" }
                span { class: "v-carousel-note__orbit" }
                ShapeArtwork {
                    name: current_shape,
                    tone: note.tone,
                    rotation,
                    shadow: false,
                    echo: true,
                    echo_angle: 12.0,
                }
            }
            div { class: "v-carousel-note__body",
                div {
                    p { class: "v-carousel-note__kicker", "A thought to take with you" }
                    h3 { "{note.title}" }
                    p { "{note.detail}" }
                    p { class: "v-carousel-note__prompt", "{note.prompt}" }
                }
                Button {
                    variant: if saved { ButtonVariant::Secondary } else { ButtonVariant::Outline },
                    aria_label: button_label,
                    "aria-pressed": if saved { "true" } else { "false" },
                    "data-stable-hit": "",
                    onclick: move |_| on_save.call(()),
                    Icon { icon: if saved { icons::CHECK } else { icons::BOOKMARK }, size: IconSize::Sm }
                    span { if saved { "Kept" } else { "Keep this idea" } }
                }
            }
        }
    }
}

#[component]
fn CarouselDemo(config: PreviewConfig, compact: bool) -> Element {
    let mut index = use_signal(|| 0usize);
    let mut saved = use_signal(Vec::<usize>::new);
    let presentation = carousel_presentation(&config.variant);
    let saved_count = saved().len();
    let idea_word = if saved_count == 1 { "idea" } else { "ideas" };

    if compact {
        return rsx! {
            Carousel {
                aria_label: "Field notes to keep",
                presentation: Some(presentation),
                class: "v-carousel-example",
                on_index_change: move |next| index.set(next),
                CarouselContent {
                    scrollbar: true,
                    aria_label: "Field note slides",
                    for (i, note) in CAROUSEL_NOTES.iter().enumerate() {
                        CarouselItem {
                            key: "{note.title}",
                            aria_label: format!("{} of {}: {}", i + 1, CAROUSEL_NOTES.len(), note.title),
                            CarouselNoteCard {
                                note: *note,
                                index: i,
                                saved: saved().contains(&i),
                                on_save: move |()| {
                                    let mut list = saved.write();
                                    if let Some(pos) = list.iter().position(|&item| item == i) {
                                        list.remove(pos);
                                    } else {
                                        list.push(i);
                                    }
                                },
                            }
                        }
                    }
                }
                CarouselNavigation {
                    CarouselDots {
                        aria_label: "Choose an idea",
                        if presentation == CarouselPresentation::Index {
                            for (i, note) in CAROUSEL_NOTES.iter().enumerate() {
                                CarouselDot {
                                    key: "{note.title}",
                                    index: i,
                                    class: "v-carousel-example__thumbnail",
                                    ShapeMorph {
                                        name: note.shape,
                                        style: format!("color:var(--v-{})", note.tone_css),
                                    }
                                    span { "{note.title}" }
                                }
                            }
                        }
                    }
                    CarouselPrevious {}
                    CarouselNext {}
                }
            }
        };
    }

    rsx! {
        Carousel {
            aria_label: "Field notes to keep",
            presentation: Some(presentation),
            class: "v-carousel-example",
            on_index_change: move |next| index.set(next),
            header { class: "v-carousel-example__intro",
                div {
                    p { "The little collection" }
                    h3 { "Ideas worth a second look." }
                }
                span { aria_hidden: "true",
                    "0{index() + 1}"
                    small { "/ 0{CAROUSEL_NOTES.len()}" }
                }
            }
            CarouselContent {
                scrollbar: true,
                aria_label: "Field note slides",
                for (i, note) in CAROUSEL_NOTES.iter().enumerate() {
                    CarouselItem {
                        key: "{note.title}",
                        aria_label: format!("{} of {}: {}", i + 1, CAROUSEL_NOTES.len(), note.title),
                        CarouselNoteCard {
                            note: *note,
                            index: i,
                            saved: saved().contains(&i),
                            on_save: move |()| {
                                let mut list = saved.write();
                                if let Some(pos) = list.iter().position(|&item| item == i) {
                                    list.remove(pos);
                                } else {
                                    list.push(i);
                                }
                            },
                        }
                    }
                }
            }
            CarouselNavigation {
                CarouselDots {
                    aria_label: "Choose an idea",
                    if presentation == CarouselPresentation::Index {
                        for (i, note) in CAROUSEL_NOTES.iter().enumerate() {
                            CarouselDot {
                                key: "{note.title}",
                                index: i,
                                class: "v-carousel-example__thumbnail",
                                ShapeMorph {
                                    name: note.shape,
                                    style: format!("color:var(--v-{})", note.tone_css),
                                }
                                span { "{note.title}" }
                            }
                        }
                    }
                }
                CarouselPrevious {}
                CarouselNext {}
            }
            footer { class: "v-carousel-example__footer",
                p { "Swipe, scroll sideways or use the arrows." }
                p { role: "status",
                    "Idea {index() + 1} of {CAROUSEL_NOTES.len()} · {saved_count} {idea_word} kept in this example."
                }
            }
        }
    }
}

fn carousel_code(config: &PreviewConfig) -> String {
    let pres = match config.variant.as_str() {
        "story" => "CarouselPresentation::Story",
        "index" => "CarouselPresentation::Index",
        _ => "CarouselPresentation::Shelf",
    };
    format!(
        r#"let mut index = use_signal(|| 0usize);
let slides = ["Make space", "Follow a thread", "Keep the useful bits", "Try something small"];
rsx! {{
    Carousel {{
        aria_label: "Field notes to keep",
        presentation: {pres},
        class: "v-carousel-example",
        on_index_change: move |next| index.set(next),
        CarouselContent {{
            scrollbar: true,
            for slide in slides {{
                CarouselItem {{ key: "{{slide}}",
                    Card {{ "{{slide}}" }}
                }}
            }}
        }}
        CarouselNavigation {{
            CarouselDots {{}}
            CarouselPrevious {{}}
            CarouselNext {{}}
        }}
    }}
}}"#
    )
}

// ---------------------------------------------------------------------------
// 5. Dock
// ---------------------------------------------------------------------------

fn dock_variant(value: &str) -> DockVariant {
    match value {
        "shelf" => DockVariant::Shelf,
        "rail" => DockVariant::Rail,
        _ => DockVariant::Glass,
    }
}

fn dock_item_size(value: &str, compact: bool) -> f64 {
    if compact {
        return 32.0;
    }
    match value {
        "sm" => 36.0,
        "lg" => 56.0,
        _ => 44.0,
    }
}

fn dock_magnification(value: &str) -> f64 {
    match value {
        "subtle" => 1.25,
        "none" => 1.0,
        _ => 1.55,
    }
}

fn build_dock_items(on_receipt: Callback<String>, compact: bool) -> Vec<DockItem> {
    let mut items = vec![
        DockItem {
            value: "focus".to_string(),
            label: "Focus".to_string(),
            icon: rsx! { Icon { icon: icons::SPARKLES, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: None,
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Focus is open.".to_string());
            })),
        },
        DockItem {
            value: "work".to_string(),
            label: "Work".to_string(),
            icon: rsx! { Icon { icon: icons::BRIEFCASE, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: None,
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Work is open.".to_string());
            })),
        },
        DockItem {
            value: "memory".to_string(),
            label: "Memory".to_string(),
            icon: rsx! { Icon { icon: icons::BRAIN, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: Some(rsx! { "4" }),
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Memory is open.".to_string());
            })),
        },
        DockItem {
            value: "settings".to_string(),
            label: "Settings".to_string(),
            icon: rsx! { Icon { icon: icons::SETTINGS_2, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: None,
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Settings is open.".to_string());
            })),
        },
    ];
    if !compact {
        items.insert(
            2,
            DockItem {
                value: "automations".to_string(),
                label: "Automations".to_string(),
                icon: rsx! { Icon { icon: icons::BOT, feedback: false, "aria-hidden": "true" } },
                disabled: true,
                badge: None,
                on_select: Some(Callback::new(move |_| {
                    on_receipt.call("Automations is open.".to_string());
                })),
            },
        );
    }
    items
}

#[component]
fn DockDemo(config: PreviewConfig, compact: bool) -> Element {
    let mut active = use_signal(|| "focus".to_string());
    let mut receipt = use_signal(|| "Focus is open.".to_string());
    let variant = dock_variant(&config.variant);
    let item_size = dock_item_size(&config.size, compact);
    let magnification = dock_magnification(config.extra("appearance"));

    let on_receipt = use_callback(move |next: String| {
        receipt.set(next);
    });
    let on_value_change = use_callback(move |next: String| {
        active.set(next);
    });

    let align = if variant == DockVariant::Rail {
        "align-items:start"
    } else {
        "align-items:center"
    };

    rsx! {
        div { style: "display:flex;flex-direction:column;{align};gap:var(--s-3);width:100%;max-width:460px;min-width:0",
            div { style: "max-width:100%;min-width:0",
                Dock {
                    items: build_dock_items(on_receipt, compact),
                    variant,
                    value: active,
                    on_value_change,
                    item_size,
                    magnification,
                    aria_label: "Workspace dock",
                }
            }
            if !compact {
                p {
                    role: "status",
                    "aria-live": "polite",
                    style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                    "{receipt}"
                }
            }
        }
    }
}

fn dock_code(config: &PreviewConfig) -> String {
    let variant = match config.variant.as_str() {
        "shelf" => "DockVariant::Shelf",
        "rail" => "DockVariant::Rail",
        _ => "DockVariant::Glass",
    };
    let item_size = dock_item_size(&config.size, false);
    let mag = dock_magnification(config.extra("appearance"));
    format!(
        r#"let mut active = use_signal(|| "focus".to_string());
rsx! {{
    Dock {{
        items,
        variant: {variant},
        value: active,
        on_value_change: move |next| active.set(next),
        item_size: {item_size:.1},
        magnification: {mag:.2},
        aria_label: "Workspace dock",
    }}
}}"#
    )
}

// ---------------------------------------------------------------------------
// 6. LivingLink
// ---------------------------------------------------------------------------

fn link_treatment(value: &str) -> LivingLinkTreatment {
    match value {
        "underline-start" => LivingLinkTreatment::UnderlineStart,
        "underline-end" => LivingLinkTreatment::UnderlineEnd,
        "underline-center" => LivingLinkTreatment::UnderlineCenter,
        "wash-up" => LivingLinkTreatment::WashUp,
        "wash-across" => LivingLinkTreatment::WashAcross,
        _ => LivingLinkTreatment::Contour,
    }
}

fn link_tone(value: &str) -> LivingLinkTone {
    match value {
        "pink" => LivingLinkTone::Pink,
        "olive" => LivingLinkTone::Olive,
        "yellow" => LivingLinkTone::Yellow,
        _ => LivingLinkTone::Blue,
    }
}

fn link_direction(value: &str) -> LivingLinkDirection {
    match value {
        "forward" => LivingLinkDirection::Forward,
        _ => LivingLinkDirection::UpRight,
    }
}

#[component]
fn LivingLinkDemo(config: PreviewConfig, compact: bool) -> Element {
    let mut clicks = use_signal(|| 0usize);
    let treatment = link_treatment(&config.variant);
    let tone = link_tone(config.extra("tone"));
    let direction = link_direction(config.extra("appearance"));
    let disabled = config.extra("secondary") == "disabled";

    let label = if direction == LivingLinkDirection::Forward {
        "Next chapter"
    } else {
        "Read the essay"
    };

    rsx! {
        div { style: "display:grid;justify-items:center;gap:var(--s-2);min-width:0",
            LivingLink {
                href: "#living-link-demo",
                treatment,
                tone,
                direction,
                disabled,
                onclick: move |e: MouseEvent| {
                    e.prevent_default();
                    clicks.set(clicks() + 1);
                },
                "{label}"
            }
            if !compact && clicks() > 0 {
                span {
                    role: "status",
                    style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                    "Activated {clicks()} time(s)"
                }
            }
        }
    }
}

fn living_link_code(config: &PreviewConfig) -> String {
    let treatment = match config.variant.as_str() {
        "underline-start" => "LivingLinkTreatment::UnderlineStart",
        "underline-end" => "LivingLinkTreatment::UnderlineEnd",
        "underline-center" => "LivingLinkTreatment::UnderlineCenter",
        "wash-up" => "LivingLinkTreatment::WashUp",
        "wash-across" => "LivingLinkTreatment::WashAcross",
        _ => "LivingLinkTreatment::Contour",
    };
    let tone = match config.extra("tone") {
        "pink" => "LivingLinkTone::Pink",
        "olive" => "LivingLinkTone::Olive",
        "yellow" => "LivingLinkTone::Yellow",
        _ => "LivingLinkTone::Blue",
    };
    let direction = if config.extra("appearance") == "forward" {
        "LivingLinkDirection::Forward"
    } else {
        "LivingLinkDirection::UpRight"
    };
    let disabled_line = if config.extra("secondary") == "disabled" {
        "\n        disabled: true,"
    } else {
        ""
    };
    format!(
        r#"rsx! {{
    LivingLink {{
        href: "/docs/getting-started",
        treatment: {treatment},
        tone: {tone},
        direction: {direction},{disabled_line}
        "Read the essay"
    }}
}}"#
    )
}

// ---------------------------------------------------------------------------
// 7. Pagination
// ---------------------------------------------------------------------------

fn pagination_appearance(value: &str) -> PaginationAppearance {
    match value {
        "chapter" => PaginationAppearance::Chapter,
        "jump" => PaginationAppearance::Jump,
        _ => PaginationAppearance::Pages,
    }
}

fn pagination_total(value: &str, compact: bool) -> usize {
    if compact {
        return 5;
    }
    match value {
        "5" => 5,
        "24" => 24,
        _ => 12,
    }
}

#[component]
fn PaginationDemo(config: PreviewConfig, compact: bool) -> Element {
    let appearance = pagination_appearance(&config.variant);
    let total = pagination_total(config.extra("secondary"), compact);
    let mut page = use_signal(|| 2usize);
    let clamped = page().clamp(1, total);

    rsx! {
        div { style: "display:grid;justify-items:center;gap:var(--s-2);width:100%;max-width:560px;min-width:0",
            Pagination {
                page: clamped,
                total_pages: Some(total),
                appearance,
                aria_label: "Example pages",
                on_page_change: move |next| page.set(next),
            }
            if !compact {
                p {
                    role: "status",
                    style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2);font-variant-numeric:tabular-nums",
                    "Showing page {clamped} of {total}"
                }
            }
        }
    }
}

fn pagination_code(config: &PreviewConfig) -> String {
    let appearance = match config.variant.as_str() {
        "chapter" => "PaginationAppearance::Chapter",
        "jump" => "PaginationAppearance::Jump",
        _ => "PaginationAppearance::Pages",
    };
    let total = pagination_total(config.extra("secondary"), false);
    format!(
        r#"let mut page = use_signal(|| 2usize);
rsx! {{
    Pagination {{
        page,
        total_pages: {total},
        appearance: {appearance},
        on_page_change: move |next| page.set(next),
    }}
}}"#
    )
}

// ---------------------------------------------------------------------------
// 8. ReadingTrail
// ---------------------------------------------------------------------------

fn trail_presentation(value: &str) -> ReadingTrailPresentation {
    match value {
        "bookmark" => ReadingTrailPresentation::Bookmark,
        "overview" => ReadingTrailPresentation::Overview,
        _ => ReadingTrailPresentation::Spine,
    }
}

#[component]
fn ReadingTrailDemo(config: PreviewConfig, compact: bool) -> Element {
    let prefix = use_hook(|| next_demo_id("demo-trail"));
    let presentation = trail_presentation(&config.variant);
    let panel_id = format!("{prefix}-panel");

    let items = vec![
        ReadingTrailItem {
            id: format!("{prefix}-notice"),
            label: rsx! { "Notice what matters" },
            description: Some(rsx! { "Start with one useful detail." }),
        },
        ReadingTrailItem {
            id: format!("{prefix}-connect"),
            label: rsx! { "Make a connection" },
            description: Some(rsx! { "Give the thought some context." }),
        },
        ReadingTrailItem {
            id: format!("{prefix}-return"),
            label: rsx! { "Leave a way back" },
            description: Some(rsx! { "Keep the next step in sight." }),
        },
    ];

    let sections = [
        (
            format!("{prefix}-notice"),
            "01",
            "Notice what matters",
            "A useful note starts with something specific: a question, an observation, or a small detail you want to keep.",
        ),
        (
            format!("{prefix}-connect"),
            "02",
            "Make a connection",
            "Ideas become more useful when they find one another. Link each thought to a project, question, or decision.",
        ),
        (
            format!("{prefix}-return"),
            "03",
            "Leave a way back",
            "Finish with one clear next step. A gentle trail back turns passing thoughts into work you can continue.",
        ),
    ];

    let panel_height = if compact { "120px" } else { "200px" };
    let sec_height = if compact { "116px" } else { "190px" };
    let panel_style = format!(
        "height:{panel_height};overflow:auto;scroll-padding-block-start:16px;border:1px solid var(--v-border);border-radius:var(--r-card);background:var(--v-canvas);min-width:0"
    );

    if compact {
        return rsx! {
            div { style: "display:grid;gap:var(--s-2);width:100%;min-width:0",
                ReadingTrail {
                    presentation: Some(presentation),
                    items,
                    scroll_root: Some(panel_id.clone()),
                    label: "In this note",
                }
                div {
                    id: "{panel_id}",
                    role: "region",
                    "aria-label": "Compact demo article",
                    tabindex: "0",
                    style: "{panel_style}",
                    for (idx, (id, num, title, text)) in sections.iter().enumerate() {
                        section {
                            key: "{id}",
                            id: "{id}",
                            style: if idx + 1 == sections.len() {
                                format!("min-height:{sec_height};padding:var(--s-3);box-sizing:border-box")
                            } else {
                                format!("min-height:{sec_height};padding:var(--s-3);border-bottom:1px dashed var(--v-border);box-sizing:border-box")
                            },
                            span { style: "font-family:var(--font-mono);font-size:var(--fs-caps);color:var(--v-text-2)", "{num}" }
                            h4 { style: "margin:var(--s-1) 0;font-size:var(--fs-small);font-weight:var(--fw-semibold)", "{title}" }
                            p { style: "margin:0;font-size:var(--fs-caps);color:var(--v-text-2);line-height:1.45", "{text}" }
                        }
                    }
                }
            }
        };
    }

    rsx! {
        div {
            class: "v-reading-example",
            "data-presentation": config.variant.as_str(),
            style: "width:100%;max-width:720px;min-width:0",
            div { class: "v-reading-example__layout",
                ReadingTrail {
                    presentation: Some(presentation),
                    items,
                    scroll_root: Some(panel_id.clone()),
                    label: "In this note",
                }
                div {
                    id: "{panel_id}",
                    role: "region",
                    "aria-label": "Example article",
                    tabindex: "0",
                    style: "{panel_style}",
                    for (idx, (id, num, title, text)) in sections.iter().enumerate() {
                        section {
                            key: "{id}",
                            id: "{id}",
                            style: if idx + 1 == sections.len() {
                                format!("min-height:{sec_height};padding:var(--s-4) var(--s-5);box-sizing:border-box")
                            } else {
                                format!("min-height:{sec_height};padding:var(--s-4) var(--s-5);border-bottom:1px dashed var(--v-border);box-sizing:border-box")
                            },
                            div { style: "display:flex;justify-content:space-between;align-items:center;margin-bottom:var(--s-2);font-size:var(--fs-caps);color:var(--v-text-2)",
                                span { "THE PRACTICE OF NOTICING" }
                                span { style: "font-family:var(--font-mono)", "{num}" }
                            }
                            h4 { style: "font-family:var(--font-display);font-size:var(--fs-title);margin:0 0 var(--s-2)", "{title}" }
                            p { style: "margin:0;font-size:var(--fs-control);line-height:1.6;color:var(--v-text-2);max-width:52ch", "{text}" }
                        }
                    }
                }
            }
        }
    }
}

fn reading_trail_code(config: &PreviewConfig) -> String {
    let pres = match config.variant.as_str() {
        "bookmark" => "ReadingTrailPresentation::Bookmark",
        "overview" => "ReadingTrailPresentation::Overview",
        _ => "ReadingTrailPresentation::Spine",
    };
    format!(
        r#"let items = vec![
    ReadingTrailItem {{
        id: "demo-trail-notice".to_owned(),
        label: rsx! {{ "Notice what matters" }},
        description: Some(rsx! {{ "Start with one useful detail." }}),
    }},
    ReadingTrailItem {{
        id: "demo-trail-connect".to_owned(),
        label: rsx! {{ "Make a connection" }},
        description: Some(rsx! {{ "Give the thought some context." }}),
    }},
];

rsx! {{
    ReadingTrail {{
        presentation: {pres},
        items,
        scroll_root: Some("demo-trail-panel".to_owned()),
        label: "In this note",
    }}
}}"#
    )
}

// ---------------------------------------------------------------------------
// 9. Sidebar
// ---------------------------------------------------------------------------

fn sidebar_appearance(value: &str) -> Option<SidebarAppearance> {
    match value {
        "folio" => Some(SidebarAppearance::Folio),
        "index" => Some(SidebarAppearance::Index),
        "drawer" => Some(SidebarAppearance::Drawer),
        _ => None,
    }
}

#[component]
fn SidebarDemo(config: PreviewConfig, compact: bool) -> Element {
    let initial_open = config.extra("appearance") != "collapsed";
    let mut open = use_signal(|| initial_open);
    let mut drawer_open = use_signal(|| false);
    let mut active = use_signal(|| "Notes".to_string());
    let mut draft = use_signal(|| "Leave a little space for an idea.".to_string());
    let mut long = use_signal(|| false);

    use_effect(use_reactive(&initial_open, move |next| {
        open.set(next);
    }));

    let appearance = sidebar_appearance(&config.variant);
    let is_drawer = config.variant == "drawer";
    let data_appearance = match config.variant.as_str() {
        "index" => "index",
        "drawer" => "drawer",
        "default" => "default",
        _ => "folio",
    };

    if compact {
        let frame_style = "height:220px;width:100%;max-width:620px;min-width:0;display:flex;overflow:hidden;border:1px solid var(--v-border);border-radius:var(--r-card);background:var(--v-canvas)";
        return rsx! {
            div { style: "{frame_style}",
                Sidebar {
                    open,
                    on_open_change: move |next| open.set(next),
                    appearance,
                    style: "height:100%;min-height:0;flex-shrink:0",
                    SidebarHeader {
                        span { class: "v-sidebar-example__seal", aria_hidden: "true",
                            Icon { icon: icons::BOOK_OPEN, style: "color:inherit" }
                        }
                        SidebarMenuLabel {
                            if config.variant == "index" { "Index" } else { "Notebook" }
                        }
                        SidebarTrigger {}
                    }
                    SidebarContent { aria_label: "Your notebook destinations",
                        SidebarMenuButton {
                            label: "Notes",
                            is_active: active() == "Notes",
                            r#as: move |slot: Slot| rsx! {
                                button { r#type: "button", ..slot.attributes, {slot.children} }
                            },
                            onclick: move |_| active.set("Notes".to_string()),
                            Icon { icon: icons::FILE_TEXT }
                            SidebarMenuLabel { "Notes" }
                            SidebarMenuBadge { "data-morph": "none", "aria-hidden": "true", "12" }
                        }
                        SidebarMenuButton {
                            label: "Ideas",
                            is_active: active() == "Ideas",
                            r#as: move |slot: Slot| rsx! {
                                button { r#type: "button", ..slot.attributes, {slot.children} }
                            },
                            onclick: move |_| active.set("Ideas".to_string()),
                            Icon { icon: icons::SPARKLES }
                            SidebarMenuLabel { "Ideas" }
                        }
                    }
                }
            }
        };
    }

    let mut entries = vec![
        ("Notes".to_string(), icons::FILE_TEXT, 12usize),
        ("Ideas".to_string(), icons::SPARKLES, 8usize),
        ("Archive".to_string(), icons::ARCHIVE, 24usize),
    ];
    if long() {
        for i in 1..=12 {
            entries.push((format!("Chapter {i:02}"), icons::BOOK_OPEN, i));
        }
    }

    let navigation = rsx! {
        SidebarContent { aria_label: "Your notebook destinations",
            SidebarGroupLabel { "Your space" }
            for (name, icon, count) in entries {
                {
                    let entry_key = name.clone();
                    let entry_label = name.clone();
                    let click_name = name.clone();
                    let is_active = active() == name;
                    rsx! {
                        SidebarMenuButton {
                            key: "{entry_key}",
                            is_active,
                            label: entry_label,
                            r#as: move |slot: Slot| rsx! {
                                button { r#type: "button", ..slot.attributes, {slot.children} }
                            },
                            onclick: move |_| {
                                active.set(click_name.clone());
                                if is_drawer {
                                    drawer_open.set(false);
                                }
                            },
                            Icon { icon }
                            SidebarMenuLabel { "{name}" }
                            SidebarMenuBadge { "data-morph": "none", "aria-hidden": "true", "{count}" }
                        }
                    }
                }
            }
        }
    };

    let rail = rsx! {
        Sidebar {
            appearance,
            open: if is_drawer {
                ariadyne_ui::Controlled::Value(true)
            } else {
                ariadyne_ui::Controlled::Signal(open.into())
            },
            on_open_change: move |next| open.set(next),
            "data-morph": if is_drawer { "none" } else { "both" },
            if !is_drawer {
                SidebarHeader {
                    span { class: "v-sidebar-example__seal", aria_hidden: "true",
                        Icon { icon: icons::BOOK_OPEN, style: "color:inherit" }
                    }
                    SidebarMenuLabel {
                        if config.variant == "index" { "Index" } else { "Notebook" }
                    }
                    SidebarTrigger {}
                }
            }
            if is_drawer {
                {navigation}
            } else {
                ScrollArea {
                    variant: ScrollAreaVariant::Plain,
                    class: "v-sidebar-example__scroll",
                    aria_label: "Notebook index",
                    scrollbar_size: Some(6.0),
                    {navigation}
                }
            }
            SidebarFooter {
                p { "A place for useful little things." }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| long.set(!long()),
                    if long() { "Short index" } else { "Full index" }
                    Icon { icon: if long() { icons::CHEVRON_UP } else { icons::CHEVRON_DOWN } }
                }
            }
        }
    };

    let canvas_copy = match active().as_str() {
        "Ideas" => "Catch the thought before it gets away.",
        "Archive" => "Good work, ready to return to.",
        _ => "Keep a little room for what comes next.",
    };

    rsx! {
        section {
            class: "v-sidebar-example",
            "data-appearance": data_appearance,
            aria_label: "Notebook workspace example",
            style: "min-width:0;box-sizing:border-box",
            header {
                span { "A QUIET PLACE TO BEGIN" }
                h3 { "Everything has its place." }
                p { "Folio gives the notebook room. Index keeps it close. Drawer brings it forward when you need it." }
            }
            div { class: "v-sidebar-example__stage",
                if !is_drawer {
                    {rail.clone()}
                }
                article {
                    if is_drawer {
                        MotionDrawer {
                            title: "Your notebook".to_string(),
                            description: Some("Choose a destination. Your draft stays where you left it.".to_string()),
                            width: Some(320.0),
                            variant: MotionDrawerVariant::Floating,
                            side: MotionDrawerSide::Start,
                            open: drawer_open,
                            on_open_change: move |next| drawer_open.set(next),
                            button_opening_variants: ButtonOpeningVariant::Stay,
                            trigger_label: "Open notebook navigation".to_string(),
                            {rail}
                        }
                    }
                    div { class: "v-sidebar-example__canvas",
                        span { "LOCAL WORKSPACE PREVIEW" }
                        h4 { "{active}" }
                        p { "{canvas_copy}" }
                        label { class: "v-sidebar-example__draft",
                            "Workspace draft"
                            Input {
                                aria_label: "Workspace draft",
                                value: draft,
                                oninput: move |e: FormEvent| draft.set(e.value()),
                                appearance: FieldAppearance::Editorial,
                            }
                        }
                    }
                }
            }
            p { role: "status",
                "Current destination: {active}. Draft retained locally in this example."
            }
        }
    }
}

fn sidebar_code(config: &PreviewConfig) -> String {
    let appearance_line = match config.variant.as_str() {
        "folio" => "\n        appearance: SidebarAppearance::Folio,",
        "index" => "\n        appearance: SidebarAppearance::Index,",
        "drawer" => "\n        appearance: SidebarAppearance::Drawer,",
        _ => "",
    };
    let default_open = if config.extra("appearance") == "collapsed" {
        "false"
    } else {
        "true"
    };
    if config.variant == "drawer" {
        return r#"rsx! {
    MotionDrawer {
        title: "Your notebook".to_string(),
        description: Some("Choose a destination. Your draft stays where you left it.".to_string()),
        width: Some(320.0),
        variant: MotionDrawerVariant::Floating,
        side: MotionDrawerSide::Start,
        button_opening_variants: ButtonOpeningVariant::Stay,
        trigger_label: "Open notebook navigation".to_string(),
        Sidebar {
            appearance: SidebarAppearance::Drawer,
            open: true,
            SidebarContent {
                aria_label: "Your notebook destinations",
                SidebarGroupLabel { "Your space" }
                SidebarMenuButton {
                    is_active: true,
                    label: "Notes",
                    Icon { icon: icons::FILE_TEXT }
                    SidebarMenuLabel { "Notes" }
                    SidebarMenuBadge { "12" }
                }
            }
        }
    }
}"#
        .to_string();
    }
    format!(
        r#"rsx! {{
    section {{ class: "v-sidebar-example", "data-appearance": "{}",
        div {{ class: "v-sidebar-example__stage",
            Sidebar {{{appearance_line}
                default_open: {default_open},
                SidebarHeader {{
                    span {{ class: "v-sidebar-example__seal", aria_hidden: "true",
                        Icon {{ icon: icons::BOOK_OPEN }}
                    }}
                    SidebarMenuLabel {{ "Notebook" }}
                    SidebarTrigger {{}}
                }}
                ScrollArea {{
                    variant: ScrollAreaVariant::Plain,
                    class: "v-sidebar-example__scroll",
                    aria_label: "Notebook index",
                    scrollbar_size: Some(6.0),
                    SidebarContent {{
                        aria_label: "Your notebook destinations",
                        SidebarGroupLabel {{ "Your space" }}
                        SidebarMenuButton {{
                            is_active: true,
                            label: "Notes",
                            Icon {{ icon: icons::FILE_TEXT }}
                            SidebarMenuLabel {{ "Notes" }}
                            SidebarMenuBadge {{ "12" }}
                        }}
                    }}
                }}
                SidebarFooter {{
                    p {{ "A place for useful little things." }}
                }}
            }}
        }}
    }}
}}"#,
        config.variant
    )
}

// ---------------------------------------------------------------------------
// 10. ScrollArea
// ---------------------------------------------------------------------------

fn scroll_area_variant(value: &str) -> ScrollAreaVariant {
    match value {
        "ink" => ScrollAreaVariant::Ink,
        "plain" => ScrollAreaVariant::Plain,
        _ => ScrollAreaVariant::Default,
    }
}

fn scrollbar_variant(value: &str) -> ScrollbarVariant {
    match value {
        "rounded" => ScrollbarVariant::Rounded,
        "minimal" => ScrollbarVariant::Minimal,
        _ => ScrollbarVariant::Organic,
    }
}

fn scrollbar_size(value: &str) -> f64 {
    match value {
        "sm" => 4.0,
        "lg" => 10.0,
        _ => 6.0,
    }
}

fn scrollbar_color(value: &str) -> Option<String> {
    match value {
        "blue" => Some("var(--v-blue)".to_string()),
        "pink" => Some("var(--v-pink)".to_string()),
        "olive" => Some("var(--v-olive)".to_string()),
        _ => None,
    }
}

#[component]
fn ScrollAreaDemo(config: PreviewConfig, compact: bool) -> Element {
    let variant = scroll_area_variant(&config.variant);
    let thumb_variant = scrollbar_variant(config.extra("appearance"));
    let thumb_size = scrollbar_size(&config.size);
    let thumb_color = scrollbar_color(config.extra("tone"));
    let axis = config.extra("secondary");
    let horizontal = matches!(axis, "horizontal" | "both");
    let label = match axis {
        "horizontal" => "Horizontal field notes",
        "both" => "Two-way field notes",
        _ => "Scrollable field notes",
    };
    let row_width = if axis == "both" { "640px" } else { "auto" };
    let height = if compact { "150px" } else { "220px" };
    let container_style = format!("height:{height};width:100%;max-width:460px;min-width:0");
    let row_count = if compact { 10 } else { 16 };

    rsx! {
        ScrollArea {
            variant,
            scrollbar_size: Some(thumb_size),
            scrollbar_color: thumb_color,
            scrollbar_variant: Some(thumb_variant),
            style: "{container_style}",
            aria_label: label,
            viewport_wrapper: move |viewport| rsx! {
                {viewport}
                if horizontal {
                    ScrollBar { orientation: ScrollOrientation::Horizontal }
                }
            },
            if axis == "horizontal" {
                div { style: "display:flex;align-items:center;gap:var(--s-4);width:max-content;padding:var(--s-4)",
                    for i in 1..=10 {
                        div {
                            key: "{i}",
                            style: "min-width:140px;padding:var(--s-3) var(--s-4);border:1px solid var(--v-border);border-radius:var(--r-card-sm);background:var(--v-paper);white-space:nowrap",
                            "Note card {i}"
                        }
                    }
                }
            } else {
                for i in 1..=row_count {
                    p {
                        key: "{i}",
                        style: "min-width:{row_width};margin:0;padding:var(--s-2) var(--s-3);border-bottom:1px solid color-mix(in srgb, var(--v-border) 50%, transparent);font-size:var(--fs-small)",
                        "Small discovery {i} — a quiet note worth keeping for later."
                    }
                }
            }
        }
    }
}

fn scroll_area_code(config: &PreviewConfig) -> String {
    let variant = match config.variant.as_str() {
        "ink" => "ScrollAreaVariant::Ink",
        "plain" => "ScrollAreaVariant::Plain",
        _ => "ScrollAreaVariant::Default",
    };
    let thumb_variant = match config.extra("appearance") {
        "rounded" => "ScrollbarVariant::Rounded",
        "minimal" => "ScrollbarVariant::Minimal",
        _ => "ScrollbarVariant::Organic",
    };
    let thumb_size = scrollbar_size(&config.size);
    let color_line = scrollbar_color(config.extra("tone"))
        .map(|c| format!("\n        scrollbar_color: \"{c}\".to_string(),"))
        .unwrap_or_default();
    let axis = config.extra("secondary");
    let label = match axis {
        "horizontal" => "Horizontal field notes",
        "both" => "Two-way field notes",
        _ => "Scrollable field notes",
    };
    let rail = if matches!(axis, "horizontal" | "both") {
        r#"
        viewport_wrapper: move |viewport| rsx! {
            {viewport}
            ScrollBar { orientation: ScrollOrientation::Horizontal }
        },"#
    } else {
        ""
    };
    let content = match axis {
        "horizontal" => {
            r#"div { style: "display:flex;gap:var(--s-4);width:max-content",
            for i in 1..=10 {
                span { key: "{i}", style: "min-width:140px", "Note card {i}" }
            }
        }"#
        }
        "both" => {
            r#"for i in 1..=16 {
            p { key: "{i}", style: "min-width:640px", "Small discovery {i}." }
        }"#
        }
        _ => {
            r#"for i in 1..=16 {
            p { key: "{i}", "Small discovery {i}." }
        }"#
        }
    };
    format!(
        r#"rsx! {{
    ScrollArea {{
        variant: {variant},
        scrollbar_size: {thumb_size:.1},{color_line}
        scrollbar_variant: {thumb_variant},
        style: "height:220px;width:100%;max-width:460px",
        aria_label: "{label}",{rail}
        {content}
    }}
}}"#
    )
}
