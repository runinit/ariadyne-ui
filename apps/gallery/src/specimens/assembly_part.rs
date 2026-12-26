use ariadyne_ui::{
    Slot,
    ui::{icons, *},
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut wide = use_signal(|| false);
    let mut presses = use_signal(|| 0_u32);
    let mut settled = use_signal(|| false);
    let mut exited = use_signal(|| false);
    let mut exit_mounted = use_signal(|| true);

    let is_wide = wide();
    let is_settled = settled();
    let press_count = presses();
    let is_exited = exited();
    let is_exit_mounted = exit_mounted();

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:340px;min-width:0",
            div { style: "display:flex;align-items:center;gap:8px;flex-wrap:wrap",
                Button {
                    id: "reshape-btn",
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        settled.set(false);
                        wide.toggle();
                    },
                    "Reshape button"
                }
                Button {
                    id: "exit-btn",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        let next = !exited();
                        exited.set(next);
                        if !next {
                            exit_mounted.set(true);
                        }
                    },
                    if is_exited { "Restore part" } else { "Exit part" }
                }
                span {
                    id: "state-readout",
                    style: "font-size:var(--fs-small);color:var(--v-text-2);font-variant-numeric:tabular-nums",
                    if is_wide { "Wide · {press_count}" } else { "Shape · {press_count}" }
                }
            }

            div { style: "position:relative;height:110px;width:100%",
                AssemblyPart {
                    identity: "example-button",
                    rect: if is_wide {
                        AssemblyRect::new(12.0, 30.0, 212.0, 48.0)
                    } else {
                        AssemblyRect::new(12.0, 18.0, 76.0, 76.0).with_rotate(-12.0)
                    },
                    contour: if is_wide {
                        AssemblyContour::Rounded
                    } else {
                        AssemblyContour::Shape(SignatureShape::CloverSoft)
                    },
                    release: is_wide && is_settled,
                    interactive: is_settled,
                    on_rest: move |()| settled.set(true),
                    r#as: move |slot: Slot| {
                        let mut attrs = slot.attributes;
                        attrs.push(Attribute::new("id", "native-btn", None, false));
                        attrs.push(Attribute::new(
                            "aria-label",
                            format!("Press count: {press_count}"),
                            None,
                            false,
                        ));
                        rsx! {
                            Button {
                                variant: ButtonVariant::Accent,
                                onclick: move |_| presses.set(press_count + 1),
                                attributes: attrs,
                                {slot.children}
                            }
                        }
                    },
                    span {
                        class: "v-assembly-content",
                        style: "display:inline-flex;align-items:center;gap:6px",
                        Icon { icon: icons::STAR }
                        "{press_count}"
                    }
                }
            }

            div { style: "position:relative;height:80px;width:100%",
                AssemblyPart {
                    identity: "tone-pink",
                    rect: AssemblyRect::new(4.0, 8.0, 64.0, 64.0),
                    contour: AssemblyContour::Shape(SignatureShape::Daisy12),
                    tone: AssemblyPartTone::Pink,
                    immediate: true,
                    interactive: false,
                    span { class: "v-assembly-content", "Pink" }
                }
                AssemblyPart {
                    identity: "tone-blue",
                    rect: AssemblyRect::new(82.0, 8.0, 64.0, 64.0),
                    contour: AssemblyContour::Shape(SignatureShape::ScallopedSquare),
                    tone: AssemblyPartTone::Blue,
                    immediate: true,
                    interactive: false,
                    span { class: "v-assembly-content", "Blue" }
                }
                AssemblyPart {
                    identity: "tone-olive",
                    rect: AssemblyRect::new(160.0, 8.0, 64.0, 64.0),
                    contour: AssemblyContour::Circle,
                    tone: AssemblyPartTone::Olive,
                    immediate: true,
                    interactive: false,
                    span { class: "v-assembly-content", "Olive" }
                }
                AssemblyPart {
                    identity: "tone-yellow",
                    rect: AssemblyRect::new(238.0, 8.0, 64.0, 64.0),
                    contour: AssemblyContour::Rounded,
                    tone: AssemblyPartTone::Yellow,
                    immediate: true,
                    interactive: false,
                    span { class: "v-assembly-content", "Gold" }
                }
            }

            div { style: "position:relative;height:72px;width:100%",
                AssemblyPart {
                    identity: "released-part",
                    rect: AssemblyRect::new(4.0, 14.0, 108.0, 44.0),
                    contour: AssemblyContour::Rounded,
                    release: true,
                    r#as: move |slot: Slot| {
                        let mut attrs = slot.attributes;
                        attrs.push(Attribute::new("id", "released-btn", None, false));
                        rsx! {
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                attributes: attrs,
                                {slot.children}
                            }
                        }
                    },
                    span { class: "v-assembly-content", "Released" }
                }
                AssemblyPart {
                    identity: "hidden-content",
                    rect: AssemblyRect::new(124.0, 8.0, 72.0, 56.0),
                    contour: AssemblyContour::Shape(SignatureShape::RibbonSoft),
                    tone: AssemblyPartTone::Blue,
                    reveal: false,
                    interactive: false,
                    immediate: true,
                    span { class: "v-assembly-content", "Hidden" }
                }
                if is_exit_mounted {
                    AssemblyPart {
                        identity: "exit-demo",
                        rect: AssemblyRect::new(208.0, 8.0, 92.0, 56.0),
                        from: AssemblyRect::new(224.0, 16.0, 52.0, 40.0).with_rotate(12.0),
                        from_contour: AssemblyContour::Shape(SignatureShape::Petal7),
                        contour: AssemblyContour::Shape(SignatureShape::Petal7),
                        tone: AssemblyPartTone::Olive,
                        present: !is_exited,
                        duration: 0.6,
                        interactive: false,
                        on_exit_complete: move |()| exit_mounted.set(false),
                        span { class: "v-assembly-content", "Exit" }
                    }
                }
            }
        }
    }
}
