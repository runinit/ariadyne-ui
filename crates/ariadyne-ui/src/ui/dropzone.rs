//! Collects local files through drag and drop or a native file picker and reports the selection.
//!
//! Exports [`Dropzone`], [`DropzoneVariant`], [`DropzoneFile`], [`DropzoneRejection`], and
//! [`DropzoneRejectionCode`].
//!
//! `DropzoneFile` and `DropzoneRejection` carry plain metadata (`name`, `size`, `file_type`,
//! `last_modified`) rather than a browser-only `File` handle so callbacks and tests compile
//! natively as well as on wasm.

use super::{
    Icon, MotionPresence, MotionSurface, PresencePreset, ShapeMorph, SignatureShape, icons,
};
use crate::attributes::{Slot, merge};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;

/// Layout density of a [`Dropzone`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DropzoneVariant {
    /// Centered silhouette with headline, action, and help copy.
    #[default]
    Default,
    /// Horizontal layout for tighter forms and side panels.
    Compact,
}

impl DropzoneVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-drop",
            Self::Compact => "v-drop -compact",
        }
    }
}

/// Metadata snapshot of a file chosen or dropped on a [`Dropzone`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropzoneFile {
    /// File name without directory components.
    pub name: String,
    /// Size in bytes.
    pub size: u64,
    /// MIME type reported by the browser, or an empty string if unknown.
    pub file_type: String,
    /// Last modification timestamp in milliseconds since the Unix epoch.
    pub last_modified: i64,
}

/// Machine-readable reason a file was rejected by a [`Dropzone`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropzoneRejectionCode {
    /// The file did not match the `accept` filter.
    FileType,
    /// The file exceeded `max_size`.
    FileSize,
}

impl DropzoneRejectionCode {
    /// Upstream's string identifier for this rejection code.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FileType => "file-type",
            Self::FileSize => "file-size",
        }
    }
}

/// A file that failed validation along with the reason shown to the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropzoneRejection {
    /// Metadata for the rejected file.
    pub file: DropzoneFile,
    /// Why the file was rejected.
    pub code: DropzoneRejectionCode,
    /// Human-readable message suitable for status announcements.
    pub reason: String,
}

fn file_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", (bytes as f64 / 1024.0).round() as u64)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn accepts_file(file: &DropzoneFile, accept: Option<&str>) -> bool {
    let Some(accept) = accept.filter(|a| !a.trim().is_empty()) else {
        return true;
    };
    let name = file.name.to_lowercase();
    let file_type = file.file_type.to_lowercase();
    accept.split(',').any(|rule| {
        let rule = rule.trim().to_lowercase();
        if rule.is_empty() {
            false
        } else if rule == "*/*" {
            true
        } else if rule.starts_with('.') {
            name.ends_with(&rule)
        } else if rule.ends_with("/*") {
            file_type.starts_with(&rule[..rule.len() - 1])
        } else {
            file_type == rule
        }
    })
}

#[cfg(any(target_arch = "wasm32", test))]
fn classify_files(
    files: &[DropzoneFile],
    accept: Option<&str>,
    max_size: Option<u64>,
    multiple: bool,
) -> (Vec<DropzoneFile>, Vec<DropzoneRejection>) {
    let chosen = if multiple {
        files
    } else {
        &files[..files.len().min(1)]
    };
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    for file in chosen {
        if !accepts_file(file, accept) {
            rejected.push(DropzoneRejection {
                file: file.clone(),
                code: DropzoneRejectionCode::FileType,
                reason: "This file type is not accepted.".to_string(),
            });
        } else if let Some(max) = max_size.filter(|&max| file.size > max) {
            rejected.push(DropzoneRejection {
                file: file.clone(),
                code: DropzoneRejectionCode::FileSize,
                reason: format!("Choose a file of {} or less.", size_limit(max)),
            });
        } else {
            accepted.push(file.clone());
        }
    }
    (accepted, rejected)
}

