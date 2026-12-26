use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const PORTRAITS: [&str; 3] = [
    "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22160%22%20height%3D%22160%22%20viewBox%3D%220%200%20160%20160%22%3E%3Crect%20width%3D%22160%22%20height%3D%22160%22%20fill%3D%22%23F2D9D3%22%2F%3E%3Cpath%20d%3D%22M-20%20166C4%2060%2073%20154%20181%2040L180%20180Z%22%20fill%3D%22%23A2BFCC%22%2F%3E%3Cpath%20d%3D%22M34%2090C0%2059%2049%2027%2085%2042C102%208%20140%2033%20127%2076C165%2092%20141%20144%20105%20123C77%20164%2030%20139%2034%2090Z%22%20fill%3D%22%23EDB4C4%22%2F%3E%3Cpath%20d%3D%22M43%20113C67%2075%20102%20101%20121%2060%22%20fill%3D%22none%22%20stroke%3D%22%23292D32%22%20stroke-width%3D%222%22%2F%3E%3Ccircle%20cx%3D%2252%22%20cy%3D%2248%22%20r%3D%226%22%20fill%3D%22%23292D32%22%2F%3E%3C%2Fsvg%3E",
    "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22160%22%20height%3D%22160%22%20viewBox%3D%220%200%20160%20160%22%3E%3Crect%20width%3D%22160%22%20height%3D%22160%22%20fill%3D%22%23DEE6CC%22%2F%3E%3Cpath%20d%3D%22M-20%20166C4%2060%2073%20154%20181%2040L180%20180Z%22%20fill%3D%22%23E3BE67%22%2F%3E%3Cpath%20d%3D%22M34%2090C0%2059%2049%2027%2085%2042C102%208%20140%2033%20127%2076C165%2092%20141%20144%20105%20123C77%20164%2030%20139%2034%2090Z%22%20fill%3D%22%23AAC7D8%22%2F%3E%3Cpath%20d%3D%22M43%20113C67%2075%20102%20101%20121%2060%22%20fill%3D%22none%22%20stroke%3D%22%23292D32%22%20stroke-width%3D%222%22%2F%3E%3Ccircle%20cx%3D%2252%22%20cy%3D%2248%22%20r%3D%226%22%20fill%3D%22%23292D32%22%2F%3E%3C%2Fsvg%3E",
    "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22160%22%20height%3D%22160%22%20viewBox%3D%220%200%20160%20160%22%3E%3Crect%20width%3D%22160%22%20height%3D%22160%22%20fill%3D%22%23DBE4EF%22%2F%3E%3Cpath%20d%3D%22M-20%20166C4%2060%2073%20154%20181%2040L180%20180Z%22%20fill%3D%22%23DCB2C3%22%2F%3E%3Cpath%20d%3D%22M34%2090C0%2059%2049%2027%2085%2042C102%208%20140%2033%20127%2076C165%2092%20141%20144%20105%20123C77%20164%2030%20139%2034%2090Z%22%20fill%3D%22%23BAA586%22%2F%3E%3Cpath%20d%3D%22M43%20113C67%2075%20102%20101%20121%2060%22%20fill%3D%22none%22%20stroke%3D%22%23292D32%22%20stroke-width%3D%222%22%2F%3E%3Ccircle%20cx%3D%2252%22%20cy%3D%2248%22%20r%3D%226%22%20fill%3D%22%23292D32%22%2F%3E%3C%2Fsvg%3E",
];

const BROKEN_SRC: &str = "data:image/svg+xml,broken";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ImageMode {
    Artwork,
    Broken,
    Initials,
}

const VARIANTS: &[(AvatarVariant, &str)] = &[
    (AvatarVariant::Default, "MS"),
    (AvatarVariant::Square, "SQ"),
    (AvatarVariant::Pink, "PK"),
    (AvatarVariant::Yellow, "YL"),
    (AvatarVariant::Olive, "OL"),
    (AvatarVariant::Blue, "BL"),
    (AvatarVariant::Ink, "IN"),
];

