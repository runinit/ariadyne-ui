//! Dioxus SSR structural determinism smoke tests across all feature tiers.
//!
//! Each tier test is gated by its Cargo feature so `cargo test --no-default-features --features <tier>`
//! stays green on every composable tier (`primitives`, `organisms`, `core`, `overlays`, `charts`,
//! `effects`, `webgl`, and `full`).

use crate::common;

use common::{assert_has, render};
use dioxus::prelude::*;
use std::collections::HashMap;

/// Attributes whose generated values may carry monotonic counter IDs across `VirtualDom` mounts.
const GENERATED_ID_ATTRS: &[&str] = &[
    "id",
    "for",
    "aria-controls",
    "aria-labelledby",
    "aria-describedby",
    "aria-activedescendant",
    "aria-owns",
    "clip-path",
    "fill",
    "href",
    "name",
];

/// Returns `true` when `token` looks like a generated ID containing a digit after `-`, `_`, or `:`.
fn is_generated_id(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes
        .windows(2)
        .any(|w| matches!(w[0], b'-' | b'_' | b':') && w[1].is_ascii_digit())
}

/// Returns `true` when `slice` begins with `prefix` followed by a tag boundary.
fn tag_matches(slice: &str, prefix: &str) -> bool {
    slice
        .strip_prefix(prefix)
        .is_some_and(|rest| match rest.as_bytes().first() {
            None => true,
            Some(b) => b.is_ascii_whitespace() || matches!(b, b'>' | b'/'),
        })
}

/// Finds the byte index of the unquoted `>` closing the tag that starts at `start`.
fn scan_tag_end(html: &str, start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut in_quote = false;
    let mut j = start + 1;
    while j < bytes.len() {
        match bytes[j] {
            b'"' => in_quote = !in_quote,
            b'>' if !in_quote => return Some(j),
            _ => {}
        }
        j += 1;
    }
    None
}

fn is_self_closing_tag(tag: &str) -> bool {
    tag.strip_suffix('>')
        .is_some_and(|inner| inner.trim_end().ends_with('/'))
}

/// Visits every opening tag `<...>` in `html` in document order, skipping comments,
/// declarations, processing instructions, and closing tags.
fn for_each_start_tag(html: &str, mut f: impl FnMut(&str)) {
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let rest = &html[i..];
        if rest.starts_with("<!--") {
            if let Some(rel_end) = html[i + 4..].find("-->") {
                i = i + 4 + rel_end + 3;
                continue;
            }
            break;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") || rest.starts_with("</") {
            if let Some(rel_end) = html[i + 2..].find('>') {
                i = i + 2 + rel_end + 1;
                continue;
            }
            break;
        }
        let Some(end) = scan_tag_end(html, i) else {
            break;
        };
        f(&html[i..=end]);
        i = end + 1;
    }
}

/// Extracts the balanced `<tag_name ...>...</tag_name>` subtree for the first opening tag
/// matching `tag_name` whose raw start tag contains `marker`.
fn extract_element_subtree<'a>(html: &'a str, tag_name: &str, marker: &str) -> Option<&'a str> {
    let open_prefix = format!("<{tag_name}");
    let close_prefix = format!("</{tag_name}");
    let bytes = html.as_bytes();
    let mut i = 0;
    let mut open_start: Option<usize> = None;
    let mut depth = 0usize;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let rest = &html[i..];
        if rest.starts_with("<!--") {
            if let Some(rel_end) = html[i + 4..].find("-->") {
                i = i + 4 + rel_end + 3;
                continue;
            }
            return None;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            if let Some(rel_end) = html[i + 2..].find('>') {
                i = i + 2 + rel_end + 1;
                continue;
            }
            return None;
        }
        let end = scan_tag_end(html, i)?;
        let tag = &html[i..=end];
        if let Some(start) = open_start {
            if tag_matches(tag, &open_prefix) && !is_self_closing_tag(tag) {
                depth += 1;
            } else if tag_matches(tag, &close_prefix) {
                depth -= 1;
                if depth == 0 {
                    return Some(&html[start..=end]);
                }
            }
        } else if tag_matches(tag, &open_prefix) && tag.contains(marker) {
            if is_self_closing_tag(tag) {
                return Some(tag);
            }
            open_start = Some(i);
            depth = 1;
        }
        i = end + 1;
    }
    None
}

