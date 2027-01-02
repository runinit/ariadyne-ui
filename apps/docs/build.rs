//! Generates a compact static component catalog from `../../docs/inventory.json` at build time
//! so `serde_json` and the raw JSON stay completely out of the wasm bundle.

use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process,
};

fn run() -> Result<(), String> {
    let manifest_dir =
        env::var("CARGO_MANIFEST_DIR").map_err(|e| format!("CARGO_MANIFEST_DIR: {e}"))?;
    let repo_root = PathBuf::from(&manifest_dir).join("../..");
    let inv_path = repo_root.join("docs/inventory.json");
    println!("cargo:rerun-if-changed={}", inv_path.display());

    let git_rev = resolve_git_rev(&repo_root);
    println!("cargo:rustc-env=ARIADYNE_GIT_REV={git_rev}");

    let raw = fs::read_to_string(&inv_path)
        .map_err(|e| format!("failed to read {}: {e}", inv_path.display()))?;
    let parsed: Value =
        serde_json::from_str(&raw).map_err(|e| format!("failed to parse inventory.json: {e}"))?;
    let map = parsed
        .as_object()
        .ok_or_else(|| "inventory.json root must be an object".to_string())?;

    let mut entries: Vec<(&String, &Value)> = map.iter().collect();
    entries.sort_by_key(|(name, _)| *name);

    let mut out = String::from("pub(crate) const PORTED_INVENTORY: &[InventoryEntry] = &[\n");
    for (name, val) in entries {
        let category = val
            .get("category")
            .and_then(Value::as_str)
            .unwrap_or("Other");
        let phase = val.get("phase").and_then(Value::as_u64).unwrap_or(0) as u8;
        let wave = val.get("wave").and_then(Value::as_u64).unwrap_or(0) as u8;
        let status = match val.get("status").and_then(Value::as_str).unwrap_or("todo") {
            "done" => "ComponentStatus::Done",
            "wip" => "ComponentStatus::Wip",
            "dropped" => "ComponentStatus::Dropped",
            _ => "ComponentStatus::Todo",
        };
        let exports = string_slice(val.get("exports"));
        let deps = string_slice(val.get("deps"));
        let (source_file, feature) = resolve_ui_source_file(&repo_root, name);

        out.push_str(&format!(
            "    InventoryEntry {{\n        name: {name:?},\n        category: {category:?},\n        origin: EntryOrigin::Ported,\n        module_path: \"ariadyne_ui::ui\",\n        source_file: {source_file:?},\n        feature: {feature:?},\n        phase: {phase},\n        wave: {wave},\n        status: {status},\n        exports: &[{exports}],\n        deps: &[{deps}],\n    }},\n"
        ));
    }
    out.push_str("];\n");

    let out_dir = env::var("OUT_DIR").map_err(|e| format!("OUT_DIR: {e}"))?;
    let dest = PathBuf::from(out_dir).join("inventory_gen.rs");
    fs::write(&dest, out).map_err(|e| format!("failed to write {}: {e}", dest.display()))?;
    Ok(())
}

fn resolve_git_rev(repo_root: &Path) -> String {
    println!("cargo:rerun-if-env-changed=ARIADYNE_GIT_REV");
    let git_head = repo_root.join(".git/HEAD");
    if git_head.exists() {
        println!("cargo:rerun-if-changed={}", git_head.display());
    }

    if let Ok(raw) = env::var("ARIADYNE_GIT_REV") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    if let Ok(output) = process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo_root)
        .output()
        && output.status.success()
        && let Ok(stdout) = String::from_utf8(output.stdout)
    {
        let trimmed = stdout.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    "main".to_string()
}

fn resolve_ui_source_file(repo_root: &Path, slug: &str) -> (String, &'static str) {
    let stem = slug.replace('-', "_");
    for (crate_dir, feature) in [
        ("ariadyne-primitives", "primitives"),
        ("ariadyne-organisms", "organisms"),
        ("ariadyne-overlays", "overlays"),
        ("ariadyne-charts", "charts"),
        ("ariadyne-grid", "grid"),
        ("ariadyne-workflow-editor", "workflow-editor"),
        ("ariadyne-effects", "effects"),
        ("ariadyne-webgl", "webgl"),
        ("ariadyne-ui", "primitives"),
    ] {
        let rel = format!("crates/{crate_dir}/src/ui/{stem}.rs");
        if repo_root.join(&rel).exists() {
            return (rel, feature);
        }
    }
    (format!("crates/ariadyne-ui/src/ui/{stem}.rs"), "primitives")
}

fn string_slice(value: Option<&Value>) -> String {
    let Some(arr) = value.and_then(Value::as_array) else {
        return String::new();
    };
    arr.iter()
        .filter_map(Value::as_str)
        .map(|s| format!("{s:?}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn main() {
    if let Err(err) = run() {
        eprintln!("docs build.rs error: {err}");
        process::exit(1);
    }
}
