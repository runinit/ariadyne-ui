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
        let mut choice = use_signal(|| None::<String>);
        rsx! {
            AppearanceProvider {
                Select {
                    open: true,
                    value: choice,
                    default_value: "daily",
                    on_value_change: move |next| choice.set(next),
                    SelectTrigger {
                        SelectValue { placeholder: "Choose a frequency" }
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
            r#"role="listbox""#,
            "Choose a frequency",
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
        let mut service = use_signal(|| Some("checkout".to_string()));
        let disabled = use_memo(move || service().is_none());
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
                                    value: service,
                                    on_value_change: move |next| service.set(next),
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
                        disabled,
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
                        open: true,
                        DialogContent {
                            force_mount: Some(true),
                            DialogHeader {
                                DialogTitle { "Scoped dialog" }
                                DialogDescription { "Inherited overlay surface" }
                            }
                        }
                    }
                    Popover {
                        open: true,
                        PopoverTrigger { "Open" }
                        PopoverContent {
                            force_mount: Some(true),
                            "Scoped popover"
                        }
                    }
                    DropdownMenu {
                        open: true,
                        DropdownMenuTrigger { "Menu" }
                        DropdownMenuContent {
                            force_mount: Some(true),
                            DropdownMenuItem { text_value: "Action", "Action" }
                        }
                    }
                    Toast {
                        open: true,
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

#[test]
fn wave_10d_empty_values_override_defaults_and_signals_remain_reactive() {
    use ariadyne_ui::ui::{ToggleGroup, ToggleGroupItem, ToggleGroupMode};

    let html = common::render(|| {
        let mut draft = use_signal(|| "draft".to_string());
        let preview = use_memo(move || draft().to_uppercase());
        let locked = use_memo(move || !draft().is_empty());
        rsx! {
            Input { default_value: "local" }
            Input { value: "", default_value: "ignored" }
            Input { value: draft, oninput: move |event: FormEvent| draft.set(event.value()) }
            Textarea { value: preview, disabled: locked }
            ToggleGroup { value: None::<String>, default_value: "one",
                ToggleGroupItem { value: "one", "Single" }
            }
            ToggleGroup {
                mode: ToggleGroupMode::Multiple,
                values: vec![],
                default_values: vec!["two".to_string()],
                ToggleGroupItem { value: "two", "Multiple" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"value="local""#,
            r#"value="""#,
            r#"value="draft""#,
            r#"value="DRAFT""#,
            " disabled",
            r#"data-disabled="true""#,
            r#"data-state="disabled""#,
            r#"aria-checked="false""#,
            r#"aria-pressed="false""#,
        ],
    );
    common::assert_lacks(&html, &["ignored", r#"data-state="on""#]);
}

#[test]
fn wave_10d_direction_calendar_and_native_veto_handlers() {
    use ariadyne_ui::ui::{
        Calendar, CalendarDate, CalendarSelection, Checkbox, DateMatcher, Direction,
    };

    let html = common::render(|| {
        let day = CalendarDate {
            year: 2026,
            month: 9,
            day: 10,
        };
        rsx! {
            Direction { dir: Direction::Rtl,
                Checkbox {
                    onclick: move |event: MouseEvent| event.prevent_default(),
                    onkeydown: move |event: KeyboardEvent| event.prevent_default(),
                    "Locked choice"
                }
                Calendar {
                    default_month: day, today: day,
                    selection: CalendarSelection::Single(Some(day)),
                    disabled_dates: vec![DateMatcher::DaysOfWeek(vec![0, 6])],
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"dir="rtl""#,
            r#"role="checkbox""#,
            r#"data-selection-mode="single""#,
            r#"aria-pressed="true""#,
            r#"data-day="2026-09-12""#,
            r#"data-disabled="true""#,
        ],
    );
}

#[cfg(feature = "core")]
#[test]
fn wave_10d_sidebar_inherits_controlled_state_and_shared_disabled_signal() {
    use ariadyne_ui::ui::{DataTableFilterButton, Sidebar, SidebarProvider, SidebarTrigger};

    let html = common::render(|| {
        let mut expanded = use_signal(|| false);
        let disabled = use_signal(|| true);
        rsx! {
            SidebarProvider { open: expanded, on_open_change: move |next| expanded.set(next),
                Sidebar { SidebarTrigger { disabled } }
            }
            DataTableFilterButton { disabled, "Active only" }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-state="collapsed""#,
            r#"aria-expanded="false""#,
            r#"data-slot="data-table-filter-button""#,
        ],
    );
    assert_eq!(html.matches(r#"aria-disabled="true""#).count(), 2, "{html}");
}

#[cfg(feature = "overlays")]
#[test]
fn wave_10d_overlay_veto_handlers_and_toast_lifetime() {
    use ariadyne_ui::ui::{
        ContextMenu, ContextMenuTrigger, Select, SelectTrigger, SelectValue, Toast, ToastLifetime,
        ToastProvider, ToastTitle, ToastViewport,
    };

    let html = common::render(|| {
        let disabled = use_signal(|| true);
        rsx! {
            Select {
                SelectTrigger {
                    onpointerdown: move |event: PointerEvent| event.prevent_default(),
                    SelectValue { placeholder: "Choose" }
                }
            }
            ContextMenu {
                ContextMenuTrigger {
                    disabled,
                    oncontextmenu: move |event: MouseEvent| event.prevent_default(),
                    "Actions"
                }
            }
            ToastProvider { lifetime: ToastLifetime::from_millis(2500),
                Toast { open: true, lifetime: ToastLifetime::Persistent,
                    ToastTitle { "Saved" }
                }
                ToastViewport {}
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="select-trigger""#,
            r#"data-slot="context-menu-trigger""#,
            r#"data-disabled="true""#,
            r#"data-slot="toast""#,
            "Saved",
        ],
    );
}

#[cfg(feature = "overlays")]
#[test]
fn wave_10d_form_data_and_reset_share_one_external_form() {
    use ariadyne_ui::ui::{
        CalendarDate, CalendarSelection, Checkbox, CheckboxState, Combobox, ComboboxOption,
        DatePicker, Slider, SliderRange, Switch,
    };

    let html = common::render(|| {
        let mut submitted = use_signal(Vec::new);
        rsx! {
            form { id: "settings", onsubmit: move |event: FormEvent| {
                event.prevent_default();
                submitted.set(event.values());
            },
                button { r#type: "submit", "Save" }
                button { r#type: "reset", "Reset" }
            }
            Checkbox { name: "policy", value: "yes", form: "settings", required: true,
                default_checked: CheckboxState::Checked, "Accept" }
            Switch { name: "alerts", form: "settings", default_checked: true, aria_label: "Alerts" }
            Slider { name: "speed", form: "settings", range: SliderRange::new(0.0, 10.0).with_step(0.5),
                default_value: vec![2.5] }
            DatePicker { name: "start", form: "settings",
                default_selection: CalendarSelection::Single(Some(CalendarDate { year: 2026, month: 9, day: 10 })) }
            Combobox { name: "project", form: "settings", default_value: "notes",
                options: vec![ComboboxOption::new("notes", "Personal notes")] }
        }
    });
    assert_has(
        &html,
        &[
            r#"<form id="settings""#,
            r#"type="reset""#,
            r#"aria-valuenow="2.5""#,
        ],
    );
    for (name, value) in [
        ("policy", "yes"),
        ("alerts", "on"),
        ("speed", "2.5"),
        ("start", "2026-09-10"),
        ("project", "notes"),
    ] {
        let field = html
            .split("<input ")
            .skip(1)
            .filter_map(|tag| tag.split('>').next())
            .find(|tag| tag.contains(&format!(r#"name="{name}""#)))
            .unwrap_or_else(|| panic!("missing {name} in {html}"));
        assert_has(
            field,
            &[r#"form="settings""#, &format!(r#"value="{value}""#)],
        );
        if matches!(name, "policy" | "alerts") {
            assert_has(field, &["checked"]);
        }
    }
}

#[cfg(feature = "charts")]
#[test]
fn wave_10d_chart_selector_reads_shared_disabled_signal() {
    use ariadyne_ui::ui::{ChartDatasetOption, ChartDatasetSelect};

    let html = common::render(|| {
        let mut dataset = use_signal(|| "week".to_string());
        let disabled = use_signal(|| true);
        rsx! {
            ChartDatasetSelect { value: dataset(), disabled,
                options: vec![ChartDatasetOption::new("week", "This week")],
                on_value_change: move |next| dataset.set(next) }
        }
    });
    assert_has(&html, &["This week", r#"data-disabled="true""#]);
}

#[test]
fn saved_views_and_applied_filters_share_the_query_under_primitives() {
    use ariadyne_ui::blocks::{RecordSummary, SavedViewPicker};
    use ariadyne_ui::ui::{AppliedFilter, AppliedFilters, Input};

    let html = common::render(|| {
        let mut query = use_signal(|| "Ops".to_string());
        let current = use_memo(move || match query.read().as_str() {
            "" => Some("all".to_string()),
            "Ops" => Some("ops".to_string()),
            _ => None,
        });
        let filters = use_memo(move || {
            let text = query.read();
            if text.is_empty() {
                Vec::new()
            } else {
                vec![AppliedFilter::new("query", format!("Search: {text}"))]
            }
        });
        rsx! {
            SavedViewPicker {
                select_id: "team-view", label: "Team view",
                views: vec![RecordSummary::new("all", "All teams"), RecordSummary::new("ops", "Operations")],
                selected_id: current,
                on_select: move |id: String| query.set(if id == "ops" { "Ops".into() } else { String::new() }),
            }
            AppliedFilters {
                label: "Filters", items: filters, return_focus_id: "teams",
                on_remove: move |_| query.set(String::new()),
            }
            Input { id: "teams", aria_label: "Search teams", value: query,
                oninput: move |ev: FormEvent| query.set(ev.value()) }
        }
    });
    assert_has(
        &html,
        &[
            r#"for="team-view""#,
            "Operations",
            r#"aria-label="Remove Search: Ops""#,
            r#"value="Ops""#,
        ],
    );
}

#[test]
fn wave_10d_expansion_primitives_snippet() {
    use ariadyne_ui::Controlled;
    use ariadyne_ui::blocks::{CapacityInspector, RecordSummary, RecordsWorkspace};
    use ariadyne_ui::prelude::{PresetSelection, use_persisted_preset};
    use ariadyne_ui::ui::{
        ActivityCalendar, AnnotatedText, AnnotatedTextVariant, BorderBeam, CalendarDate,
        CircuitBoard, CodeComparison, ColorContrast, ColorField, ColorSwatch, ColorSwatchPicker,
        Meter, Rating, SearchHighlight, SwatchOption, matches_search,
    };

    assert!(matches_search("Café [OPS]", "ops"));

    let html = common::render(|| {
        let selection: PresetSelection =
            use_persisted_preset("expansion-demo", |_| Some(PresentationPreset::default()));
        let mut query = use_signal(|| "ops".to_string());
        let mut selected = use_signal(|| Some("ops-eu".to_string()));
        let accent = parse_rgb("#265d83");
        let surface = parse_rgb("#ffffff");

        rsx! {
            ThemeScope {
                preset: selection.preset,
                RecordsWorkspace {
                    title: "Workspaces",
                    search_id: "workspace-filter",
                    records: vec![RecordSummary::new("ops-eu", "Café [OPS]")],
                    query,
                    on_query_change: move |next| query.set(next),
                    selected_id: selected,
                    on_select: move |id| selected.set(Some(id)),
                    CapacityInspector {
                        title: "Café [OPS]",
                        label: "Storage",
                        unit: "GB",
                        used: 72u32,
                        limit: 100u32,
                    }
                }
                Meter {
                    label: "Bandwidth",
                    value: 45.0,
                    max: 100.0,
                    value_text: "45 / 100 GB",
                }
                SearchHighlight {
                    text: "Café [OPS]",
                    query: "ops",
                }
                ColorSwatch {
                    color: accent,
                    label: "Ocean",
                }
                ColorContrast {
                    foreground: accent,
                    background: surface,
                }
                ColorSwatchPicker {
                    label: "Accent",
                    options: vec![SwatchOption::new("Ocean", accent)],
                    value: Controlled::Value(Some(accent)),
                    on_value_change: move |_: Option<Rgb>| {},
                }
                ColorField {
                    label: "Hex color",
                    value: "#265d83",
                }
                Rating {
                    label: "Release quality",
                    value: 4u8,
                    on_value_change: move |_: u8| {},
                }
                AnnotatedText {
                    variant: AnnotatedTextVariant::Brackets,
                    "Verified release"
                }
                ActivityCalendar {
                    label: "June activity",
                    start: CalendarDate { year: 2026, month: 6, day: 1 },
                    counts: vec![2, 0, 5],
                }
                CodeComparison {
                    label: "Config diff",
                    before: "cache_seconds = 60\n",
                    after: "cache_seconds = 300\n",
                }
                BorderBeam {
                    replay_key: 0u64,
                    "Release ready"
                }
                CircuitBoard {
                    label: "Release pipeline",
                    inputs: vec!["Build".to_string()],
                    hub: "Gate".to_string(),
                    outputs: vec!["Prod".to_string()],
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="records-workspace""#,
            r#"data-slot="capacity-inspector""#,
            r#"data-slot="meter""#,
            r#"data-slot="search-highlight""#,
            "<mark>OPS</mark>",
            r#"data-slot="color-swatch""#,
            r#"data-slot="color-contrast""#,
            r#"data-slot="color-swatch-picker""#,
            r#"data-slot="color-field""#,
            r#"data-slot="rating""#,
            r#"data-slot="annotated-text""#,
            r#"data-slot="activity-calendar""#,
            r#"data-date="2026-06-01""#,
            r#"data-slot="code-comparison""#,
            r#"data-slot="border-beam""#,
            r#"data-slot="circuit-board""#,
        ],
    );
}

#[test]
fn records_and_table_share_bulk_selection_under_primitives() {
    use ariadyne_ui::blocks::{RecordSummary, RecordsWorkspace};
    use ariadyne_ui::ui::{
        BulkAction, BulkActionBar, BulkSelectAllCheckbox, BulkSelectableItem, BulkSelection, Table,
        TableBody, TableCell, TableHead, TableHeader, TableRow, matches_search,
    };

    let html = common::render(|| {
        let mut query = use_signal(String::new);
        let mut current = use_signal(|| Some("ops".to_owned()));
        let mut selected = use_signal(|| BulkSelection::items(["ops"]));
        let visible = use_memo(move || {
            ["ops", "media"]
                .into_iter()
                .filter(|name| matches_search(name, &query.read()))
                .map(BulkSelectableItem::new)
                .collect::<Vec<_>>()
        });
        rsx! {
            RecordsWorkspace {
                title: "Teams", search_id: "teams",
                records: vec![RecordSummary::new("ops", "Ops"), RecordSummary::new("media", "Media")],
                query, on_query_change: move |text| {
                    selected.with_mut(|s| *s = s.on_filter_change(true));
                    query.set(text);
                },
                selected_id: current, on_select: move |id| current.set(Some(id)),
                Table {
                    TableHeader { TableRow { TableHead {
                        BulkSelectAllCheckbox {
                            summary: selected.read().summarize(&visible.read(), None),
                            on_toggle: move |_| selected.with_mut(|s| *s = s.toggle_visible(&visible.peek(), None)),
                            show_label: true,
                        }
                    } } }
                    TableBody {
                        for team in visible.read().iter() {
                            TableRow { key: "{team.id}", TableCell { "{team.id}" } }
                        }
                    }
                }
                BulkActionBar {
                    selection: selected, on_selection_change: move |next| selected.set(next),
                    visible_items: visible, return_focus_id: "teams",
                    actions: vec![BulkAction::new("tag", "Tag")],
                    on_action: move |_| selected.set(BulkSelection::empty()),
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="records-workspace""#,
            r#"data-slot="table""#,
            r#"aria-checked="mixed""#,
            "1 record selected",
            "Tag",
        ],
    );
}

#[test]
fn field_control_as_child_doc_snippet_compiles_and_renders() {
    use ariadyne_ui::prelude::Slot;
    use ariadyne_ui::ui::{Field, FieldControl, FieldDescription, FieldLabel};

    let html = common::render(|| {
        rsx! {
            Field { control_id: "email",
                FieldLabel { "Email" }
                FieldControl {
                    r#as: |slot: Slot| rsx! { input { r#type: "email", ..slot.attributes } },
                }
                FieldDescription { "We will send receipts here." }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"for="email""#,
            r#"id="email""#,
            r#"type="email""#,
            r#"data-part="input""#,
            r#"data-slot="field-description""#,
            "We will send receipts here.",
        ],
    );
}

#[test]
fn layout_primitives_and_hooks_doc_snippets_compile_and_render() {
    use ariadyne_ui::hooks::{
        ClipboardStatus, PressHoldState, use_clipboard, use_media_query, use_press_hold,
    };
    use ariadyne_ui::ui::{
        Container, ContainerSize, Grid, GridStackBelow, Inline, LayoutAlign, LayoutJustify, Space,
        Stack,
    };

    let html = common::render(|| {
        let narrow = use_media_query("(max-width: 768px)");
        let clip = use_clipboard(Some(1500));
        let hold = use_press_hold(900, Callback::new(|()| {}));
        let status = match (clip.status)() {
            ClipboardStatus::Idle => "idle",
            ClipboardStatus::Copying => "copying",
            ClipboardStatus::Copied => "copied",
            ClipboardStatus::Error => "error",
        };
        let hold_state = match (hold.state)() {
            PressHoldState::Idle => "idle",
            PressHoldState::Holding => "holding",
            PressHoldState::Completed => "completed",
            PressHoldState::Cancelled => "cancelled",
        };
        rsx! {
            Container { size: ContainerSize::Standard,
                Stack { gap: Space::CardGap,
                    Inline { align: LayoutAlign::Center, justify: LayoutJustify::Between,
                        span { "narrow={narrow()} clip={status} hold={hold_state}" }
                    }
                    Grid { columns: Some(2u8), stack_below: Some(GridStackBelow::Md),
                        div { "A" }
                        div { "B" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="container""#,
            r#"data-size="standard""#,
            r#"data-slot="stack""#,
            r#"data-layout-gap="card-gap""#,
            r#"data-slot="inline""#,
            r#"data-slot="grid""#,
            r#"data-grid-mode="fixed""#,
            r#"data-stack-below="md""#,
            "narrow=false clip=idle hold=idle",
        ],
    );
}

#[test]
fn phase_11f_wave1_snippets_compile_and_render() {
    use ariadyne_ui::form_state::{FormFieldSpec, use_form_state};
    use ariadyne_ui::theme::{PORTABLE_THEME_VERSION, PortableThemePreset, export_theme_css};
    use ariadyne_ui::ui::{
        BottomNav, BottomNavItem, HoldButton, Toolbar, ToolbarButton, ToolbarGroup,
        ToolbarSeparator, ToolbarToggle,
    };

    let spec = ariadyne_ui::theme::paper_theme();
    let portable = PortableThemePreset::from_theme_spec(
        &spec,
        60.0,
        None,
        Density::Standard,
        MotionPolicy::Inherit,
        None,
        None,
    );
    assert_eq!(portable.version, PORTABLE_THEME_VERSION);
    let round_trip = match PortableThemePreset::from_json(&portable.to_json()) {
        Ok(preset) => preset,
        Err(err) => panic!("portable preset round-trip failed: {err}"),
    };
    assert_eq!(round_trip.id, spec.id);
    assert!(export_theme_css(&spec, 60.0).is_ok());

    let html = common::render(|| {
        let form =
            use_form_state(|| vec![FormFieldSpec::new("zip", "Postal code").with_initial("00123")]);
        let zip = form.state().raw("zip").to_string();
        rsx! {
            Toolbar { aria_label: "Formatting",
                ToolbarGroup { aria_label: "Style",
                    ToolbarToggle { default_pressed: true, "Bold" }
                    ToolbarButton { "Clear" }
                }
                ToolbarSeparator {}
                span { "{zip}" }
            }
            BottomNav { aria_label: "Primary",
                BottomNavItem { active: true, href: "#home", "Home" }
                BottomNavItem { href: "#settings", "Settings" }
            }
            HoldButton {
                duration_ms: 900,
                instant_label: "Confirm now",
                on_confirm: move |()| {},
                "Hold to confirm"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="toolbar""#,
            r#"data-slot="toolbar-toggle""#,
            "00123",
            r#"data-slot="bottom-nav""#,
            r#"aria-current="page""#,
            r#"data-slot="hold-button""#,
            "Confirm now",
        ],
    );
}

#[cfg(feature = "grid")]
#[test]
fn editable_grid_snippet_compiles_and_renders() {
    use ariadyne_ui::ui::{
        EditableDataGrid, GridColumn, GridCommitDecision, GridContextualAction,
        GridEditCommitRequest, GridPin, GridRow,
    };
    use std::collections::BTreeMap;

    let html = common::render(|| {
        let columns = use_signal(|| {
            vec![
                GridColumn::new("sku", "SKU")
                    .width_px(112)
                    .pin(GridPin::Left)
                    .sortable(true),
                GridColumn::new("qty", "Qty")
                    .width_px(96)
                    .numeric(true)
                    .editable(true),
                GridColumn::new("total", "Total")
                    .width_px(120)
                    .pin(GridPin::Right)
                    .numeric(true),
            ]
        });
        let rows = use_signal(|| {
            vec![GridRow::new(
                "row-0",
                BTreeMap::from([
                    ("sku".into(), "SKU-0".into()),
                    ("qty".into(), "10".into()),
                    ("total".into(), "100".into()),
                ]),
            )]
        });
        let actions = vec![GridContextualAction::new("copy-tsv", "Copy TSV")];
        let on_commit = use_callback(move |_req: GridEditCommitRequest| GridCommitDecision::Accept);
        rsx! {
            EditableDataGrid {
                columns,
                rows,
                contextual_actions: actions,
                on_commit,
                aria_label: "Inventory ledger",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="editable-grid""#,
            r#"data-slot="editable-grid-viewport""#,
            r#"role="grid""#,
            r#"data-pinned="left""#,
            r#"data-pinned="right""#,
            "SKU-0",
        ],
    );
}

#[cfg(feature = "workflow-editor")]
#[test]
fn workflow_editor_snippet_compiles_and_renders() {
    use ariadyne_ui::ui::{WorkflowEditor, WorkflowGraph};

    let html = common::render(|| {
        let mut last_node_count = use_signal(|| WorkflowGraph::sample().nodes.len());
        rsx! {
            WorkflowEditor {
                initial_graph: WorkflowGraph::sample(),
                on_change: move |next: WorkflowGraph| last_node_count.set(next.nodes.len()),
            }
            p { "Nodes: {last_node_count}" }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="workflow-editor""#,
            r#"data-slot="workflow-editor-canvas""#,
            r#"data-slot="workflow-editor-node""#,
            r#"role="status""#,
            "Nodes: 4",
        ],
    );
}
