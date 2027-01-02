//! Characterization test pinning the public crate root, prelude, module, and tier re-export paths.

#[test]
fn root_and_foundation_exports_remain_accessible() {
    use ariadyne_ui::form_state::{FormFieldSpec, FormState, focus_first_invalid, use_form_state};
    use ariadyne_ui::hooks::{use_clipboard, use_media_query, use_press_hold};
    use ariadyne_ui::motion::{FlowOptions, MorphCategory, MotionMode, MotionSettings};
    use ariadyne_ui::position::{Align, Padding, Side, Sticky};
    use ariadyne_ui::prelude::*;
    use ariadyne_ui::surface::{SurfaceRole, SurfaceStyle, resolve_surface};
    use ariadyne_ui::theme::{
        PORTABLE_THEME_VERSION, PortableThemeError, PortableThemePreset, ThemeId, ThemeMode,
        ThemeSpec, export_theme_css,
    };
    use ariadyne_ui::{AriadyneRoot, AriadyneStyles, AsChild, Controlled, Slot};

    let _ = (
        std::any::type_name::<AsChild>(),
        std::any::type_name::<Slot>(),
        std::any::type_name::<Controlled<bool>>(),
        std::any::type_name::<FlowOptions>(),
        std::any::type_name::<MorphCategory>(),
        std::any::type_name::<MotionMode>(),
        std::any::type_name::<MotionSettings>(),
        std::any::type_name::<Align>(),
        std::any::type_name::<Padding>(),
        std::any::type_name::<Side>(),
        std::any::type_name::<Sticky>(),
        std::any::type_name::<SurfaceRole>(),
        std::any::type_name::<SurfaceStyle>(),
        std::any::type_name::<ThemeId>(),
        std::any::type_name::<ThemeMode>(),
        std::any::type_name::<ThemeSpec>(),
        AriadyneRoot as fn(_) -> dioxus::prelude::Element,
        AriadyneStyles as fn() -> dioxus::prelude::Element,
        resolve_surface
            as fn(Option<SurfaceStyle>, Option<SurfaceStyle>, SurfaceRole) -> Option<SurfaceStyle>,
        std::any::type_name::<Density>(),
        (|q: &str| use_media_query(q)) as fn(&str) -> dioxus::prelude::ReadSignal<bool>,
        use_clipboard as fn(Option<u32>) -> ariadyne_ui::hooks::ClipboardHandle,
        use_press_hold
            as fn(u32, dioxus::prelude::Callback<()>) -> ariadyne_ui::hooks::PressHoldHandle,
        PORTABLE_THEME_VERSION,
        std::any::type_name::<PortableThemeError>(),
        std::any::type_name::<PortableThemePreset>(),
        export_theme_css as fn(&ThemeSpec, f64) -> Result<String, ThemeError>,
        std::any::type_name::<FormFieldSpec>(),
        std::any::type_name::<FormState>(),
        focus_first_invalid as fn(&FormState) -> bool,
        use_form_state as fn(fn() -> Vec<FormFieldSpec>) -> ariadyne_ui::form_state::FormHandle,
    );
}

