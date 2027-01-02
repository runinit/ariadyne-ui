//! Interactive Visual Theme Studio with live `ThemeScope` preview, contrast diagnostics,
//! deterministic CSS export, and strict portable JSON round-tripping.

use crate::{
    brand::{SiteFooter, SiteHeader},
    code_panel::CodePanel,
};
use ariadyne_ui::{
    Controlled, Slot,
    surface::{ControlRadius, SurfaceStyle, SurfaceTreatment},
    theme::{
        ContrastDiagnostic, Density, MotionPolicy, PORTABLE_THEME_VERSION, PortableThemePreset,
        PresentationPreset, Rgb, ThemeError, ThemeId, ThemeMode, ThemeScope, ThemeSpec,
        builtin_themes, export_theme_css, find_theme, paper_theme, resolve_theme, use_theme,
    },
    ui::{
        Alert, AlertBody, AlertDescription, AlertTitle, AlertVariant, Badge, BadgeSize,
        BadgeVariant, BarChart, BarChartVariant, Button, ButtonSize, ButtonType, ButtonVariant,
        Card, CardContent, CardDescription, CardHeader, CardSize, CardTitle, CardVariant,
        ChartAppearance, ChartPoint, ChartRole, ChartSeries, ColorContrast, ColorField,
        ColorSwatch, ColorSwatchPicker, Container, ContainerSize, Dialog, DialogBody, DialogClose,
        DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogPortal, DialogTitle,
        DialogTrigger, Grid, GridStackBelow, Inline, Input, InputSize, LayoutAlign, LayoutJustify,
        Separator, Space, Stack, SwatchOption, Table, TableBody, TableCell, TableContainer,
        TableHead, TableHeader, TableRow, Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant,
    },
};
use dioxus::prelude::*;

const BASE_THEME_CHOICES: &[(&str, &str)] = &[
    ("paper", "Paper"),
    ("tide", "Tide"),
    ("grove", "Grove"),
    ("clay", "Clay"),
    ("orchid", "Orchid"),
    ("graphite", "Graphite"),
    ("rose-pine", "Rosé Pine"),
    ("rose-pine-moon", "Rosé Pine Moon"),
];

const RADIUS_CHOICES: &[(ControlRadius, &str)] = &[
    (ControlRadius::Square, "Square"),
    (ControlRadius::Soft, "Soft"),
    (ControlRadius::Round, "Round"),
    (ControlRadius::Pill, "Pill"),
];

const TREATMENT_CHOICES: &[(SurfaceTreatment, &str)] = &[
    (SurfaceTreatment::Adaptive, "Adaptive"),
    (SurfaceTreatment::Rigid, "Rigid"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorSlot {
    Accent,
    Canvas,
    Paper,
}

fn accent_preset_options() -> Vec<SwatchOption> {
    vec![
        SwatchOption::new("Rose", Rgb::new(0xf0, 0xa4, 0xcc)),
        SwatchOption::new("Iris", Rgb::new(0x95, 0xba, 0xe8)),
        SwatchOption::new("Sage", Rgb::new(0xa8, 0xbc, 0x75)),
        SwatchOption::new("Gold", Rgb::new(0xf1, 0xd3, 0x69)),
        SwatchOption::new("Dawn Rose", Rgb::new(0xd7, 0x82, 0x7e)),
        SwatchOption::new("Foam", Rgb::new(0x56, 0x94, 0x9f)),
    ]
}

fn build_presentation_preset(
    density: Density,
    motion: MotionPolicy,
    radius: Option<ControlRadius>,
    treatment: Option<SurfaceTreatment>,
) -> PresentationPreset {
    let mut preset = PresentationPreset::default()
        .with_density(density)
        .with_motion(motion);
    let surface = match (radius, treatment) {
        (Some(r), Some(SurfaceTreatment::Rigid)) => Some(SurfaceStyle::from(r).rigid()),
        (Some(r), Some(SurfaceTreatment::Adaptive) | None) => Some(SurfaceStyle::from(r)),
        (None, Some(SurfaceTreatment::Rigid)) => Some(SurfaceStyle::soft().rigid()),
        (None, Some(SurfaceTreatment::Adaptive) | None) => None,
    };
    if let Some(surface) = surface {
        preset = preset.with_surface(surface);
    }
    preset
}

fn apply_color_override(
    current: &ThemeSpec,
    contrast: f64,
    mode: ThemeMode,
    slot: ColorSlot,
    color: Rgb,
) -> Result<ThemeSpec, ThemeError> {
    let mut candidate = current.clone();
    let variant = match mode {
        ThemeMode::Light => &mut candidate.light,
        ThemeMode::Dark => &mut candidate.dark,
    };
    match slot {
        ColorSlot::Accent => variant.accents.pink = color,
        ColorSlot::Canvas => variant.surfaces.canvas = color,
        ColorSlot::Paper => variant.surfaces.paper = color,
    }
    resolve_theme(&candidate, mode, contrast)?;
    Ok(candidate)
}

fn preview_chart_data() -> Vec<ChartPoint> {
    vec![
        ChartPoint::new(
            "Mon",
            [
                ("ui", Some(28.0)),
                ("tokens", Some(16.0)),
                ("a11y", Some(22.0)),
            ],
        ),
        ChartPoint::new(
            "Tue",
            [
                ("ui", Some(34.0)),
                ("tokens", Some(19.0)),
                ("a11y", Some(25.0)),
            ],
        ),
        ChartPoint::new(
            "Wed",
            [
                ("ui", Some(31.0)),
                ("tokens", Some(24.0)),
                ("a11y", Some(29.0)),
            ],
        ),
        ChartPoint::new(
            "Thu",
            [
                ("ui", Some(42.0)),
                ("tokens", Some(21.0)),
                ("a11y", Some(33.0)),
            ],
        ),
    ]
}

fn preview_chart_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("ui", "Controls").with_role(ChartRole::Series1),
        ChartSeries::new("tokens", "Tokens").with_role(ChartRole::Series2),
        ChartSeries::new("a11y", "Checks").with_role(ChartRole::Series3),
    ]
}

