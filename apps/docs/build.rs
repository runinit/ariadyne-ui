//! Generates a compact static component catalog from `../../docs/inventory.json` at build time
//! so `serde_json` and the raw JSON stay completely out of the wasm bundle.

use serde_json::Value;
use std::{env, fs, path::PathBuf, process};

fn run() -> Result<(), String> {
    let manifest_dir =
        env::var("CARGO_MANIFEST_DIR").map_err(|e| format!("CARGO_MANIFEST_DIR: {e}"))?;
    let repo_root = PathBuf::from(&manifest_dir).join("../..");
    let inv_path = repo_root.join("docs/inventory.json");
    println!("cargo:rerun-if-changed={}", inv_path.display());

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
        let primitive = match val.get("primitive").and_then(Value::as_str) {
            Some(p) => format!("Some({p:?})"),
            None => "None".to_string(),
        };
        let source_file = resolve_ui_source_file(&repo_root, name);

        out.push_str(&format!(
            "    InventoryEntry {{\n        name: {name:?},\n        category: {category:?},\n        origin: EntryOrigin::Ported,\n        module_path: \"ariadyne_ui::ui\",\n        source_file: {source_file:?},\n        phase: {phase},\n        wave: {wave},\n        status: {status},\n        exports: &[{exports}],\n        deps: &[{deps}],\n        primitive: {primitive},\n    }},\n"
        ));
    }
    out.push_str("];\n");

    let out_dir = env::var("OUT_DIR").map_err(|e| format!("OUT_DIR: {e}"))?;
    let dest = PathBuf::from(out_dir).join("inventory_gen.rs");
    fs::write(&dest, out).map_err(|e| format!("failed to write {}: {e}", dest.display()))?;
    Ok(())
}

fn resolve_ui_source_file(repo_root: &std::path::Path, slug: &str) -> String {
    let stem = slug.replace('-', "_");
    for crate_dir in [
        "ariadyne-primitives",
        "ariadyne-organisms",
        "ariadyne-overlays",
        "ariadyne-charts",
        "ariadyne-effects",
        "ariadyne-webgl",
        "ariadyne-ui",
    ] {
        let rel = format!("crates/{crate_dir}/src/ui/{stem}.rs");
        if repo_root.join(&rel).exists() {
            return rel;
        }
    }
    format!("crates/ariadyne-ui/src/ui/{stem}.rs")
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
