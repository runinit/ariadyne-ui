//! Drift guard, WCAG 2.2 contrast sweep, persistence contract, and SSR scoping tests for the
//! data-driven theme engine (`crates/ariadyne-ui/src/theme/`).

use crate::common;

use ariadyne_ui::theme::{
    BENTO_HINT_OPACITY, ChartPaletteSpec, ColorParseError, ContrastBackground, ContrastDiagnostic,
    LEGACY_APPEARANCE_STORAGE_KEY, ROSE_PINE_ATTRIBUTION, ROSE_PINE_DAWN_SOURCE,
    ROSE_PINE_MAIN_SOURCE, ROSE_PINE_MOON_SOURCE, Rgb, RoleOverrides, SemanticSeeds,
    THEME_PREFERENCES_VERSION, THEME_STORAGE_KEY, ThemeAccents, ThemeError, ThemeMode,
    ThemePreferences, ThemeRole, ThemeScope, ThemeSpec, ThemeSurfaces, ThemeVariant,
    WCAG_BOUNDARY_MIN, WCAG_TEXT_MIN, builtin_themes, clay_theme, composited_contrast_ratio,
    graphite_theme, grove_theme, orchid_theme, paper_theme, resolve_theme, resolve_variant,
    rose_pine_dawn_variant, rose_pine_moon_theme, rose_pine_moon_variant, rose_pine_theme,
    tide_theme,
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

fn srgb_channel_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_rgb_to_oklab(r: f64, g: f64, b: f64) -> [f64; 3] {
    let r = r.clamp(0.0, 1.0);
    let g = g.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

fn min_categorical_pair_distance(colors: [Rgb; 5], matrix: [[f64; 3]; 3]) -> (usize, usize, f64) {
    let labs: [[f64; 3]; 5] = colors.map(|c| {
        let r = srgb_channel_to_linear(c.r);
        let g = srgb_channel_to_linear(c.g);
        let b = srgb_channel_to_linear(c.b);
        linear_rgb_to_oklab(
            matrix[0][0] * r + matrix[0][1] * g + matrix[0][2] * b,
            matrix[1][0] * r + matrix[1][1] * g + matrix[1][2] * b,
            matrix[2][0] * r + matrix[2][1] * g + matrix[2][2] * b,
        )
    });
    let mut worst = (0, 1, f64::INFINITY);
    for i in 0..labs.len() {
        for j in (i + 1)..labs.len() {
            let dl = labs[i][0] - labs[j][0];
            let da = labs[i][1] - labs[j][1];
            let db = labs[i][2] - labs[j][2];
            let dist = (dl * dl + da * da + db * db).sqrt();
            if dist < worst.2 {
                worst = (i, j, dist);
            }
        }
    }
    worst
}

fn resolved_categorical_rgbs(resolved: &ariadyne_ui::theme::ResolvedTheme) -> [Rgb; 5] {
    [
        "--chart-1",
        "--chart-2",
        "--chart-3",
        "--chart-4",
        "--chart-5",
    ]
    .map(|key| {
        let Some(hex) = resolved.token(key) else {
            panic!("missing resolved chart token {key}");
        };
        match Rgb::parse_hex(hex) {
            Ok(rgb) => rgb,
            Err(err) => panic!("invalid hex for {key} ({hex:?}): {err}"),
        }
    })
}

fn baseline_variant_for(theme_id: &str, mode: ThemeMode) -> ThemeVariant {
    let orig_cojeev = |id: &str,
                       name: &str,
                       light: [Rgb; 3],
                       dark: [Rgb; 3],
                       accents: [Rgb; 4]|
     -> ThemeVariant {
        let (surfaces, seed) = if mode == ThemeMode::Light {
            (
                ThemeSurfaces::new(light[0], light[1], light[2]),
                Rgb::new(0x72, 0x77, 0x81),
            )
        } else {
            (
                ThemeSurfaces::new(dark[0], dark[1], dark[2]),
                Rgb::new(0x7e, 0x85, 0x8e),
            )
        };
        ThemeVariant::new(
            format!(
                "{id}-{}",
                if mode == ThemeMode::Light {
                    "light"
                } else {
                    "dark"
                }
            ),
            name,
            mode,
            surfaces,
            seed,
            ThemeAccents::new(accents[0], accents[1], accents[2], accents[3]),
        )
    };
    let rp_base = |id: &str, name: &str, m: ThemeMode, src: ariadyne_ui::theme::RosePineSource| {
        let (accents, semantics, charts, ink_pole) = if m == ThemeMode::Light {
            (
                ThemeAccents::new(src.rose, src.foam, src.iris, src.gold),
                SemanticSeeds {
                    positive: src.foam,
                    negative: src.love,
                    negative_fill: Rgb::new(0x9c, 0x41, 0x5b),
                    negative_ink_seed: src.love,
                    alert_surface: src.love,
                    warning: src.gold,
                    info: src.pine,
                    neutral: None,
                },
                ChartPaletteSpec {
                    categorical: [
                        Some(src.rose),
                        Some(src.pine),
                        Some(src.foam),
                        Some(src.gold),
                        Some(src.iris),
                    ],
                    positive: Some(src.pine),
                    negative: Some(src.love),
                    neutral: Some(src.subtle),
                    ..ChartPaletteSpec::default()
                },
                Some(ROSE_PINE_MAIN_SOURCE.base),
            )
        } else {
            (
                ThemeAccents::new(src.rose, src.foam, src.iris, src.gold),
                SemanticSeeds {
                    positive: src.foam,
                    negative: src.love,
                    negative_fill: Rgb::new(0xa5, 0x38, 0x5a),
                    negative_ink_seed: src.love,
                    alert_surface: src.love,
                    warning: src.gold,
                    info: src.iris,
                    neutral: None,
                },
                ChartPaletteSpec {
                    categorical: [
                        Some(src.rose),
                        Some(src.foam),
                        Some(src.iris),
                        Some(src.gold),
                        Some(src.love),
                    ],
                    positive: Some(src.foam),
                    negative: Some(src.love),
                    neutral: Some(src.subtle),
                    ..ChartPaletteSpec::default()
                },
                None,
            )
        };
        let mut variant = ThemeVariant::new(
            id,
            name,
            m,
            ThemeSurfaces::new(src.base, src.surface, src.overlay),
            src.subtle,
            accents,
        )
        .with_semantics(semantics)
        .with_charts(charts);
        variant.ink_pole = ink_pole;
        variant.structure = rose_pine_dawn_variant().structure;
        variant
    };

    match (theme_id, mode) {
        ("paper", _) => orig_cojeev(
            "paper",
            "Paper",
            [
                Rgb::new(0xf8, 0xf6, 0xf1),
                Rgb::WHITE,
                Rgb::new(0xee, 0xe9, 0xe1),
            ],
            [
                Rgb::new(0x15, 0x17, 0x1a),
                Rgb::new(0x20, 0x24, 0x2a),
                Rgb::new(0x29, 0x2f, 0x37),
            ],
            [
                Rgb::new(0xf0, 0xa4, 0xcc),
                Rgb::new(0xa8, 0xbc, 0x75),
                Rgb::new(0x95, 0xba, 0xe8),
                Rgb::new(0xf1, 0xd3, 0x69),
            ],
        ),
        ("tide", _) => orig_cojeev(
            "tide",
            "Tide",
            [
                Rgb::new(0xf1, 0xf6, 0xf9),
                Rgb::WHITE,
                Rgb::new(0xdf, 0xe9, 0xf0),
            ],
            [
                Rgb::new(0x10, 0x1b, 0x24),
                Rgb::new(0x19, 0x2a, 0x37),
                Rgb::new(0x23, 0x39, 0x47),
            ],
            [
                Rgb::new(0xda, 0xa8, 0xd5),
                Rgb::new(0x8b, 0xc3, 0xb2),
                Rgb::new(0x82, 0xbc, 0xeb),
                Rgb::new(0xef, 0xcd, 0x79),
            ],
        ),
        ("grove", _) => orig_cojeev(
            "grove",
            "Grove",
            [
                Rgb::new(0xf4, 0xf6, 0xed),
                Rgb::new(0xfc, 0xfe, 0xf8),
                Rgb::new(0xe4, 0xea, 0xda),
            ],
            [
                Rgb::new(0x14, 0x1c, 0x15),
                Rgb::new(0x21, 0x30, 0x26),
                Rgb::new(0x2d, 0x3d, 0x30),
            ],
            [
                Rgb::new(0xe4, 0xa8, 0xb2),
                Rgb::new(0xb1, 0xca, 0x78),
                Rgb::new(0xa5, 0xc7, 0xd9),
                Rgb::new(0xe7, 0xce, 0x85),
            ],
        ),
        ("clay", _) => orig_cojeev(
            "clay",
            "Clay",
            [
                Rgb::new(0xfb, 0xf3, 0xeb),
                Rgb::new(0xff, 0xfc, 0xf7),
                Rgb::new(0xef, 0xdf, 0xd2),
            ],
            [
                Rgb::new(0x21, 0x18, 0x14),
                Rgb::new(0x30, 0x23, 0x1f),
                Rgb::new(0x3f, 0x30, 0x28),
            ],
            [
                Rgb::new(0xed, 0xa9, 0x92),
                Rgb::new(0xb7, 0xc2, 0x81),
                Rgb::new(0xa4, 0xbc, 0xcf),
                Rgb::new(0xf1, 0xcb, 0x7a),
            ],
        ),
        ("orchid", _) => orig_cojeev(
            "orchid",
            "Orchid",
            [
                Rgb::new(0xf7, 0xf3, 0xfa),
                Rgb::new(0xff, 0xfc, 0xff),
                Rgb::new(0xe9, 0xe0, 0xf0),
            ],
            [
                Rgb::new(0x1b, 0x15, 0x21),
                Rgb::new(0x2a, 0x21, 0x33),
                Rgb::new(0x38, 0x2c, 0x43),
            ],
            [
                Rgb::new(0xd6, 0xad, 0xee),
                Rgb::new(0xb7, 0xc9, 0x93),
                Rgb::new(0xa6, 0xbc, 0xec),
                Rgb::new(0xf0, 0xd1, 0x8c),
            ],
        ),
        ("graphite", _) => orig_cojeev(
            "graphite",
            "Graphite",
            [
                Rgb::new(0xf4, 0xf5, 0xf6),
                Rgb::WHITE,
                Rgb::new(0xe5, 0xe8, 0xeb),
            ],
            [
                Rgb::new(0x11, 0x14, 0x18),
                Rgb::new(0x20, 0x25, 0x2c),
                Rgb::new(0x2c, 0x33, 0x3d),
            ],
            [
                Rgb::new(0xe9, 0xac, 0xc5),
                Rgb::new(0xb4, 0xc3, 0xa0),
                Rgb::new(0xab, 0xbe, 0xdc),
                Rgb::new(0xe7, 0xcf, 0x98),
            ],
        ),
        ("rose-pine" | "rose-pine-moon", ThemeMode::Light) => rp_base(
            "rose-pine-dawn",
            "Rosé Pine Dawn",
            ThemeMode::Light,
            ROSE_PINE_DAWN_SOURCE,
        ),
        ("rose-pine", ThemeMode::Dark) => rp_base(
            "rose-pine-main",
            "Rosé Pine",
            ThemeMode::Dark,
            ROSE_PINE_MAIN_SOURCE,
        ),
        ("rose-pine-moon", ThemeMode::Dark) => rp_base(
            "rose-pine-moon",
            "Rosé Pine Moon",
            ThemeMode::Dark,
            ROSE_PINE_MOON_SOURCE,
        ),
        other => panic!("unexpected baseline variant request: {other:?}"),
    }
}

fn color_pair_oklab_distance(a: Rgb, b: Rgb, matrix: [[f64; 3]; 3]) -> f64 {
    let to_lab = |c: Rgb| {
        let r = srgb_channel_to_linear(c.r);
        let g = srgb_channel_to_linear(c.g);
        let b = srgb_channel_to_linear(c.b);
        linear_rgb_to_oklab(
            matrix[0][0] * r + matrix[0][1] * g + matrix[0][2] * b,
            matrix[1][0] * r + matrix[1][1] * g + matrix[1][2] * b,
            matrix[2][0] * r + matrix[2][1] * g + matrix[2][2] * b,
        )
    };
    let la = to_lab(a);
    let lb = to_lab(b);
    let dl = la[0] - lb[0];
    let da = la[1] - lb[1];
    let db = la[2] - lb[2];
    (dl * dl + da * da + db * db).sqrt()
}

#[test]
fn all_eight_presets_match_revision_2_palettes_and_preserve_independent_roles() {
    type ExpectedRow = (
        &'static str,
        ThemeMode,
        [&'static str; 4],
        [&'static str; 5],
        &'static str,
        &'static str,
    );
    let expected: [ExpectedRow; 16] = [
        (
            "paper",
            ThemeMode::Light,
            ["#f0a4cc", "#a8bc75", "#95bae8", "#f1d369"],
            ["#b76e97", "#3d91dd", "#74964f", "#8d6804", "#775eba"],
            "#016766",
            "#ffffff",
        ),
        (
            "paper",
            ThemeMode::Dark,
            ["#f0a4cc", "#a8bc75", "#95bae8", "#f1d369"],
            ["#f791ca", "#87c3ff", "#a7cc83", "#bb9549", "#a48cec"],
            "#a8bc75",
            "#20242a",
        ),
        (
            "tide",
            ThemeMode::Light,
            ["#73c0fa", "#8ad3bf", "#d2acd1", "#f7cf6e"],
            ["#9250a0", "#0a88cc", "#0e8264", "#a88404", "#bc5146"],
            "#6a9589",
            "#ffffff",
        ),
        (
            "tide",
            ThemeMode::Dark,
            ["#73c0fa", "#8ad3bf", "#d2acd1", "#f7cf6e"],
            ["#b886c4", "#48b1f8", "#76d7b5", "#e2b842", "#f38275"],
            "#8bc3b2",
            "#192a37",
        ),
        (
            "grove",
            ThemeMode::Light,
            ["#7ec49c", "#e8a4a9", "#99c7e0", "#eacd76"],
            ["#b04559", "#01769a", "#579d47", "#926f05", "#8469c7"],
            "#05685d",
            "#fcfef8",
        ),
        (
            "grove",
            ThemeMode::Dark,
            ["#7ec49c", "#e8a4a9", "#99c7e0", "#eacd76"],
            ["#e47384", "#60d0fe", "#99cf8e", "#d8aa32", "#a88eef"],
            "#b1ca78",
            "#213026",
        ),
        (
            "clay",
            ThemeMode::Light,
            ["#f19977", "#75c2c5", "#a4bfdc", "#f3c270"],
            ["#b35025", "#497db7", "#3f7c45", "#a38131", "#109d97"],
            "#016670",
            "#fffcf7",
        ),
        (
            "clay",
            ThemeMode::Dark,
            ["#f19977", "#75c2c5", "#a4bfdc", "#f3c270"],
            ["#f0875e", "#6a9fdb", "#94d398", "#e7b643", "#52c6c0"],
            "#b7c281",
            "#30231f",
        ),
        (
            "orchid",
            ThemeMode::Light,
            ["#c49cee", "#b8ce95", "#73cfe0", "#f2d081"],
            ["#8152aa", "#018fa9", "#577832", "#a98738", "#ad4979"],
            "#85926d",
            "#fffcff",
        ),
        (
            "orchid",
            ThemeMode::Dark,
            ["#c49cee", "#b8ce95", "#73cfe0", "#f2d081"],
            ["#ac8ace", "#03d0f3", "#9dcc68", "#c39308", "#f3a1c4"],
            "#b7c993",
            "#2a2133",
        ),
        (
            "graphite",
            ThemeMode::Light,
            ["#89b0e7", "#abc2a8", "#dfb0c2", "#e6cfa2"],
            ["#ab4a7e", "#166eb9", "#5e9a61", "#94711f", "#9a80c5"],
            "#859078",
            "#ffffff",
        ),
        (
            "graphite",
            ThemeMode::Dark,
            ["#89b0e7", "#abc2a8", "#dfb0c2", "#e6cfa2"],
            ["#f58dc2", "#8fc6ff", "#77b378", "#c49209", "#aa85e4"],
            "#b4c3a0",
            "#20252c",
        ),
        (
            "rose-pine",
            ThemeMode::Light,
            ["#d8847f", "#70a4ac", "#a795b8", "#ea9d34"],
            ["#ac4259", "#2676a5", "#159d98", "#b57d00", "#9a7ad9"],
            "#286983",
            "#fffaf3",
        ),
        (
            "rose-pine",
            ThemeMode::Dark,
            ["#ebbcba", "#9ccfd8", "#c4a7e7", "#f6c177"],
            ["#d7828f", "#58a4d5", "#55cac4", "#daab64", "#c9b2ff"],
            "#9ccfd8",
            "#242234",
        ),
        (
            "rose-pine-moon",
            ThemeMode::Light,
            ["#d8847f", "#70a4ac", "#a795b8", "#ea9d34"],
            ["#ac4259", "#2676a5", "#159d98", "#b57d00", "#9a7ad9"],
            "#286983",
            "#fffaf3",
        ),
        (
            "rose-pine-moon",
            ThemeMode::Dark,
            ["#ea9a97", "#9ccfd8", "#c4a7e7", "#f6c177"],
            ["#d7828f", "#58a4d5", "#55cac4", "#daab64", "#c9b2ff"],
            "#9ccfd8",
            "#302d45",
        ),
    ];

    let accent_keys = ["--v-pink", "--v-olive", "--v-blue", "--v-yellow"];
    let chart_keys = [
        "--chart-1",
        "--chart-2",
        "--chart-3",
        "--chart-4",
        "--chart-5",
    ];
    let pinned_chart_ramps = [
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

    let themes = builtin_themes();
    assert_eq!(themes.len(), 8);

    for (id, mode, exp_accents, exp_charts, exp_pos, exp_paper) in expected {
        let theme = themes.iter().find(|t| t.id == id).unwrap();
        let resolved = resolve_theme(theme, mode, 60.0).unwrap();
        let baseline = resolve_variant(&baseline_variant_for(id, mode), 60.0).unwrap();

        for (key, hex) in accent_keys.into_iter().zip(exp_accents) {
            assert_eq!(resolved.token(key), Some(hex), "{id}/{mode:?}: {key}");
        }
        for (key, hex) in chart_keys.into_iter().zip(exp_charts) {
            assert_eq!(resolved.token(key), Some(hex), "{id}/{mode:?}: {key}");
        }
        assert_eq!(
            resolved.token("--chart-positive"),
            Some(exp_pos),
            "{id}/{mode:?}: --chart-positive"
        );
        assert_eq!(
            resolved.token("--v-paper"),
            Some(exp_paper),
            "{id}/{mode:?}: --v-paper"
        );

        // Sequential & diverging ramps and negative/neutral chart roles never drift.
        for key in pinned_chart_ramps {
            assert_eq!(
                resolved.token(key),
                baseline.token(key),
                "{id}/{mode:?}: drift on {key}"
            );
        }

        // For Cojeev themes, status, market, execution, and primary ink roles remain independent.
        if !id.starts_with("rose-pine") {
            for (key, base_val) in baseline.market_css_vars() {
                assert_eq!(
                    resolved.token(key),
                    Some(base_val.as_str()),
                    "{id}/{mode:?}: market/exec drift on {key}"
                );
            }
            for key in [
                "--status-ok-bg",
                "--status-ok-ink",
                "--status-warn-bg",
                "--status-warn-ink",
                "--status-danger-bg",
                "--status-danger-ink",
                "--status-info-bg",
                "--status-info-ink",
                "--status-pending-bg",
                "--status-pending-ink",
                "--v-ink",
                "--v-on-ink",
                "--v-danger",
                "--v-danger-fill",
                "--v-danger-ink",
                "--v-danger-soft",
            ] {
                assert_eq!(
                    resolved.token(key),
                    baseline.token(key),
                    "{id}/{mode:?}: semantic drift on {key}"
                );
            }
        } else {
            assert_eq!(theme.attribution.as_deref(), Some(ROSE_PINE_ATTRIBUTION));
            if mode == ThemeMode::Dark {
                let canvas = Rgb::parse_hex(resolved.token("--v-canvas").unwrap()).unwrap();
                let paper = Rgb::parse_hex(resolved.token("--v-paper").unwrap()).unwrap();
                let id_mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
                let dl = color_pair_oklab_distance(canvas, paper, id_mat);
                assert!(dl >= 0.045, "{id}/dark card ΔL {dl:.4} < 0.045");
            }
        }

        // Expected diagnostics remain preserved across all 16 outputs.
        match (id, mode) {
            ("rose-pine" | "rose-pine-moon", ThemeMode::Light) => {
                let lifts: Vec<usize> = resolved
                    .diagnostics()
                    .iter()
                    .filter_map(|d| match d {
                        ContrastDiagnostic::AccentFillLifted { index, .. } => Some(*index),
                        _ => None,
                    })
                    .collect();
                assert_eq!(lifts, vec![0, 1, 2], "{id}/light lifts");
                assert!(!resolved.has_saturation(), "{id}/light saturation");
            }
            ("tide" | "grove" | "rose-pine-moon", ThemeMode::Dark) => {
                assert!(
                    resolved.diagnostics().iter().any(|d| matches!(
                        d,
                        ContrastDiagnostic::PreferredSaturated {
                            role: ThemeRole::Text,
                            background: ContrastBackground::Inset,
                            ..
                        }
                    )),
                    "{id}/dark must preserve preferred text saturation"
                );
            }
            _ => {
                assert!(
                    resolved.diagnostics().is_empty(),
                    "{id}/{mode:?} unexpected diagnostics: {:?}",
                    resolved.diagnostics()
                );
            }
        }
    }

    // Preserve pinned upstream Rosé Pine source constants.
    assert_eq!(ROSE_PINE_MAIN_SOURCE.surface, Rgb::new(0x1f, 0x1d, 0x2e));
    assert_eq!(ROSE_PINE_MOON_SOURCE.surface, Rgb::new(0x2a, 0x27, 0x3f));

    // Custom theme with `charts: None` keeps the generic fallback and derives sequential from `--chart-2`.
    let custom = ThemeVariant::new(
        "custom-fallback",
        "Custom Fallback",
        ThemeMode::Light,
        ThemeSurfaces::new(
            Rgb::new(0xf7, 0xf7, 0xf7),
            Rgb::WHITE,
            Rgb::new(0xe6, 0xe6, 0xe6),
        ),
        Rgb::new(0x60, 0x60, 0x60),
        ThemeAccents::new(
            Rgb::new(0xf0, 0xa8, 0xcc),
            Rgb::new(0xa8, 0xc2, 0x84),
            Rgb::new(0x90, 0xbc, 0xe8),
            Rgb::new(0xf0, 0xd4, 0x70),
        ),
    );
    let custom_resolved = resolve_variant(&custom, 60.0).unwrap();
    assert_eq!(
        custom_resolved.token("--chart-1"),
        custom_resolved.token("--v-pink")
    );
    assert_eq!(
        custom_resolved.token("--chart-2"),
        custom_resolved.token("--v-blue")
    );
    assert_eq!(
        custom_resolved.token("--chart-3"),
        custom_resolved.token("--v-olive")
    );
    assert_eq!(
        custom_resolved.token("--chart-4"),
        custom_resolved.token("--v-yellow")
    );
    assert_eq!(
        custom_resolved.token("--chart-5"),
        custom_resolved.token("--v-text")
    );
    assert_eq!(
        custom_resolved.token("--chart-seq-5"),
        custom_resolved.token("--chart-2")
    );

    // Overriding a single categorical slot leaves the remaining slots and opposite mode intact.
    let mut custom_clay = clay_theme();
    let baseline_clay = resolve_theme(&custom_clay, ThemeMode::Light, 60.0).unwrap();
    let baseline_clay_dark = resolve_theme(&custom_clay, ThemeMode::Dark, 60.0).unwrap();
    let mut charts: ChartPaletteSpec = custom_clay.light.charts.unwrap();
    charts.categorical[0] = Some(Rgb::new(0x11, 0x22, 0x33));
    custom_clay.light.charts = Some(charts);
    let overridden_light = resolve_theme(&custom_clay, ThemeMode::Light, 60.0).unwrap();
    let untouched_dark = resolve_theme(&custom_clay, ThemeMode::Dark, 60.0).unwrap();
    assert_eq!(overridden_light.token("--chart-1"), Some("#112233"));
    for key in [
        "--chart-2",
        "--chart-3",
        "--chart-4",
        "--chart-5",
        "--chart-seq-5",
    ] {
        assert_eq!(overridden_light.token(key), baseline_clay.token(key));
    }
    assert_eq!(
        untouched_dark.inline_style(),
        baseline_clay_dark.inline_style()
    );
}

#[test]
fn all_eight_presets_meet_revision_2_cvd_separation_polarity_and_surface_contrast() {
    let deutan = [
        [0.367_322, 0.860_646, -0.227_968],
        [0.280_085, 0.672_501, 0.047_413],
        [-0.011_820, 0.042_940, 0.968_881],
    ];
    let conditions: [(&str, [[f64; 3]; 3]); 4] = [
        (
            "normal",
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        ),
        ("deutan", deutan),
        (
            "protan",
            [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
        ),
        (
            "tritan",
            [
                [1.255_528, -0.076_749, -0.178_779],
                [-0.078_411, 0.930_809, 0.147_602],
                [0.004_733, 0.691_367, 0.303_900],
            ],
        ),
    ];

    let all_themes = [
        paper_theme(),
        tide_theme(),
        grove_theme(),
        clay_theme(),
        orchid_theme(),
        graphite_theme(),
        rose_pine_theme(),
        rose_pine_moon_theme(),
    ];

    for theme in all_themes {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let baseline = resolve_variant(&baseline_variant_for(&theme.id, mode), 60.0).unwrap();
            let candidate = resolve_theme(&theme, mode, 60.0).unwrap();
            let base_colors = resolved_categorical_rgbs(&baseline);
            let cand_colors = resolved_categorical_rgbs(&candidate);

            for (cond, matrix) in conditions {
                let (_, _, base_min) = min_categorical_pair_distance(base_colors, matrix);
                let (_, _, cand_min) = min_categorical_pair_distance(cand_colors, matrix);
                match (theme.id.as_str(), mode, cond) {
                    // Disclosed Revision 2 tradeoffs (Section 2): 2 slight decreases of 64 comparisons.
                    ("paper", ThemeMode::Light, "normal") => {
                        assert!(
                            cand_min >= 0.123,
                            "paper/light normal {cand_min:.5} < 0.123 (baseline {base_min:.5})"
                        );
                    }
                    ("rose-pine-moon", ThemeMode::Dark, "protan") => {
                        assert!(
                            cand_min >= 0.086,
                            "rose-pine-moon/dark protan {cand_min:.5} < 0.086 (baseline {base_min:.5})"
                        );
                    }
                    _ => {
                        assert!(
                            cand_min > base_min,
                            "{}/{mode:?} {cond}: candidate {cand_min:.4} did not improve over baseline {base_min:.4}",
                            theme.id
                        );
                    }
                }
                if cond == "deutan" {
                    assert!(
                        cand_min >= 0.035,
                        "{}/{mode:?} deutan min {cand_min:.4} < 0.035",
                        theme.id
                    );
                }
            }

            if mode == ThemeMode::Light && matches!(theme.id.as_str(), "paper" | "grove" | "clay") {
                let pos = Rgb::parse_hex(candidate.token("--chart-positive").unwrap()).unwrap();
                let neg = Rgb::parse_hex(candidate.token("--chart-negative").unwrap()).unwrap();
                let pd = color_pair_oklab_distance(pos, neg, deutan);
                assert!(
                    pd >= 0.18,
                    "{}/light pos/neg deutan {pd:.4} < 0.18",
                    theme.id
                );
            }

            let canvas = Rgb::parse_hex(candidate.token("--v-canvas").unwrap()).unwrap();
            let paper = Rgb::parse_hex(candidate.token("--v-paper").unwrap()).unwrap();
            let inset = Rgb::parse_hex(candidate.token("--v-beige").unwrap()).unwrap();
            for (idx, mark) in cand_colors.into_iter().enumerate() {
                assert!(
                    mark.contrast_ratio(canvas) >= WCAG_BOUNDARY_MIN,
                    "{}/{mode:?} --chart-{} on canvas < 3.0",
                    theme.id,
                    idx + 1
                );
                assert!(
                    mark.contrast_ratio(paper) >= WCAG_BOUNDARY_MIN,
                    "{}/{mode:?} --chart-{} on paper < 3.0",
                    theme.id,
                    idx + 1
                );
                if mode == ThemeMode::Dark {
                    assert!(
                        mark.contrast_ratio(inset) >= WCAG_BOUNDARY_MIN,
                        "{}/{mode:?} --chart-{} on inset < 3.0",
                        theme.id,
                        idx + 1
                    );
                }
            }

            let pos = Rgb::parse_hex(candidate.token("--chart-positive").unwrap()).unwrap();
            assert!(
                pos.contrast_ratio(canvas) >= WCAG_BOUNDARY_MIN,
                "{}/{mode:?} --chart-positive on canvas < 3.0",
                theme.id
            );
            assert!(
                pos.contrast_ratio(paper) >= WCAG_BOUNDARY_MIN,
                "{}/{mode:?} --chart-positive on paper < 3.0",
                theme.id
            );
        }
    }
}