#[cfg(feature = "primitives")]
#[test]
fn primitives_and_blocks_exports_remain_accessible() {
    use ariadyne_ui::blocks::{DashboardShell, LoginBlock, VirtualTableShell};
    use ariadyne_ui::prelude::{CalendarSelection, Direction, NumericText, SliderRange};
    use ariadyne_ui::ui::{
        Accordion, BottomNav, BottomNavItem, Button, Calendar, Checkbox, CheckboxState, Container,
        ContainerSize, Field, Grid, GridStackBelow, HoldButton, Icon, Inline, Input, LayoutAlign,
        LayoutJustify, ShapeMorph, Space, Stack, Tabs, Toolbar, ToolbarButton, ToolbarGroup,
        ToolbarOrientation, ToolbarSeparator, ToolbarToggle, icons,
    };

    let _ = (
        std::any::type_name::<CalendarSelection>(),
        std::any::type_name::<CheckboxState>(),
        std::any::type_name::<Direction>(),
        std::any::type_name::<SliderRange>(),
        icons::CHECK.name(),
        Button as fn(_) -> dioxus::prelude::Element,
        Checkbox as fn(_) -> dioxus::prelude::Element,
        Input as fn(_) -> dioxus::prelude::Element,
        Accordion as fn(_) -> dioxus::prelude::Element,
        Calendar as fn(_) -> dioxus::prelude::Element,
        Field as fn(_) -> dioxus::prelude::Element,
        Icon as fn(_) -> dioxus::prelude::Element,
        ShapeMorph as fn(_) -> dioxus::prelude::Element,
        Tabs as fn(_) -> dioxus::prelude::Element,
        NumericText as fn(_) -> dioxus::prelude::Element,
        DashboardShell as fn(_) -> dioxus::prelude::Element,
        LoginBlock as fn(_) -> dioxus::prelude::Element,
        VirtualTableShell as fn(_) -> dioxus::prelude::Element,
        Stack as fn(_) -> dioxus::prelude::Element,
        Inline as fn(_) -> dioxus::prelude::Element,
        Grid as fn(_) -> dioxus::prelude::Element,
        Container as fn(_) -> dioxus::prelude::Element,
        std::any::type_name::<Space>(),
        std::any::type_name::<LayoutAlign>(),
        std::any::type_name::<LayoutJustify>(),
        std::any::type_name::<ContainerSize>(),
        std::any::type_name::<GridStackBelow>(),
        std::any::type_name::<ToolbarOrientation>(),
        Toolbar as fn(_) -> dioxus::prelude::Element,
        ToolbarGroup as fn(_) -> dioxus::prelude::Element,
        ToolbarButton as fn(_) -> dioxus::prelude::Element,
        ToolbarToggle as fn(_) -> dioxus::prelude::Element,
        ToolbarSeparator as fn(_) -> dioxus::prelude::Element,
        BottomNav as fn(_) -> dioxus::prelude::Element,
        BottomNavItem as fn(_) -> dioxus::prelude::Element,
        HoldButton as fn(_) -> dioxus::prelude::Element,
    );
}

#[cfg(feature = "organisms")]
#[test]
#[allow(deprecated, reason = "pinning deprecated public alias")]
fn organisms_exports_and_submodules_remain_accessible() {
    use ariadyne_ui::ui::{
        ActivityFeed, DataTable, MilestonePath, OrganismAssembly, OrganismComposition, Tree,
        action_dock, compact_dashboard, conversation_panel, focus_session, invite_card,
        profile_card, work_side_panel,
    };

    let _ = (
        ActivityFeed as fn(_) -> dioxus::prelude::Element,
        DataTable::<String> as fn(_) -> dioxus::prelude::Element,
        MilestonePath as fn(_) -> dioxus::prelude::Element,
        OrganismAssembly as fn(_) -> dioxus::prelude::Element,
        OrganismComposition as fn(_) -> dioxus::prelude::Element,
        Tree as fn(_) -> dioxus::prelude::Element,
        action_dock::ActionDock as fn(_) -> dioxus::prelude::Element,
        compact_dashboard::CompactDashboard as fn(_) -> dioxus::prelude::Element,
        conversation_panel::ConversationPanel as fn(_) -> dioxus::prelude::Element,
        focus_session::FocusSession as fn(_) -> dioxus::prelude::Element,
        invite_card::InviteCard as fn(_) -> dioxus::prelude::Element,
        profile_card::ProfileCard as fn(_) -> dioxus::prelude::Element,
        work_side_panel::WorkSidePanel as fn(_) -> dioxus::prelude::Element,
    );
}