fn lookup_builtin(id: &str) -> ThemeSpec {
    let builtins = builtin_themes();
    find_theme(&builtins, id)
        .cloned()
        .unwrap_or_else(paper_theme)
}

fn radius_label(radius: Option<ControlRadius>) -> &'static str {
    match radius {
        None => "inherit",
        Some(ControlRadius::Square) => "square",
        Some(ControlRadius::Soft) => "soft",
        Some(ControlRadius::Round) => "round",
        Some(ControlRadius::Pill) => "pill",
    }
}

fn treatment_label(treatment: Option<SurfaceTreatment>) -> &'static str {
    match treatment {
        None => "inherit",
        Some(SurfaceTreatment::Adaptive) => "adaptive",
        Some(SurfaceTreatment::Rigid) => "rigid",
    }
}

#[derive(Clone, Copy)]
struct StudioDrafts {
    base_theme_id: Signal<String>,
    active_spec: Signal<ThemeSpec>,
    theme_id: Signal<String>,
    theme_name: Signal<String>,
    mode: Signal<ThemeMode>,
    contrast: Signal<f64>,
    density: Signal<Density>,
    motion: Signal<MotionPolicy>,
    radius: Signal<Option<ControlRadius>>,
    treatment: Signal<Option<SurfaceTreatment>>,
    light_accent: Signal<String>,
    light_canvas: Signal<String>,
    light_paper: Signal<String>,
    dark_accent: Signal<String>,
    dark_canvas: Signal<String>,
    dark_paper: Signal<String>,
    edit_error: Signal<Option<String>>,
}

impl StudioDrafts {
    fn sync_from_spec(mut self, spec: &ThemeSpec) {
        self.theme_id.set(spec.id.clone());
        self.theme_name.set(spec.name.clone());
        self.light_accent.set(spec.light.accents.pink.to_hex());
        self.light_canvas.set(spec.light.surfaces.canvas.to_hex());
        self.light_paper.set(spec.light.surfaces.paper.to_hex());
        self.dark_accent.set(spec.dark.accents.pink.to_hex());
        self.dark_canvas.set(spec.dark.surfaces.canvas.to_hex());
        self.dark_paper.set(spec.dark.surfaces.paper.to_hex());
    }

    fn update_hex(mut self, target_mode: ThemeMode, slot: ColorSlot, raw: String) {
        match (target_mode, slot) {
            (ThemeMode::Light, ColorSlot::Accent) => self.light_accent.set(raw.clone()),
            (ThemeMode::Light, ColorSlot::Canvas) => self.light_canvas.set(raw.clone()),
            (ThemeMode::Light, ColorSlot::Paper) => self.light_paper.set(raw.clone()),
            (ThemeMode::Dark, ColorSlot::Accent) => self.dark_accent.set(raw.clone()),
            (ThemeMode::Dark, ColorSlot::Canvas) => self.dark_canvas.set(raw.clone()),
            (ThemeMode::Dark, ColorSlot::Paper) => self.dark_paper.set(raw.clone()),
        }
        if let Ok(color) = Rgb::parse_hex(&raw) {
            let result = {
                let spec = self.active_spec.peek();
                let contrast = *self.contrast.peek();
                apply_color_override(&spec, contrast, target_mode, slot, color)
            };
            match result {
                Ok(updated) => {
                    self.active_spec.set(updated);
                    self.edit_error.set(None);
                }
                Err(err) => {
                    self.edit_error.set(Some(err.to_string()));
                }
            }
        }
    }

