use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut loading = use_signal(|| Some(true));
    let is_loading = loading().unwrap_or(false);
    rsx! {
        div { style: "display:grid;gap:16px;padding:16px;max-width:640px",
            div { style: "display:flex;flex-wrap:wrap;gap:12px;align-items:center",
                Skeleton { style: "width:56px;height:24px" }
                Skeleton { variant: SkeletonVariant::Pill, style: "width:56px;height:24px" }
                Skeleton { variant: SkeletonVariant::Card, style: "width:56px;height:36px" }
                Skeleton { variant: SkeletonVariant::Disk, style: "width:32px;height:32px" }
                Skeleton { variant: SkeletonVariant::Line, style: "width:80px" }
                Skeleton { variant: SkeletonVariant::SkelGroup, style: "width:56px;height:24px" }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(76px,1fr));gap:10px",
                Skeleton { id: "fx-shimmer", effect: SkeletonEffect::Shimmer, style: "height:32px" }
                Skeleton { id: "fx-pulse", effect: SkeletonEffect::Pulse, style: "height:32px" }
                Skeleton { id: "fx-ink", effect: SkeletonEffect::Ink, style: "height:32px" }
                Skeleton { id: "fx-paused", effect: SkeletonEffect::Shimmer, paused: true, style: "height:32px" }
            }
            SkeletonGroup { class: "v-card",
                Skeleton { variant: SkeletonVariant::Line }
                Skeleton { variant: SkeletonVariant::Line }
                Skeleton { variant: SkeletonVariant::Line }
            }
            AsyncContent {
                AsyncRow {
                    Skeleton { variant: SkeletonVariant::Disk, paused: true, style: "width:20px;height:20px;flex-shrink:0" }
                    Quiet { "Syncing notes..." }
                }
            }
            button {
                id: "toggle",
                r#type: "button",
                style: "justify-self:start;padding:6px 12px;min-height:44px;border:1px solid var(--v-border);border-radius:var(--r-pill);background:var(--v-paper);color:var(--v-text);font:inherit;font-size:var(--fs-small);cursor:pointer",
                onclick: move |_| loading.set(Some(!is_loading)),
                if is_loading { "Show content" } else { "Show placeholder" }
            }
            AsyncContent { id: "controlled-async", loading,
                input {
                    id: "kept-input",
                    aria_label: "Draft note",
                    initial_value: "Keep this edit",
                    style: "width:100%;min-width:0;padding:8px 12px;border:1px solid var(--v-border);border-radius:var(--r-sm);background:var(--v-paper);color:var(--v-text);font:inherit;font-size:var(--fs-small)",
                }
            }
        }
    }
}