#[component]
pub fn Specimen() -> Element {
    let mut art = use_signal(|| 0_usize);
    let mut mode = use_signal(|| ImageMode::Artwork);
    let mut edit_disabled = use_signal(|| false);

    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-bottom:20px";
    let stack = "display:grid;gap:8px;max-width:560px";

    let active_src = match mode() {
        ImageMode::Artwork => Some(PORTRAITS[art() % PORTRAITS.len()].to_string()),
        ImageMode::Broken => Some(BROKEN_SRC.to_string()),
        ImageMode::Initials => None,
    };

    let status_label = match mode() {
        ImageMode::Artwork => format!("Artwork {}", (art() % PORTRAITS.len()) + 1),
        ImageMode::Broken => "Broken image fallback".to_string(),
        ImageMode::Initials => "Initials fallback".to_string(),
    };

    rsx! {
        div { style: stack,
            div { style: row,
                for (variant , label) in VARIANTS.iter().copied() {
                    Avatar { variant, role: "img", aria_label: label,
                        AvatarFallback { "{label}" }
                    }
                }
            }
            div { style: row,
                Avatar { size: AvatarSize::Sm, variant: AvatarVariant::Pink, role: "img", aria_label: "Small",
                    AvatarFallback { "SM" }
                }
                Avatar { variant: AvatarVariant::Blue, role: "img", aria_label: "Default",
                    AvatarFallback { "DF" }
                }
                Avatar { size: AvatarSize::Default, variant: AvatarVariant::Olive, shape: AvatarShape::Circle, role: "img", aria_label: "Circle",
                    AvatarImage { src: PORTRAITS[0], alt: "" }
                    AvatarFallback { "CI" }
                }
                Avatar { size: AvatarSize::Default, variant: AvatarVariant::Yellow, shape: AvatarShape::Rounded, role: "img", aria_label: "Rounded",
                    AvatarImage { src: PORTRAITS[1], alt: "" }
                    AvatarFallback { "RD" }
                }
                Avatar { size: AvatarSize::Default, variant: AvatarVariant::Pink, shape: AvatarShape::Pebble, role: "img", aria_label: "Pebble",
                    AvatarImage { src: PORTRAITS[2], alt: "" }
                    AvatarFallback { "PB" }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:24px;align-items:center;margin-bottom:20px",
                AvatarWrapper { id: "editable-wrap",
                    Avatar { id: "editable-avatar", size: AvatarSize::Lg, variant: AvatarVariant::Pink, shape: AvatarShape::Circle, role: "img", aria_label: "Mira Sen",
                        if let Some(src) = active_src {
                            AvatarImage { src, alt: "" }
                        }
                        AvatarFallback { "MS" }
                    }
                    AvatarEdit {
                        id: "avatar-edit",
                        aria_label: "Change artwork",
                        disabled: edit_disabled(),
                        onclick: move |_| {
                            art.set(art() + 1);
                            mode.set(ImageMode::Artwork);
                        },
                        Icon { icon: icons::REFRESH, aria_hidden: "true" }
                    }
                }
                div { style: "display:grid;gap:12px",
                    AvatarGroup { id: "avatar-group", aria_label: "Participants",
                        Avatar { variant: AvatarVariant::Pink, role: "img", aria_label: "Mira Sen",
                            AvatarImage { src: PORTRAITS[0], alt: "" }
                            AvatarFallback { "MS" }
                        }
                        Avatar { variant: AvatarVariant::Yellow, role: "img", aria_label: "Dev Patel",
                            AvatarImage { src: PORTRAITS[1], alt: "" }
                            AvatarFallback { "DP" }
                        }
                        Avatar { variant: AvatarVariant::Blue, role: "img", aria_label: "Ira Shah",
                            AvatarFallback { "IS" }
                        }
                    }
                    AvatarHexGroup { id: "hex-group", aria_label: "Hexagonal group",
                        AvatarHex { "DP" }
                        AvatarHex { style: "--c:var(--v-pink)", "IS" }
                        AvatarHex { style: "--c:var(--v-olive)", "NA" }
                        AvatarMore { "+3" }
                    }
                }
            }
            div { style: row,
                Button {
                    id: "toggle-initials",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        let next = match mode() {
                            ImageMode::Initials => ImageMode::Artwork,
                            _ => ImageMode::Initials,
                        };
                        mode.set(next);
                    },
                    if mode() == ImageMode::Initials { "Show artwork" } else { "Show initials" }
                }
                Button {
                    id: "trigger-broken",
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    onclick: move |_| mode.set(ImageMode::Broken),
                    "Break image"
                }
                Button {
                    id: "toggle-edit-disabled",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| edit_disabled.set(!edit_disabled()),
                    if edit_disabled() { "Enable edit" } else { "Disable edit" }
                }
            }
            p { id: "avatar-status", role: "status", style: "margin:0;font-size:var(--fs-caps);color:var(--v-text-3)", "{status_label}" }
        }
    }
}
