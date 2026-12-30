//! Clean 404 fallback for unmatched routes.

use crate::{
    inventory::total_count,
    route::{Route, route_slot},
    search::use_docs_search,
};
use ariadyne_ui::{
    Slot,
    ui::{
        Badge, BadgeVariant, Button, ButtonVariant, Empty, EmptyDescription, EmptyTitle, Icon,
        IconSize, icons,
    },
};
use dioxus::prelude::*;

#[component]
pub(crate) fn NotFound(segments: Vec<String>) -> Element {
    let search = use_docs_search();
    let path = if segments.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", segments.join("/"))
    };

    rsx! {
        div { class: "story-page", style: "justify-content:center;align-items:center;padding-block:80px",
            div { style: "max-width:520px;width:100%;display:grid;gap:var(--s-5);justify-items:center;text-align:center",
                Badge { variant: BadgeVariant::PinkSoft, "404 · Not found" }
                Empty {
                    EmptyTitle { "We couldn’t find {path}" }
                    EmptyDescription {
                        "Try searching all {total_count()} components and blocks or return to the catalog."
                    }
                }
                div { style: "display:flex;flex-wrap:wrap;gap:var(--s-3);justify-content:center",
                    Button {
                        variant: ButtonVariant::Default,
                        r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                        "Browse catalog"
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| search.open_search(),
                        Icon { icon: icons::SEARCH, size: IconSize::Sm }
                        "Search (⌘K)"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        r#as: move |slot: Slot| route_slot(Route::Landing {}, slot, None),
                        "Home"
                    }
                }
            }
        }
    }
}
