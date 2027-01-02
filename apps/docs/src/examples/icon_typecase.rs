//! Interactive Icon Typecase explorer shared by `/docs/icon` and `/docs/animated-icon`.
//!
//! Curates 96 authored action and motion icons from `ariadyne_ui::ui::icons` without referencing
//! `icons::ALL`, keeping the docs Wasm binary lean while matching upstream's `.v-icon-studio` UI.

use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, Button, ButtonShape, ButtonSize, ButtonVariant, Collapsible,
        CollapsibleContent, CollapsibleTrigger, CopyButton, Icon, IconData, IconEase, IconMotion,
        IconSize, IconTone, IconTreatment, InputGroup, InputGroupAddon, InputGroupButton,
        InputGroupInput, Label, Slider, SliderAppearance, SliderRange, SliderThumbLabel, icons,
    },
};
use dioxus::prelude::*;

const PAGE_SIZE: usize = 24;

#[derive(Clone, Copy)]
struct IconEntry {
    const_name: &'static str,
    label: &'static str,
    icon: IconData,
    description: &'static str,
}

const ICON_CATALOG: &[IconEntry] = &[
    // Core action & status marks (matching the leading showcase row)
    IconEntry {
        const_name: "CHECK",
        label: "Check",
        icon: icons::CHECK,
        description: "Draws the tick in a single confident stroke.",
    },
    IconEntry {
        const_name: "CHECK_CIRCLE",
        label: "Check Circle",
        icon: icons::CHECK_CIRCLE,
        description: "Confirms completion with a crisp validation tick inside the ring.",
    },
    IconEntry {
        const_name: "X",
        label: "Close",
        icon: icons::X,
        description: "Crosses briskly to dismiss or clear the active surface.",
    },
    IconEntry {
        const_name: "ACTIVITY",
        label: "Activity",
        icon: icons::ACTIVITY,
        description: "Traces a quick pulse across the waveform line.",
    },
    IconEntry {
        const_name: "ALERT_TRIANGLE",
        label: "Alert",
        icon: icons::ALERT_TRIANGLE,
        description: "Gives a brief attention tremor without startling the layout.",
    },
    IconEntry {
        const_name: "INFO",
        label: "Info",
        icon: icons::INFO,
        description: "Nods subtly to draw focus to supporting detail.",
    },
    IconEntry {
        const_name: "LOADER",
        label: "Loader",
        icon: icons::LOADER,
        description: "Spins smoothly while work is in flight and stops when idle.",
    },
    IconEntry {
        const_name: "CAMERA",
        label: "Camera",
        icon: icons::CAMERA,
        description: "The camera lens closes and reopens like a shutter.",
    },
    IconEntry {
        const_name: "HEART",
        label: "Heart",
        icon: icons::HEART,
        description: "Pulses warmly once to acknowledge a saved favourite.",
    },
    IconEntry {
        const_name: "LEAF",
        label: "Leaf",
        icon: icons::LEAF,
        description: "Tilts gently as if catching a brief breeze.",
    },
    IconEntry {
        const_name: "SPARKLES",
        label: "Sparkles",
        icon: icons::SPARKLES,
        description: "Twinkles with staggered scale and rotation across its stars.",
    },
    IconEntry {
        const_name: "BELL",
        label: "Bell",
        icon: icons::BELL,
        description: "Swings from its crown like a small desk bell.",
    },
    IconEntry {
        const_name: "COPY",
        label: "Copy",
        icon: icons::COPY,
        description: "Lifts the front sheet cleanly away from the stack.",
    },
    IconEntry {
        const_name: "DOWNLOAD",
        label: "Download",
        icon: icons::DOWNLOAD,
        description: "Drops the arrow smoothly into the waiting tray.",
    },
    IconEntry {
        const_name: "UPLOAD",
        label: "Upload",
        icon: icons::UPLOAD,
        description: "Lifts the arrow upward out of the tray.",
    },
    IconEntry {
        const_name: "PLUS",
        label: "Plus",
        icon: icons::PLUS,
        description: "Rotates a crisp quarter turn on activation.",
    },
    IconEntry {
        const_name: "REFRESH_CW",
        label: "Refresh",
        icon: icons::REFRESH_CW,
        description: "Turns clockwise once to signal fresh data.",
    },
    IconEntry {
        const_name: "SEARCH",
        label: "Search",
        icon: icons::SEARCH,
        description: "Tilts forward slightly to inspect the query.",
    },
    IconEntry {
        const_name: "SETTINGS",
        label: "Settings",
        icon: icons::SETTINGS,
        description: "Rotates the gear smoothly by a partial step.",
    },
    IconEntry {
        const_name: "STAR",
        label: "Star",
        icon: icons::STAR,
        description: "Pops upward with a gentle celebratory lift.",
    },
    IconEntry {
        const_name: "THUMBS_UP",
        label: "Thumbs Up",
        icon: icons::THUMBS_UP,
        description: "Rocks upward in a quick gesture of approval.",
    },
    IconEntry {
        const_name: "TRASH_2",
        label: "Trash",
        icon: icons::TRASH_2,
        description: "Tips the lid open briefly before settling.",
    },
    IconEntry {
        const_name: "BOOKMARK",
        label: "Bookmark",
        icon: icons::BOOKMARK,
        description: "Tucks downward gently to mark a page.",
    },
    IconEntry {
        const_name: "FOLDER",
        label: "Folder",
        icon: icons::FOLDER,
        description: "Lifts slightly as if opening a file tab.",
    },
    // Authored per-part motion icons (pages 2–4)
    IconEntry {
        const_name: "ARROW_RIGHT",
        label: "Arrow Right",
        icon: icons::ARROW_RIGHT,
        description: "Nudges forward along the reading axis.",
    },
    IconEntry {
        const_name: "ARROW_LEFT",
        label: "Arrow Left",
        icon: icons::ARROW_LEFT,
        description: "Steps back cleanly toward the previous view.",
    },
    IconEntry {
        const_name: "ARROW_UP",
        label: "Arrow Up",
        icon: icons::ARROW_UP,
        description: "Lifts upward toward the top of the flow.",
    },
    IconEntry {
        const_name: "ARROW_DOWN",
        label: "Arrow Down",
        icon: icons::ARROW_DOWN,
        description: "Dips downward toward lower content.",
    },
    IconEntry {
        const_name: "CHEVRON_DOWN",
        label: "Chevron Down",
        icon: icons::CHEVRON_DOWN,
        description: "Drops slightly to cue an expandable disclosure.",
    },
    IconEntry {
        const_name: "CHEVRON_UP",
        label: "Chevron Up",
        icon: icons::CHEVRON_UP,
        description: "Rises slightly to cue collapsing a section.",
    },
    IconEntry {
        const_name: "CHEVRON_LEFT",
        label: "Chevron Left",
        icon: icons::CHEVRON_LEFT,
        description: "Glides left to indicate stepping back.",
    },
    IconEntry {
        const_name: "CHEVRON_RIGHT",
        label: "Chevron Right",
        icon: icons::CHEVRON_RIGHT,
        description: "Glides right to indicate drilling deeper.",
    },
    IconEntry {
        const_name: "MAIL",
        label: "Mail",
        icon: icons::MAIL,
        description: "Tips the envelope flap as if a message arrived.",
    },
    IconEntry {
        const_name: "INBOX",
        label: "Inbox",
        icon: icons::INBOX,
        description: "Settles lightly into the tray base.",
    },
    IconEntry {
        const_name: "MESSAGE_CIRCLE",
        label: "Message",
        icon: icons::MESSAGE_CIRCLE,
        description: "Bobs gently like a fresh reply bubble.",
    },
    IconEntry {
        const_name: "PHONE",
        label: "Phone",
        icon: icons::PHONE,
        description: "Rocks briefly like a ringing handset.",
    },
    IconEntry {
        const_name: "CALENDAR",
        label: "Calendar",
        icon: icons::CALENDAR,
        description: "Shifts its header pins like flipping to a new date.",
    },
    IconEntry {
        const_name: "CLOCK",
        label: "Clock",
        icon: icons::CLOCK,
        description: "Advances the clock hand forward by a smooth beat.",
    },
    IconEntry {
        const_name: "TIMER",
        label: "Timer",
        icon: icons::TIMER,
        description: "Presses the top crown and ticks the hand.",
    },
    IconEntry {
        const_name: "EYE",
        label: "Eye",
        icon: icons::EYE,
        description: "Blinks the pupil cleanly and returns to focus.",
    },
    IconEntry {
        const_name: "EYE_OFF",
        label: "Eye Off",
        icon: icons::EYE_OFF,
        description: "Sweeps the slash across to conceal sensitive values.",
    },
    IconEntry {
        const_name: "LOCK",
        label: "Lock",
        icon: icons::LOCK,
        description: "Seats the shackle firmly into the lock body.",
    },
    IconEntry {
        const_name: "KEY",
        label: "Key",
        icon: icons::KEY,
        description: "Turns smoothly as if unlocking a latch.",
    },
    IconEntry {
        const_name: "SHIELD",
        label: "Shield",
        icon: icons::SHIELD,
        description: "Braces lightly with a reassuring settle.",
    },
    IconEntry {
        const_name: "SUN",
        label: "Sun",
        icon: icons::SUN,
        description: "Rotates the sun rays gently around the core.",
    },
    IconEntry {
        const_name: "MOON",
        label: "Moon",
        icon: icons::MOON,
        description: "Rocks the crescent softly into dark mode.",
    },
    IconEntry {
        const_name: "CLOUD",
        label: "Cloud",
        icon: icons::CLOUD,
        description: "Drifts sideways with a weightless float.",
    },
    IconEntry {
        const_name: "FLAME",
        label: "Flame",
        icon: icons::FLAME,
        description: "Flickers upward gently from its base.",
    },
    IconEntry {
        const_name: "ZAP",
        label: "Zap",
        icon: icons::ZAP,
        description: "Snaps forward with quick electric energy.",
    },
    IconEntry {
        const_name: "ROCKET",
        label: "Rocket",
        icon: icons::ROCKET,
        description: "Lifts diagonally along its nose axis.",
    },
    IconEntry {
        const_name: "PLAY",
        label: "Play",
        icon: icons::PLAY,
        description: "Nudges forward to start playback.",
    },
    IconEntry {
        const_name: "PAUSE",
        label: "Pause",
        icon: icons::PAUSE,
        description: "Tightens the two bars cleanly to hold state.",
    },
    IconEntry {
        const_name: "SKIP_FORWARD",
        label: "Skip Forward",
        icon: icons::SKIP_FORWARD,
        description: "Steps the arrow toward the end bar.",
    },
    IconEntry {
        const_name: "VOLUME_2",
        label: "Volume",
        icon: icons::VOLUME_2,
        description: "Pulses the outer sound arcs outward.",
    },
    IconEntry {
        const_name: "VOLUME_X",
        label: "Mute",
        icon: icons::VOLUME_X,
        description: "Shakes the mute cross subtly.",
    },
    IconEntry {
        const_name: "MIC",
        label: "Microphone",
        icon: icons::MIC,
        description: "Bobs the capsule softly inside its cradle.",
    },
    IconEntry {
        const_name: "VIDEO",
        label: "Video",
        icon: icons::VIDEO,
        description: "Nudges the lens cone forward.",
    },
    IconEntry {
        const_name: "IMAGE",
        label: "Image",
        icon: icons::IMAGE,
        description: "Shifts the horizon ridge lightly inside the frame.",
    },
    IconEntry {
        const_name: "FILE_TEXT",
        label: "File Text",
        icon: icons::FILE_TEXT,
        description: "Highlights the document lines in sequence.",
    },
    IconEntry {
        const_name: "SAVE",
        label: "Save",
        icon: icons::SAVE,
        description: "Settles downward to confirm persistence.",
    },
    IconEntry {
        const_name: "PENCIL",
        label: "Pencil",
        icon: icons::PENCIL,
        description: "Tilts the nib as if sketching a stroke.",
    },
    IconEntry {
        const_name: "FILTER",
        label: "Filter",
        icon: icons::FILTER,
        description: "Funnel settles downward to narrow results.",
    },
    IconEntry {
        const_name: "LINK",
        label: "Link",
        icon: icons::LINK,
        description: "Draws the chain loops closer together.",
    },
    IconEntry {
        const_name: "EXTERNAL_LINK",
        label: "External Link",
        icon: icons::EXTERNAL_LINK,
        description: "Sends the arrow outward from the corner.",
    },
    IconEntry {
        const_name: "SHARE_2",
        label: "Share",
        icon: icons::SHARE_2,
        description: "Radiates the connected nodes outward.",
    },
    IconEntry {
        const_name: "LOG_OUT",
        label: "Log Out",
        icon: icons::LOG_OUT,
        description: "Slides the exit arrow out through the doorway.",
    },
    IconEntry {
        const_name: "HOME",
        label: "Home",
        icon: icons::HOME,
        description: "Lifts the roofline gently over the doorway.",
    },
    IconEntry {
        const_name: "MENU",
        label: "Menu",
        icon: icons::MENU,
        description: "Staggers the three bars slightly as it opens.",
    },
    IconEntry {
        const_name: "ELLIPSIS",
        label: "Ellipsis",
        icon: icons::ELLIPSIS,
        description: "Ripples across the three overflow dots.",
    },
    IconEntry {
        const_name: "LAYOUT_GRID",
        label: "Layout Grid",
        icon: icons::LAYOUT_GRID,
        description: "Nudges the tiles smoothly in formation.",
    },
    IconEntry {
        const_name: "MAXIMIZE",
        label: "Maximize",
        icon: icons::MAXIMIZE,
        description: "Expands the opposing corners outward.",
    },
    IconEntry {
        const_name: "CODE",
        label: "Code",
        icon: icons::CODE,
        description: "Parts the angle brackets cleanly.",
    },
    IconEntry {
        const_name: "TERMINAL",
        label: "Terminal",
        icon: icons::TERMINAL,
        description: "Steps the prompt chevron forward.",
    },
    IconEntry {
        const_name: "DATABASE",
        label: "Database",
        icon: icons::DATABASE,
        description: "Settles the stacked cylinder layers.",
    },
    IconEntry {
        const_name: "GLOBE",
        label: "Globe",
        icon: icons::GLOBE,
        description: "Rotates subtly along its meridian.",
    },
    IconEntry {
        const_name: "MONITOR",
        label: "Monitor",
        icon: icons::MONITOR,
        description: "Lifts the display screen above its stand.",
    },
    IconEntry {
        const_name: "SMARTPHONE",
        label: "Smartphone",
        icon: icons::SMARTPHONE,
        description: "Tilts briskly like a handheld notification.",
    },
    IconEntry {
        const_name: "USER",
        label: "User",
        icon: icons::USER,
        description: "Nods the profile head above the shoulders.",
    },
    IconEntry {
        const_name: "USER_PLUS",
        label: "User Plus",
        icon: icons::USER_PLUS,
        description: "Pops the plus badge beside the profile.",
    },
    IconEntry {
        const_name: "USERS",
        label: "Users",
        icon: icons::USERS,
        description: "Brings the group silhouettes lightly into focus.",
    },
    IconEntry {
        const_name: "AWARD",
        label: "Award",
        icon: icons::AWARD,
        description: "Lifts the medallion with a gentle ribbon sway.",
    },
    IconEntry {
        const_name: "TROPHY",
        label: "Trophy",
        icon: icons::TROPHY,
        description: "Raises the cup slightly in recognition.",
    },
    IconEntry {
        const_name: "CROWN",
        label: "Crown",
        icon: icons::CROWN,
        description: "Tilts the crown points with a playful bounce.",
    },
    IconEntry {
        const_name: "GEM",
        label: "Gem",
        icon: icons::GEM,
        description: "Catches light with a crisp scale gleam.",
    },
    IconEntry {
        const_name: "GIFT",
        label: "Gift",
        icon: icons::GIFT,
        description: "Lifts the ribbon lid slightly above the box.",
    },
    IconEntry {
        const_name: "PARTY_POPPER",
        label: "Party Popper",
        icon: icons::PARTY_POPPER,
        description: "Bursts the confetti accents outward from the cone.",
    },
    IconEntry {
        const_name: "TARGET",
        label: "Target",
        icon: icons::TARGET,
        description: "Centers the inner bullseye ring.",
    },
    IconEntry {
        const_name: "TAG",
        label: "Tag",
        icon: icons::TAG,
        description: "Swings lightly from its eyelet.",
    },
    IconEntry {
        const_name: "PACKAGE",
        label: "Package",
        icon: icons::PACKAGE,
        description: "Settles the parcel box with a light tap.",
    },
    IconEntry {
        const_name: "SHOPPING_CART",
        label: "Shopping Cart",
        icon: icons::SHOPPING_CART,
        description: "Rolls forward briskly on its wheels.",
    },
    IconEntry {
        const_name: "CREDIT_CARD",
        label: "Credit Card",
        icon: icons::CREDIT_CARD,
        description: "Slides cleanly along the swipe stripe.",
    },
    IconEntry {
        const_name: "WALLET",
        label: "Wallet",
        icon: icons::WALLET,
        description: "Opens the clasp slightly to show the billfold.",
    },
    IconEntry {
        const_name: "DOLLAR_SIGN",
        label: "Dollar Sign",
        icon: icons::DOLLAR_SIGN,
        description: "Lifts the currency mark cleanly.",
    },
    IconEntry {
        const_name: "BAR_CHART_3",
        label: "Bar Chart",
        icon: icons::BAR_CHART_3,
        description: "Grows the three bars cleanly upward.",
    },
    IconEntry {
        const_name: "TRENDING_UP",
        label: "Trending Up",
        icon: icons::TRENDING_UP,
        description: "Traces upward toward the rising arrowhead.",
    },
    IconEntry {
        const_name: "TRENDING_DOWN",
        label: "Trending Down",
        icon: icons::TRENDING_DOWN,
        description: "Traces downward toward the falling arrowhead.",
    },
];

