//! Drift guard, WCAG 2.2 contrast sweep, persistence contract, and SSR scoping tests for the
//! data-driven theme engine (`crates/ariadyne-ui/src/theme/`).

use crate::common;

use ariadyne_ui::theme::{
    BENTO_HINT_OPACITY, ColorParseError, ContrastBackground, ContrastDiagnostic,
    LEGACY_APPEARANCE_STORAGE_KEY, Rgb, RoleOverrides, THEME_PREFERENCES_VERSION,
    THEME_STORAGE_KEY, ThemeAccents, ThemeError, ThemeMode, ThemePreferences, ThemeRole,
    ThemeScope, ThemeSpec, ThemeSurfaces, ThemeVariant, WCAG_BOUNDARY_MIN, WCAG_TEXT_MIN,
    builtin_themes, composited_contrast_ratio, paper_theme, resolve_theme, resolve_variant,
    rose_pine_dawn_variant, rose_pine_moon_variant, rose_pine_theme, tide_theme,
};
use dioxus::prelude::*;
use std::collections::HashMap;

const TOKENS_CSS: &str = include_str!("../../../styles/tokens.css");
const LIGHT_START_MARKER: &str = "/* @generated-tokens:light:start */";
const LIGHT_END_MARKER: &str = "/* @generated-tokens:light:end */";
const DARK_START_MARKER: &str = "/* @generated-tokens:dark:start */";
const DARK_END_MARKER: &str = "/* @generated-tokens:dark:end */";

fn strip_css_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("*/") else {
            return out;
        };
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

fn parse_custom_props(block: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for decl in block.split(';') {
        let Some((raw_name, raw_val)) = decl.split_once(':') else {
            continue;
        };
        let name = raw_name.trim();
        if name.starts_with("--") {
            map.insert(name.to_string(), raw_val.trim().to_string());
        }
    }
    map
}

/// Extracts custom property declarations for top-level selector blocks (ignoring `@media`).
fn parse_top_level_rule_props(css: &str, selector: &str) -> HashMap<String, String> {
    let stripped = strip_css_comments(css);
    let bytes = stripped.as_bytes();
    let mut depth = 0usize;
    let mut header_start = 0usize;
    let mut block_start = 0usize;
    let mut active_match = false;
    let mut props = HashMap::new();

    for (idx, &b) in bytes.iter().enumerate() {
        match b {
            b'{' => {
                if depth == 0 {
                    let header = stripped[header_start..idx].trim();
                    active_match = header == selector;
                    block_start = idx + 1;
                }
                depth += 1;
            }
            b'}' => {
                if depth == 1 && active_match {
                    for (k, v) in parse_custom_props(&stripped[block_start..idx]) {
                        props.insert(k, v);
                    }
                    active_match = false;
                }
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    header_start = idx + 1;
                }
            }
            _ => {}
        }
    }
    props
}

fn parse_delimited_block_props(
    css: &str,
    start_marker: &str,
    end_marker: &str,
) -> HashMap<String, String> {
    let start = css
        .find(start_marker)
        .unwrap_or_else(|| panic!("missing marker {start_marker}"))
        + start_marker.len();
    let end = css
        .find(end_marker)
        .unwrap_or_else(|| panic!("missing marker {end_marker}"));
    assert!(
        end > start,
        "reversed markers {start_marker} / {end_marker}"
    );
    parse_custom_props(&strip_css_comments(&css[start..end]))
}

fn resolve_css_var_value(value: &str, table: &HashMap<String, String>, max_depth: usize) -> String {
    let mut current = value.trim().to_string();
    for _ in 0..max_depth {
        let Some(rest) = current.strip_prefix("var(") else {
            break;
        };
        let Some(inner) = rest.strip_suffix(')') else {
            break;
        };
        let var_name = inner.split(',').next().unwrap_or(inner).trim();
        let Some(next) = table.get(var_name) else {
            break;
        };
        current = next.trim().to_string();
    }
    current
}