/// Visits every `attr="value"` pair in `html` in document order.
fn for_each_attr<'a>(html: &'a str, mut f: impl FnMut(&'a str, &'a str)) {
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'=' && i + 1 < bytes.len() && bytes[i + 1] == b'"' {
            let name_end = i;
            let mut name_start = i;
            while name_start > 0 {
                let b = bytes[name_start - 1];
                if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b':' {
                    name_start -= 1;
                } else {
                    break;
                }
            }
            let attr_name = &html[name_start..name_end];
            let val_start = i + 2;
            if let Some(rel_end) = html[val_start..].find('"') {
                let val_end = val_start + rel_end;
                f(attr_name, &html[val_start..val_end]);
                i = val_end + 1;
                continue;
            }
        }
        if let Some(ch) = html[i..].chars().next() {
            i += ch.len_utf8();
        } else {
            break;
        }
    }
}

fn map_tokens(value: &str, id_map: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(value.len());
    let mut i = 0;
    let bytes = value.as_bytes();
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            out.push(bytes[i] as char);
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let tok = &value[start..i];
        if let Some(mapped) = id_map.get(tok) {
            out.push_str(mapped);
        } else {
            out.push_str(tok);
        }
    }
    out
}

fn map_attr_value(attr_name: &str, value: &str, id_map: &HashMap<String, String>) -> String {
    if matches!(attr_name, "clip-path" | "fill")
        && let Some(rest) = value.strip_prefix("url(#")
        && let Some(frag) = rest.strip_suffix(')')
    {
        return match id_map.get(frag) {
            Some(mapped) => format!("url(#{mapped})"),
            None => value.to_string(),
        };
    }
    if attr_name == "href"
        && let Some(frag) = value.strip_prefix('#')
    {
        return match id_map.get(frag) {
            Some(mapped) => format!("#{mapped}"),
            None => value.to_string(),
        };
    }
    map_tokens(value, id_map)
}

