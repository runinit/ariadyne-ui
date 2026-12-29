//! Feature-gated compile and SSR verification for displayed RSX documentation snippets.

mod common;

use ariadyne_ui::blocks::{
    BasisPoints, DashboardShell, DashboardToolbar, DraftMoneyInput, FormErrorSummary,
    FormFieldError, FormWizardShell, LoginAuthState, LoginBlock, LoginCredentials, MetricCard,
    MoneyCents, OrderLayoutShell, OrderReviewCard, OrderTotals, OrderTotalsCard, PasswordField,
    ReviewRow, ReviewSummaryList, StepIndicator, SubmitAttempt, SubmitGuard, SubmitOutcome,
    SwitchableMetricsPanel, VirtualListViewport, VirtualTableCell, VirtualTableHeaderCell,
    VirtualTableRow, VirtualTableShell, WizardStep, apply_watchlist_tick, build_interval_series,
    compute_virtual_window, generate_batch_ticks, generate_watchlist_instruments,
    wizard_step_progress,
};
use ariadyne_ui::motion::theme_transition::{
    ThemeChangeDetails, ThemeMode, ThemeRevealOptions, apply_theme,
};
use ariadyne_ui::prelude::{
    AriadyneStyles, ChangeDirection, ChangeIndicator, Density, ExecutionTone, MarketRole,
    MotionPolicy, NumericAlign, NumericText, NumericTone, PresentationPreset, Rgb, SurfaceStyle,
    ThemeAccents, ThemePreferences, ThemeScope, ThemeSpec, ThemeSurfaces, ThemeVariant,
};
use ariadyne_ui::theme::{rose_pine_moon_theme, rose_pine_theme};
use ariadyne_ui::ui::{
    Badge, Button, ButtonType, ButtonVariant, Card, Input, Separator, Tabs, TabsContent, TabsList,
    TabsTrigger, Textarea, ThemeToggle,
};
use common::assert_has;
use dioxus::prelude::*;

fn parse_rgb(hex: &str) -> Rgb {
    match Rgb::parse_hex(hex) {
        Ok(rgb) => rgb,
        Err(err) => panic!("invalid hex {hex}: {err}"),
    }
}