fn extract_tag_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!(r#"{name}=""#);
    let mut offset = 0;
    while let Some(rel) = tag[offset..].find(&needle) {
        let abs = offset + rel;
        let boundary_ok = abs == 0 || tag.as_bytes()[abs - 1].is_ascii_whitespace();
        if boundary_ok {
            let start = abs + needle.len();
            let end = tag[start..].find('"')? + start;
            return Some(&tag[start..end]);
        }
        offset = abs + needle.len();
    }
    None
}

fn extract_start_tag_by_id<'a>(html: &'a str, id: &str) -> &'a str {
    let needle = format!(r#"id="{id}""#);
    let pos = html
        .find(&needle)
        .unwrap_or_else(|| panic!("missing element with {needle} in {html}"));
    let start = html[..pos]
        .rfind('<')
        .unwrap_or_else(|| panic!("missing '<' before {needle}"));
    let end = html[pos..]
        .find('>')
        .unwrap_or_else(|| panic!("missing '>' after {needle}"))
        + pos;
    &html[start..=end]
}

fn extract_inline_token<'a>(style: &'a str, token: &str) -> Option<&'a str> {
    for decl in style.split(';') {
        let Some((k, v)) = decl.split_once(':') else {
            continue;
        };
        if k.trim() == token {
            return Some(v.trim());
        }
    }
    None
}

#[test]
fn tokens_css_matches_paper_core_chart_and_market_tokens_without_drift() {
    let root_light = parse_top_level_rule_props(TOKENS_CSS, ":root");
    let root_dark_overrides = parse_top_level_rule_props(TOKENS_CSS, r#":root[data-mode="dark"]"#);
    let mut root_dark = root_light.clone();
    root_dark.extend(root_dark_overrides.clone());

    let light_block = parse_delimited_block_props(TOKENS_CSS, LIGHT_START_MARKER, LIGHT_END_MARKER);
    let dark_block = parse_delimited_block_props(TOKENS_CSS, DARK_START_MARKER, DARK_END_MARKER);

    let paper = paper_theme();
    let light = resolve_theme(&paper, ThemeMode::Light, 60.0).unwrap();
    let dark = resolve_theme(&paper, ThemeMode::Dark, 60.0).unwrap();

    assert_eq!(light.core_79_css_vars().len(), 79);
    assert_eq!(dark.core_79_css_vars().len(), 79);
    assert_eq!(light_block.len(), 79);
    assert_eq!(dark_block.len(), 79);

    for (mode_label, resolved, rule_map, block_map) in [
        ("light", &light, &root_light, &light_block),
        ("dark", &dark, &root_dark, &dark_block),
    ] {
        for (name, expected) in resolved.core_79_css_vars() {
            let rule_val = rule_map
                .get(*name)
                .unwrap_or_else(|| panic!("{mode_label}: missing {name} in tokens.css rule"));
            assert!(
                rule_val.eq_ignore_ascii_case(expected),
                "{mode_label}: rule drift for {name}: tokens.css={rule_val:?} != rust={expected:?}"
            );
            let block_val = block_map
                .get(*name)
                .unwrap_or_else(|| panic!("{mode_label}: missing {name} in generated block"));
            assert!(
                block_val.eq_ignore_ascii_case(expected),
                "{mode_label}: block drift for {name}: tokens.css={block_val:?} != \
                 rust={expected:?}"
            );
        }

        let chart_vars = resolved.chart_css_vars();
        let expected_chart_keys = [
            "--chart-1",
            "--chart-2",
            "--chart-3",
            "--chart-4",
            "--chart-5",
            "--chart-positive",
            "--chart-negative",
            "--chart-neutral",
            "--chart-seq-1",
            "--chart-seq-2",
            "--chart-seq-3",
            "--chart-seq-4",
            "--chart-seq-5",
            "--chart-div-neg",
            "--chart-div-mid",
            "--chart-div-pos",
        ];
        assert_eq!(chart_vars.len(), expected_chart_keys.len());
        for key in expected_chart_keys {
            let expected = chart_vars
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.as_str())
                .unwrap_or_else(|| panic!("{mode_label}: missing resolved chart token {key}"));
            let raw = rule_map
                .get(key)
                .unwrap_or_else(|| panic!("{mode_label}: missing {key} in tokens.css"));
            let actual = resolve_css_var_value(raw, rule_map, 8);
            assert!(
                actual.eq_ignore_ascii_case(expected),
                "{mode_label}: chart drift for {key}: tokens.css={raw:?} \
                 (resolved {actual:?}) != rust={expected:?}"
            );
        }

        let market = resolved.market_css_vars();
        assert_eq!(market.len(), 20);
        assert_eq!(&resolved.css_vars()[79 + 16..], market);
        let mut generated = format!("/* @generated-market-tokens:{mode_label}:start */\n");
        for (name, expected) in market {
            assert_eq!(rule_map.get(*name), Some(expected), "{mode_label}: {name}");
            assert_eq!(resolved.token(name), Some(expected.as_str()));
            assert_eq!(
                extract_inline_token(resolved.inline_style(), name),
                Some(expected.as_str())
            );
            generated.push_str(&format!("{name}:{expected};\n"));
        }
        generated.push_str(&format!("/* @generated-market-tokens:{mode_label}:end */"));
        assert!(
            TOKENS_CSS.contains(&generated),
            "{mode_label}: market block drift"
        );

        for [ink, tint] in market.as_chunks::<2>().0 {
            let checks: Vec<_> = resolved
                .checks()
                .iter()
                .filter(|check| format!("--v-{}", check.role) == ink.0)
                .collect();
            assert_eq!(checks.len(), 4, "{mode_label}: {}", ink.0);
            for surface in [
                ContrastBackground::Canvas,
                ContrastBackground::Paper,
                ContrastBackground::Inset,
            ] {
                assert!(checks.iter().any(|check| check.background == surface));
            }
            assert!(
                checks
                    .iter()
                    .all(|check| check.foreground.to_hex() == ink.1)
            );
            assert!(checks.iter().any(|check| {
                format!("--v-{}", check.background) == tint.0
                    && check.background_color.to_hex() == tint.1
            }));
        }

        let down = resolved.token("--v-market-down").unwrap();
        let rejected = resolved.token("--v-exec-rejected").unwrap();
        let danger = resolved.token("--v-danger-ink").unwrap();
        assert_ne!(down, danger);
        assert_ne!(rejected, danger);
        assert_ne!(down, rejected);
    }
}