/// Canonicalizes only generated `id` and `name` definitions encountered in this render using a
/// per-render bijective map, preserving distinct IDs and leaving unmatched or broken references
/// untouched so mismatched ARIA links fail structural equality. Synthetic IDs for unmounted
/// `Tabs` panels (`cojeev-tabs-<N>-content-<val>`) are restricted to inactive triggers
/// (`aria-selected="false"` or `data-state="inactive"`, never active triggers), so a missing
/// active panel fails structural equality.
fn normalize_structural_html(html: &str) -> String {
    let mut id_map: HashMap<String, String> = HashMap::new();
    let mut next_idx = 0usize;

    // Pass 1: register generated ID/name definitions in document order.
    for_each_start_tag(html, |tag| {
        let mut is_inactive_tab_trigger = false;
        let mut is_active_tab_trigger = false;
        for_each_attr(tag, |attr_name, value| {
            if (attr_name == "aria-selected" && value == "false")
                || (attr_name == "data-state" && value == "inactive")
            {
                is_inactive_tab_trigger = true;
            }
            if (attr_name == "aria-selected" && value == "true")
                || (attr_name == "data-state" && value == "active")
            {
                is_active_tab_trigger = true;
            }
        });
        let allow_unmounted_panel = is_inactive_tab_trigger && !is_active_tab_trigger;

        for_each_attr(tag, |attr_name, value| {
            if matches!(attr_name, "id" | "name") {
                for tok in value.split_ascii_whitespace() {
                    if is_generated_id(tok) && !id_map.contains_key(tok) {
                        let mapped = format!("__gen_id_{next_idx}__");
                        next_idx += 1;
                        // Only inactive Tabs panels may be unmounted in SSR; tie their panel ID
                        // to the mounted inactive trigger of the exact same instance and suffix.
                        if allow_unmounted_panel
                            && let Some(rest) = tok.strip_prefix("cojeev-tabs-")
                            && let Some((instance, suffix)) = rest.split_once("-trigger-")
                            && !instance.is_empty()
                            && instance.bytes().all(|b| b.is_ascii_digit())
                        {
                            let panel_id = format!("cojeev-tabs-{instance}-content-{suffix}");
                            id_map
                                .entry(panel_id)
                                .or_insert_with(|| format!("{mapped}-panel"));
                        }
                        id_map.insert(tok.to_string(), mapped);
                    }
                }
            }
        });
    });

    // Pass 2: rewrite definitions and references only when the target exists in `id_map`.
    let bytes = html.as_bytes();
    let mut out = String::with_capacity(html.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'=' && i + 1 < bytes.len() && bytes[i + 1] == b'"' {
            let name_end = i;
            let mut name_start = i;
            while name_start > 0 {
                let b = bytes[name_start - 1];
                if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b':' {
                    name_start -= 1;
                } else {
                    break;
                }
            }
            let attr_name = &html[name_start..name_end];
            let val_start = i + 2;
            if let Some(rel_end) = html[val_start..].find('"') {
                let val_end = val_start + rel_end;
                let value = &html[val_start..val_end];
                out.push_str("=\"");
                if GENERATED_ID_ATTRS.contains(&attr_name) {
                    out.push_str(&map_attr_value(attr_name, value, &id_map));
                } else {
                    out.push_str(value);
                }
                out.push('"');
                i = val_end + 1;
                continue;
            }
        }
        if let Some(ch) = html[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Renders `app` twice in fresh `VirtualDom` instances and asserts identical normalized markup.
fn assert_ssr_deterministic(label: &str, app: fn() -> Element) -> String {
    let first = render(app);
    let second = render(app);
    assert!(!first.is_empty(), "{label}: SSR rendered empty markup");
    assert_eq!(
        normalize_structural_html(&first),
        normalize_structural_html(&second),
        "{label}: SSR markup diverged structurally across renders"
    );
    first
}

#[test]
fn normalizer_rejects_broken_or_mismatched_aria_references() {
    let valid_a = r#"<button role="tab" aria-selected="true" data-state="active" id="cojeev-tabs-8-trigger-one" aria-controls="cojeev-tabs-8-content-one">One</button><button role="tab" aria-selected="false" data-state="inactive" id="cojeev-tabs-8-trigger-two" aria-controls="cojeev-tabs-8-content-two">Two</button><div role="tabpanel" id="cojeev-tabs-8-content-one"></div>"#;
    let valid_b = r#"<button role="tab" aria-selected="true" data-state="active" id="cojeev-tabs-19-trigger-one" aria-controls="cojeev-tabs-19-content-one">One</button><button role="tab" aria-selected="false" data-state="inactive" id="cojeev-tabs-19-trigger-two" aria-controls="cojeev-tabs-19-content-two">Two</button><div role="tabpanel" id="cojeev-tabs-19-content-one"></div>"#;
    let broken_instance = r#"<button role="tab" aria-selected="true" data-state="active" id="cojeev-tabs-8-trigger-one" aria-controls="cojeev-tabs-99-content-one">One</button><button role="tab" aria-selected="false" data-state="inactive" id="cojeev-tabs-8-trigger-two" aria-controls="cojeev-tabs-8-content-two">Two</button><div role="tabpanel" id="cojeev-tabs-8-content-one"></div>"#;
    let swapped = r#"<button role="tab" aria-selected="true" data-state="active" id="cojeev-tabs-8-trigger-one" aria-controls="cojeev-tabs-8-content-two">One</button><button role="tab" aria-selected="false" data-state="inactive" id="cojeev-tabs-8-trigger-two" aria-controls="cojeev-tabs-8-content-two">Two</button><div role="tabpanel" id="cojeev-tabs-8-content-one"></div>"#;
    let bogus_unmounted = r#"<button role="tab" aria-selected="true" data-state="active" id="cojeev-tabs-8-trigger-one" aria-controls="cojeev-tabs-8-content-one">One</button><button role="tab" aria-selected="false" data-state="inactive" id="cojeev-tabs-8-trigger-two" aria-controls="cojeev-tabs-8-content-ghost">Two</button><div role="tabpanel" id="cojeev-tabs-8-content-one"></div>"#;
    let missing_active_a = r#"<button role="tab" aria-selected="true" data-state="active" id="cojeev-tabs-8-trigger-one" aria-controls="cojeev-tabs-8-content-one">One</button><button role="tab" aria-selected="false" data-state="inactive" id="cojeev-tabs-8-trigger-two" aria-controls="cojeev-tabs-8-content-two">Two</button>"#;
    let missing_active_b = r#"<button role="tab" aria-selected="true" data-state="active" id="cojeev-tabs-19-trigger-one" aria-controls="cojeev-tabs-19-content-one">One</button><button role="tab" aria-selected="false" data-state="inactive" id="cojeev-tabs-19-trigger-two" aria-controls="cojeev-tabs-19-content-two">Two</button>"#;

    assert_eq!(
        normalize_structural_html(valid_a),
        normalize_structural_html(valid_b),
        "shifted monotonic counters with matching mounted active and unmounted inactive Tabs references should normalize identically"
    );
    assert_ne!(
        normalize_structural_html(valid_a),
        normalize_structural_html(broken_instance),
        "broken aria-controls instance must not normalize equal to a valid reference"
    );
    assert_ne!(
        normalize_structural_html(valid_a),
        normalize_structural_html(swapped),
        "swapped aria-controls pointing to a different valid panel must not normalize equal"
    );
    assert_ne!(
        normalize_structural_html(valid_a),
        normalize_structural_html(bogus_unmounted),
        "unmounted Tabs panel with no matching trigger must not normalize equal"
    );
    assert_ne!(
        normalize_structural_html(valid_a),
        normalize_structural_html(missing_active_a),
        "missing active Tabs panel must not normalize equal to a mounted active panel"
    );
    assert_ne!(
        normalize_structural_html(missing_active_a),
        normalize_structural_html(missing_active_b),
        "missing active Tabs panel must not synthesize a panel ID across shifted counters"
    );
}

#[test]
fn element_subtree_helper_respects_nesting_and_boundaries() {
    let inside = r#"<div data-slot="preview-canvas"><div>inner</div><span>Live example</span></div><div>Sibling text</div>"#;
    let inside_slice = extract_element_subtree(inside, "div", r#"data-slot="preview-canvas""#)
        .expect("expected preview-canvas subtree");
    assert!(
        inside_slice.contains("Live example"),
        "expected nested content inside preview-canvas: {inside_slice}"
    );
    assert!(
        !inside_slice.contains("Sibling text"),
        "subtree must stop at the matching closing tag: {inside_slice}"
    );

    let sibling =
        r#"<div data-slot="preview-canvas"><div>inner</div></div><div>Live example</div>"#;
    let sibling_slice = extract_element_subtree(sibling, "div", r#"data-slot="preview-canvas""#)
        .expect("expected preview-canvas subtree");
    assert!(
        !sibling_slice.contains("Live example"),
        "content in a following sibling must not be matched inside preview-canvas: {sibling_slice}"
    );
}

#[cfg(feature = "primitives")]
#[test]
fn primitives_ssr_structural_determinism() {
    use ariadyne_ui::ui::*;

    fn app() -> Element {
        rsx! {
            div { class: "ssr-primitives",
                Button { variant: ButtonVariant::Accent, "Save" }
                Input { placeholder: "Name", aria_label: "Name" }
                Badge { "New" }
                Card {
                    CardHeader { CardTitle { "Summary" } }
                    CardContent { "Body" }
                }
                Progress { value: Some(42.0), max: 100.0, aria_label: "Upload progress" }
                Separator {}
                Icon { icon: icons::CHECK_CIRCLE, size: IconSize::Sm }
                Shape { name: ShapeName::Hex }
            }
        }
    }

    let html = assert_ssr_deterministic("primitives", app);
    assert_has(
        &html,
        &[
            r#"data-slot="button""#,
            r#"data-slot="input""#,
            r#"data-slot="badge""#,
            r#"data-slot="card""#,
            r#"data-slot="progress""#,
            r#"data-slot="separator""#,
            r#"data-icon-name="check-circle""#,
            r#"v-shape -hex"#,
        ],
    );
}

#[cfg(feature = "organisms")]
#[test]
fn organisms_ssr_structural_determinism() {
    use ariadyne_ui::ui::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Row {
        name: &'static str,
        count: usize,
    }

    fn app() -> Element {
        let rows = vec![
            Row {
                name: "Alpha",
                count: 3,
            },
            Row {
                name: "Beta",
                count: 7,
            },
        ];
        let columns = vec![
            DataTableColumn::new(
                "name",
                "Name",
                Callback::new(|row: Row| rsx! { "{row.name}" }),
            ),
            DataTableColumn::new(
                "count",
                "Count",
                Callback::new(|row: Row| rsx! { "{row.count}" }),
            )
            .numeric(true),
        ];
        let layout = BentoLayout {
            columns: 4,
            rows: 2,
            seed: 7,
            tiles: vec![
                BentoTile {
                    id: "t1".into(),
                    x: 0,
                    y: 0,
                    width: 2,
                    height: 2,
                    label: "One".into(),
                },
                BentoTile {
                    id: "t2".into(),
                    x: 2,
                    y: 0,
                    width: 2,
                    height: 2,
                    label: "Two".into(),
                },
            ],
        };
        let nodes = vec![TreeNode {
            children: Some(vec![TreeNode::file("readme", "README.md")]),
            ..TreeNode::folder("docs", "Docs")
        }];

        rsx! {
            div { class: "ssr-organisms",
                DataTable { data: rows, columns, caption: "Items" }
                BentoGrid { layout }
                Tree {
                    aria_label: "Project files",
                    nodes,
                    expanded_ids: vec!["docs".to_string()],
                    on_expanded_change: move |_| {},
                    on_selection_change: move |_| {},
                }
                Carousel {
                    aria_label: "Slides",
                    CarouselContent {
                        CarouselItem { aria_label: "1 of 2: First", "First" }
                        CarouselItem { aria_label: "2 of 2: Second", "Second" }
                    }
                    CarouselNavigation {
                        CarouselPrevious {}
                        CarouselNext {}
                    }
                }
                Questionnaire {
                    QuestionnaireProgress { value: 1.0, total: 2.0, label: "Progress" }
                    QuestionnaireQuestion {
                        legend { "Cadence" }
                        QuestionnaireOptions {
                            name: Some("cadence".to_string()),
                            default_value: Some("daily".to_string()),
                            aria_label: "Cadence",
                            QuestionnaireOption {
                                value: "daily",
                                QuestionnaireOptionBody { "Daily" }
                            }
                            QuestionnaireOption {
                                value: "weekly",
                                QuestionnaireOptionBody { "Weekly" }
                            }
                        }
                    }
                }
            }
        }
    }

    let html = assert_ssr_deterministic("organisms", app);
    assert_has(
        &html,
        &[
            r#"data-slot="data-table""#,
            r#"data-slot="bento-grid""#,
            r#"data-slot="tree""#,
            r#"data-slot="carousel""#,
            r#"data-slot="questionnaire""#,
        ],
    );
}

#[cfg(feature = "overlays")]
#[test]
fn overlays_ssr_structural_determinism() {
    use ariadyne_ui::ui::*;

    fn app() -> Element {
        rsx! {
            AppearanceProvider {
                TooltipProvider {
                    div { class: "ssr-overlays",
                        Dialog {
                            DialogTrigger { "Open dialog" }
                            DialogContent {
                                DialogTitle { "Settings" }
                                DialogDescription { "Preferences" }
                            }
                        }
                        Popover {
                            PopoverTrigger { "Info" }
                            PopoverContent { "Popover details" }
                        }
                        Select {
                            SelectTrigger {
                                SelectValue { placeholder: "Choose one" }
                            }
                            SelectContent {
                                SelectItem { value: "a", "Alpha" }
                            }
                        }
                        Tabs { default_value: "one".to_string(),
                            TabsList { "aria-label": "Sections",
                                TabsTrigger { value: "one".to_string(), "One" }
                                TabsTrigger { value: "two".to_string(), "Two" }
                            }
                            TabsContent { value: "one".to_string(), "Panel one" }
                            TabsContent { value: "two".to_string(), "Panel two" }
                        }
                        DropdownMenu {
                            DropdownMenuTrigger { chevron: true, "Actions" }
                            DropdownMenuContent {
                                DropdownMenuItem { "Duplicate" }
                            }
                        }
                        Calendar {
                            "aria-label": "Appointment calendar",
                            default_month: CalendarDate { year: 2026, month: 9, day: 1 },
                            today: CalendarDate { year: 2026, month: 9, day: 10 },
                        }
                        Tooltip {
                            TooltipTrigger { "Hover me" }
                            TooltipContent { "Helpful note" }
                        }
                    }
                }
            }
        }
    }

    let html = assert_ssr_deterministic("overlays", app);
    assert_has(
        &html,
        &[
            r#"data-slot="dialog-trigger""#,
            r#"data-slot="popover-trigger""#,
            r#"data-slot="select""#,
            r#"data-slot="tabs""#,
            r#"data-slot="dropdown-menu-trigger""#,
            r#"data-slot="calendar""#,
            r#"data-slot="tooltip-trigger""#,
        ],
    );

    use std::collections::HashSet;
    let mut active_tab_controls = Vec::new();
    let mut mounted_tabpanels = HashSet::new();
    for_each_start_tag(&html, |tag| {
        let mut role = None;
        let mut aria_selected = None;
        let mut aria_controls = None;
        let mut id = None;
        for_each_attr(tag, |attr_name, value| match attr_name {
            "role" => role = Some(value),
            "aria-selected" => aria_selected = Some(value),
            "aria-controls" => aria_controls = Some(value),
            "id" => id = Some(value),
            _ => {}
        });
        if role == Some("tab") && aria_selected == Some("true") {
            active_tab_controls.push(
                aria_controls
                    .expect("active tab trigger must declare aria-controls")
                    .to_string(),
            );
        }
        if role == Some("tabpanel")
            && let Some(panel_id) = id
        {
            mounted_tabpanels.insert(panel_id.to_string());
        }
    });
    assert!(
        !active_tab_controls.is_empty(),
        "expected at least one active tab trigger"
    );
    for target in &active_tab_controls {
        assert!(
            mounted_tabpanels.contains(target),
            "active tab aria-controls={target:?} did not resolve to a mounted role=\"tabpanel\""
        );
    }
}

#[cfg(feature = "charts")]
#[test]
fn charts_ssr_structural_determinism() {
    use ariadyne_ui::ui::*;

    fn app() -> Element {
        let data = vec![
            ChartPoint::new("Mon", [("notes", Some(12.0)), ("ideas", Some(8.0))]),
            ChartPoint::new("Tue", [("notes", Some(18.0)), ("ideas", Some(10.0))]),
            ChartPoint::new("Wed", [("notes", Some(9.0)), ("ideas", Some(14.0))]),
        ];
        let series = vec![
            ChartSeries::new("notes", "Notes"),
            ChartSeries::new("ideas", "Ideas"),
        ];

        rsx! {
            div { class: "ssr-charts",
                AreaChart { data: data.clone(), series: series.clone() }
                BarChart { data: data.clone(), series: series.clone() }
                RadarChart { data, series, max: 25.0 }
            }
        }
    }

    let html = assert_ssr_deterministic("charts", app);
    assert_has(
        &html,
        &[
            r#"aria-label="Area chart visible data""#,
            r#"aria-label="Bar chart visible data""#,
            r#"aria-label="Radar chart visible data""#,
            r#"data-slot="chart-mark""#,
        ],
    );
}

#[cfg(feature = "effects")]
#[test]
fn effects_ssr_structural_determinism() {
    use ariadyne_ui::ui::*;

    fn app() -> Element {
        rsx! {
            div { class: "ssr-effects",
                Marquee { items: vec![rsx! { "One" }, rsx! { "Two" }] }
                ShapeArtwork { name: SignatureShape::Daisy12, filled: true, label: "Daisy" }
                ScrollReveal { text: "Quiet motion", paused: true }
                WordStream { text: "First thought | Second thought", paused: true }
                ClickSpark { button { "Spark" } }
            }
        }
    }

    let html = assert_ssr_deterministic("effects", app);
    assert_has(
        &html,
        &[
            r#"data-slot="marquee""#,
            r#"data-slot="shape-artwork""#,
            r#"data-slot="scroll-reveal""#,
            r#"data-slot="word-stream""#,
            r#"data-slot="click-spark""#,
        ],
    );
}

#[cfg(feature = "webgl")]
#[test]
fn webgl_ssr_fallbacks_and_structural_determinism() {
    use ariadyne_ui::ui::{
        AppearanceProvider, ContourField, GlassSculpture, Preview, ShapeScene, TooltipProvider,
        living_shader::FieldTone,
    };
    use common::assert_lacks;

    fn contour_app() -> Element {
        rsx! { ContourField { tone: FieldTone::Cool, paused: true } }
    }
    fn shape_scene_app() -> Element {
        rsx! { ShapeScene {} }
    }
    fn glass_app() -> Element {
        rsx! { GlassSculpture { paused: true } }
    }
    fn preview_app() -> Element {
        rsx! {
            AppearanceProvider {
                TooltipProvider {
                    Preview { code: "let x = 1;", "Live example" }
                }
            }
        }
    }

    let contour = assert_ssr_deterministic("contour-field", contour_app);
    assert_has(
        &contour,
        &[
            r#"data-slot="contour-field""#,
            r#"data-renderer="pending""#,
            r#"data-slot="field-fallback""#,
            r#"data-slot="field-canvas""#,
        ],
    );
    assert_lacks(
        &contour,
        &[r#"data-renderer="webgl""#, "NaN", "Infinity", "undefined"],
    );

    let shape = assert_ssr_deterministic("shape-scene", shape_scene_app);
    assert_has(
        &shape,
        &[
            r#"data-slot="shape-scene""#,
            r#"data-renderer="pending""#,
            r#"data-slot="shape-scene-fallback""#,
            r#"data-slot="shape""#,
            r#"data-slot="shape-scene-surface""#,
        ],
    );
    assert_lacks(
        &shape,
        &[r#"data-renderer="webgl""#, "NaN", "Infinity", "undefined"],
    );

    let glass = assert_ssr_deterministic("glass-sculpture", glass_app);
    assert_has(
        &glass,
        &[
            r#"data-slot="glass-sculpture""#,
            r#"data-renderer="pending""#,
            r#"<svg data-slot="material-still""#,
            r#"data-slot="material-canvas""#,
        ],
    );
    assert_lacks(
        &glass,
        &[r#"data-renderer="webgl""#, "NaN", "Infinity", "undefined"],
    );
    let still_svg = extract_element_subtree(&glass, "svg", r#"data-slot="material-still""#)
        .expect(r#"expected <svg data-slot="material-still"> subtree"#);
    let mut has_non_empty_path = false;
    for_each_start_tag(still_svg, |tag| {
        if tag_matches(tag, "<path") {
            for_each_attr(tag, |attr_name, value| {
                if attr_name == "d" && !value.trim().is_empty() {
                    has_non_empty_path = true;
                }
            });
        }
    });
    assert!(
        has_non_empty_path,
        "expected non-empty <path d=\"...\"> inside material-still: {still_svg}"
    );

    let preview = assert_ssr_deterministic("preview", preview_app);
    assert_has(
        &preview,
        &[r#"data-slot="preview""#, r#"data-slot="preview-canvas""#],
    );
    assert_lacks(&preview, &["NaN", "Infinity", "undefined"]);
    let canvas = extract_element_subtree(&preview, "div", r#"data-slot="preview-canvas""#)
        .expect(r#"expected <div data-slot="preview-canvas"> subtree"#);
    assert!(
        canvas.contains("Live example"),
        "expected example content inside preview-canvas: {canvas}"
    );
    assert!(
        !canvas.contains("let x = 1;"),
        "preview-canvas subtree must exclude the sibling code panel: {canvas}"
    );
}

#[cfg(feature = "primitives")]
#[test]
fn theme_scope_ssr_structural_determinism() {
    use ariadyne_ui::theme::{
        Rgb, RoleOverrides, ThemeAccents, ThemeMode, ThemeScope, ThemeSpec, ThemeSurfaces,
        ThemeVariant, paper_theme, tide_theme,
    };

    fn app() -> Element {
        let custom = ThemeSpec {
            id: "meadow".to_string(),
            name: "Meadow".to_string(),
            description: "Custom checked-Rgb theme".to_string(),
            attribution: None,
            light: ThemeVariant {
                id: "meadow-light".to_string(),
                name: "Meadow Light".to_string(),
                mode: ThemeMode::Light,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#f5f9f2").expect("valid meadow canvas"),
                    paper: Rgb::WHITE,
                    inset: Rgb::parse_hex("#e4ede0").expect("valid meadow inset"),
                },
                foreground_seed: Rgb::parse_hex("#526050").expect("valid meadow seed"),
                ink_pole: None,
                accents: ThemeAccents {
                    pink: Rgb::parse_hex("#eab2c8").expect("valid meadow pink"),
                    olive: Rgb::parse_hex("#a8c78a").expect("valid meadow olive"),
                    blue: Rgb::parse_hex("#9cc4e8").expect("valid meadow blue"),
                    yellow: Rgb::parse_hex("#f0d77d").expect("valid meadow yellow"),
                },
                semantics: None,
                charts: None,
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            dark: ThemeVariant {
                id: "meadow-dark".to_string(),
                name: "Meadow Dark".to_string(),
                mode: ThemeMode::Dark,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#121814").expect("valid meadow dark canvas"),
                    paper: Rgb::parse_hex("#1d2620").expect("valid meadow dark paper"),
                    inset: Rgb::parse_hex("#29342c").expect("valid meadow dark inset"),
                },
                foreground_seed: Rgb::parse_hex("#88998c").expect("valid meadow dark seed"),
                ink_pole: None,
                accents: ThemeAccents {
                    pink: Rgb::parse_hex("#eab2c8").expect("valid meadow pink"),
                    olive: Rgb::parse_hex("#a8c78a").expect("valid meadow olive"),
                    blue: Rgb::parse_hex("#9cc4e8").expect("valid meadow blue"),
                    yellow: Rgb::parse_hex("#f0d77d").expect("valid meadow yellow"),
                },
                semantics: None,
                charts: None,
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            extra_variants: Vec::new(),
        };

        rsx! {
            ThemeScope {
                id: "ssr-outer-paper",
                theme: Some(paper_theme()),
                mode: Some(ThemeMode::Light),
                contrast: Some(60.0),
                ThemeScope {
                    id: "ssr-inner-tide",
                    theme: Some(tide_theme()),
                    mode: Some(ThemeMode::Dark),
                    contrast: Some(75.0),
                    span { "Inner Tide" }
                }
                ThemeScope {
                    id: "ssr-custom-meadow",
                    theme: Some(custom),
                    mode: Some(ThemeMode::Light),
                    contrast: Some(60.0),
                    span { "Custom Meadow" }
                }
            }
        }
    }

    let html = assert_ssr_deterministic("theme-scope-nested", app);
    let mut canvas_by_id = HashMap::new();
    for_each_start_tag(&html, |tag| {
        let mut id = None;
        let mut slot = None;
        let mut style = None;
        for_each_attr(tag, |attr_name, value| match attr_name {
            "id" => id = Some(value),
            "data-slot" => slot = Some(value),
            "style" => style = Some(value),
            _ => {}
        });
        if slot == Some("theme-scope")
            && let Some(elem_id) = id
            && let Some(style_str) = style
            && let Some(canvas) = style_str
                .split(';')
                .filter_map(|decl| decl.split_once(':'))
                .find(|(k, _)| k.trim() == "--v-canvas")
                .map(|(_, v)| v.trim().to_string())
        {
            canvas_by_id.insert(elem_id.to_string(), canvas);
        }
    });
    assert_eq!(
        canvas_by_id.get("ssr-outer-paper").map(String::as_str),
        Some("#f8f6f1")
    );
    assert_eq!(
        canvas_by_id.get("ssr-inner-tide").map(String::as_str),
        Some("#101b24")
    );
    assert_eq!(
        canvas_by_id.get("ssr-custom-meadow").map(String::as_str),
        Some("#f5f9f2")
    );
}

#[cfg(feature = "overlays")]
#[test]
fn appearance_ssr_structural_determinism_and_aria_links() {
    use ariadyne_ui::ui::{AppearanceControls, AppearanceProvider};
    use std::collections::HashSet;

    fn app() -> Element {
        rsx! {
            AppearanceProvider {
                AppearanceControls {}
            }
        }
    }

    let html = assert_ssr_deterministic("appearance", app);
    assert_has(
        &html,
        &[
            r#"data-slot="appearance-controls""#,
            r#"role="combobox""#,
            r#"role="slider""#,
        ],
    );

    let mut ids = HashSet::new();
    let mut for_refs = Vec::new();
    let mut labelledby_refs = Vec::new();
    for_each_start_tag(&html, |tag| {
        for_each_attr(tag, |attr_name, value| match attr_name {
            "id" if !value.is_empty() => {
                ids.insert(value.to_string());
            }
            "for" if !value.is_empty() => {
                for_refs.push(value.to_string());
            }
            "aria-labelledby" if !value.is_empty() => {
                for token in value.split_ascii_whitespace() {
                    labelledby_refs.push(token.to_string());
                }
            }
            _ => {}
        });
    });

    assert!(
        !for_refs.is_empty(),
        "expected at least one label[for] reference in AppearanceControls"
    );
    assert!(
        !labelledby_refs.is_empty(),
        "expected at least one aria-labelledby reference in AppearanceControls"
    );
    for target in &for_refs {
        assert!(
            ids.contains(target),
            "label[for]={target:?} did not resolve to any mounted id"
        );
    }
    for target in &labelledby_refs {
        assert!(
            ids.contains(target),
            "aria-labelledby={target:?} did not resolve to any mounted id"
        );
    }
}