    fn update_contrast(mut self, next: f64) {
        let clamped = next.clamp(0.0, 100.0);
        if resolve_theme(&self.active_spec.peek(), ThemeMode::Light, clamped).is_ok()
            && resolve_theme(&self.active_spec.peek(), ThemeMode::Dark, clamped).is_ok()
        {
            self.contrast.set(clamped);
            self.edit_error.set(None);
        } else {
            self.edit_error.set(Some(format!(
                "Contrast {clamped:.0} could not satisfy WCAG minimums for this theme."
            )));
        }
    }
}

struct DiagnosticItem {
    key: String,
    variant: AlertVariant,
    title: String,
    description: String,
}

fn format_diagnostics(diagnostics: &[ContrastDiagnostic]) -> Vec<DiagnosticItem> {
    diagnostics
        .iter()
        .enumerate()
        .map(|(idx, diag)| match diag {
            ContrastDiagnostic::PreferredSaturated {
                role,
                background,
                preferred,
                achieved,
                required,
            } => DiagnosticItem {
                key: format!("sat-{idx}"),
                variant: AlertVariant::Warn,
                title: format!("Preferred contrast saturated: {role} on {background}"),
                description: format!(
                    "Achieved {achieved:.2}:1 (minimum {required:.1}:1 satisfied, preferred target {preferred:.2}:1)."
                ),
            },
            ContrastDiagnostic::AccentFillLifted {
                index,
                from,
                to,
                achieved_hint_78,
            } => DiagnosticItem {
                key: format!("lift-{idx}"),
                variant: AlertVariant::Info,
                title: format!("Accent {index} lifted for 78% hint readability"),
                description: format!(
                    "Adjusted from {from} to {to} so composited 78% hint ink clears {achieved_hint_78:.2}:1."
                ),
            },
        })
        .collect()
}

