use ariadyne_ui::ui::{icons, *};
use dioxus::prelude::*;

const FACES: [IconData; 8] = [
    icons::CAMERA,
    icons::HEART,
    icons::ARROW_RIGHT,
    icons::CHECK,
    icons::MENU,
    icons::A_ARROW_DOWN,
    icons::FILE_TEXT,
    icons::CHART_PIE,
];
const TONES: [IconTone; 5] = [
    IconTone::Current,
    IconTone::Pink,
    IconTone::Blue,
    IconTone::Olive,
    IconTone::Yellow,
];
/// One of each way to move.
const MOVING: [IconData; 16] = [
    icons::SEARCH,
    icons::BELL,
    icons::DOWNLOAD,
    icons::TRASH,
    icons::SETTINGS,
    icons::PLUS,
    icons::HEART,
    icons::CLOCK,
    icons::ROCKET,
    icons::GEM,
    icons::MIC,
    icons::LEAF,
    icons::MESSAGE_SQUARE,
    icons::WIFI,
    icons::MOVE_LEFT,
    icons::AXE,
];

#[component]
pub fn Specimen() -> Element {
    let mut drawing = use_signal(|| false);
    let mut playing = use_signal(|| false);
    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-bottom:16px";
    rsx! {
        div { style: row,
            Icon { icon: icons::SEARCH, size: IconSize::Sm }
            Icon { icon: icons::SEARCH }
            Icon { icon: icons::SEARCH, size: IconSize::Lg }
            Icon { icon: icons::SEARCH, size: IconSize::Lg, stroke_width: 3.0, color: "var(--v-brand)" }
        }
        for treatment in [IconTreatment::Outline, IconTreatment::Duotone, IconTreatment::Organic] {
            div { style: row,
                for (icon , tone) in FACES.into_iter().zip(TONES.into_iter().cycle()) {
                    Icon { icon, treatment, tone, size: IconSize::Lg }
                }
            }
        }
        div { style: row,
            Disk { Icon { icon: icons::LEAF } }
            Disk { variant: DiskVariant::Pink, size: DiskSize::Sm, Icon { icon: icons::LEAF } }
            Disk { variant: DiskVariant::Yellow, size: DiskSize::Lg, Icon { icon: icons::LEAF } }
            Disk { variant: DiskVariant::Olive, Icon { icon: icons::LEAF } }
            Disk { variant: DiskVariant::Blue, Icon { icon: icons::LEAF } }
            Disk { variant: DiskVariant::Ink, Icon { icon: icons::LEAF } }
            Disk { variant: DiskVariant::Cream, Icon { icon: icons::LEAF } }
            Disk { variant: DiskVariant::Beige, Icon { icon: icons::LEAF } }
        }
        div { style: row,
            IconButton { id: "plain", aria_label: "Add", Icon { icon: icons::PLUS } }
            IconButton { variant: IconButtonVariant::Dashed, aria_label: "Add", Icon { icon: icons::PLUS } }
            IconButton { variant: IconButtonVariant::Ink, size: IconButtonSize::Sm, aria_label: "Add", Icon { icon: icons::PLUS } }
            IconButton { id: "pink", variant: IconButtonVariant::Pink, size: IconButtonSize::Lg, aria_label: "Add", Icon { icon: icons::DOWNLOAD } }
            IconButton { variant: IconButtonVariant::Beige, size: IconButtonSize::Xl, aria_label: "Add", Icon { icon: icons::PLUS } }
            IconButton { variant: IconButtonVariant::Cream, aria_label: "Add", Icon { icon: icons::PLUS } }
            IconButton { disabled: true, aria_label: "Add", Icon { icon: icons::PLUS } }
        }
        div { style: row,
            for icon in MOVING {
                button { "data-moves": "", Icon { icon, size: IconSize::Lg } }
            }
            button { "data-moves": "",
                Icon { icon: icons::DOWNLOAD, treatment: IconTreatment::Organic, size: IconSize::Lg }
            }
            button { "data-moves": "", disabled: true, Icon { icon: icons::BELL } }
            button { "data-moves": "", Icon { icon: icons::BELL, feedback: false } }
            button { "data-moves": "",
                Icon { icon: icons::BELL, feedback_duration: 0.3, feedback_ease: IconEase::Linear }
            }
        }
        div { style: row,
            button { id: "draw", onclick: move |_| drawing.toggle(),
                Icon { icon: icons::CAMERA, size: IconSize::Lg, draw: drawing() }
            }
            IconButton { id: "swap", aria_label: "Play", onclick: move |_| playing.toggle(),
                Icon { icon: if playing() { icons::PAUSE } else { icons::PLAY } }
            }
        }
    }
}