#[test]
fn contrast_sweep_enforces_wcag_minimums_and_reports_saturation() {
    let slider_stops: Vec<f64> = (0..=100).map(f64::from).collect();
    let boundary_inputs = [
        -50.0, -0.01, 0.0, 0.5, 12.5, 33.333, 59.9, 60.0, 60.1, 99.5, 100.0, 150.0,
    ];
    let mut all_contrasts = slider_stops;
    all_contrasts.extend(boundary_inputs);

    for theme in builtin_themes() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for non_finite in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert!(
                    matches!(
                        resolve_theme(&theme, mode, non_finite),
                        Err(ThemeError::InvalidContrast(_))
                    ),
                    "{}/{mode:?} must reject non-finite contrast {non_finite:?}",
                    theme.id
                );
            }

            let at_zero = resolve_theme(&theme, mode, 0.0).unwrap();
            let at_neg = resolve_theme(&theme, mode, -50.0).unwrap();
            assert_eq!(at_zero.inline_style(), at_neg.inline_style());

            let at_hundred = resolve_theme(&theme, mode, 100.0).unwrap();
            let at_over = resolve_theme(&theme, mode, 150.0).unwrap();
            assert_eq!(at_hundred.inline_style(), at_over.inline_style());

            for &contrast in &all_contrasts {
                let resolved = resolve_theme(&theme, mode, contrast).unwrap();
                for check in resolved.checks() {
                    let expected_min = match check.role {
                        ThemeRole::Text
                        | ThemeRole::TextSecondary
                        | ThemeRole::TextMuted
                        | ThemeRole::OnAccent
                        | ThemeRole::OnAccentHint78
                        | ThemeRole::AccentInk
                        | ThemeRole::OliveInk
                        | ThemeRole::DangerInk
                        | ThemeRole::SelectionInk
                        | ThemeRole::PrimaryAction
                        | ThemeRole::StatusOkInk
                        | ThemeRole::StatusWarnInk
                        | ThemeRole::StatusDangerInk
                        | ThemeRole::StatusInfoInk
                        | ThemeRole::StatusPendingInk
                        | ThemeRole::MarketUp
                        | ThemeRole::MarketDown
                        | ThemeRole::MarketFlat
                        | ThemeRole::MarketBid
                        | ThemeRole::MarketAsk
                        | ThemeRole::ExecFilled
                        | ThemeRole::ExecPartial
                        | ThemeRole::ExecWorking
                        | ThemeRole::ExecStale
                        | ThemeRole::ExecRejected => WCAG_TEXT_MIN,
                        ThemeRole::Edge
                        | ThemeRole::SelectionEdge
                        | ThemeRole::FocusRing
                        | ThemeRole::ChartPositive
                        | ThemeRole::ChartNegative
                        | ThemeRole::ChartNeutral => WCAG_BOUNDARY_MIN,
                        ThemeRole::Border => 0.0,
                    };
                    if expected_min > 0.0 {
                        assert!(
                            check.required >= expected_min,
                            "{}/{mode:?}@{contrast}: {} on {} required {} < {expected_min}",
                            theme.id,
                            check.role,
                            check.background,
                            check.required
                        );
                        assert!(
                            check.achieved >= expected_min,
                            "{}/{mode:?}@{contrast}: {} on {} achieved {:.4} < {expected_min}",
                            theme.id,
                            check.role,
                            check.background,
                            check.achieved
                        );
                    }
                }
            }
        }
    }

    // Rosé Pine Moon dark inset #393552 at contrast 60.0 -> preferred 12.2:1.
    let moon = resolve_variant(&rose_pine_moon_variant(), 60.0).unwrap();
    assert!(moon.has_saturation());
    assert!(moon.diagnostics().iter().any(|diag| matches!(
        diag,
        ContrastDiagnostic::PreferredSaturated {
            role: ThemeRole::Text,
            background: ContrastBackground::Inset,
            preferred,
            required,
            ..
        } if (*preferred - 12.2).abs() < 1e-9 && (*required - WCAG_TEXT_MIN).abs() < 1e-9
    )));

    // Paper dark inset #292f37 at contrast 100.0 -> preferred 15.0:1.
    let paper_dark = resolve_theme(&paper_theme(), ThemeMode::Dark, 100.0).unwrap();
    assert!(paper_dark.has_saturation());
    assert!(paper_dark.diagnostics().iter().any(|diag| matches!(
        diag,
        ContrastDiagnostic::PreferredSaturated {
            role: ThemeRole::Text,
            background: ContrastBackground::Inset,
            preferred,
            required,
            ..
        } if (*preferred - 15.0).abs() < 1e-9 && (*required - WCAG_TEXT_MIN).abs() < 1e-9
    )));
}

