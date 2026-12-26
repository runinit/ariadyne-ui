use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const WRAP: &str = "display:grid;gap:12px;width:100%;max-width:480px;min-width:0";
const STATUS: &str = "margin:0;font-size:var(--fs-meta);color:var(--v-text-2);line-height:1.4";
const ROW_RESTORE: &str = "display:flex;align-items:center;min-height:56px";

#[component]
pub fn Specimen() -> Element {
    let mut present = use_signal(|| true);
    let mut status = use_signal(|| "Ready");

    rsx! {
        div { style: WRAP,
            if present() {
                Attachment { id: "attach-main",
                    AttachmentType { "TXT" }
                    AttachmentName {
                        "weekly-notes.txt"
                        AttachmentMeta { "Local example · plain text" }
                    }
                    AttachmentActions {
                        AttachmentAction {
                            id: "attach-download",
                            aria_label: "Download weekly notes",
                            onclick: move |_| status.set("Downloaded weekly-notes.txt"),
                            Icon { icon: icons::DOWNLOAD }
                        }
                        AttachmentAction {
                            id: "attach-remove",
                            aria_label: "Remove attachment",
                            onclick: move |_| {
                                present.set(false);
                                status.set("Removed weekly-notes.txt");
                            },
                            Icon { icon: icons::X }
                        }
                    }
                }
            } else {
                div { style: ROW_RESTORE,
                    Button {
                        id: "attach-restore",
                        onclick: move |_| {
                            present.set(true);
                            status.set("Restored weekly-notes.txt");
                        },
                        "Restore attachment"
                    }
                }
            }

            Attachment { id: "attach-long",
                AttachmentType { "PDF" }
                div {
                    AttachmentName {
                        title: "quarterly-research-synthesis-notes-and-appendix-2026-final-reviewed.pdf",
                        "quarterly-research-synthesis-notes-and-appendix-2026-final-reviewed.pdf"
                    }
                    AttachmentMeta { "2.4 MB · 18 pages" }
                }
                AttachmentActions {
                    AttachmentAction {
                        id: "attach-preview",
                        aria_label: "Preview quarterly research synthesis",
                        onclick: move |_| status.set("Previewed report"),
                        Icon { icon: icons::EYE }
                    }
                }
            }

            Attachment { id: "attach-disabled",
                AttachmentType { aria_hidden: "true",
                    Icon { icon: icons::FILE_TEXT, style: "width:16px;height:16px" }
                }
                AttachmentName { "metrics-export.csv" }
                AttachmentActions {
                    AttachmentAction {
                        id: "attach-disabled-btn",
                        aria_label: "Remove metrics export",
                        disabled: true,
                        Icon { icon: icons::TRASH_2 }
                    }
                }
            }

            p { id: "attach-status", role: "status", style: STATUS, "{status()}" }
        }
    }
}
