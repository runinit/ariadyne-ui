//! Dedicated `/workflow-editor` route wrapping the opt-in `ariadyne_ui::ui::WorkflowEditor`.

use crate::brand::{SiteFooter, SiteHeader};
use ariadyne_ui::ui::{Container, ContainerSize, WorkflowEditor as UiWorkflowEditor};
use dioxus::prelude::*;

/// Full-page docs route hosting the reusable [`ariadyne_ui::ui::WorkflowEditor()`].
#[component]
pub(crate) fn WorkflowEditor() -> Element {
    rsx! {
        div { class: "story-page",
            SiteHeader {}
            main { id: "story-main", class: "wf-ed-page",
                Container { size: ContainerSize::Wide, padded: true,
                    UiWorkflowEditor { "data-testid": "workflow-editor-root" }
                }
            }
            SiteFooter { compact: true }
        }
    }
}