#[test]
fn malformed_hex_inputs_are_rejected_without_black_fallback() {
    for bad in [
        "",
        "fff",
        "#12",
        "#12345",
        "#GGGGGG",
        "#12345678",
        " #ffffff",
    ] {
        let err: ColorParseError = match Rgb::parse_hex(bad) {
            Err(err) => err,
            Ok(rgb) => panic!("expected ColorParseError for {bad:?}, got {rgb}"),
        };
        assert!(!err.to_string().is_empty());
    }
    assert_eq!(Rgb::parse_hex("#fff"), Ok(Rgb::WHITE));
    assert_eq!(Rgb::parse_hex("#14171b"), Ok(Rgb::new(0x14, 0x17, 0x1b)));
}

#[test]
fn unsafe_role_overrides_fail_including_bento_78_percent_composited_check() {
    let mut low_text = paper_theme().light;
    low_text.overrides.text = Some(Rgb::new(0xee, 0xe9, 0xe1));
    assert!(matches!(
        resolve_variant(&low_text, 60.0),
        Err(ThemeError::UnsafeOverride {
            role: ThemeRole::Text,
            background: ContrastBackground::Canvas,
            ..
        })
    ));

    let mut low_edge = paper_theme().light;
    low_edge.overrides.edge = Some(Rgb::new(0xe0, 0xe0, 0xe0));
    assert!(matches!(
        resolve_variant(&low_edge, 60.0),
        Err(ThemeError::UnsafeOverride {
            role: ThemeRole::Edge,
            background: ContrastBackground::Canvas,
            ..
        })
    ));

    let ink = Rgb::new(0x14, 0x17, 0x1b);
    let rose = Rgb::parse_hex("#d7827e").unwrap();
    let solid = ink.contrast_ratio(rose);
    let hint_78 = composited_contrast_ratio(ink, BENTO_HINT_OPACITY, rose);
    assert!(
        solid >= WCAG_TEXT_MIN,
        "expected solid ratio {solid:.2} >= 4.5"
    );
    assert!(
        hint_78 < WCAG_TEXT_MIN,
        "expected 78% Bento hint ratio {hint_78:.2} < 4.5"
    );

    let mut dawn = rose_pine_dawn_variant();
    dawn.overrides.on_accent = Some(ink);
    assert!(matches!(
        resolve_variant(&dawn, 60.0),
        Err(ThemeError::UnsafeOverride {
            role: ThemeRole::OnAccentHint78,
            background: ContrastBackground::Accent(0),
            opacity,
            achieved,
            required,
            ..
        }) if (opacity - BENTO_HINT_OPACITY).abs() < 1e-9
            && achieved < WCAG_TEXT_MIN
            && (required - WCAG_TEXT_MIN).abs() < 1e-9
    ));
}