const TREATMENTS: &[(IconTreatment, &str, &str)] = &[
    (IconTreatment::Outline, "Outline", "IconTreatment::Outline"),
    (IconTreatment::Duotone, "Duotone", "IconTreatment::Duotone"),
    (IconTreatment::Organic, "Organic", "IconTreatment::Organic"),
];

const TONES: &[(IconTone, &str, &str, &str, &str)] = &[
    (
        IconTone::Current,
        "Current",
        "var(--v-text)",
        "currentColor",
        "IconTone::Current",
    ),
    (
        IconTone::Pink,
        "Pink",
        "var(--v-pink)",
        "var(--v-accent-ink)",
        "IconTone::Pink",
    ),
    (
        IconTone::Blue,
        "Blue",
        "var(--v-blue)",
        "var(--status-info-ink)",
        "IconTone::Blue",
    ),
    (
        IconTone::Olive,
        "Olive",
        "var(--v-olive)",
        "var(--v-olive-ink)",
        "IconTone::Olive",
    ),
    (
        IconTone::Yellow,
        "Yellow",
        "var(--v-yellow)",
        "var(--status-warn-ink)",
        "IconTone::Yellow",
    ),
];

fn tone_ink(tone: IconTone) -> &'static str {
    TONES
        .iter()
        .find(|(t, _, _, _, _)| *t == tone)
        .map_or("currentColor", |(_, _, _, ink, _)| *ink)
}