#[cfg(feature = "overlays")]
#[test]
fn overlays_exports_remain_accessible() {
    use ariadyne_ui::prelude::ToastLifetime;
    use ariadyne_ui::ui::{
        AlertDialog, CheckboxState, Combobox, Command, ContextMenu, Dialog, DropdownMenu,
        HoverCard, Menubar, NavigationMenu, Popover, Select, Sheet, Tooltip,
    };

    let _ = (
        std::any::type_name::<CheckboxState>(),
        std::any::type_name::<ToastLifetime>(),
        AlertDialog as fn(_) -> dioxus::prelude::Element,
        Combobox as fn(_) -> dioxus::prelude::Element,
        Command as fn(_) -> dioxus::prelude::Element,
        ContextMenu as fn(_) -> dioxus::prelude::Element,
        Dialog as fn(_) -> dioxus::prelude::Element,
        DropdownMenu as fn(_) -> dioxus::prelude::Element,
        HoverCard as fn(_) -> dioxus::prelude::Element,
        Menubar as fn(_) -> dioxus::prelude::Element,
        NavigationMenu as fn(_) -> dioxus::prelude::Element,
        Popover as fn(_) -> dioxus::prelude::Element,
        Select as fn(_) -> dioxus::prelude::Element,
        Sheet as fn(_) -> dioxus::prelude::Element,
        Tooltip as fn(_) -> dioxus::prelude::Element,
    );
}

#[cfg(feature = "charts")]
#[test]
fn charts_exports_remain_accessible() {
    use ariadyne_ui::ui::{AreaChart, BarChart, LineChart, PieChart, RadarChart, RadialChart};

    let _ = (
        AreaChart as fn(_) -> dioxus::prelude::Element,
        BarChart as fn(_) -> dioxus::prelude::Element,
        LineChart as fn(_) -> dioxus::prelude::Element,
        PieChart as fn(_) -> dioxus::prelude::Element,
        RadarChart as fn(_) -> dioxus::prelude::Element,
        RadialChart as fn(_) -> dioxus::prelude::Element,
    );
}

#[cfg(feature = "effects")]
#[test]
fn effects_exports_and_submodules_remain_accessible() {
    use ariadyne_ui::ui::{
        AmbientBackground, ClickSpark, Marquee, ParticleText, TextReveal, reference_gallery,
    };

    let _ = (
        AmbientBackground as fn(_) -> dioxus::prelude::Element,
        ClickSpark as fn(_) -> dioxus::prelude::Element,
        Marquee as fn(_) -> dioxus::prelude::Element,
        ParticleText as fn(_) -> dioxus::prelude::Element,
        TextReveal as fn(_) -> dioxus::prelude::Element,
        std::any::type_name::<reference_gallery::TransitionKind>(),
    );
}

#[cfg(feature = "webgl")]
#[test]
fn webgl_exports_and_submodules_remain_accessible() {
    use ariadyne_ui::ui::{PortalField, ShapeScene, living_shader, sculpture_core, svg_extrude};

    let _ = (
        PortalField as fn(_) -> dioxus::prelude::Element,
        ShapeScene as fn(_) -> dioxus::prelude::Element,
        std::any::type_name::<living_shader::ShaderMotion>(),
        sculpture_core::SCULPTURE_MAX_VERTICES,
        std::any::type_name::<svg_extrude::ExtrudedMesh>(),
    );
}