#[test]
fn theme_preferences_storage_contract_and_legacy_migration() {
    assert_eq!(THEME_PREFERENCES_VERSION, 1);
    assert_eq!(THEME_STORAGE_KEY, "ariadyne-theme");
    assert_eq!(LEGACY_APPEARANCE_STORAGE_KEY, "cojeev-appearance");

    let prefs = ThemePreferences::for_theme("rose-pine-moon", 75.0);
    assert_eq!(prefs.theme_id(), "rose-pine-moon");
    let json = prefs.to_json();
    assert!(!json.contains("--v-"));
    assert!(!json.contains("--chart-"));
    assert_eq!(ThemePreferences::from_json(&json), Ok(prefs));

    let migrated =
        ThemePreferences::from_legacy_json(r#"{"palette":"tide","contrast":80}"#).unwrap();
    assert_eq!(migrated.version, 1);
    assert_eq!(migrated.light_variant, "tide-light");
    assert_eq!(migrated.dark_variant, "tide-dark");
    assert_eq!(migrated.contrast, 80.0);
    assert_eq!(migrated.theme_id(), "tide");

    for bad in [
        "",
        "not json",
        "[]",
        r#"{"v":2,"light":"paper-light","dark":"paper-dark","contrast":60}"#,
        r#"{"light":"paper-light","dark":"paper-dark","contrast":60}"#,
        r#"{"v":1,"light":"INVALID","dark":"paper-dark","contrast":60}"#,
        r#"{"v":1,"light":"paper-light","dark":"paper-dark","contrast":"loud"}"#,
    ] {
        assert!(
            ThemePreferences::from_json(bad).is_err(),
            "expected invalid JSON rejection for {bad:?}"
        );
    }
}

#[test]
fn ssr_nested_theme_scopes_isolate_attributes_and_tokens_without_clobbering_siblings() {
    fn app() -> Element {
        let custom = ThemeSpec {
            id: "custom-meadow".to_string(),
            name: "Meadow".to_string(),
            description: "Test custom theme".to_string(),
            attribution: None,
            light: ThemeVariant {
                id: "custom-meadow-light".to_string(),
                name: "Meadow Light".to_string(),
                mode: ThemeMode::Light,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#f5f9f2").unwrap(),
                    paper: Rgb::WHITE,
                    inset: Rgb::parse_hex("#e4ede0").unwrap(),
                },
                foreground_seed: Rgb::parse_hex("#526050").unwrap(),
                ink_pole: None,
                accents: ThemeAccents {
                    pink: Rgb::parse_hex("#eab2c8").unwrap(),
                    olive: Rgb::parse_hex("#a8c78a").unwrap(),
                    blue: Rgb::parse_hex("#9cc4e8").unwrap(),
                    yellow: Rgb::parse_hex("#f0d77d").unwrap(),
                },
                semantics: None,
                charts: None,
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            dark: ThemeVariant {
                id: "custom-meadow-dark".to_string(),
                name: "Meadow Dark".to_string(),
                mode: ThemeMode::Dark,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#121814").unwrap(),
                    paper: Rgb::parse_hex("#1d2620").unwrap(),
                    inset: Rgb::parse_hex("#29342c").unwrap(),
                },
                foreground_seed: Rgb::parse_hex("#88998c").unwrap(),
                ink_pole: None,
                accents: ThemeAccents {
                    pink: Rgb::parse_hex("#eab2c8").unwrap(),
                    olive: Rgb::parse_hex("#a8c78a").unwrap(),
                    blue: Rgb::parse_hex("#9cc4e8").unwrap(),
                    yellow: Rgb::parse_hex("#f0d77d").unwrap(),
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
                id: "scope-outer",
                theme: Some(paper_theme()),
                mode: Some(ThemeMode::Light),
                contrast: Some(60.0),
                ThemeScope {
                    id: "scope-inner",
                    theme: Some(tide_theme()),
                    mode: Some(ThemeMode::Dark),
                    contrast: Some(75.0),
                    span { "Inner Tide" }
                }
                ThemeScope {
                    id: "scope-sibling",
                    theme: Some(rose_pine_theme()),
                    mode: Some(ThemeMode::Light),
                    contrast: Some(60.0),
                    span { "Sibling Rose Pine" }
                }
                ThemeScope {
                    id: "scope-custom",
                    theme: Some(custom),
                    mode: Some(ThemeMode::Light),
                    contrast: Some(60.0),
                    span { "Custom Meadow" }
                }
            }
        }
    }

    let html = common::render(app);
    for (id, expected_theme, expected_variant, expected_mode, expected_canvas) in [
        ("scope-outer", "paper", "paper-light", "light", "#f8f6f1"),
        ("scope-inner", "tide", "tide-dark", "dark", "#101b24"),
        (
            "scope-sibling",
            "rose-pine",
            "rose-pine-dawn",
            "light",
            "#faf4ed",
        ),
        (
            "scope-custom",
            "custom-meadow",
            "custom-meadow-light",
            "light",
            "#f5f9f2",
        ),
    ] {
        let tag = extract_start_tag_by_id(&html, id);
        assert_eq!(extract_tag_attr(tag, "data-slot"), Some("theme-scope"));
        assert_eq!(extract_tag_attr(tag, "data-theme"), Some(expected_theme));
        assert_eq!(
            extract_tag_attr(tag, "data-variant"),
            Some(expected_variant)
        );
        assert_eq!(extract_tag_attr(tag, "data-mode"), Some(expected_mode));
        let style =
            extract_tag_attr(tag, "style").unwrap_or_else(|| panic!("{id}: missing inline style"));
        assert_eq!(
            extract_inline_token(style, "--v-canvas"),
            Some(expected_canvas),
            "{id}: unexpected --v-canvas in {style}"
        );
    }
}