fn tone_rust(tone: IconTone) -> &'static str {
    TONES
        .iter()
        .find(|(t, _, _, _, _)| *t == tone)
        .map_or("IconTone::Current", |(_, _, _, _, rust)| *rust)
}

fn treatment_rust(treatment: IconTreatment) -> &'static str {
    TREATMENTS
        .iter()
        .find(|(t, _, _)| *t == treatment)
        .map_or("IconTreatment::Outline", |(_, _, rust)| *rust)
}

fn preset_rust(preset: IconMotion) -> &'static str {
    match preset {
        IconMotion::Auto => "IconMotion::Auto",
        IconMotion::Tremor => "IconMotion::Tremor",
        IconMotion::Draw => "IconMotion::Draw",
        IconMotion::Spin => "IconMotion::Spin",
        IconMotion::Bounce => "IconMotion::Bounce",
        IconMotion::Validation => "IconMotion::Validation",
        IconMotion::Pulse => "IconMotion::Pulse",
        IconMotion::None => "IconMotion::None",
    }
}

fn initial_treatment(raw: &str) -> IconTreatment {
    match raw {
        "duotone" => IconTreatment::Duotone,
        "organic" => IconTreatment::Organic,
        _ => IconTreatment::Outline,
    }
}

fn initial_tone(raw: &str) -> IconTone {
    match raw {
        "current" => IconTone::Current,
        "blue" => IconTone::Blue,
        "olive" => IconTone::Olive,
        "yellow" => IconTone::Yellow,
        _ => IconTone::Pink,
    }
}

