#!/usr/bin/env node
// Build minimal external consumer apps outside the workspace to verify feature tiers,
// embedded isolation, Tailwind coexistence, tabs/form semantics, and nested overlays.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const VALID_PROFILES = ["dev-web", "release-fast", "release"];
const VALID_TAILWIND = ["none", "prefixed", "unprefixed-shadcn"];
const VALID_APPS = ["all", "settings-primitives", "overlay-nested"];

export const CONSUMER_APPS = [
  { name: "settings-primitives", feature: "primitives" },
  { name: "overlay-nested", feature: "overlays" },
];

function extractProfiles(rootCargoToml) {
  return ["release", "wasm-release", "release-fast", "dev-web"].map((name) => {
    const header = `[profile.${name}]`;
    const section = rootCargoToml
      .split(header)[1]
      ?.split(/^\[/m)[0]
      .replace(/^#.*$/gm, "")
      .trim();
    assert.ok(section, `Missing ${header}`);
    return `${header}\n${section}`;
  });
}

function extractPins(rootCargoToml) {
  return ["dioxus"].map((name) => {
    const entry = rootCargoToml.match(new RegExp(`^${name} = \\{.*\\}$`, "m"))?.[0];
    assert.ok(entry && /version = "=|rev = "[0-9a-f]{40}"/.test(entry), `Missing ${name} pin`);
    return entry;
  });
}

function resolveSource({ path: pathArg, git, rev } = {}) {
  if (pathArg && (git || rev)) {
    throw new TypeError("Specify either --path or --git/--rev, not both");
  }
  if (git && !rev) {
    throw new TypeError("--git requires --rev <sha>");
  }
  if (rev && !git) {
    throw new TypeError("--rev requires --git <url>");
  }
  if (git) {
    return { kind: "git", git, rev };
  }
  const resolved = path.resolve(pathArg ?? path.join(ROOT, "crates/ariadyne-ui"));
  assert.ok(
    fs.statSync(path.join(resolved, "Cargo.toml"), { throwIfNoEntry: false })?.isFile(),
    `Missing Cargo.toml at ${resolved}`,
  );
  return { kind: "path", path: resolved };
}

function formatAriadyneDep(source, features) {
  const featList = JSON.stringify(features);
  if (source.kind === "git") {
    return `ariadyne-ui = { git = ${JSON.stringify(source.git)}, rev = ${JSON.stringify(source.rev)}, default-features = false, features = ${featList} }`;
  }
  return `ariadyne-ui = { path = ${JSON.stringify(source.path)}, default-features = false, features = ${featList} }`;
}

function tailwindInputCss(mode, mainRsPath) {
  const posixSource = mainRsPath.split(path.sep).join("/");
  const twPkgPosix = path
    .join(ROOT, "tools/node_modules/tailwindcss")
    .split(path.sep)
    .join("/");
  if (mode === "prefixed") {
    return `@layer theme, base, components, ariadyne-base, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;
@import "${twPkgPosix}/theme.css" layer(theme) prefix(tw);
@import "${twPkgPosix}/utilities.css" layer(utilities) prefix(tw) source(none);
@source "${posixSource}";
`;
  }
  return `@import "${twPkgPosix}/index.css";
@source "${posixSource}";

:root {
  --background: oklch(1 0 0);
  --foreground: oklch(0.145 0 0);
  --primary: oklch(0.205 0 0);
  --border: oklch(0.922 0 0);
  --ring: oklch(0.708 0 0);
}
`;
}

function renderHostChrome(tailwind) {
  const twProbe =
    tailwind === "prefixed"
      ? `div { id: "tw-probe", class: "tw:p-4 tw:rounded tw:border", "Tailwind prefixed utility probe" }`
      : tailwind === "unprefixed-shadcn"
        ? `div { id: "tw-probe", class: "p-4 rounded border", "Tailwind unprefixed shadcn probe" }`
        : "";
  return `
        header {
            id: "host-header",
            h1 { id: "host-heading", "Host Page Heading" }
            button { id: "host-button", r#type: "button", "Host Button" }
            input { id: "host-input", r#type: "text", placeholder: "Host input" }
            ${twProbe}
        }`;
}

function renderSettingsPrimitivesMain({ embedded, tailwind }) {
  const rootImport = embedded ? "{AriadyneRoot, AriadyneStyles}" : "AriadyneStyles";
  const twDecl =
    tailwind === "none"
      ? ""
      : `const HOST_TW_CSS: Asset = asset!("/assets/host-tailwind.css", AssetOptions::css().with_static_head(true));\n\n`;
  const twLink = tailwind === "none" ? "" : `document::Stylesheet { href: HOST_TW_CSS }\n        `;
  const containerOpen = embedded
    ? `AriadyneRoot {`
    : `div { id: "consumer-container", "data-consumer-container": "plain",`;
  const containerClose = `}`;

  return `use ariadyne_ui::prelude::{ThemeMode, ThemeScope};
use ariadyne_ui::ui::{
    Button, ButtonType, ButtonVariant, Container, ContainerSize, Grid, Inline, Space, Stack, Tabs,
    TabsContent, TabsList, TabsTrigger, TabsVariant,
};
use ariadyne_ui::${rootImport};
use dioxus::prelude::*;

${twDecl}fn format_form_values(values: &[(String, dioxus::html::FormValue)]) -> String {
    values
        .iter()
        .map(|(name, value)| {
            let text = match value {
                dioxus::html::FormValue::Text(s) => s.as_str(),
                dioxus::html::FormValue::File(Some(_)) => "<file>",
                dioxus::html::FormValue::File(None) => "",
            };
            format!("{name}={text}")
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut profile_tab = use_signal(|| "account".to_string());
    let mut team_tab = use_signal(|| "account".to_string());
    let mut notebook_tab = use_signal(|| "notes".to_string());
    let mut rail_tab = use_signal(|| "general".to_string());

    let mut profile_account_draft = use_signal(String::new);
    let mut profile_password_draft = use_signal(String::new);
    let mut team_account_draft = use_signal(String::new);
    let mut team_password_draft = use_signal(String::new);
    let mut notebook_notes_draft = use_signal(String::new);
    let mut notebook_refs_draft = use_signal(String::new);
    let mut rail_general_draft = use_signal(String::new);
    let mut rail_security_draft = use_signal(String::new);

    let mut input_rev = use_signal(|| 0u64);
    let mut submit_count = use_signal(|| 0u64);
    let mut live_form_data = use_signal(|| "{}".to_string());
    let mut submitted_form_data = use_signal(String::new);
    let mut scope_mode = use_signal(|| ThemeMode::Light);

    use_effect(move || {
        let _ = (
            profile_tab(),
            team_tab(),
            notebook_tab(),
            rail_tab(),
            input_rev(),
        );
        spawn(async move {
            let script = r#"
                const form = document.getElementById("settings-form");
                if (!form) return "{}";
                const out = {};
                for (const [k, v] of new FormData(form).entries()) {
                    out[k] = typeof v === "string" ? v : (v.name || "");
                }
                return JSON.stringify(out);
            "#;
            if let Ok(val) = document::eval(script).await {
                let json = val.as_str().unwrap_or("{}").to_string();
                if *live_form_data.peek() != json {
                    live_form_data.set(json);
                }
            }
        });
    });

    rsx! {
        ${twLink}AriadyneStyles {}
        ${renderHostChrome(tailwind)}
        ${containerOpen}
            main {
                id: "settings-main",
                Container {
                    size: ContainerSize::Standard,
                    Stack {
                        gap: Space::Lg,
                        form {
                            id: "settings-form",
                            oninput: move |_| input_rev += 1,
                            onchange: move |_| input_rev += 1,
                            onsubmit: move |event: FormEvent| {
                                event.prevent_default();
                                submit_count += 1;
                                submitted_form_data.set(format_form_values(&event.values()));
                            },
                            Stack {
                                gap: Space::Base,
                                Grid {
                                    min_item_width: "16rem",
                                    gap: Space::CardGap,
                                    section {
                                        id: "section-profile",
                                        h2 { "Profile" }
                                        Tabs {
                                            value: profile_tab,
                                            on_value_change: move |next: String| profile_tab.set(next),
                                            TabsList {
                                                aria_label: "Profile settings",
                                                TabsTrigger { value: "account", "Account" }
                                                TabsTrigger { value: "password", "Password" }
                                            }
                                            TabsContent {
                                                value: "account",
                                                input {
                                                    name: "profile_account",
                                                    r#type: "text",
                                                    placeholder: "Profile account",
                                                    value: profile_account_draft,
                                                    oninput: move |e: FormEvent| profile_account_draft.set(e.value()),
                                                }
                                            }
                                            TabsContent {
                                                value: "password",
                                                input {
                                                    name: "profile_password",
                                                    r#type: "password",
                                                    placeholder: "Profile password",
                                                    value: profile_password_draft,
                                                    oninput: move |e: FormEvent| profile_password_draft.set(e.value()),
                                                }
                                            }
                                        }
                                    }
                                    section {
                                        id: "section-team",
                                        h2 { "Team" }
                                        Tabs {
                                            value: team_tab,
                                            on_value_change: move |next: String| team_tab.set(next),
                                            TabsList {
                                                aria_label: "Team settings",
                                                TabsTrigger { value: "account", "Account" }
                                                TabsTrigger { value: "password", "Password" }
                                            }
                                            TabsContent {
                                                value: "account",
                                                force_mount: true,
                                                hidden: team_tab() != "account",
                                                input {
                                                    name: "team_account",
                                                    r#type: "text",
                                                    placeholder: "Team account",
                                                    value: team_account_draft,
                                                    oninput: move |e: FormEvent| team_account_draft.set(e.value()),
                                                }
                                            }
                                            TabsContent {
                                                value: "password",
                                                force_mount: true,
                                                hidden: team_tab() != "password",
                                                input {
                                                    name: "team_password",
                                                    r#type: "password",
                                                    placeholder: "Team password",
                                                    value: team_password_draft,
                                                    oninput: move |e: FormEvent| team_password_draft.set(e.value()),
                                                }
                                            }
                                        }
                                    }
                                    section {
                                        id: "section-notebook",
                                        h2 { "Notebook" }
                                        Tabs {
                                            variant: TabsVariant::Notebook,
                                            value: notebook_tab,
                                            on_value_change: move |next: String| notebook_tab.set(next),
                                            TabsList {
                                                aria_label: "Notebook settings",
                                                TabsTrigger { value: "notes", "Notes" }
                                                TabsTrigger { value: "refs", "References" }
                                            }
                                            TabsContent {
                                                value: "notes",
                                                force_mount: true,
                                                hidden: notebook_tab() != "notes",
                                                input {
                                                    name: "notebook_notes",
                                                    r#type: "text",
                                                    placeholder: "Notebook notes",
                                                    value: notebook_notes_draft,
                                                    oninput: move |e: FormEvent| notebook_notes_draft.set(e.value()),
                                                }
                                            }
                                            TabsContent {
                                                value: "refs",
                                                force_mount: true,
                                                hidden: notebook_tab() != "refs",
                                                input {
                                                    name: "notebook_refs",
                                                    r#type: "text",
                                                    placeholder: "Notebook references",
                                                    value: notebook_refs_draft,
                                                    oninput: move |e: FormEvent| notebook_refs_draft.set(e.value()),
                                                }
                                            }
                                        }
                                    }
                                    section {
                                        id: "section-rail",
                                        h2 { "Rail" }
                                        Tabs {
                                            variant: TabsVariant::Rail,
                                            value: rail_tab,
                                            on_value_change: move |next: String| rail_tab.set(next),
                                            TabsList {
                                                aria_label: "Rail settings",
                                                TabsTrigger { value: "general", "General" }
                                                TabsTrigger { value: "security", "Security" }
                                            }
                                            TabsContent {
                                                value: "general",
                                                force_mount: true,
                                                hidden: rail_tab() != "general",
                                                input {
                                                    name: "rail_general",
                                                    r#type: "text",
                                                    placeholder: "Rail general",
                                                    value: rail_general_draft,
                                                    oninput: move |e: FormEvent| rail_general_draft.set(e.value()),
                                                }
                                            }
                                            TabsContent {
                                                value: "security",
                                                force_mount: true,
                                                hidden: rail_tab() != "security",
                                                input {
                                                    name: "rail_security",
                                                    r#type: "text",
                                                    placeholder: "Rail security",
                                                    value: rail_security_draft,
                                                    oninput: move |e: FormEvent| rail_security_draft.set(e.value()),
                                                }
                                            }
                                        }
                                    }
                                }
                                Inline {
                                    id: "settings-actions",
                                    gap: Space::Sm,
                                    Button {
                                        id: "save-btn",
                                        r#type: ButtonType::Submit,
                                        variant: ButtonVariant::Accent,
                                        "Save"
                                    }
                                }
                                Stack {
                                    id: "readouts",
                                    gap: Space::Xs,
                                    p {
                                        "Submits: "
                                        output {
                                            id: "submit-count",
                                            "data-submit-count": "{submit_count()}",
                                            "{submit_count()}"
                                        }
                                    }
                                    pre {
                                        id: "live-form-data",
                                        style: "white-space:pre-wrap;overflow-wrap:anywhere;max-width:100%",
                                        "{live_form_data()}"
                                    }
                                    pre {
                                        id: "submitted-form-data",
                                        style: "white-space:pre-wrap;overflow-wrap:anywhere;max-width:100%",
                                        "{submitted_form_data()}"
                                    }
                                }
                            }
                        }
                        ThemeScope {
                            id: "nested-theme-scope",
                            mode: Some(scope_mode()),
                            Inline {
                                gap: Space::Sm,
                                Button {
                                    id: "scope-mode-toggle",
                                    r#type: ButtonType::Button,
                                    onclick: move |_| scope_mode.set(scope_mode().toggled()),
                                    "Toggle scope mode ({scope_mode().as_str()})"
                                }
                                p {
                                    id: "scope-mode-readout",
                                    "data-mode": scope_mode().as_str(),
                                    "{scope_mode().as_str()}"
                                }
                            }
                        }
                    }
                }
            }
        ${containerClose}
    }
}
`;
}

function renderOverlayNestedMain({ embedded, tailwind }) {
  const rootImport = embedded ? "{AriadyneRoot, AriadyneStyles}" : "AriadyneStyles";
  const twDecl =
    tailwind === "none"
      ? ""
      : `const HOST_TW_CSS: Asset = asset!("/assets/host-tailwind.css", AssetOptions::css().with_static_head(true));\n\n`;
  const twLink = tailwind === "none" ? "" : `document::Stylesheet { href: HOST_TW_CSS }\n        `;
  const containerOpen = embedded
    ? `AriadyneRoot {`
    : `div { id: "consumer-container", "data-consumer-container": "plain",`;
  const containerClose = `}`;

  return `use ariadyne_ui::ui::{
    Button, ButtonType, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger, Select, SelectContent, SelectItem, SelectTrigger,
    SelectValue,
};
use ariadyne_ui::${rootImport};
use dioxus::prelude::*;

${twDecl}fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut show_dialog = use_signal(|| true);
    let mut dialog_open = use_signal(|| false);
    let mut selected_role = use_signal(|| None::<String>);

    rsx! {
        ${twLink}AriadyneStyles {}
        ${renderHostChrome(tailwind)}
        ${containerOpen}
            main {
                id: "overlay-main",
                div {
                    id: "scroll-spacer-top",
                    style: "height: 110vh; min-height: 900px;",
                    "Scroll down to open the nested overlay."
                }
                section {
                    id: "overlay-controls",
                    p {
                        id: "dialog-state",
                        "data-mounted": "{show_dialog()}",
                        "data-open": "{dialog_open()}",
                        "mounted={show_dialog()} open={dialog_open()} role={selected_role().unwrap_or_default()}"
                    }
                    if show_dialog() {
                        Dialog {
                            open: dialog_open,
                            on_open_change: move |next: bool| dialog_open.set(next),
                            DialogTrigger {
                                id: "open-dialog-btn",
                                "Open nested dialog"
                            }
                            DialogContent {
                                DialogHeader {
                                    DialogTitle { "Nested Overlay Check" }
                                    DialogDescription {
                                        "Escape closes the Select first, then the Dialog."
                                    }
                                }
                                div {
                                    id: "nested-select-wrap",
                                    Select {
                                        value: selected_role,
                                        on_value_change: move |next: Option<String>| selected_role.set(next),
                                        SelectTrigger {
                                            id: "nested-select-trigger",
                                            SelectValue { placeholder: "Choose a role" }
                                        }
                                        SelectContent {
                                            SelectItem { value: "viewer", "Viewer" }
                                            SelectItem { value: "editor", "Editor" }
                                            SelectItem { value: "admin", "Admin" }
                                        }
                                    }
                                }
                                DialogFooter {
                                    Button {
                                        id: "unmount-open-dialog-btn",
                                        r#type: ButtonType::Button,
                                        onclick: move |_| show_dialog.set(false),
                                        "Unmount while open"
                                    }
                                    DialogClose { "Close" }
                                }
                            }
                        }
                    } else {
                        Button {
                            id: "remount-dialog-btn",
                            r#type: ButtonType::Button,
                            onclick: move |_| {
                                dialog_open.set(false);
                                show_dialog.set(true);
                            },
                            "Remount dialog"
                        }
                    }
                }
                div {
                    id: "scroll-spacer-bottom",
                    style: "height: 110vh; min-height: 900px;",
                    "Bottom spacer for scroll-lock testing."
                }
            }
        ${containerClose}
    }
}
`;
}

function profileBuildArgs(profile, name) {
  const args = profile === "release"
    ? ["--release"]
    : ["--profile", profile, "--debug-symbols", "false"];
  return ["dx", "build", "--web", "--package", name, ...args];
}

function buildCargoEnv(dir) {
  const env = {
    ...process.env,
    CARGO_TARGET_DIR: path.join(dir, "target"),
    CARGO_BUILD_BUILD_DIR: process.env.CARGO_BUILD_BUILD_DIR || path.join(ROOT, "target/consumer-check"),
  };
  if (env.HOME) {
    env.PATH = [`${env.HOME}/.cargo/bin`, `${env.HOME}/.local/bin`, env.PATH]
      .filter(Boolean)
      .join(path.delimiter);
  }
  return env;
}

export function prepareConsumerWorkspace(options = {}) {
  const profile = options.profile ?? "dev-web";
  const embedded = Boolean(options.embedded);
  const tailwind = options.tailwind ?? "none";
  const appFilter = options.app ?? "all";
  if (!VALID_PROFILES.includes(profile)) {
    throw new TypeError(`Expected --profile in ${VALID_PROFILES.join("|")}, got ${profile}`);
  }
  if (!VALID_TAILWIND.includes(tailwind)) {
    throw new TypeError(`Expected --tailwind in ${VALID_TAILWIND.join("|")}, got ${tailwind}`);
  }
  if (!VALID_APPS.includes(appFilter)) {
    throw new TypeError(`Expected --app in ${VALID_APPS.join("|")}, got ${appFilter}`);
  }

  const source = resolveSource({ path: options.path, git: options.git, rev: options.rev });
  const selected =
    appFilter === "all" ? CONSUMER_APPS : CONSUMER_APPS.filter((a) => a.name === appFilter);
  const dir = options.dir ?? fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-consumer-"));
  const rootCargoToml = fs.readFileSync(path.join(ROOT, "Cargo.toml"), "utf8");
  const profiles = extractProfiles(rootCargoToml);
  const pins = extractPins(rootCargoToml);

  const workspace = `[workspace]
resolver = "3"
members = ${JSON.stringify(selected.map((app) => app.name))}

[workspace.dependencies]
${pins.join("\n")}

${profiles.join("\n\n")}
`;
  fs.writeFileSync(path.join(dir, "Cargo.toml"), workspace);
  fs.copyFileSync(path.join(ROOT, "Cargo.lock"), path.join(dir, "Cargo.lock"));
  // dx varies this unused metadata per binary, invalidating dioxus-cli-config and its dependents.
  fs.mkdirSync(path.join(dir, ".cargo"), { recursive: true });
  fs.writeFileSync(
    path.join(dir, ".cargo/config.toml"),
    '[env]\nDIOXUS_PRODUCT_NAME = { value = "AriadyneConsumerCheck", force = true }\n',
  );

  const tailwindBin = path.join(ROOT, "tools/node_modules/.bin/tailwindcss");
  const apps = selected.map(({ name, feature }) => {
    const appDir = path.join(dir, name);
    fs.mkdirSync(path.join(appDir, "src"), { recursive: true });
    const features = embedded ? [feature, "embedded-styles"] : [feature];
    fs.writeFileSync(
      path.join(appDir, "Cargo.toml"),
      `[package]
name = "${name}"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
${formatAriadyneDep(source, features)}
dioxus = { workspace = true, features = ["minimal", "lib", "web"] }
`,
    );
    fs.writeFileSync(path.join(appDir, "Dioxus.toml"), `[application]\nname = "${name}"\n`);
    const mainRsPath = path.join(appDir, "src/main.rs");
    const mainSrc =
      name === "settings-primitives"
        ? renderSettingsPrimitivesMain({ embedded, tailwind })
        : renderOverlayNestedMain({ embedded, tailwind });
    fs.writeFileSync(mainRsPath, mainSrc);

    let tailwindInputPath = null;
    let tailwindOutputPath = null;
    let tailwindCommand = null;
    if (tailwind !== "none") {
      fs.mkdirSync(path.join(appDir, "assets"), { recursive: true });
      tailwindInputPath = path.join(appDir, "host-tailwind.input.css");
      tailwindOutputPath = path.join(appDir, "assets/host-tailwind.css");
      fs.writeFileSync(tailwindInputPath, tailwindInputCss(tailwind, mainRsPath));
      fs.writeFileSync(tailwindOutputPath, "/* Compiled by tailwindcss before dx build */\n");
      tailwindCommand = [tailwindBin, "-i", tailwindInputPath, "-o", tailwindOutputPath];
    }

    for (const file of ["Cargo.toml", "Dioxus.toml", "src/main.rs"]) {
      assert.ok(fs.statSync(path.join(appDir, file)).size > 0, `Missing ${name}/${file}`);
    }

    return {
      name,
      features,
      dir: appDir,
      command: profileBuildArgs(profile, name),
      tailwindInputPath,
      tailwindOutputPath,
      tailwindCommand,
      publicDir: null,
    };
  });

  return {
    dir,
    source,
    profile,
    embedded,
    tailwind,
    pins,
    apps,
    cleanup() {
      fs.rmSync(dir, { recursive: true, force: true });
    },
  };
}

export function buildConsumers(options = {}) {
  const dryRun = Boolean(options.dryRun);
  const ws = prepareConsumerWorkspace(options);
  try {
    if (!dryRun) {
      const env = buildCargoEnv(ws.dir);
      const toolsDir = path.join(ROOT, "tools");
      for (const app of ws.apps) {
        if (app.tailwindCommand) {
          const [twBin, ...twArgs] = app.tailwindCommand;
          if (!fs.existsSync(twBin)) {
            throw new Error(
              `Missing Tailwind CLI at ${twBin}; install tools dependencies with npm ci --prefix tools`,
            );
          }
          execFileSync(twBin, twArgs, { cwd: toolsDir, env, stdio: ["ignore", 2, 2] });
        }
        const [cmd, ...args] = app.command;
        execFileSync(cmd, args, { cwd: ws.dir, env, stdio: ["ignore", 2, 2] });
        const output = path.join(ws.dir, "target/dx", app.name);
        const candidates = fs
          .readdirSync(output)
          .map((entry) => path.join(output, entry, "web/public"))
          .filter((entry) => fs.existsSync(path.join(entry, "index.html")));
        assert.equal(candidates.length, 1, `Expected one fresh public directory for ${app.name}`);
        app.publicDir = candidates[0];
      }
    }
    return { ...ws, dryRun };
  } catch (error) {
    if (!options.keepTemp) ws.cleanup();
    throw error;
  }
}

function renderMarkdown(report) {
  const { dryRun, source, profile, embedded, tailwind, apps, tempDir } = report;
  const sourceLabel = source.kind === "git" ? `${source.git}@${source.rev}` : source.path;
  const lines = [
    `## External consumer check (${profile}${dryRun ? ", dry run" : ""})`,
    "",
    `- Source: \`${sourceLabel}\``,
    `- Embedded (\`embedded-styles\` + \`AriadyneRoot\`): **${embedded ? "yes" : "no"}**`,
    `- Tailwind: **${tailwind}**`,
    "",
  ];
  for (const app of apps) {
    lines.push(
      `- **${app.name}** (\`${app.features.join(", ")}\`) — \`${app.command.join(" ")}\``,
    );
    if (app.tailwindCommand) {
      lines.push(`  - Tailwind: \`${app.tailwindCommand.join(" ")}\``);
    }
    if (app.publicDir) {
      lines.push(`  - Public: \`${app.publicDir}\``);
    }
  }
  if (tempDir) lines.push("", `Workspace retained at \`${tempDir}\``);
  return lines.join("\n") + "\n";
}

function main() {
  const bool = { type: "boolean" };
  const { values } = parseArgs({
    options: {
      path: { type: "string" },
      git: { type: "string" },
      rev: { type: "string" },
      profile: { type: "string", default: "dev-web" },
      embedded: bool,
      tailwind: { type: "string", default: "none" },
      app: { type: "string", default: "all" },
      "keep-temp": bool,
      json: bool,
      "dry-run": bool,
    },
  });
  const result = buildConsumers({
    path: values.path,
    git: values.git,
    rev: values.rev,
    profile: values.profile,
    embedded: values.embedded,
    tailwind: values.tailwind,
    app: values.app,
    keepTemp: values["keep-temp"],
    dryRun: values["dry-run"],
  });
  try {
    const report = {
      dryRun: result.dryRun,
      source: result.source,
      profile: result.profile,
      embedded: result.embedded,
      tailwind: result.tailwind,
      pins: result.pins,
      apps: result.apps.map((app) => ({
        name: app.name,
        features: app.features,
        command: app.command,
        ...(app.tailwindCommand && { tailwindCommand: app.tailwindCommand }),
        ...(app.publicDir && { publicDir: app.publicDir }),
      })),
      ...(values["keep-temp"] && { tempDir: result.dir }),
    };
    if (values.json) process.stdout.write(JSON.stringify(report, null, 2) + "\n");
    else process.stdout.write(renderMarkdown(report));
  } finally {
    if (!values["keep-temp"]) result.cleanup();
  }
}

const isMain =
  Boolean(process.argv[1]) &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (isMain) {
  try {
    main();
  } catch (error) {
    console.error(`consumer-check: ${error.message}`);
    process.exitCode = 1;
  }
}