fn help_accept_text(accept: Option<&str>) -> String {
    match accept.filter(|a| !a.is_empty()) {
        Some(accept) => format!(
            "Accepts {}.",
            accept
                .split(',')
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        None => "Any file type.".to_string(),
    }
}

// Unlike the receipt, the advertised limit must not round up or down.
fn size_limit(bytes: u64) -> String {
    if bytes >= 1_048_576 && bytes.is_multiple_of(1_048_576) {
        format!("{} MiB", bytes / 1_048_576)
    } else if bytes >= 1024 && bytes.is_multiple_of(1024) {
        format!("{} KiB", bytes / 1024)
    } else {
        format!("{bytes} B")
    }
}

fn help_size_text(max_size: Option<u64>) -> Option<String> {
    max_size.map(|max| format!(" Up to {} per file.", size_limit(max)))
}

#[cfg(test)]
fn help_text(accept: Option<&str>, max_size: Option<u64>, multiple: bool) -> String {
    let mut text = help_accept_text(accept);
    if let Some(size) = help_size_text(max_size) {
        text.push_str(&size);
    }
    if !multiple {
        text.push_str(" One file at a time.");
    }
    text
}

fn build_described_by(
    id: &str,
    show_receipt: bool,
    has_selected: bool,
    has_error: bool,
    extra: Option<&str>,
) -> String {
    let mut parts = vec![format!("{id}-help")];
    if show_receipt && has_selected {
        parts.push(format!("{id}-receipt"));
    }
    if has_error {
        parts.push(format!("{id}-error"));
    }
    if let Some(extra) = extra.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(extra.to_string());
    }
    parts.join(" ")
}

fn extract_described_by(attributes: Vec<Attribute>) -> (Option<String>, Vec<Attribute>) {
    let extra = attributes.iter().rev().find_map(|attr| {
        if attr.name != "aria-describedby" {
            return None;
        }
        match &attr.value {
            AttributeValue::Text(text) if !text.trim().is_empty() => Some(text.clone()),
            _ => None,
        }
    });
    let rest = attributes
        .into_iter()
        .filter(|attr| attr.name != "aria-describedby")
        .collect();
    (extra, rest)
}

fn state_name(disabled: bool, over: bool, has_error: bool, has_selected: bool) -> &'static str {
    if disabled {
        "disabled"
    } else if over {
        "over"
    } else if has_error {
        "error"
    } else if has_selected {
        "selected"
    } else {
        "rest"
    }
}

#[cfg(target_arch = "wasm32")]
fn files_from_list(list: Option<web_sys::FileList>) -> Vec<DropzoneFile> {
    let Some(list) = list else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| list.get(i))
        .map(|file| DropzoneFile {
            name: file.name(),
            size: file.size().max(0.0) as u64,
            file_type: file.type_(),
            last_modified: file.last_modified() as i64,
        })
        .collect()
}