/// Interactive Icon Typecase matching upstream's `.v-icon-studio`.
#[component]
pub(crate) fn IconTypecase(
    #[props(default)] animated: bool,
    #[props(default = IconMotion::Auto)] preset: IconMotion,
    #[props(default = IconSize::Default)] size: IconSize,
    #[props(default = "outline".to_owned())] initial_variant: String,
    #[props(default = "pink".to_owned())] initial_tone_name: String,
    #[props(default)] compact: bool,
) -> Element {
    let mut query = use_signal(String::new);
    let mut page = use_signal(|| 0usize);
    let mut selected_idx = use_signal(|| {
        ICON_CATALOG
            .iter()
            .position(|e| e.const_name == "CAMERA")
            .unwrap_or(0)
    });
    let mut disabled = use_signal(|| false);
    let mut treatment = use_signal(|| initial_treatment(&initial_variant));
    let mut tone = use_signal(|| initial_tone(&initial_tone_name));
    let mut replay = use_signal(|| 0u32);
    let mut duration = use_signal(|| 0.7_f64);
    let mut ease = use_signal(|| IconEase::Gentle);

    // Sync workbench variant/tone overrides when the user changes the top bar selects.
    use_effect(use_reactive((&initial_variant,), move |(v,)| {
        if matches!(v.as_str(), "outline" | "duotone" | "organic") {
            ariadyne_ui::hooks::set_if_changed(treatment, initial_treatment(&v));
        }
    }));
    use_effect(use_reactive((&initial_tone_name,), move |(t,)| {
        if matches!(t.as_str(), "current" | "pink" | "blue" | "olive" | "yellow") {
            ariadyne_ui::hooks::set_if_changed(tone, initial_tone(&t));
        }
    }));

    let current_treatment = treatment();
    let current_tone = tone();
    let ink = tone_ink(current_tone);
    let px = match size {
        IconSize::Sm => 20,
        IconSize::Lg => 40,
        _ => 30,
    };
    let icon_style = format!("width:{px}px;height:{px}px;color:{ink}");

    if compact {
        let samples = [
            ("heart", icons::HEART),
            ("camera", icons::CAMERA),
            ("leaf", icons::LEAF),
        ];
        return rsx! {
            div { class: "v-icon-studio__compact",
                for (name, icon) in samples {
                    Button {
                        key: "{name}",
                        variant: ButtonVariant::Ghost,
                        aria_label: "Try {name}",
                        AnimatedIcon {
                            icon,
                            size,
                            preset,
                            treatment: current_treatment,
                            tone: current_tone,
                            style: icon_style.clone(),
                        }
                    }
                }
            }
        };
    }

    let selected = ICON_CATALOG[selected_idx() % ICON_CATALOG.len()];
    let raw_query = query();
    let terms: Vec<String> = raw_query
        .to_ascii_lowercase()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let matches: Vec<(usize, IconEntry)> = ICON_CATALOG
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, entry)| {
            if terms.is_empty() {
                return true;
            }
            let haystack = format!(
                "{} {} {} {}",
                entry.icon.name(),
                entry.label,
                entry.const_name,
                entry.description
            )
            .to_ascii_lowercase();
            terms.iter().all(|term| haystack.contains(term))
        })
        .collect();

    let pages = matches.len().div_ceil(PAGE_SIZE).max(1);
    let current_page = page().min(pages - 1);
    let start = current_page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(matches.len());
    let visible = &matches[start..end];

    let ease_rust = match ease() {
        IconEase::Settle => "IconEase::Settle",
        _ => "IconEase::Gentle",
    };
    let mut snippet = if animated {
        format!("AnimatedIcon {{ icon: icons::{}", selected.const_name)
    } else {
        format!("Icon {{ icon: icons::{}", selected.const_name)
    };
    if current_treatment != IconTreatment::Outline {
        snippet.push_str(&format!(
            ", treatment: {}, tone: {}",
            treatment_rust(current_treatment),
            tone_rust(current_tone)
        ));
    } else if current_tone != IconTone::Current {
        snippet.push_str(&format!(", style: \"color:{ink}\""));
    }
    if animated && preset != IconMotion::Auto {
        snippet.push_str(&format!(", preset: {}", preset_rust(preset)));
    }
    if animated {
        snippet.push_str(&format!(
            ", duration: {:.1}, ease: {} }}",
            duration(),
            ease_rust
        ));
    } else {
        snippet.push_str(&format!(
            ", feedback_duration: {:.1}, feedback_ease: {} }}",
            duration(),
            ease_rust
        ));
    }

    let replay_active: Option<bool> = (replay() > 0).then_some(true);
    let replay_key = format!(
        "{}:{:?}:{:?}:{}",
        selected.const_name,
        current_treatment,
        current_tone,
        replay()
    );
    let explorer_mode = if animated { "animated" } else { "native" };
    let search_id = if animated {
        "icon-typecase-search-animated"
    } else {
        "icon-typecase-search"
    };
    let duration_id = if animated {
        "icon-typecase-duration-animated"
    } else {
        "icon-typecase-duration"
    };

    rsx! {
        div {
            "data-icon-explorer": explorer_mode,
            class: "v-icon-studio",
            header { class: "v-icon-studio__heading",
                span { class: "v-icon-studio__eyebrow", "THE ICON TYPECASE" }
                h3 {
                    "A small sign."
                    br {}
                    "A clear idea."
                }
                p {
                    "1,722 typed constants in ariadyne_ui::ui::icons, three ways to draw them."
                    br {}
                    "Browse {ICON_CATALOG.len()} curated action marks below. Choose a mark. See what moves."
                }
            }
            section {
                "data-icon-inspector": "",
                class: "v-icon-studio__inspector",
                aria_label: "Selected icon inspector",
                div { class: "v-icon-studio__proof",
                    span { class: "v-icon-studio__eyebrow", "LIVE SPECIMEN" }
                    Button {
                        "data-icon-replay-control": "",
                        class: "v-icon-studio__replay",
                        shape: ButtonShape::Card,
                        variant: ButtonVariant::Ghost,
                        aria_label: format!("Replay {} animation", selected.icon.name()),
                        disabled: disabled(),
                        onclick: move |_| replay.set(replay() + 1),
                        AnimatedIcon {
                            key: "{replay_key}",
                            icon: selected.icon,
                            treatment: current_treatment,
                            tone: current_tone,
                            preset,
                            duration: duration(),
                            ease: ease(),
                            active: replay_active,
                            style: format!("width:84px;height:84px;color:{ink}"),
                        }
                    }
                    span { class: "v-icon-studio__proof-label",
                        Icon { icon: icons::REFRESH_CW, size: IconSize::Sm }
                        "Click to replay"
                    }
                }
                div { class: "v-icon-studio__details",
                    div { class: "v-icon-studio__name",
                        code { "data-icon-selected": "", title: "{selected.icon.name()}",
                            "{selected.icon.name()}"
                        }
                        CopyButton {
                            code: snippet,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            "Copy RSX"
                        }
                    }
                    p { "data-icon-description": "", "{selected.description}" }
                    div { class: "v-icon-studio__control",
                        span { class: "v-icon-studio__control-label", "Drawing" }
                        div {
                            role: "group",
                            aria_label: "Icon treatment",
                            class: "v-icon-studio__choices",
                            for (value, label, _) in TREATMENTS {
                                Button {
                                    key: "{label}",
                                    size: ButtonSize::Sm,
                                    variant: if current_treatment == *value {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    "aria-pressed": if current_treatment == *value { "true" } else { "false" },
                                    onclick: move |_| treatment.set(*value),
                                    "{label}"
                                }
                            }
                        }
                    }
                    div { class: "v-icon-studio__control",
                        span { class: "v-icon-studio__control-label", "Colour" }
                        div {
                            role: "group",
                            aria_label: "Accent color",
                            class: "v-icon-studio__tones",
                            for (value, label, swatch, _, _) in TONES {
                                Button {
                                    key: "{label}",
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Ghost,
                                    aria_label: "{label} accent",
                                    "aria-pressed": if current_tone == *value { "true" } else { "false" },
                                    onclick: move |_| tone.set(*value),
                                    span { aria_hidden: "true", style: "background:{swatch}" }
                                    "{label}"
                                }
                            }
                        }
                        small {
                            "Legible ink for Outline; a coloured wash or contour for Duotone and Organic."
                        }
                    }
                }
            }
            Collapsible { class: "v-icon-studio__timing",
                CollapsibleTrigger {
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            variant: ButtonVariant::Ghost,
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    },
                    Icon { icon: icons::SETTINGS }
                    "Motion timing"
                    Icon { icon: icons::CHEVRON_DOWN, size: IconSize::Sm }
                }
                CollapsibleContent {
                    div {
                        role: "group",
                        aria_label: "Motion timing",
                        class: "v-icon-studio__timing-controls",
                        Label { id: "{duration_id}", "Duration" }
                        Slider {
                            aria_labelledby: "{duration_id}",
                            thumb_label: SliderThumbLabel::text("Icon motion duration"),
                            range: SliderRange::new(0.3, 2.0).with_step(0.1),
                            value: vec![duration()],
                            appearance: SliderAppearance::Line,
                            on_value_change: move |vals: Vec<f64>| {
                                if let Some(&v) = vals.first() {
                                    duration.set(v);
                                }
                            },
                        }
                        output { "{duration():.1}s" }
                        div { class: "v-icon-studio__choices",
                            for (value, label) in [(IconEase::Gentle, "Gentle"), (IconEase::Settle, "Settle")] {
                                Button {
                                    key: "{label}",
                                    size: ButtonSize::Sm,
                                    variant: if ease() == value {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    "aria-pressed": if ease() == value { "true" } else { "false" },
                                    onclick: move |_| ease.set(value),
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "v-icon-studio__search",
                Label { r#for: "{search_id}", "Find an icon" }
                InputGroup { aria_label: "Find an icon",
                    InputGroupAddon { aria_hidden: "true",
                        Icon { icon: icons::SEARCH, size: IconSize::Sm, feedback: false }
                    }
                    InputGroupInput {
                        id: "{search_id}",
                        r#type: "search",
                        value: raw_query.clone(),
                        placeholder: "Try camera, folder, or arrow",
                        oninput: move |event: FormEvent| {
                            query.set(event.value());
                            page.set(0);
                        },
                    }
                    if !raw_query.is_empty() {
                        InputGroupButton {
                            shape: ButtonShape::Card,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            aria_label: "Clear icon search",
                            onclick: move |_| {
                                query.set(String::new());
                                page.set(0);
                            },
                            Icon { icon: icons::X, size: IconSize::Sm }
                        }
                    }
                }
                if animated {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        "aria-pressed": if disabled() { "true" } else { "false" },
                        onclick: move |_| disabled.toggle(),
                        if disabled() { "Enable actions" } else { "Disable actions" }
                    }
                }
            }
            p { role: "status", "aria-atomic": "true", class: "v-icon-studio__status",
                if matches.is_empty() {
                    "No matching icons. Try a different name or action."
                } else {
                    "{start + 1}–{end} of {matches.len()} curated icons · hover, focus or select to animate"
                }
            }
            div { "data-icon-grid": "", class: "v-icon-studio__grid",
                for (idx, entry) in visible.iter().copied() {
                    Button {
                        key: "{entry.const_name}",
                        "data-icon-option": entry.icon.name(),
                        shape: ButtonShape::Card,
                        variant: if selected_idx() == idx {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                        disabled: disabled(),
                        aria_label: entry.label,
                        "aria-pressed": if selected_idx() == idx { "true" } else { "false" },
                        onclick: move |_| {
                            selected_idx.set(idx);
                            replay.set(replay() + 1);
                        },
                        if animated {
                            AnimatedIcon {
                                icon: entry.icon,
                                size,
                                preset,
                                treatment: current_treatment,
                                tone: current_tone,
                                duration: duration(),
                                ease: ease(),
                                style: icon_style.clone(),
                            }
                        } else {
                            Icon {
                                icon: entry.icon,
                                size,
                                treatment: current_treatment,
                                tone: current_tone,
                                feedback_duration: duration(),
                                feedback_ease: ease(),
                                style: icon_style.clone(),
                            }
                        }
                        span { "{entry.label}" }
                    }
                }
            }
            nav { aria_label: "Icon result pages", class: "v-icon-studio__pages",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    disabled: current_page == 0,
                    onclick: move |_| page.set(current_page.saturating_sub(1)),
                    Icon { icon: icons::ARROW_LEFT, size: IconSize::Sm }
                    "Previous icons"
                }
                span { "Page {current_page + 1} of {pages}" }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    disabled: current_page + 1 >= pages,
                    onclick: move |_| page.set((current_page + 1).min(pages - 1)),
                    "Next icons"
                    Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                }
            }
            p { class: "v-icon-studio__credit",
                "Based on "
                a { href: "https://lucide.dev/", target: "_blank", rel: "noreferrer", "Lucide" }
                ", with Cojeev ink and motion. Import only the "
                code { "icons::*" }
                " constants you use so unused glyphs drop out of your Wasm bundle."
            }
        }
    }
}
