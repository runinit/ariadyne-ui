//! Static AST guard ensuring every `#[component]` function calls Dioxus hooks
//! unconditionally and before any component-level early `return`.
//!
//! Nested closures, async blocks, inner `fn` items, and `rsx!` bodies are excluded
//! because `return` statements inside them do not exit the component render body.

use std::fs;
use std::path::{Path, PathBuf};

use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprIf, ExprLoop, ExprMatch, ExprReturn, ExprWhile, Item, ItemFn, Stmt};

/// Dioxus and crate hook function names whose call order must stay constant across renders.
fn is_dioxus_hook(name: &str) -> bool {
    matches!(
        name,
        "use_signal"
            | "use_memo"
            | "use_effect"
            | "use_callback"
            | "use_context"
            | "try_use_context"
            | "use_try_context"
            | "use_context_provider"
            | "use_hook"
            | "use_behaviour"
            | "use_behavior"
            | "use_loop"
            | "use_lane"
            | "use_live_lane"
            | "use_motion_visibility"
            | "use_disclosure_height"
            | "use_depth"
            | "use_living_shader"
            | "use_guidance_motion"
            | "use_controlled"
            | "use_controlled_state"
            | "use_controlled_resettable"
            | "use_form_reset"
            | "use_form_state"
            | "use_picker_selection"
            | "use_direction"
            | "use_instance_id"
            | "use_instance_uid"
            | "use_unique_id"
            | "use_mounted"
            | "use_on_destroy"
            | "use_drop"
            | "use_ref"
            | "use_coroutine"
            | "use_resource"
            | "use_future"
            | "use_morph"
            | "use_press"
            | "use_flow_appearance"
            | "use_flow_group"
            | "use_flow_presence"
            | "use_theme_transition"
            | "use_number_motion"
            | "use_surface"
            | "use_menu_direction"
            | "use_menu_open"
            | "use_menu_open_focus"
            | "use_menu_prefixed_id"
            | "use_menu_uid"
            | "use_modal_lifecycle"
            | "use_window_pointerdown_capture"
            | "use_persisted_preset"
            | "use_media_query"
            | "use_clipboard"
            | "use_press_hold"
            | "use_trace_replay"
    )
}

#[derive(Debug, PartialEq, Eq)]
struct Violation {
    component: String,
    hook: String,
    reason: &'static str,
}

struct ComponentBodyVisitor {
    component: String,
    conditional_depth: usize,
    saw_early_return: bool,
    violations: Vec<Violation>,
}

impl ComponentBodyVisitor {
    fn new(component: String) -> Self {
        Self {
            component,
            conditional_depth: 0,
            saw_early_return: false,
            violations: Vec::new(),
        }
    }

    fn check_hook_call(&mut self, call: &ExprCall) {
        let Expr::Path(path) = call.func.as_ref() else {
            return;
        };
        let Some(seg) = path.path.segments.last() else {
            return;
        };
        let name = seg.ident.to_string();
        if !is_dioxus_hook(&name) {
            return;
        }
        if self.conditional_depth > 0 {
            self.violations.push(Violation {
                component: self.component.clone(),
                hook: name,
                reason: "hook called inside conditional branch or loop",
            });
        } else if self.saw_early_return {
            self.violations.push(Violation {
                component: self.component.clone(),
                hook: name,
                reason: "hook called after component-level early return",
            });
        }
    }
}

impl<'ast> Visit<'ast> for ComponentBodyVisitor {
    fn visit_expr(&mut self, expr: &'ast Expr) {
        match expr {
            // Do not descend into closures, async blocks, or macros (`rsx!`, `use_reactive!`):
            // `return` inside a closure or inner function does not return from the component.
            Expr::Closure(_) | Expr::Async(_) | Expr::Macro(_) => {}
            _ => visit::visit_expr(self, expr),
        }
    }

    fn visit_stmt(&mut self, stmt: &'ast Stmt) {
        match stmt {
            Stmt::Item(_) | Stmt::Macro(_) => {}
            _ => visit::visit_stmt(self, stmt),
        }
    }

    fn visit_item(&mut self, _item: &'ast Item) {
        // Inner `fn` / `impl` / `mod` items have their own control flow.
    }

    fn visit_expr_return(&mut self, node: &'ast ExprReturn) {
        visit::visit_expr_return(self, node);
        self.saw_early_return = true;
    }

    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        self.visit_expr(&node.cond);
        self.conditional_depth += 1;
        self.visit_block(&node.then_branch);
        if let Some((_, else_branch)) = &node.else_branch {
            self.visit_expr(else_branch);
        }
        self.conditional_depth -= 1;
    }

    fn visit_expr_match(&mut self, node: &'ast ExprMatch) {
        self.visit_expr(&node.expr);
        self.conditional_depth += 1;
        for arm in &node.arms {
            if let Some((_, guard)) = &arm.guard {
                self.visit_expr(guard);
            }
            self.visit_expr(&arm.body);
        }
        self.conditional_depth -= 1;
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.visit_expr(&node.expr);
        self.conditional_depth += 1;
        self.visit_block(&node.body);
        self.conditional_depth -= 1;
    }

    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        self.visit_expr(&node.cond);
        self.conditional_depth += 1;
        self.visit_block(&node.body);
        self.conditional_depth -= 1;
    }

    fn visit_expr_loop(&mut self, node: &'ast ExprLoop) {
        self.conditional_depth += 1;
        self.visit_block(&node.body);
        self.conditional_depth -= 1;
    }

    fn visit_expr_call(&mut self, node: &'ast ExprCall) {
        self.check_hook_call(node);
        visit::visit_expr_call(self, node);
    }
}