#[cfg(feature = "grid")]
#[test]
fn grid_exports_remain_accessible() {
    use ariadyne_ui::ui::{
        EditableDataGrid, GridAxisWindow, GridCellCoord, GridCellId, GridColumn, GridColumnLayout,
        GridColumnWindow, GridCommitDecision, GridCommitFeedback, GridContextualAction,
        GridContextualActionEvent, GridEditCommitRequest, GridPin, GridRow, GridSelectionRange,
        GridSelectionRect, GridSort, GridSortDirection, GridViewportMetrics, apply_fill_down,
        compute_column_layout, compute_column_window, compute_row_window, format_selection_tsv,
        resolve_selection_rect, row_index_by_id, selected_cells_in_rect, sort_grid_rows,
    };

    let _ = (
        EditableDataGrid as fn(_) -> dioxus::prelude::Element,
        std::any::type_name::<GridAxisWindow>(),
        std::any::type_name::<GridCellCoord>(),
        std::any::type_name::<GridCellId>(),
        std::any::type_name::<GridColumn>(),
        std::any::type_name::<GridColumnLayout>(),
        std::any::type_name::<GridColumnWindow>(),
        std::any::type_name::<GridCommitDecision>(),
        std::any::type_name::<GridCommitFeedback>(),
        std::any::type_name::<GridContextualAction>(),
        std::any::type_name::<GridContextualActionEvent>(),
        std::any::type_name::<GridEditCommitRequest>(),
        std::any::type_name::<GridPin>(),
        std::any::type_name::<GridRow>(),
        std::any::type_name::<GridSelectionRange>(),
        std::any::type_name::<GridSelectionRect>(),
        std::any::type_name::<GridSort>(),
        std::any::type_name::<GridSortDirection>(),
        std::any::type_name::<GridViewportMetrics>(),
        apply_fill_down as fn(&mut [GridRow], GridSelectionRect, &GridColumnLayout) -> usize,
        compute_column_layout as fn(&[GridColumn]) -> GridColumnLayout,
        compute_column_window as fn(&GridColumnLayout, f64, f64, usize) -> GridColumnWindow,
        compute_row_window as fn(usize, u32, f64, f64, usize) -> GridAxisWindow,
        format_selection_tsv as fn(GridSelectionRect, &[GridRow], &GridColumnLayout) -> String,
        resolve_selection_rect
            as fn(&GridSelectionRange, &[GridRow], &GridColumnLayout) -> Option<GridSelectionRect>,
        row_index_by_id as fn(&[GridRow], &str) -> Option<usize>,
        selected_cells_in_rect
            as fn(GridSelectionRect, &[GridRow], &GridColumnLayout) -> Vec<GridCellId>,
        sort_grid_rows as fn(&[GridRow], &[GridColumn], Option<&GridSort>) -> Vec<GridRow>,
    );
}

#[cfg(feature = "workflow-editor")]
#[test]
fn workflow_editor_exports_remain_accessible() {
    use ariadyne_ui::ui::{
        ConnectionError, INVALID_SNAPSHOT_SAMPLE, MAX_HISTORY_DEPTH, NodeKind, PortDir, PortOption,
        PortSpec, PortType, SnapshotError, WORKFLOW_SNAPSHOT_VERSION, WorkflowEdge, WorkflowEditor,
        WorkflowGraph, WorkflowHistory, WorkflowNode, clamp_position, decode_snapshot,
        edge_bezier_path, encode_snapshot, parse_port_ref, port_anchor_at,
    };

    let _ = (
        WorkflowEditor as fn(_) -> dioxus::prelude::Element,
        std::any::type_name::<WorkflowGraph>(),
        std::any::type_name::<WorkflowNode>(),
        std::any::type_name::<WorkflowEdge>(),
        std::any::type_name::<NodeKind>(),
        std::any::type_name::<PortDir>(),
        std::any::type_name::<PortType>(),
        std::any::type_name::<PortSpec>(),
        std::any::type_name::<PortOption>(),
        std::any::type_name::<ConnectionError>(),
        std::any::type_name::<WorkflowHistory>(),
        std::any::type_name::<SnapshotError>(),
        WORKFLOW_SNAPSHOT_VERSION,
        MAX_HISTORY_DEPTH,
        INVALID_SNAPSHOT_SAMPLE,
        encode_snapshot as fn(&WorkflowGraph) -> String,
        decode_snapshot as fn(&str) -> Result<WorkflowGraph, SnapshotError>,
        clamp_position as fn(i32, i32) -> (i32, i32),
        port_anchor_at as fn(&WorkflowNode, (i32, i32), &str) -> Option<(i32, i32)>,
        edge_bezier_path as fn((i32, i32), (i32, i32)) -> String,
        parse_port_ref as fn(&str) -> Option<(&str, &str)>,
    );
}