/// Interactive theme studio for tuning palettes, checking WCAG contrast, and exporting CSS/JSON.
#[component]
pub(crate) fn ThemeStudio() -> Element {
    let initial_mode = use_theme()
        .map(|ctx| *ctx.mode.peek())
        .unwrap_or(ThemeMode::Light);
    let initial_spec = paper_theme();

    let mut drafts = StudioDrafts {
        base_theme_id: use_signal(|| "paper".to_string()),
        active_spec: use_signal(|| initial_spec.clone()),
        theme_id: use_signal(|| initial_spec.id.clone()),
        theme_name: use_signal(|| initial_spec.name.clone()),
        mode: use_signal(move || initial_mode),
        contrast: use_signal(|| 60.0_f64),
        density: use_signal(|| Density::Standard),
        motion: use_signal(|| MotionPolicy::Inherit),
        radius: use_signal(|| Some(ControlRadius::Soft)),
        treatment: use_signal(|| Some(SurfaceTreatment::Adaptive)),
        light_accent: use_signal(|| initial_spec.light.accents.pink.to_hex()),
        light_canvas: use_signal(|| initial_spec.light.surfaces.canvas.to_hex()),
        light_paper: use_signal(|| initial_spec.light.surfaces.paper.to_hex()),
        dark_accent: use_signal(|| initial_spec.dark.accents.pink.to_hex()),
        dark_canvas: use_signal(|| initial_spec.dark.surfaces.canvas.to_hex()),
        dark_paper: use_signal(|| initial_spec.dark.surfaces.paper.to_hex()),
        edit_error: use_signal(|| None::<String>),
    };

    let mut active_tab = use_signal(|| "diagnostics".to_string());
    let mut json_draft = use_signal(|| {
        PortableThemePreset::from_theme_spec(
            &initial_spec,
            60.0,
            Some(initial_mode),
            Density::Standard,
            MotionPolicy::Inherit,
            Some(ControlRadius::Soft),
            Some(SurfaceTreatment::Adaptive),
        )
        .to_json()
    });
    let mut json_error = use_signal(|| None::<String>);
    let mut json_notice = use_signal(|| None::<String>);

    let swatch_options = use_signal(accent_preset_options);

    let scope_theme = use_memo(move || Some((drafts.active_spec)()));
    let scope_mode = use_memo(move || Some((drafts.mode)()));
    let scope_contrast = use_memo(move || Some((drafts.contrast)()));
    let scope_preset = use_memo(move || {
        Some(build_presentation_preset(
            (drafts.density)(),
            (drafts.motion)(),
            (drafts.radius)(),
            (drafts.treatment)(),
        ))
    });

    let current_spec = (drafts.active_spec)();
    let current_mode = (drafts.mode)();
    let current_contrast = (drafts.contrast)();
    let current_density = (drafts.density)();
    let current_motion = (drafts.motion)();
    let current_radius = (drafts.radius)();
    let current_treatment = (drafts.treatment)();

    let chart_data = use_hook(preview_chart_data);
    let chart_series = use_hook(preview_chart_series);
    let resolved_result = use_memo(move || {
        resolve_theme(
            &(drafts.active_spec)(),
            (drafts.mode)(),
            (drafts.contrast)(),
        )
    });
    let css_result =
        use_memo(move || export_theme_css(&(drafts.active_spec)(), (drafts.contrast)()));
    let json_export = use_memo(move || {
        PortableThemePreset::from_theme_spec(
            &(drafts.active_spec)(),
            (drafts.contrast)(),
            Some((drafts.mode)()),
            (drafts.density)(),
            (drafts.motion)(),
            (drafts.radius)(),
            (drafts.treatment)(),
        )
        .to_json()
    });
    let contrast_display = current_contrast.round() as i32;

    rsx! {
        div { class: "story-page",
            SiteHeader {}
            main { id: "story-main", class: "launch-guide",
                Container { size: ContainerSize::Wide, padded: true,
                    Stack { gap: Space::Lg,
                        header {
                            Stack { gap: Space::Sm,
                                Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                    Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                                        "Visual Theme Studio"
                                    }
                                    Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm,
                                        "Portable JSON v{PORTABLE_THEME_VERSION}"
                                    }
                                }
                                h1 { style: "margin:0;font-size:var(--fs-display)", "Theme Studio" }
                                p { style: "margin:0;max-width:68ch;color:var(--v-text-2)",
                                    "Customize built-in palettes, presentation density, motion policy, and surface geometry with live WCAG 2.2 contrast diagnostics, deterministic CSS export, and strict portable JSON import/export."
                                }
                            }
                        }

                        if let Some(err) = (drafts.edit_error)() {
                            Alert { variant: AlertVariant::Danger,
                                AlertBody {
                                    AlertTitle { "Color change rejected" }
                                    AlertDescription { "{err}" }
                                }
                            }
                        }

                        Grid { columns: Some(2), stack_below: Some(GridStackBelow::Lg), gap: Space::Lg, align: Some(LayoutAlign::Start),
                            // Controls column
                            Card { variant: CardVariant::Cream, size: CardSize::Sm,
                                CardHeader {
                                    CardTitle { "Palette & presentation" }
                                    CardDescription { "Incomplete hex drafts stay in the field without altering the active theme." }
                                }
                                CardContent {
                                    Stack { gap: Space::Md,
                                        // Base theme selector
                                        Stack { gap: Space::Xs,
                                            span { style: "font-weight:var(--fw-medium);font-size:var(--fs-sm)", "Base theme" }
                                            Inline { gap: Space::Xs, wrap: true, role: "group", aria_label: "Base theme",
                                                for (id, label) in BASE_THEME_CHOICES {
                                                    Button {
                                                        key: "{id}",
                                                        r#type: ButtonType::Button,
                                                        size: ButtonSize::Sm,
                                                        variant: if (drafts.base_theme_id)() == *id { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                                        aria_pressed: if (drafts.base_theme_id)() == *id { "true" } else { "false" },
                                                        onclick: move |_| {
                                                            let spec = lookup_builtin(id);
                                                            drafts.base_theme_id.set((*id).to_string());
                                                            drafts.sync_from_spec(&spec);
                                                            drafts.active_spec.set(spec);
                                                            drafts.edit_error.set(None);
                                                            json_error.set(None);
                                                            json_notice.set(None);
                                                        },
                                                        "{label}"
                                                    }
                                                }
                                            }
                                        }

                                        // Metadata
                                        Grid { min_item_width: "12rem", gap: Space::Sm,
                                            Stack { gap: Space::Xs,
                                                label { r#for: "studio-theme-id", style: "font-size:var(--fs-sm)", "Theme ID" }
                                                Input {
                                                    id: "studio-theme-id",
                                                    size: InputSize::Sm,
                                                    value: drafts.theme_id,
                                                    oninput: move |event: FormEvent| {
                                                        let val = event.value();
                                                        drafts.theme_id.set(val.clone());
                                                        if ThemeId::new(&val).is_ok() {
                                                            let mut next = drafts.active_spec.peek().clone();
                                                            next.id = val;
                                                            drafts.active_spec.set(next);
                                                            drafts.edit_error.set(None);
                                                        }
                                                    },
                                                }
                                            }
                                            Stack { gap: Space::Xs,
                                                label { r#for: "studio-theme-name", style: "font-size:var(--fs-sm)", "Display name" }
                                                Input {
                                                    id: "studio-theme-name",
                                                    size: InputSize::Sm,
                                                    value: drafts.theme_name,
                                                    oninput: move |event: FormEvent| {
                                                        let val = event.value();
                                                        drafts.theme_name.set(val.clone());
                                                        let mut next = drafts.active_spec.peek().clone();
                                                        next.name = val;
                                                        drafts.active_spec.set(next);
                                                    },
                                                }
                                            }
                                        }

                                        Separator { decorative: true }

                                        // Mode & contrast
                                        Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Md, wrap: true,
                                            Stack { gap: Space::Xs,
                                                span { style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)", "Mode" }
                                                Inline { gap: Space::Xs, role: "group", aria_label: "Preview mode",
                                                    Button {
                                                        r#type: ButtonType::Button,
                                                        size: ButtonSize::Sm,
                                                        variant: if current_mode == ThemeMode::Light { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                                        aria_pressed: if current_mode == ThemeMode::Light { "true" } else { "false" },
                                                        onclick: move |_| drafts.mode.set(ThemeMode::Light),
                                                        "Light"
                                                    }
                                                    Button {
                                                        r#type: ButtonType::Button,
                                                        size: ButtonSize::Sm,
                                                        variant: if current_mode == ThemeMode::Dark { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                                        aria_pressed: if current_mode == ThemeMode::Dark { "true" } else { "false" },
                                                        onclick: move |_| drafts.mode.set(ThemeMode::Dark),
                                                        "Dark"
                                                    }
                                                }
                                            }
                                            Stack { gap: Space::Xs,
                                                label { r#for: "studio-contrast-range", style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)",
                                                    "Contrast: {contrast_display}"
                                                }
                                                Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                                    Button {
                                                        r#type: ButtonType::Button,
                                                        size: ButtonSize::Sm,
                                                        variant: ButtonVariant::Outline,
                                                        aria_label: "Decrease contrast by 5",
                                                        onclick: move |_| drafts.update_contrast(*drafts.contrast.peek() - 5.0),
                                                        "-5"
                                                    }
                                                    input {
                                                        r#type: "range",
                                                        id: "studio-contrast-range",
                                                        min: "0",
                                                        max: "100",
                                                        step: "5",
                                                        value: "{contrast_display}",
                                                        aria_label: "Contrast target",
                                                        oninput: move |event: FormEvent| {
                                                            if let Ok(parsed) = event.value().parse::<f64>()
                                                                && parsed.is_finite()
                                                            {
                                                                drafts.update_contrast(parsed);
                                                            }
                                                        },
                                                    }
                                                    Button {
                                                        r#type: ButtonType::Button,
                                                        size: ButtonSize::Sm,
                                                        variant: ButtonVariant::Outline,
                                                        aria_label: "Increase contrast by 5",
                                                        onclick: move |_| drafts.update_contrast(*drafts.contrast.peek() + 5.0),
                                                        "+5"
                                                    }
                                                }
                                            }
                                        }

                                        // Density & motion
                                        Grid { min_item_width: "12rem", gap: Space::Sm,
                                            Stack { gap: Space::Xs,
                                                span { style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)", "Density" }
                                                Inline { gap: Space::Xs, wrap: true, role: "group", aria_label: "Density",
                                                    for d in Density::ALL {
                                                        Button {
                                                            key: "{d.as_str()}",
                                                            r#type: ButtonType::Button,
                                                            size: ButtonSize::Sm,
                                                            variant: if current_density == *d { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                                            aria_pressed: if current_density == *d { "true" } else { "false" },
                                                            onclick: move |_| drafts.density.set(*d),
                                                            "{d.as_str()}"
                                                        }
                                                    }
                                                }
                                            }
                                            Stack { gap: Space::Xs,
                                                span { style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)", "Motion policy" }
                                                Inline { gap: Space::Xs, wrap: true, role: "group", aria_label: "Motion policy",
                                                    for m in MotionPolicy::ALL {
                                                        Button {
                                                            key: "{m.as_str()}",
                                                            r#type: ButtonType::Button,
                                                            size: ButtonSize::Sm,
                                                            variant: if current_motion == *m { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                                            aria_pressed: if current_motion == *m { "true" } else { "false" },
                                                            onclick: move |_| drafts.motion.set(*m),
                                                            "{m.as_str()}"
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        // Surface radius & treatment
                                        Grid { min_item_width: "12rem", gap: Space::Sm,
                                            Stack { gap: Space::Xs,
                                                span { style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)", "Surface radius" }
                                                Inline { gap: Space::Xs, wrap: true, role: "group", aria_label: "Surface radius",
                                                    for (choice, label) in RADIUS_CHOICES {
                                                        Button {
                                                            key: "{label}",
                                                            r#type: ButtonType::Button,
                                                            size: ButtonSize::Sm,
                                                            variant: if current_radius == Some(*choice) { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                                            aria_pressed: if current_radius == Some(*choice) { "true" } else { "false" },
                                                            onclick: move |_| drafts.radius.set(Some(*choice)),
                                                            "{label}"
                                                        }
                                                    }
                                                }
                                            }
                                            Stack { gap: Space::Xs,
                                                span { style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)", "Surface treatment" }
                                                Inline { gap: Space::Xs, wrap: true, role: "group", aria_label: "Surface treatment",
                                                    for (choice, label) in TREATMENT_CHOICES {
                                                        Button {
                                                            key: "{label}",
                                                            r#type: ButtonType::Button,
                                                            size: ButtonSize::Sm,
                                                            variant: if current_treatment == Some(*choice) { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                                            aria_pressed: if current_treatment == Some(*choice) { "true" } else { "false" },
                                                            onclick: move |_| drafts.treatment.set(Some(*choice)),
                                                            "{label}"
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        Separator { decorative: true }

                                        // Quick accent swatches
                                        ColorSwatchPicker {
                                            label: if current_mode == ThemeMode::Light {
                                                "Light accent preset"
                                            } else {
                                                "Dark accent preset"
                                            },
                                            options: swatch_options,
                                            value: Controlled::Value(Some(match current_mode {
                                                ThemeMode::Light => current_spec.light.accents.pink,
                                                ThemeMode::Dark => current_spec.dark.accents.pink,
                                            })),
                                            on_value_change: move |next: Option<Rgb>| {
                                                if let Some(color) = next {
                                                    drafts.update_hex(*drafts.mode.peek(), ColorSlot::Accent, color.to_hex());
                                                }
                                            },
                                        }

                                        // Light variant overrides
                                        Stack { gap: Space::Xs,
                                            span { style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)", "Light overrides" }
                                            Grid { min_item_width: "10rem", gap: Space::Sm,
                                                ColorField {
                                                    id: "studio-light-accent",
                                                    label: "Accent",
                                                    value: drafts.light_accent,
                                                    on_value_change: move |next: String| {
                                                        drafts.update_hex(ThemeMode::Light, ColorSlot::Accent, next);
                                                    },
                                                }
                                                ColorField {
                                                    id: "studio-light-canvas",
                                                    label: "Canvas",
                                                    value: drafts.light_canvas,
                                                    on_value_change: move |next: String| {
                                                        drafts.update_hex(ThemeMode::Light, ColorSlot::Canvas, next);
                                                    },
                                                }
                                                ColorField {
                                                    id: "studio-light-paper",
                                                    label: "Paper",
                                                    value: drafts.light_paper,
                                                    on_value_change: move |next: String| {
                                                        drafts.update_hex(ThemeMode::Light, ColorSlot::Paper, next);
                                                    },
                                                }
                                            }
                                        }

                                        // Dark variant overrides
                                        Stack { gap: Space::Xs,
                                            span { style: "font-size:var(--fs-sm);font-weight:var(--fw-medium)", "Dark overrides" }
                                            Grid { min_item_width: "10rem", gap: Space::Sm,
                                                ColorField {
                                                    id: "studio-dark-accent",
                                                    label: "Accent",
                                                    value: drafts.dark_accent,
                                                    on_value_change: move |next: String| {
                                                        drafts.update_hex(ThemeMode::Dark, ColorSlot::Accent, next);
                                                    },
                                                }
                                                ColorField {
                                                    id: "studio-dark-canvas",
                                                    label: "Canvas",
                                                    value: drafts.dark_canvas,
                                                    on_value_change: move |next: String| {
                                                        drafts.update_hex(ThemeMode::Dark, ColorSlot::Canvas, next);
                                                    },
                                                }
                                                ColorField {
                                                    id: "studio-dark-paper",
                                                    label: "Paper",
                                                    value: drafts.dark_paper,
                                                    on_value_change: move |next: String| {
                                                        drafts.update_hex(ThemeMode::Dark, ColorSlot::Paper, next);
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Live ThemeScope preview column
                            ThemeScope {
                                theme: scope_theme,
                                mode: scope_mode,
                                contrast: scope_contrast,
                                preset: scope_preset,
                                style: "border-radius:var(--r-lg, 16px);background:var(--v-canvas);color:var(--v-text);border:1px solid var(--v-border);padding:var(--s-4)",
                                Stack { gap: Space::Md,
                                    Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Sm, wrap: true,
                                        span { style: "font-weight:var(--fw-semibold)", "Live ThemeScope preview" }
                                        Inline { gap: Space::Xs, wrap: true,
                                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "{current_spec.id}" }
                                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "{current_mode.as_str()}" }
                                            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "{current_density.as_str()}" }
                                            Badge { variant: BadgeVariant::YellowSoft, size: BadgeSize::Sm, "{current_motion.as_str()}" }
                                            Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm,
                                                "{radius_label(current_radius)} / {treatment_label(current_treatment)}"
                                            }
                                        }
                                    }

                                    Card { variant: CardVariant::Default, size: CardSize::Sm,
                                        CardHeader {
                                            CardTitle { "{current_spec.name}" }
                                            CardDescription { "Buttons, inputs, badges, charts, and portaled dialogs inherit this scope." }
                                        }
                                        CardContent {
                                            Stack { gap: Space::Md,
                                                Inline { gap: Space::Sm, wrap: true,
                                                    Button { r#type: ButtonType::Button, variant: ButtonVariant::Accent, size: ButtonSize::Sm, "Primary" }
                                                    Button { r#type: ButtonType::Button, variant: ButtonVariant::Secondary, size: ButtonSize::Sm, "Secondary" }
                                                    Button { r#type: ButtonType::Button, variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Outline" }
                                                    Button { r#type: ButtonType::Button, variant: ButtonVariant::Danger, size: ButtonSize::Sm, "Danger" }
                                                }
                                                Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                                    Input {
                                                        size: InputSize::Sm,
                                                        default_value: Some("Preview input".to_string()),
                                                        aria_label: "Preview input",
                                                    }
                                                    Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Passing" }
                                                    Badge { variant: BadgeVariant::YellowSoft, size: BadgeSize::Sm, "Warning" }
                                                    Badge { variant: BadgeVariant::Danger, size: BadgeSize::Sm, "Alert" }
                                                }
                                                Dialog {
                                                    DialogTrigger {
                                                        r#as: move |slot: Slot| rsx! {
                                                            Button {
                                                                r#type: ButtonType::Button,
                                                                variant: ButtonVariant::Outline,
                                                                size: ButtonSize::Sm,
                                                                attributes: slot.attributes,
                                                                {slot.children}
                                                            }
                                                        },
                                                        "Open scoped dialog"
                                                    }
                                                    DialogPortal {
                                                        DialogContent {
                                                            show_close_button: true,
                                                            DialogHeader {
                                                                DialogTitle { "Scoped dialog preview" }
                                                                DialogDescription {
                                                                    "This portaled top-layer dialog inherits tokens, density, motion, and surface geometry from the ThemeScope above."
                                                                }
                                                            }
                                                            DialogBody {
                                                                Stack { gap: Space::Sm,
                                                                    p { style: "margin:0", "Active theme: {current_spec.name} ({current_spec.id})" }
                                                                    Inline { gap: Space::Xs, wrap: true,
                                                                        Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Contrast {contrast_display}" }
                                                                        Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "{current_mode.as_str()}" }
                                                                    }
                                                                }
                                                            }
                                                            DialogFooter {
                                                                DialogClose {
                                                                    r#as: move |slot: Slot| rsx! {
                                                                        Button {
                                                                            r#type: ButtonType::Button,
                                                                            variant: ButtonVariant::Accent,
                                                                            size: ButtonSize::Sm,
                                                                            attributes: slot.attributes,
                                                                            {slot.children}
                                                                        }
                                                                    },
                                                                    "Done"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    BarChart {
                                        data: chart_data,
                                        series: chart_series,
                                        variant: BarChartVariant::Grouped,
                                        appearance: Some(ChartAppearance::Analysis),
                                        caption: "Scoped palette chart",
                                        description: "Series 1–3 update live from the resolved chart tokens.",
                                        show_table: false,
                                    }
                                }
                            }
                        }

                        Separator { decorative: true }

                        // Diagnostics / CSS / Portable JSON tabs
                        Tabs {
                            variant: TabsVariant::Underline,
                            value: active_tab,
                            on_value_change: move |next: String| active_tab.set(next),
                            TabsList {
                                TabsTrigger { value: "diagnostics", "Diagnostics" }
                                TabsTrigger { value: "css", "Generated CSS" }
                                TabsTrigger { value: "json", "Portable JSON" }
                            }

                            TabsContent { value: "diagnostics",
                                Stack { gap: Space::Md,
                                    match &*resolved_result.read() {
                                        Ok(resolved) => rsx! {
                                            if !resolved.diagnostics().is_empty() {
                                                Stack { gap: Space::Xs,
                                                    for item in format_diagnostics(resolved.diagnostics()) {
                                                        Alert { key: "{item.key}", variant: item.variant,
                                                            AlertBody {
                                                                AlertTitle { "{item.title}" }
                                                                AlertDescription { "{item.description}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            TableContainer {
                                                Table {
                                                    TableHeader {
                                                        TableRow {
                                                            TableHead { "Role" }
                                                            TableHead { "Background" }
                                                            TableHead { "Pair" }
                                                            TableHead { "Opacity" }
                                                            TableHead { "Required" }
                                                            TableHead { "Status" }
                                                        }
                                                    }
                                                    TableBody {
                                                        for (idx, check) in resolved.checks().iter().enumerate() {
                                                            TableRow { key: "check-{idx}-{check.role}-{check.background}",
                                                                TableCell { code { "{check.role}" } }
                                                                TableCell { code { "{check.background}" } }
                                                                TableCell {
                                                                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                                                        ColorSwatch { color: check.foreground, aria_hidden: "true" }
                                                                        span { "on" }
                                                                        ColorSwatch { color: check.background_color, aria_hidden: "true" }
                                                                    }
                                                                }
                                                                TableCell {
                                                                    "{(check.opacity * 100.0).round() as i32}%"
                                                                }
                                                                TableCell {
                                                                    if check.required > 0.0 {
                                                                        "{check.required:.1}:1"
                                                                    } else {
                                                                        "Decorative"
                                                                    }
                                                                }
                                                                TableCell {
                                                                    if check.required <= 0.0 {
                                                                        Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm,
                                                                            "{check.achieved:.2}:1 decorative"
                                                                        }
                                                                    } else {
                                                                        ColorContrast {
                                                                            foreground: check.foreground.composite_over(check.background_color, check.opacity),
                                                                            background: check.background_color,
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                        Err(err) => rsx! {
                                            Alert { variant: AlertVariant::Danger,
                                                AlertBody {
                                                    AlertTitle { "Resolution failed" }
                                                    AlertDescription { "{err}" }
                                                }
                                            }
                                        },
                                    }
                                }
                            }

                            TabsContent { value: "css",
                                match css_result() {
                                    Ok(css) => rsx! {
                                        CodePanel { label: "theme.css".to_string(), code: css }
                                    },
                                    Err(err) => rsx! {
                                        Alert { variant: AlertVariant::Danger,
                                            AlertBody {
                                                AlertTitle { "CSS export failed" }
                                                AlertDescription { "{err}" }
                                            }
                                        }
                                    },
                                }
                            }

                            TabsContent { value: "json",
                                Stack { gap: Space::Md,
                                    CodePanel { label: "theme.json".to_string(), code: json_export() }
                                    Card { variant: CardVariant::Cream, size: CardSize::Sm,
                                        CardHeader {
                                            CardTitle { "Import portable JSON" }
                                            CardDescription { "Invalid markup, unsupported versions, bad colours, or failing contrast are rejected without changing the active theme or clearing your draft." }
                                        }
                                        CardContent {
                                            Stack { gap: Space::Sm,
                                                if let Some(err) = json_error() {
                                                    Alert { variant: AlertVariant::Danger,
                                                        AlertBody {
                                                            AlertTitle { "JSON import rejected" }
                                                            AlertDescription { "{err}" }
                                                        }
                                                    }
                                                }
                                                if let Some(notice) = json_notice() {
                                                    Alert { variant: AlertVariant::Ok,
                                                        AlertBody {
                                                            AlertTitle { "Theme applied" }
                                                            AlertDescription { "{notice}" }
                                                        }
                                                    }
                                                }
                                                textarea {
                                                    id: "studio-json-input",
                                                    class: "v-input",
                                                    rows: "12",
                                                    spellcheck: "false",
                                                    aria_label: "Portable theme JSON editor",
                                                    style: "width:100%;min-height:14rem;font-family:var(--font-mono, monospace);padding:var(--s-3);resize:vertical",
                                                    value: "{json_draft}",
                                                    oninput: move |event: FormEvent| {
                                                        json_draft.set(event.value());
                                                    },
                                                }
                                                Inline { gap: Space::Sm, wrap: true,
                                                    Button {
                                                        r#type: ButtonType::Button,
                                                        variant: ButtonVariant::Accent,
                                                        size: ButtonSize::Sm,
                                                        onclick: move |_| {
                                                            let raw = json_draft.peek().clone();
                                                            match PortableThemePreset::from_json(&raw)
                                                                .and_then(|preset| preset.to_theme_spec().map(|spec| (preset, spec)))
                                                            {
                                                                Ok((preset, spec)) => {
                                                                    drafts.base_theme_id.set(spec.id.clone());
                                                                    drafts.sync_from_spec(&spec);
                                                                    drafts.active_spec.set(spec.clone());
                                                                    drafts.contrast.set(preset.contrast);
                                                                    if let Some(next_mode) = preset.mode {
                                                                        drafts.mode.set(next_mode);
                                                                    }
                                                                    drafts.density.set(preset.density);
                                                                    drafts.motion.set(preset.motion);
                                                                    drafts.radius.set(preset.radius);
                                                                    drafts.treatment.set(preset.treatment);
                                                                    drafts.edit_error.set(None);
                                                                    json_error.set(None);
                                                                    json_notice.set(Some(format!(
                                                                        "Loaded portable theme \"{}\" ({}) v{}.",
                                                                        spec.name, spec.id, preset.version
                                                                    )));
                                                                }
                                                                Err(err) => {
                                                                    json_notice.set(None);
                                                                    json_error.set(Some(err.to_string()));
                                                                }
                                                            }
                                                        },
                                                        "Apply JSON"
                                                    }
                                                    Button {
                                                        r#type: ButtonType::Button,
                                                        variant: ButtonVariant::Outline,
                                                        size: ButtonSize::Sm,
                                                        onclick: move |_| {
                                                            json_draft.set(json_export.peek().clone());
                                                            json_error.set(None);
                                                            json_notice.set(None);
                                                        },
                                                        "Load current JSON into editor"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SiteFooter { compact: true }
        }
    }
}