fn is_component_fn(func: &ItemFn) -> bool {
    func.attrs.iter().any(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|seg| seg.ident == "component")
    })
}

fn check_source(source: &str) -> Result<Vec<Violation>, String> {
    let file = syn::parse_file(source).map_err(|err| err.to_string())?;
    let mut violations = Vec::new();
    for item in &file.items {
        if let Item::Fn(func) = item
            && is_component_fn(func)
        {
            let mut visitor = ComponentBodyVisitor::new(func.sig.ident.to_string());
            visitor.visit_block(&func.block);
            violations.extend(visitor.violations);
        }
    }
    Ok(violations)
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        panic!("failed to read directory {}", dir.display());
    };
    for entry in entries {
        let Ok(entry) = entry else {
            panic!("failed to read directory entry in {}", dir.display());
        };
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn all_ui_components_call_hooks_unconditionally() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates_dir = manifest_dir.parent().unwrap_or(manifest_dir);
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(crates_dir) else {
        panic!("failed to read crates directory {}", crates_dir.display());
    };
    for entry in entries {
        let Ok(entry) = entry else {
            panic!("failed to read directory entry in {}", crates_dir.display());
        };
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.starts_with("ariadyne-") {
            continue;
        }
        for rel in ["src/ui", "src/blocks"] {
            let dir = path.join(rel);
            if dir.exists() {
                collect_rs_files(&dir, &mut files);
            }
        }
    }
    files.sort();
    assert!(
        files.len() >= 200,
        "expected >= 200 component source files across crates/ariadyne-*/src/{{ui,blocks}}, found {}",
        files.len()
    );

    let mut failures = Vec::new();
    for path in files {
        let Ok(source) = fs::read_to_string(&path) else {
            panic!("failed to read {}", path.display());
        };
        let violations = match check_source(&source) {
            Ok(v) => v,
            Err(err) => panic!("failed to parse {}: {err}", path.display()),
        };
        for v in violations {
            failures.push(format!(
                "{}: `{}` called `{}` ({})",
                path.display(),
                v.component,
                v.hook,
                v.reason
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "conditional Dioxus hook violations found:\n{}",
        failures.join("\n")
    );
}

#[test]
fn detects_hooks_after_early_return_and_in_branches() {
    let bad = r#"
        #[component]
        fn AfterIfReturn(show: bool) -> Element {
            if !show {
                return rsx! {};
            }
            let count = use_signal(|| 0);
            rsx! { "{count}" }
        }

        #[component]
        fn AfterLetElseReturn(opt: Option<i32>) -> Element {
            let Some(val) = opt else {
                return rsx! {};
            };
            let memo = use_memo(move || val);
            rsx! { "{memo}" }
        }

        #[component]
        fn InsideBranch(flag: bool) -> Element {
            if flag {
                let _s = use_signal(|| 1);
                let _id = crate::id::use_instance_id("field");
            }
            rsx! {}
        }
    "#;

    let violations = match check_source(bad) {
        Ok(v) => v,
        Err(err) => panic!("fixture failed to parse: {err}"),
    };
    assert_eq!(
        violations,
        vec![
            Violation {
                component: "AfterIfReturn".to_owned(),
                hook: "use_signal".to_owned(),
                reason: "hook called after component-level early return",
            },
            Violation {
                component: "AfterLetElseReturn".to_owned(),
                hook: "use_memo".to_owned(),
                reason: "hook called after component-level early return",
            },
            Violation {
                component: "InsideBranch".to_owned(),
                hook: "use_signal".to_owned(),
                reason: "hook called inside conditional branch or loop",
            },
            Violation {
                component: "InsideBranch".to_owned(),
                hook: "use_instance_id".to_owned(),
                reason: "hook called inside conditional branch or loop",
            },
        ]
    );
}

#[test]
fn ignores_returns_inside_closures_and_inner_functions() {
    let good = r#"
        #[component]
        fn ClosureReturns(flag: bool) -> Element {
            let mut state = use_signal(|| false);
            let handler = move || {
                if !flag {
                    return;
                }
                state.set(true);
            };
            fn inner_helper(x: bool) {
                if !x {
                    return;
                }
            }
            use_effect(move || {
                if !flag {
                    return;
                }
                inner_helper(flag);
            });
            let cb = use_callback(move |()| {
                handler();
            });
            let _ = cb;
            return rsx! {};
        }
    "#;

    let violations = match check_source(good) {
        Ok(v) => v,
        Err(err) => panic!("fixture failed to parse: {err}"),
    };
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );
}