#[test]
fn readme_quickstart_compiles_and_renders() {
    let html = common::render(|| {
        rsx! {
            AriadyneStyles {}
            Separator {}
        }
    });
    assert_has(
        &html,
        &[r#"data-slot="separator""#, r#"role="separator""#, "v-sep"],
    );
}

#[test]
fn getting_started_button_surface_and_theme_toggle_snippets() {
    let html = common::render(|| {
        let mut mode = use_signal(|| ThemeMode::Light);
        rsx! {
            form {
                Input {
                    placeholder: "you@example.com",
                    disabled: false,
                }
                Button {
                    variant: ButtonVariant::Accent,
                    r#type: ButtonType::Submit,
                    surface: SurfaceStyle::cut_diagonal(8.0),
                    "Continue"
                }
            }
            ThemeToggle {
                mode,
                on_mode_change: move |(next, details): (ThemeMode, Option<ThemeChangeDetails>)| {
                    mode.set(next);
                    let options = ThemeRevealOptions {
                        origin: details.map(|d| d.origin),
                    };
                    apply_theme(next, false, None, options);
                },
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="input""#,
            r#"data-slot="button""#,
            r#"type="submit""#,
            r#"data-surface-cut="true""#,
            r#"data-slot="theme-toggle""#,
            "Continue",
        ],
    );
}

#[test]
fn theme_scope_rose_pine_custom_spec_density_motion_and_preset() {
    let html = common::render(|| {
        let accents = ThemeAccents::new(
            parse_rgb("#c9899b"),
            parse_rgb("#7ea36d"),
            parse_rgb("#6a98a8"),
            parse_rgb("#d8b96a"),
        );
        let light = ThemeVariant::new(
            "custom-light",
            "Custom Light",
            ThemeMode::Light,
            ThemeSurfaces::new(
                parse_rgb("#f3f7f2"),
                parse_rgb("#ffffff"),
                parse_rgb("#e1ebe0"),
            ),
            parse_rgb("#4d5c50"),
            accents,
        );
        let dark = ThemeVariant::new(
            "custom-dark",
            "Custom Dark",
            ThemeMode::Dark,
            ThemeSurfaces::new(
                parse_rgb("#131b15"),
                parse_rgb("#1c271f"),
                parse_rgb("#26352a"),
            ),
            parse_rgb("#99ad9c"),
            accents,
        );
        let custom = ThemeSpec::new("custom", "Custom", "Custom theme", light, dark)
            .with_attribution("Example MIT");
        let preset = PresentationPreset::default()
            .with_density(Density::Compact)
            .with_motion(MotionPolicy::Reduced)
            .with_surface(SurfaceStyle::cut_diagonal(8.0));

        rsx! {
            ThemeScope {
                theme: rose_pine_theme(),
                density: Density::Compact,
                motion: MotionPolicy::Reduced,
                ThemeScope {
                    theme: rose_pine_moon_theme(),
                    mode: ThemeMode::Dark,
                    preset,
                    "Nested Rosé Pine Moon"
                }
                ThemeScope {
                    theme: custom,
                    "Custom scope"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="theme-scope""#,
            r#"data-theme="rose-pine""#,
            r#"data-theme="rose-pine-moon""#,
            r#"data-theme="custom""#,
            r#"data-density="compact""#,
            r#"data-motion-policy="reduced""#,
            r#"data-mode="dark""#,
            "Nested Rosé Pine Moon",
            "Custom scope",
        ],
    );
}

#[test]
fn blocks_login_compiles_and_renders_under_primitives() {
    let creds = LoginCredentials {
        identifier: "user@example.com".to_string(),
        password: "super-secret-password".to_string(),
    };
    let debug_output = format!("{creds:?}");
    assert!(debug_output.contains("[REDACTED]"));
    assert!(debug_output.contains("user@example.com"));
    assert!(!debug_output.contains("super-secret-password"));

    let html = common::render(|| {
        rsx! {
            LoginBlock {
                auth_state: LoginAuthState::Idle,
                on_submit: move |_creds: LoginCredentials| {},
            }
            PasswordField { id: "standalone-pw" }
        }
    });
    assert_has(&html, &["v-block-login", "v-block-password-row"]);
}

#[test]
fn blocks_form_wizard_compiles_and_renders_under_primitives() {
    assert!((wizard_step_progress(0, 3, false) - 33.0).abs() < f64::EPSILON);
    assert!((wizard_step_progress(2, 3, true) - 100.0).abs() < f64::EPSILON);

    let html = common::render(|| {
        let steps = vec![
            WizardStep::new("Account").with_description("Identity details"),
            WizardStep::new("Review"),
        ];
        let errors = vec![FormFieldError::new(
            "email",
            "Email",
            "Enter a valid address",
        )];
        let rows = vec![ReviewRow::new("Plan", "Starter")];
        rsx! {
            FormWizardShell {
                steps: steps.clone(),
                current_step: 0,
                errors: errors.clone(),
                StepIndicator { steps, current_step: 0 }
                FormErrorSummary { errors }
                ReviewSummaryList { rows }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-stack",
            "v-block-stepper",
            "v-block-error-summary",
            "v-block-review-list",
        ],
    );
}

#[test]
fn blocks_order_compiles_and_renders_under_primitives() {
    let unit_price = MoneyCents::from_cents(1250);
    assert_eq!(unit_price.format_usd(), "$12.50");

    let mut draft = DraftMoneyInput::from_committed(unit_price);
    draft.apply_external_quote(MoneyCents::from_cents(1400));
    assert_eq!(draft.committed, MoneyCents::from_cents(1400));

    let mut guard = SubmitGuard::with_sequence("order", 1);
    assert_eq!(guard.idempotency_key(), "order-0001");
    let cancelled: SubmitAttempt = guard.begin().unwrap();
    assert!(guard.is_in_flight());
    assert!(guard.abort(cancelled));
    let attempt = guard.begin().unwrap();
    assert_ne!(attempt.id(), cancelled.id());
    assert_eq!(
        guard.commit(cancelled, "late"),
        SubmitOutcome::RejectedStaleAttempt
    );
    assert_eq!(
        guard.commit(attempt, "rcpt-001"),
        SubmitOutcome::Accepted {
            receipt: "rcpt-001".to_string(),
        }
    );
    assert_eq!(
        guard.attempt_commit("rcpt-002"),
        SubmitOutcome::BlockedDuplicate {
            receipt: "rcpt-001".to_string(),
        }
    );

    assert!(!guard.is_in_flight());
    assert_eq!(guard.committed_receipt(), Some("rcpt-001"));
    assert_eq!(guard.submit_count(), 1);
    assert_eq!(guard.blocked_duplicates(), 1);

    let html = common::render(|| {
        let totals = OrderTotals {
            subtotal: MoneyCents::from_cents(2500),
            tax: MoneyCents::from_cents(200),
            total: MoneyCents::from_cents(2700),
        };
        rsx! {
            OrderLayoutShell {
                summary: rsx! { OrderTotalsCard { totals } },
                OrderReviewCard {
                    totals,
                    p { "Order line items" }
                }
            }
        }
    });
    assert_has(&html, &["v-block-stack", "v-block-card"]);
}

#[test]
fn blocks_dashboard_chart_free_compiles_and_renders_under_primitives() {
    let series = build_interval_series("checkout", 1);
    assert_eq!(series.len(), 6);

    let html = common::render(|| {
        rsx! {
            DashboardShell {
                header: rsx! { DashboardToolbar {} },
                metrics: rsx! { MetricCard { label: "Requests", value: "42k" } },
                SwitchableMetricsPanel {
                    chart_slot: None,
                    table_slot: rsx! { p { "Accessible interval table" } },
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-stack",
            "v-block-toolbar",
            "v-block-card",
            "Accessible interval table",
        ],
    );
}

#[test]
fn blocks_virtual_table_compiles_and_renders_under_primitives() {
    let bps = BasisPoints::new(125);
    assert_eq!(bps.as_i32(), 125);
    assert_eq!(bps.format_percent(), "+1.25%");

    let html = common::render(|| {
        let mut rows = generate_watchlist_instruments(10_000);
        let total_rows = rows.len();
        let window = compute_virtual_window(total_rows, 44, 0.0, 440.0, 4);
        let updates = generate_batch_ticks(total_rows, 1, 8, Some(window.range()));
        let _updated = apply_watchlist_tick(&mut rows, 1, &updates);
        let start = window.start;
        let visible = rows.get(window.range()).unwrap_or(&[]).to_vec();

        rsx! {
            VirtualTableShell {
                toolbar: rsx! { span { "10,000 instruments" } },
                status: rsx! { span { "{total_rows} rows" } },
                VirtualListViewport {
                    total_rows,
                    window,
                    row_height_px: Some(44),
                    aria_label: "Watchlist preview",
                    header: rsx! {
                        div { role: "row",
                            VirtualTableHeaderCell { "Symbol" }
                            VirtualTableHeaderCell { numeric: true, "Last" }
                            VirtualTableHeaderCell { numeric: true, "Change" }
                        }
                    },
                    for (offset, inst) in visible.into_iter().enumerate() {
                        VirtualTableRow {
                            key: "{inst.id}",
                            row_index: start + offset,
                            selected: offset == 0,
                            VirtualTableCell { "{inst.symbol}" }
                            VirtualTableCell { numeric: true, "{inst.last_cents.format_usd()}" }
                            VirtualTableCell { numeric: true, "{inst.change_bps.format_percent()}" }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-vtable-shell",
            r#"data-morph-isolate="""#,
            r#"role="grid""#,
            r#"aria-rowcount="10000""#,
            r#"aria-rowindex="1""#,
        ],
    );
}

#[cfg(feature = "core")]
#[test]
fn core_tier_bento_and_table_snippet() {
    use ariadyne_ui::ui::{
        BentoGrid, BentoLayout, BentoTile, BentoVariant, Table, TableBody, TableCell,
        TableContainer, TableHead, TableHeader, TableRow,
    };

    let html = common::render(|| {
        let layout = BentoLayout {
            columns: 2,
            rows: 2,
            seed: 7,
            tiles: vec![
                BentoTile {
                    id: "a".to_string(),
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 2,
                    label: "Overview".to_string(),
                },
                BentoTile {
                    id: "b".to_string(),
                    x: 1,
                    y: 0,
                    width: 1,
                    height: 2,
                    label: "Status".to_string(),
                },
            ],
        };
        rsx! {
            TableContainer {
                Table {
                    TableHeader {
                        TableRow {
                            TableHead { "Metric" }
                            TableHead { numeric: true, "Value" }
                        }
                    }
                    TableBody {
                        TableRow {
                            TableCell { "Latency" }
                            TableCell { numeric: true, "55 ms" }
                        }
                    }
                }
            }
            BentoGrid { layout, variant: BentoVariant::Classic }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="table-container""#,
            "v-table",
            r#"data-slot="bento-grid""#,
            "Overview",
        ],
    );
}

#[cfg(feature = "overlays")]
#[test]
fn overlays_tier_select_and_appearance_snippet() {
    use ariadyne_ui::ui::{
        AppearanceControls, AppearanceProvider, Select, SelectContent, SelectItem, SelectTrigger,
        SelectValue,
    };

    let html = common::render(|| {
        rsx! {
            AppearanceProvider {
                Select {
                    default_value: "daily",
                    SelectTrigger {
                        SelectValue { "Daily" }
                    }
                    SelectContent {
                        SelectItem { value: "daily", "Daily" }
                    }
                }
                AppearanceControls {}
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="select""#,
            r#"data-slot="appearance-controls""#,
            "Daily",
        ],
    );
}

#[cfg(feature = "charts")]
#[test]
fn charts_tier_bar_chart_and_dashboard_slot_snippet() {
    use ariadyne_ui::blocks::DashboardLegendItem;
    use ariadyne_ui::prelude::ChartRole;
    use ariadyne_ui::ui::{
        BarChart, ChartPoint, ChartRingRole, ChartSeries, ChartSlice, ChartSummary,
    };

    let _slice = ChartSlice::new("Healthy", Some(98.0)).with_role(ChartRole::Positive);
    assert_eq!(
        ChartRingRole::from(ChartRole::Positive),
        ChartRingRole::Positive
    );

    let html = common::render(|| {
        let data = vec![
            ChartPoint::new("Mon", [("req", Some(42.0))]),
            ChartPoint::new("Tue", [("req", Some(56.0))]),
        ];
        let series = vec![ChartSeries::new("req", "Requests").with_role(ChartRole::Series1)];
        let legend = vec![DashboardLegendItem {
            role: ChartRole::Series1,
            label: "Requests",
        }];
        let summary = Some(ChartSummary::new("Peak", rsx! { "56k" }).with_detail("Last 30m"));
        rsx! {
            SwitchableMetricsPanel {
                legend,
                chart_slot: Some(rsx! {
                    BarChart {
                        data,
                        series,
                        caption: "Traffic",
                        summary,
                    }
                }),
                table_slot: rsx! { p { "Table alternative" } },
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-card",
            "Traffic",
            "Requests",
            "Accessible table",
            r#"data-slot="chart-mark""#,
        ],
    );
}

#[cfg(feature = "full")]
#[test]
fn full_tier_composed_workspace_snippet() {
    use ariadyne_ui::prelude::ChartRole;
    use ariadyne_ui::ui::{
        BarChart, ChartPoint, ChartSeries, Select, SelectContent, SelectItem, SelectTrigger,
        SelectValue, Table, TableBody, TableCell, TableContainer, TableHead, TableHeader, TableRow,
    };

    let html = common::render(|| {
        let data = vec![ChartPoint::new("Now", [("req", Some(42.0))])];
        let series = vec![ChartSeries::new("req", "Requests").with_role(ChartRole::Series1)];
        rsx! {
            AriadyneStyles {}
            ThemeScope {
                theme: rose_pine_theme(),
                DashboardShell {
                    header: rsx! {
                        DashboardToolbar {
                            trailing: rsx! {
                                Select {
                                    default_value: "checkout",
                                    SelectTrigger { SelectValue { "Checkout" } }
                                    SelectContent {
                                        SelectItem { value: "checkout", "Checkout" }
                                    }
                                }
                            },
                        }
                    },
                    metrics: rsx! {
                        MetricCard { label: "Orders", value: "1,284" }
                    },
                    Button {
                        variant: ButtonVariant::Accent,
                        r#type: ButtonType::Submit,
                        surface: SurfaceStyle::cut_diagonal(8.0),
                        "Refresh"
                    }
                    BarChart {
                        data,
                        series,
                        caption: "Throughput",
                    }
                    TableContainer {
                        Table {
                            TableHeader {
                                TableRow {
                                    TableHead { "Service" }
                                }
                            }
                            TableBody {
                                TableRow {
                                    TableCell { "Checkout" }
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="theme-scope""#,
            r#"data-theme="rose-pine""#,
            r#"data-slot="select""#,
            r#"data-slot="table-container""#,
            "Throughput",
        ],
    );
}

#[test]
fn theme_scope_surface_inheritance_snippet() {
    let html = common::render(|| {
        rsx! {
            ThemeScope {
                surface: SurfaceStyle::cut_diagonal(8.0),
                Button { "Inherited cut" }
                Button {
                    surface: SurfaceStyle::pill(),
                    "Pill override"
                }
                Card { "Scoped card" }
                Badge { "Scoped badge" }
                Input { placeholder: "Scoped input" }
                Textarea { placeholder: "Scoped textarea" }
                Tabs {
                    default_value: "overview",
                    TabsList {
                        TabsTrigger { value: "overview", "Overview" }
                    }
                    TabsContent { value: "overview", "Overview panel" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-surface-cut="true""#,
            r#"data-slot="surface-face""#,
            r#"data-surface-role="action""#,
            r#"data-surface-role="panel""#,
            r#"data-surface-role="badge""#,
            r#"data-surface-role="field""#,
            "--v-control-radius:999px;",
        ],
    );
}

#[test]
fn financial_typography_and_market_roles_snippet() {
    let html = common::render(|| {
        let up_var = MarketRole::Up.css_var();
        let filled_var = ExecutionTone::Filled.css_var();
        rsx! {
            div {
                style: "color:{up_var};background:{filled_var};",
                NumericText {
                    align: NumericAlign::End,
                    tone: NumericTone::Bid,
                    min_chars: Some(8),
                    "101.25"
                }
                NumericText {
                    align: NumericAlign::End,
                    tone: NumericTone::Ask,
                    min_chars: Some(8),
                    "101.30"
                }
                NumericText {
                    align: NumericAlign::End,
                    tone: NumericTone::Up,
                    min_chars: Some(8),
                    "101.28"
                }
                ChangeIndicator {
                    direction: ChangeDirection::Up,
                    value: "1.25%",
                    soft: true,
                }
                ChangeIndicator {
                    direction: ChangeDirection::Down,
                    value: "0.45%",
                    soft: true,
                }
                ChangeIndicator {
                    direction: ChangeDirection::Flat,
                    value: "0.00%",
                    soft: true,
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="numeric-text""#,
            r#"data-slot="change-indicator""#,
            r#"data-direction="up""#,
            "Up",
            "+1.25%",
            "var(--v-market-up)",
            "var(--v-exec-filled)",
        ],
    );
}

#[test]
fn theme_scope_saved_density_and_motion_preferences_snippet() {
    let html = common::render(|| {
        let prefs = ThemePreferences {
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
            ..ThemePreferences::for_theme("tide", 70.0)
        };
        rsx! {
            ThemeScope {
                preferences: Some(prefs),
                "Saved density and motion scope"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-theme="tide""#,
            r#"data-density="compact""#,
            r#"data-motion-policy="reduced""#,
            r#"data-flow="off""#,
            r#"data-motion="off""#,
        ],
    );
}

#[cfg(feature = "overlays")]
#[test]
fn overlays_surface_inheritance_and_portaled_toast_snippet() {
    use ariadyne_ui::ui::{
        Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DropdownMenu,
        DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger, Popover, PopoverContent,
        PopoverTrigger, Toast, ToastProvider, ToastTitle, ToastViewport,
    };

    let html = common::render(|| {
        rsx! {
            ToastProvider {
                ThemeScope {
                    mode: Some(ThemeMode::Dark),
                    density: Some(Density::Compact),
                    motion: Some(MotionPolicy::Reduced),
                    surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                    Dialog {
                        open: Some(true),
                        DialogContent {
                            force_mount: Some(true),
                            DialogHeader {
                                DialogTitle { "Scoped dialog" }
                                DialogDescription { "Inherited overlay surface" }
                            }
                        }
                    }
                    Popover {
                        open: Some(true),
                        PopoverTrigger { "Open" }
                        PopoverContent {
                            force_mount: Some(true),
                            "Scoped popover"
                        }
                    }
                    DropdownMenu {
                        open: Some(true),
                        DropdownMenuTrigger { "Menu" }
                        DropdownMenuContent {
                            force_mount: Some(true),
                            DropdownMenuItem { text_value: "Action", "Action" }
                        }
                    }
                    Toast {
                        open: Some(true),
                        ToastTitle { "Order filled" }
                    }
                }
                ToastViewport {}
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-surface-cut="true""#,
            r#"data-surface-role="overlay""#,
            r#"data-slot="dialog-content""#,
            r#"data-slot="popover-content""#,
            r#"data-slot="dropdown-menu-content""#,
            r#"data-slot="toast""#,
            r#"data-density="compact""#,
            r#"data-motion-policy="reduced""#,
            r#"data-flow="off""#,
            r#"data-motion="off""#,
            "--v-cut-se:8px;",
        ],
    );
}