/// Interactive drop target wrapping a hidden file input with validation, drag feedback, and a
/// selection receipt.
#[component]
pub fn Dropzone(
    /// Layout density (`Default` or `Compact`).
    #[props(default)]
    variant: DropzoneVariant,
    /// Called with accepted files after selection or drop.
    on_files_selected: Option<Callback<Vec<DropzoneFile>>>,
    /// Called when one or more files fail type or size validation.
    on_files_rejected: Option<Callback<Vec<DropzoneRejection>>>,
    /// Comma-separated extensions, MIME types, or wildcard MIME types (for example `image/*,.pdf`).
    #[props(into)]
    accept: Option<String>,
    /// Maximum allowed size per file in bytes. Omit to allow any size.
    max_size: Option<u64>,
    /// Allow selecting or dropping more than one file at a time.
    #[props(default = true)]
    multiple: bool,
    /// Disable pointer, keyboard, and drag interaction.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Display the inline selection receipt when files are selected.
    #[props(default = true)]
    show_receipt: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    /// Optional custom dropzone contents. When supplying custom content without visible accessible
    /// text (such as icon-only markup), also pass `aria-label` or `aria-labelledby`.
    children: Option<Element>,
) -> Element {
    let id = crate::id::use_instance_id("cojeev-dropzone");
    let mut over = use_signal(|| false);
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut depth = use_hook(|| CopyValue::new(0i32));
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut selected = use_signal(Vec::<DropzoneFile>::new);
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut rejections = use_signal(Vec::<DropzoneRejection>::new);
    // Retained while `MotionPresence` fades out a receipt or error so text does not clear mid-exit.
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut last_receipt = use_signal(Vec::<DropzoneFile>::new);
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut last_error = use_signal(Vec::<DropzoneRejection>::new);
    #[cfg(target_arch = "wasm32")]
    let mut picker = use_hook(|| CopyValue::new(None::<web_sys::HtmlInputElement>));
    #[cfg(target_arch = "wasm32")]
    let mut picker_click =
        use_hook(|| CopyValue::new(None::<crate::motion::browser::dom::Listener>));

    #[cfg(target_arch = "wasm32")]
    let mut config = use_hook(|| {
        CopyValue::new((
            accept.clone(),
            max_size,
            multiple,
            on_files_selected,
            on_files_rejected,
        ))
    });
    #[cfg(target_arch = "wasm32")]
    config.set((
        accept.clone(),
        max_size,
        multiple,
        on_files_selected,
        on_files_rejected,
    ));
    #[cfg(target_arch = "wasm32")]
    let receive = use_callback(move |files: Vec<DropzoneFile>| {
        let (accept, max_size, multiple, on_files_selected, on_files_rejected) =
            config.peek().clone();
        let (accepted, rejected) = classify_files(&files, accept.as_deref(), max_size, multiple);
        if !accepted.is_empty() {
            last_receipt.set(accepted.clone());
        }
        if !rejected.is_empty() {
            last_error.set(rejected.clone());
        }
        selected.set(accepted.clone());
        rejections.set(rejected.clone());
        if let Some(cb) = on_files_selected {
            cb.call(accepted);
        }
        if !rejected.is_empty()
            && let Some(cb) = on_files_rejected
        {
            cb.call(rejected);
        }
    });

    let is_disabled = disabled();
    let is_over = over();
    let selected_now = selected();
    let rejections_now = rejections();
    let receipt_present = use_memo(use_reactive((&show_receipt,), move |(show,)| {
        show && !selected().is_empty()
    }));
    let error_present = use_memo(move || !rejections().is_empty());

    let (caller_described_by, forwarded) = extract_described_by(attributes);
    let described_by = build_described_by(
        &id,
        show_receipt,
        !selected_now.is_empty(),
        !rejections_now.is_empty(),
        caller_described_by.as_deref(),
    );
    let state = state_name(
        is_disabled,
        is_over,
        !rejections_now.is_empty(),
        !selected_now.is_empty(),
    );
    let help_accept = help_accept_text(accept.as_deref());
    let help_size = help_size_text(max_size);
    let has_selected = !selected_now.is_empty();

    let receipt_files = if selected_now.is_empty() {
        last_receipt()
    } else {
        selected_now
    };
    let error_list = if rejections_now.is_empty() {
        last_error()
    } else {
        rejections_now
    };

    let receipt_id = format!("{id}-receipt");
    let error_id = format!("{id}-error");
    let help_id = format!("{id}-help");

    let base = attributes!(div {
        class: variant.class(),
        "data-slot": "dropzone",
        "data-part": "root",
        "data-drop": "",
        "data-state": state,
        role: "button",
        tabindex: if is_disabled { "-1" } else { "0" },
        "aria-disabled": is_disabled.then_some("true"),
        "aria-describedby": described_by,
        onclick: move |_event: MouseEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use wasm_bindgen::JsCast;
                if !_event.default_action_enabled() || *disabled.peek() {
                    return;
                }
                let data = _event.data();
                if let Some(input) = picker.peek().as_ref() {
                    let clicked_picker = if let Some(web_ev) = data.downcast::<web_sys::MouseEvent>() {
                        if web_ev.default_prevented() {
                            return;
                        }
                        web_ev
                            .target()
                            .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                            .is_some_and(|node| node.is_same_node(Some(input.as_ref())))
                    } else {
                        false
                    };
                    if !clicked_picker {
                        input.click();
                    }
                }
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            #[cfg(target_arch = "wasm32")]
            let cancelled = !event.default_action_enabled()
                || event
                    .data()
                    .downcast::<web_sys::KeyboardEvent>()
                    .is_some_and(|e| e.default_prevented());
            #[cfg(not(target_arch = "wasm32"))]
            let cancelled = false;
            if cancelled || *disabled.peek() {
                return;
            }
            let key = event.key();
            if key == Key::Enter || matches!(&key, Key::Character(c) if c == " ") {
                event.prevent_default();
                #[cfg(target_arch = "wasm32")]
                if let Some(input) = picker.peek().as_ref() {
                    input.click();
                }
            }
        },
        ondragenter: move |event: DragEvent| {
            #[cfg(target_arch = "wasm32")]
            let cancelled = !event.default_action_enabled()
                || event
                    .data()
                    .downcast::<web_sys::DragEvent>()
                    .is_some_and(|e| e.default_prevented());
            #[cfg(not(target_arch = "wasm32"))]
            let cancelled = false;
            event.prevent_default();
            if !cancelled && !*disabled.peek() {
                let next = *depth.peek() + 1;
                depth.set(next);
                if next > 0 {
                    over.set(true);
                }
            }
        },
        ondragover: move |event: DragEvent| {
            event.prevent_default();
            #[cfg(target_arch = "wasm32")]
            if let Some(drag) = event.data().downcast::<web_sys::DragEvent>()
                && let Some(dt) = drag.data_transfer()
            {
                dt.set_drop_effect(if *disabled.peek() { "none" } else { "copy" });
            }
        },
        ondragleave: move |event: DragEvent| {
            event.prevent_default();
            let next = *depth.peek() - 1;
            if next <= 0 {
                depth.set(0);
                over.set(false);
            } else {
                depth.set(next);
            }
        },
        ondrop: move |event: DragEvent| {
            #[cfg(target_arch = "wasm32")]
            let cancelled = !event.default_action_enabled()
                || event
                    .data()
                    .downcast::<web_sys::DragEvent>()
                    .is_some_and(|e| e.default_prevented());
            #[cfg(not(target_arch = "wasm32"))]
            let cancelled = false;
            event.prevent_default();
            depth.set(0);
            over.set(false);
            #[cfg(target_arch = "wasm32")]
            if !cancelled && !*disabled.peek()
                && let Some(drag) = event.data().downcast::<web_sys::DragEvent>()
            {
                let files = drag.data_transfer().and_then(|dt| dt.files());
                receive.call(files_from_list(files));
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = cancelled;
        },
    });

    rsx! {
        div { ..merge(vec![base, forwarded]),
            input {
                r#type: "file",
                accept: accept.clone(),
                multiple,
                disabled: is_disabled,
                hidden: true,
                style: "display:none",
                onmounted: move |_event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    {
                        use wasm_bindgen::JsCast;
                        let input = _event
                            .data()
                            .downcast::<web_sys::Element>()
                            .and_then(|el| el.clone().dyn_into::<web_sys::HtmlInputElement>().ok());
                        // Stop the hidden picker's click from bubbling back into the dropzone's
                        // delegated Dioxus onclick handler while that handler is still borrowed.
                        let listener = input.as_ref().map(|el| {
                            crate::motion::browser::dom::listen(
                                el.as_ref(),
                                "click",
                                |ev: web_sys::Event| ev.stop_propagation(),
                            )
                        });
                        picker_click.set(listener);
                        picker.set(input);
                    }
                },
                onchange: move |_event: FormEvent| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(input) = picker.peek().clone() {
                        let files = files_from_list(input.files());
                        input.set_value("");
                        receive.call(files);
                    }
                },
            }
            if let Some(children) = children {
                {children}
            } else {
                span { "data-slot": "dropzone-art", "aria-hidden": "true",
                    ShapeMorph { name: SignatureShape::PebbleSoft, class: "v-drop__pebble" }
                    ShapeMorph { name: SignatureShape::Daisy12, class: "v-drop__flower" }
                    span { "data-slot": "dropzone-symbol",
                        Icon { icon: if has_selected { icons::CHECK } else { icons::UPLOAD } }
                    }
                }
                span { "data-slot": "dropzone-copy",
                    b {
                        if is_over {
                            "Let them land here"
                        } else if has_selected {
                            "Ready when you are"
                        } else {
                            "A place for your files"
                        }
                    }
                    span {
                        if is_over {
                            "Release to add your files"
                        } else {
                            "Drop files here, or choose from your device."
                        }
                    }
                }
                span { "data-slot": "dropzone-action",
                    if has_selected {
                        "Choose files again"
                    } else {
                        "Choose files"
                    }
                    Icon { icon: icons::ARROW_UP_RIGHT }
                }
            }
            span { id: help_id, "data-slot": "dropzone-help",
                "{help_accept}"
                if let Some(size_note) = help_size {
                    "{size_note}"
                }
                if !multiple {
                    " One file at a time."
                }
            }
            MotionPresence { present: receipt_present,
                MotionSurface {
                    preset: PresencePreset::Fade,
                    r#as: move |slot: Slot| rsx! { div { ..slot.attributes, {slot.children} } },
                    id: receipt_id,
                    "data-slot": "dropzone-receipt",
                    "data-drop-result": "",
                    role: "status",
                    b {
                        {
                            let count = receipt_files.len();
                            let plural = if count == 1 { "" } else { "s" };
                            format!("{count} file{plural} selected")
                        }
                    }
                    for (index, file) in receipt_files.iter().take(3).enumerate() {
                        span { key: "{file.name}-{index}", "data-slot": "dropzone-file",
                            Icon { icon: icons::FILE }
                            span { title: "{file.name}", "{file.name}" }
                            small { "{file_size(file.size)}" }
                        }
                    }
                    if receipt_files.len() > 3 {
                        small { "And {receipt_files.len() - 3} more." }
                    }
                }
            }
            MotionPresence { present: error_present,
                MotionSurface {
                    preset: PresencePreset::Fade,
                    r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                    id: error_id,
                    "data-slot": "dropzone-error",
                    role: "alert",
                    if let Some(first) = error_list.first() {
                        b {
                            {
                                if error_list.len() == 1 {
                                    first.file.name.clone()
                                } else {
                                    format!("{} files", error_list.len())
                                }
                            }
                            " "
                            "couldn\u{2019}t be added."
                        }
                        " "
                        "{first.reason}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, file_type: &str, size: u64) -> DropzoneFile {
        DropzoneFile {
            name: name.to_string(),
            size,
            file_type: file_type.to_string(),
            last_modified: 0,
        }
    }

    #[test]
    fn file_size_formats_bytes_kilobytes_and_megabytes() {
        assert_eq!(file_size(0), "0 B");
        assert_eq!(file_size(512), "512 B");
        assert_eq!(file_size(1023), "1023 B");
        assert_eq!(file_size(1024), "1 KB");
        assert_eq!(file_size(1536), "2 KB");
        assert_eq!(file_size(1024 * 1024 - 1), "1024 KB");
        assert_eq!(file_size(1024 * 1024), "1.0 MB");
        assert_eq!(file_size(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(file_size(2_621_440), "2.5 MB");
    }

    #[test]
    fn accepts_file_handles_empty_extension_wildcard_and_exact_mime() {
        let png = file("photo.PNG", "image/png", 10);
        let pdf = file("report.pdf", "application/pdf", 10);
        let txt = file("notes.txt", "text/plain", 10);
        let bin = file("archive.zip", "application/zip", 10);
        let unknown = file("blob", "", 10);

        assert!(accepts_file(&bin, None));
        assert!(accepts_file(&bin, Some("")));
        assert!(accepts_file(&bin, Some("   ")));

        assert!(accepts_file(&png, Some("image/*,.pdf")));
        assert!(accepts_file(&pdf, Some("image/*, .PDF")));
        assert!(!accepts_file(&txt, Some("image/*,.pdf")));

        assert!(accepts_file(&txt, Some("text/plain")));
        assert!(!accepts_file(&png, Some("TEXT/PLAIN")));
        assert!(accepts_file(&png, Some(".png")));
        assert!(!accepts_file(&pdf, Some(".png")));

        // Trailing commas and whitespace-only segments must not match files with an empty MIME.
        assert!(!accepts_file(&unknown, Some("image/*,")));
        assert!(!accepts_file(&unknown, Some("image/*,   , .pdf")));
        assert!(!accepts_file(&unknown, Some(" , , ")));
        assert!(accepts_file(&pdf, Some(" , .pdf , ")));

        // Universal wildcard accepts every file, including unknown browser MIME types.
        assert!(accepts_file(&bin, Some("*/*")));
        assert!(accepts_file(&unknown, Some("*/*")));
        assert!(accepts_file(&txt, Some(".pdf, */*")));
    }

    #[test]
    fn classify_files_enforces_multiple_accept_and_max_size() {
        let files = vec![
            file("a.png", "image/png", 1024),
            file("b.exe", "application/octet-stream", 100),
            file("c.pdf", "application/pdf", 1025),
        ];

        let (accepted, rejected) = classify_files(&files, Some("image/*,.pdf"), Some(1024), true);
        assert_eq!(accepted.len(), 1);
        assert_eq!(accepted[0].name, "a.png");

        assert_eq!(rejected.len(), 2);
        assert_eq!(rejected[0].file.name, "b.exe");
        assert_eq!(rejected[0].code, DropzoneRejectionCode::FileType);
        assert_eq!(rejected[0].reason, "This file type is not accepted.");
        assert_eq!(rejected[1].file.name, "c.pdf");
        assert_eq!(rejected[1].code, DropzoneRejectionCode::FileSize);
        assert_eq!(rejected[1].reason, "Choose a file of 1 KiB or less.");

        let (single_accepted, single_rejected) =
            classify_files(&files, Some("image/*,.pdf"), Some(1024), false);
        assert_eq!(single_accepted.len(), 1);
        assert_eq!(single_accepted[0].name, "a.png");
        assert!(single_rejected.is_empty());

        let (unrestricted, none_rejected) = classify_files(&files, None, None, true);
        assert_eq!(unrestricted.len(), 3);
        assert!(none_rejected.is_empty());
    }

    #[test]
    fn help_text_and_described_by_match_upstream() {
        assert_eq!(help_text(None, None, true), "Any file type.");
        assert_eq!(
            help_text(Some("image/*, .pdf"), Some(5 * 1024 * 1024), false),
            "Accepts image/*, .pdf. Up to 5 MiB per file. One file at a time."
        );
        assert_eq!(
            build_described_by("dz-1", true, false, false, None),
            "dz-1-help"
        );
        assert_eq!(
            build_described_by("dz-1", true, true, true, Some("custom-note")),
            "dz-1-help dz-1-receipt dz-1-error custom-note"
        );
        assert_eq!(
            build_described_by("dz-1", false, true, false, Some("custom-note")),
            "dz-1-help custom-note"
        );
    }
}
