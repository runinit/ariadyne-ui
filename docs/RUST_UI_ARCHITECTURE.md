# ARIADYNE and Rust/UI for Dioxus

**Source, architecture and design review · 1 January 2027**

**ARIADYNE is the stronger foundation for reusable, accessible component APIs.** Rust/UI makes it easier to take ownership of a single implementation and customize it locally. For a library installed by multiple applications, prioritize predictable interaction, safe composition with the host and a repeatable upgrade path. The [consumer tests](#reusing-components-in-another-application) show where ARIADYNE already delivers and where it still asks too much of the application.

Both teams are building familiar UI patterns with Dioxus. They have made different choices about who owns a component after installation. Rust/UI expects a developer to take the source, adjust utility classes and assemble an application. ARIADYNE expects a developer to import a versioned library, pass state into components and let shared code handle behavior, styling and motion. This explains more of the difference than the catalog sizes do.

| For this job | Advantage | Why |
| --- | --- | --- |
| Find a starter, inspect its parts and restyle one screen | Rust/UI | Source panels, small composable examples, Tailwind and many complete layouts. Check registry availability before relying on the CLI. |
| Maintain consistent controls across several applications | ARIADYNE | Shared state conventions, typed component APIs, feature tiers and centralized fixes. Git distribution adds friction today. |
| Build a keyboard-heavy dashboard with nested overlays | ARIADYNE | More explicit focus, dismissal, ownership, form association and regression coverage in the controls reviewed. |
| Build an editable spreadsheet or node editor | Rust/UI | Grid cell state, column operations, drag selection and a separate node/edge workflow system. Both require integration work. |
| Ship a distinct, themeable interface with data visualization | ARIADYNE | Scoped presentation, checked color roles, shape geometry, chart interaction and shared motion. |
| Hand a designer a theme to adapt and share | Rust/UI | A visual customizer produces CSS and a portable preset code. ARIADYNE’s stronger runtime controls could use an equally simple handoff. |
| Evaluate packaged desktop and mobile delivery | Rust/UI | More concrete desktop packaging and platform setup material. The sampled browser-specific controls still need device checks. |
| Establish evidence before upgrading a shared UI system | ARIADYNE | Tier checks, displayed Rust samples, hydration, gallery, browser and deployment-path checks are visible in the repository. |

**Reading guide** · [Reusability](#reusing-components-in-another-application) · [Similarity](#1-how-similar-are-they) · [Architecture](#2-where-the-code-lives) · [Installation](#3-from-documentation-to-an-application) · [Design](#4-visual-design-and-theming) · [Interactions](#5-how-the-same-control-behaves) · [Forms and data](#6-forms-tables-and-editable-grids) · [Hooks](#7-hooks-and-browser-integration) · [Blocks and graphics](#8-blocks-charts-and-workflows) · [Quality and cost](#9-quality-platforms-and-cost) · [All 80 entries](#10-component-crosswalk) · [Recommendations](#11-what-to-do-next) · [Evidence](#12-evidence-and-limits)

## Reusing components in another application

The useful test is whether a second team can install one component, put it in an existing form, name it for assistive technology, connect its own state and upgrade without rewriting interaction code. Evaluate the controls separately from starter layouts. A team may want to own the layout while relying on a dependency for keyboard and focus behavior.

| Reuse criterion | Assessment |
| --- | --- |
| Public API and state | ARIADYNE leads. [Controlled values][a:!controlled@1-34], defaults and change callbacks let applications own state when needed. [Native attribute forwarding][a:!attributes@1-26] lets a caller add a label, form association or test attribute where supported. |
| Accessible interaction | ARIADYNE leads on the tested tabs. The source review of Select and Dialog points the same way. Each widget still needs its own behavioral checks. |
| Customizing a single screen | Rust/UI leads. A developer owns the source, can change markup directly and can use the host’s Tailwind conventions. The team must reconcile future fixes with those edits. |
| Preserving host behavior | Mixed. ARIADYNE handled form submission correctly. Rust/UI preserved a native input through tab switches by default. Both stylesheets tested changed plain HTML outside the component. |
| Sharing updates across apps | ARIADYNE leads structurally. One upstream patch can reach multiple consumers through a dependency update. Consumers must still update their lockfiles and run their checks. |
| Distribution today | ARIADYNE’s Git path worked. Rust/UI has a published CLI and visible component source, but the tested component download paths failed. Neither offered a verified, versioned registry install for this Dioxus control in this review. |

### Two tab sets inside a settings form

I built two small applications outside both workspaces. Each rendered Profile and Team tab sets using the same Account and Password values, a native button before them and an explicit Save button. A local counter recorded form submissions and prevented navigation. The two sets test whether IDs, selection and focus stay local even when values repeat.

| Test | ARIADYNE | Rust/UI |
| --- | --- | --- |
| Enter from the preceding button | Tab focused Account | Tab focused Account |
| Press Right Arrow | Focus and selection moved to Password. Team stayed on Account. | Focus and selection stayed on Account. |
| Press Tab again | Focus entered the active Password panel | Focus moved to the other button in the same set |
| Click Password in Team | Team changed, zero submissions | Team changed and the form submitted once |
| Inspect roles and relationships | Tablist, tab and tabpanel roles, selected state, distinct IDs and linked active panels. The caller provided a group name. | Two native buttons in a generic container. The reviewed list API did not accept a group label. No tab roles, selected-state ARIA or panel ID links were rendered. |
| Type an unsaved native value, switch away and return | Default panel unmounted. The field was absent from form data while away and came back empty. | Hidden panel stayed mounted. The field retained its value and remained in form data. Both tab clicks submitted the form. |
| Run axe-core against the baseline form | Zero reported violations | Zero reported violations |

The last row explains why a clean automated scan is insufficient. The [W3C Tabs pattern](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/) describes a specific keyboard interaction and tab-to-panel relationships. A pair of ordinary buttons can pass generic checks while missing that interaction. [Rust/UI’s trigger][r:tabs@82-116] has a click handler and no explicit button type. [ARIADYNE’s trigger][a:tabs@539-551] sets the type, role, selection and controls ID.

**A concrete ARIADYNE improvement.** By default each inactive trigger referenced an ID whose panel was absent after the transition. This also explains the lost native draft. I verified an existing solution using a controlled `Tabs`, `force_mount: true` on each [TabsContent][a:tabs@649-705] and a `hidden` attribute derived from the active value. Both relationships then resolved before, during the inactive state and after returning. The draft survived, and neither tab click submitted the form. Hidden fields still participated in form data. The application must choose whether that is appropriate.

The tested composition uses one signal per group, with `group` naming the tablist. It imports `Tabs`, `TabsList`, `TabsTrigger` and `TabsContent` from `ariadyne_ui::ui` and uses `AriadyneStyles` once at the app root.

```rust
#[component]
fn GroupTabs(group: String) -> Element {
    let mut active = use_signal(|| String::from("account"));
    rsx! {
        Tabs { value: active, on_value_change: move |next| active.set(next),
            TabsList { aria_label: group.clone(),
                TabsTrigger { value: "account", "Account" }
                TabsTrigger { value: "password", "Password" }
            }
            TabsContent { value: "account", force_mount: true, hidden: active() != "account",
                p { "Account settings" }
                input { aria_label: "{group} draft", name: "{group}-draft" }
            }
            TabsContent { value: "password", force_mount: true, hidden: active() != "password",
                p { "Password settings" }
            }
        }
    }
}
```

Consider an explicit panel lifetime option that manages visibility internally. A stable, hidden panel container could preserve ID references while allowing expensive children to unmount. Preserving an uncontrolled input additionally requires retaining the child or storing its value in application state. Preserve existing defaults until their performance and compatibility consequences are understood.

### Can an application adopt just one widget?

**Styles are the largest integration surprise.** I compared computed styles on unrelated native elements with the linked sheet enabled and disabled in each test app. In Chromium, ARIADYNE’s primitives stylesheet changed a plain heading from 32px bold to 15px regular, set the body background and removed a plain button’s 2px border and 6px side padding. Rust/UI’s site stylesheet changed the heading to 16px regular and also removed that button chrome. An application compiling its own Tailwind bundle can make different choices.

ARIADYNE bundles a [global preflight][a:/crates/ariadyne-ui/styles/preflight.css@9-39] and [base rules][a:/crates/ariadyne-ui/styles/base.css@4-15]. [Feature selection][a:!styles@1-24] reduces which families load. It does not isolate CSS to a subtree. Keep the full-page experience for existing applications and offer an opt-in way to embed components without resetting the document. Verify plain siblings, nested scopes, focus rings and portaled overlays against an independently styled host.

**Installation and upgrades.** The [README][a:/README.md@5-40] dependency and component snippets passed a fresh WebAssembly consumer check with a launch entry point. A second consumer built from a pinned Git revision with defaults disabled and only `primitives` enabled. Its bundle included the stylesheet and fonts. At review time the [ARIADYNE registry lookup](https://crates.io/api/v1/crates/ariadyne-ui) returned 404, [dioxus-primitives](https://crates.io/api/v1/crates/dioxus-primitives) listed 0.0.0 and the [workspace][a:/Cargo.toml@5-16] used a Git revision with publishing disabled. The available `v0.1.0` tag predates several modules. A current tested tag and migration notes would improve distribution even before a crates.io release.

Rust/UI’s [CLI](https://crates.io/crates/ui-cli) was published at 0.3.17. The [Tabs](https://dioxus.rust-ui.com/registry/styles/default/tabs.md) and [Button](https://dioxus.rust-ui.com/registry/styles/default/button.md) artifact requests returned 404, while the [History hook](https://dioxus.rust-ui.com/registry/styles/default/use_history.md) returned 200. I used the full source from the [Tabs page](https://rust-ui.com/docs/components/tabs), verified against its repository module. The copy worked with its dependencies. I checked the endpoints directly. Other CLI paths remain unverified.

### Release criteria for a reusable ARIADYNE control

1. **Install from outside the repository.** Test a documented release tag or package in a fresh app with the smallest supported feature set. Verify CSS, fonts, required providers and a previous-version upgrade. Keep a migration example for breaking API changes.
2. **Compose in a real host.** Use two instances with repeated item values, a parent-owned value and a native form. Check IDs, reset, disabled behavior, cancellation, focus restoration, draft retention and which fields submit. Include native elements outside the library’s scope.
3. **Test the interaction the component promises.** Assert the accessible name, roles, relationships, predictable focus order, keyboard activation, touch and reduced motion. Add a screen-reader check for complex controls. Keep automated scans as a separate check.
4. **State the contract on each docs page.** Show the minimum feature, imports, providers, controlled and uncontrolled usage, accessible naming, keyboard behavior and mount/unmount semantics. Keep reusable behavior in the crate and offer editable application layouts as examples.

**Test conditions.** Both independent apps used Dioxus 0.7.10, Rust 1.98.0 and Chromium 159.0.8154.58 with normal and reduced motion. The baseline axe-core 4.14.1 scan covered the form. The follow-up draft check added one uncontrolled native text input per Account panel. The Rust/UI app used the unchanged Tabs module, `tw_merge` 0.1.22 and the linked site CSS. Its minimal Dioxus build needed the `web-sys` Location feature for `dioxus-web`. The installed Dioxus CLI 0.7.12 flagged the patch-version difference with 0.7.10, and both final builds completed. These findings apply to the two consumer fixtures. They do not establish library-wide accessibility conformance.

## 1. How similar are they?

| Measurement | Result | Interpretation |
| --- | ---: | --- |
| Rust/UI component navigation | 80 | Dioxus component routes, excluding introductory pages, hooks, blocks and separate showcases. |
| ARIADYNE UI catalog | 187 | 172 Cojeev ports and 15 additional UI entries. Eight separately classified block entries bring the combined docs inventory to 195. |
| Exact component slugs in both | 57 | **71.25%** of Rust/UI’s component list and **30.48%** of ARIADYNE’s UI list. |
| Slugs only in Rust/UI’s component navigation | 23 | Includes alternate names, composed examples and genuine gaps. All 23 are examined below. |
| Slugs only in ARIADYNE’s UI catalog | 130 | A mix of distinctive controls and finer-grained presentation, chart and effect entries. Rust/UI presents some of these in other areas. |
| Intersection divided by union | 57 / 210 = **27.14%** | Jaccard similarity of these two name sets. It says nothing about API compatibility, shared source or visual fidelity. |

Source lists are the [live Dioxus navigation](https://rust-ui.com/docs/components), Rust/UI’s [sidebar records][r:/src/__registry__/demos_sidenav.rs], ARIADYNE’s [ported inventory][a:/docs/inventory.json] and its [additional entries and merge logic][a:/apps/docs/src/inventory.rs@59-409]. Only `ariadyne_ui::ui` extensions enter the component comparison. The [coverage proposal](RUST_UI_COMPARISON.md) used a broader concept match. Its 59 candidates include Direction Provider and Form. Direction Provider exists under `direction`. Form is a more substantial capability difference.

The asymmetry matters. A team migrating a conventional forms-and-dialogs app would recognize much of the vocabulary. A team moving ARIADYNE’s graphics, motion, market charts or workflow blocks would have considerably more to rebuild. A team going the other way would miss the registry, finished page compositions and editing tools.

| Dimension | Similarity | What carries over |
| --- | --- | --- |
| Framework and authoring | High | Rust 2024, Dioxus 0.7, RSX, function components, signals, context and typed props. |
| Common interface patterns | High | Trigger/content pairs, slots for children, variant enums, form controls and composable menus. |
| Caller-facing API | Mixed | Familiar names help discovery. State ownership, callback names, required providers and item models differ. |
| Visual design | Moderate in layout, low in identity | Both use semantic colors, variants and modes. Their density, geometry, typography and motion differ. |
| Browser integration | Mixed | Both use the DOM and JavaScript interop. The reviewed overlays put listener and focus ownership in different places. |
| Distribution and change management | Low | Local copied modules and an app-owned style build versus a shared crate and packaged CSS. |

### What a like-for-like source sample shows

Of the 57 shared names, 56 have a same-named top-level Rust file in both UI directories. Rust/UI’s Combobox lives in a demo. A comparison of ordinary top-level `pub fn` declarations within those 56 pairs gives a more useful picture of source similarity.

- **54 of 56 pairs** share at least one declared public function name. Within matching files, 201 of the 307 Rust/UI names also occur among ARIADYNE’s 333 names. That is 65.5% in one direction and 60.4% in the other. These counts exclude re-exports and macro-generated APIs.
- **Five pairs** have identical sets of those names. They are Aspect Ratio, Input OTP, Separator, Tabs and Theme Toggle. Even here, prop signatures differ. [Rust/UI Tabs][r:tabs@29-54] owns a signal seeded from a default. [ARIADYNE Tabs][a:tabs@170-206] also accepts a controlled value, change callback, reading direction, keyboard activation mode and surface override. Both declare the same four component functions.
- **The two pairs without a shared declaration** are Data Table and Toast. The former illustrates the limitation of counting declarations, since Rust/UI uses re-exports. The latter really does have a different programming model.
- **The longest exact consecutive match was seven lines** after trimming indentation and excluding blank and full-line `//` comments. It spans the orientation enum and beginning of Separator in [Rust/UI][r:separator@5-14] and [ARIADYNE][a:separator@5-17]. Most long matches were short declarations, braces or component scaffolding. Exact-line comparison is sensitive to formatting and cannot determine provenance or semantic equivalence.

The counts below are files containing the indicated text at least once, restricted to those same 56 pairs.

| Source marker | Rust/UI | ARIADYNE | Why it is useful |
| --- | ---: | ---: | --- |
| `tw_merge!` | 53 | 0 | Rust/UI puts utility composition close to markup. |
| `extends = GlobalAttributes` | 0 | 56 | ARIADYNE systematically exposes native attribute extension points. |
| `dangerous_inner_html:` | 11 | 0 | Several Rust/UI overlays embed setup code in rendered output. This marker alone says nothing about input safety. |
| `web_sys::` | 2 | 36 | ARIADYNE has more direct browser bindings in these component files. |
| `use_drop(` | 0 | 20 | Explicit teardown occurs in more of ARIADYNE’s sampled components. |
| `#[test]` | 0 | 34 | Local unit tests are more common in the sampled ARIADYNE files. |

These are implementation fingerprints. A shared helper, framework primitive, external test, script or native element can supply equivalent behavior without matching a string. They measure neither defect rates nor code reuse. See the two [Rust/UI][r:mod] and [ARIADYNE][a:mod] module indexes and the reproduction notes below.

## 2. Where the code lives

### Rust/UI

1. The [root full-stack app][r:/Cargo.toml@2-60] composes configuration, domain code, routes and the registry. It pins Dioxus `0.7.9` with router and full-stack support. The reusable [registry manifest][r:/app_crates/registry/Cargo.toml] accepts `0.7`. The application’s server, storage and email dependencies should not be charged to a copied button.
2. The [registry crate][r:/app_crates/registry/src/lib.rs] groups UI, hooks, blocks, charts, demos and workflow examples. Its UI module list includes supporting modules such as date-picker state and sidenav. The directory also contains 317 `demo_*.rs` files. These include variants of the same concept.
3. The site connects Markdown, live examples and generated lookup tables. The [source map][r:/src/__registry__/source_map.rs] uses `include_str!` to expose actual Rust files. A developer can move from demo to component source without searching the repository.
4. A separate [CLI][r:/crates/ui-cli/Cargo.toml] and [client][r:/crates/ui-cli/src/shared/rust_ui_client.rs] consume registry artifacts. The [file writer][r:/crates/ui-cli/src/command_add/registry.rs@27-71] optionally applies RTL transforms, handles existing files and updates module declarations. The CLI also contains [MCP tooling][r:/crates/ui-cli/src/command_mcp/tools.rs]. The docs app, registry source and remote install artifacts can change independently.

### ARIADYNE

1. The [workspace][a:/Cargo.toml@1-21] separates `ariadyne-ui` from the gallery, docs shell and docs embed app. The library consumes Dioxus `0.7.10` with the library feature and a revision-pinned `dioxus-primitives`. A consumer chooses its renderer.
2. The [crate root][a:!lib@1-48] exposes `ui`, `blocks`, `theme`, `surface`, `motion` and `position`. Shared attribute merging, mount IDs and low-level form plumbing have restricted visibility. Users get `Controlled`, `AsChild`, `Slot` and `AriadyneStyles` as public building blocks.
3. [Cargo features][a:/crates/ariadyne-ui/Cargo.toml@15-53] control compiled families. `core` combines primitives and organisms. Overlays require primitives, charts bring overlays, effects require primitives, and WebGL adds effects and overlays. Default `full` enables all families. A small app must opt out of defaults to benefit from the split.
4. The [stylesheet loader][a:!styles@1-42] supplies a single bundle in full mode or ordered tier styles for partial builds. The [docs preview][a:/apps/docs/src/preview.rs@1-41] models selected controls, while the [embed application][a:/apps/docs-embed/src/main.rs@1-23] renders specimens. This gives examples an isolated environment and creates two build artifacts whose configuration must stay synchronized.

**Maintenance consequence.** Fixing Escape handling in ARIADYNE’s shared overlay stack can benefit many callers on their next dependency update. A regression there can affect several controls at once. A Rust/UI adopter can change one local dialog immediately, then owns the work of reconciling later fixes with their custom copy. Either approach can work. The right question is whether the application team or the library team should own long-term behavioral changes.

## 3. From documentation to an application

Rust/UI’s [installation guide](https://rust-ui.com/docs/components/installation) and [CLI guide](https://rust-ui.com/docs/components/cli) make the intended path easy to discover. Its source panels are particularly useful. ARIADYNE’s [README][a:/README.md@1-28] documents a Git dependency and a root style component. The [workspace manifest][a:/Cargo.toml@5-16] disables publishing and pins a Git dependency, which complicates adoption for teams requiring a published dependency graph. A pinned revision and lockfile are the reproducible option for the reviewed version.

### I checked the published artifacts separately

| Probe on 1 January 2027 | Result | What it establishes |
| --- | --- | --- |
| [Button](https://rust-ui.com/docs/components/button), [Dialog](https://rust-ui.com/docs/components/dialog), [Select](https://rust-ui.com/docs/components/select), [Data Table](https://rust-ui.com/docs/components/data-table), [Data Grid](https://rust-ui.com/docs/components/data-grid), [Input Phone](https://rust-ui.com/docs/components/input-phone), [AutoForm](https://rust-ui.com/docs/components/auto-form) | **7 of 7** contained a complete source panel matching the corresponding repository file after HTML decoding and trimming outer whitespace. | The sampled pages expose the reviewed Dioxus implementations. |
| [Form](https://rust-ui.com/docs/components/form) | **HTTP 500** on three requests in the review window. | The Form analysis below relies on source. The cause and duration of the page error are unknown. |
| [Dioxus registry tree](https://dioxus.rust-ui.com/registry/tree.md) and [main-site tree](https://rust-ui.com/registry/tree.md) | Both responded with 35 top-level hook records. The Dioxus document matched the [checked-in tree][r:/public/registry/tree.md] byte for byte. | The tree is narrower than the documentation catalog. |
| [History hook](https://dioxus.rust-ui.com/registry/styles/default/use_history.md) | HTTP 200. Markdown matched the checked-in artifact. Its Rust block differed in formatting from the current module. | A working hook download was available. |
| [Button](https://dioxus.rust-ui.com/registry/styles/default/button.md), [Select](https://dioxus.rust-ui.com/registry/styles/default/select.md), [Data Grid](https://dioxus.rust-ui.com/registry/styles/default/data_grid.md) install paths | HTTP 404 for these three paths on both hosts. | The specific paths built by the inspected Dioxus [framework selector][r:/crates/ui-cli/src/shared/framework.rs@12-31] and [registry client][r:/crates/ui-cli/src/shared/rust_ui_client.rs@7-18] did not return installable files. |

This is a concrete difference between discovering an example and installing it. I did not run a released CLI or test other versions, frameworks or fallback paths. The practical takeaway for ARIADYNE is to test the exact instructions a new user sees, in a clean application with the advertised features and assets. A demo running in the docs workspace can silently inherit providers, styles or scripts missing in a new project.

## 4. Visual design and theming

Rust/UI follows the [shadcn-inspired approach described by its maintainers][r:/README.md]. It has a restrained default canvas, utility-driven spacing, familiar rounded rectangles and strong customization at the call site. ARIADYNE inherits Cojeev’s warmer paper, more expressive type, pill controls and shaped surfaces. The strongest distinguishing feature is how those choices are carried through a complete application.

| Design decision | Rust/UI default | ARIADYNE default |
| --- | --- | --- |
| Light canvas and text | Neutral white `oklch(1 0 0)` background, near-black neutral primary | Paper theme, `#f8f6f1` canvas, white paper, `#26282d` text |
| Type | Inter sans stack | DM Sans for text, Bricolage Grotesque for display, separate mono stack |
| Corners | `0.625rem` base, `md` subtracts 2px | Named radii from 4px through a 40px frame and 999px pill, with role-aware overrides |
| Small / regular / large button | `h-8` / `h-9` / `h-10`, nominally 32 / 36 / 40px | `--ctl-sm/md/lg` resolve to 32 / 40 / 48px |
| Regular text button | `px-4`, `rounded-md`, small shadow, special direct SVG padding | 20px horizontal padding, pill radius, surface and shape overrides |
| Customization point | Merge caller-supplied utilities with variant and size classes | Choose typed props, scoped theme and geometry, then extend attributes or CSS |

Values come from [Rust/UI tokens][r:/tailwind.css@51-83], [radius aliases][r:/tailwind.css@188-209], [Button classes][r:button@29-89], [ARIADYNE tokens][a:/crates/ariadyne-ui/styles/tokens.css@1-175] and [button CSS][a:/crates/ariadyne-ui/styles/button.base.css@1-45]. Pixel conversions for Tailwind assume its standard quarter-rem spacing and a 16px root. These are declared defaults. Inheritance, viewport, user zoom, overrides and the loaded font can change rendered dimensions.

**What a user would notice.** Four stacked regular buttons take 16px more vertical space in ARIADYNE before gaps. A Rust/UI layout can feel more compact without any adjustments. ARIADYNE has room for expressive contours and touch surfaces, but dense tables and toolbars need deliberate spacing. A compact presentation preset is a better way to explore that trade-off than retuning every primary button.

### Two different kinds of theme flexibility

- **Rust/UI makes the initial design easy to transfer.** Its [customizer][r:/src/domain/create/components/customizer.rs@13-50] derives CSS and a preset string from theme, radius, color theme and font. The [preset codec][r:/src/domain/create/preset.rs] handles round trips. Designers can communicate a compact choice, and developers can own the resulting CSS. A utility override is fast for a bespoke screen. Widespread local overrides make later global changes harder to predict.
- **ARIADYNE makes runtime variation a library concern.** A [theme specification][a:!theme/spec@224-275] describes variants. The [resolver][a:!theme/resolve@415-461] exposes CSS, role groups, contrast checks and diagnostics. [ThemeScope][a:!theme/scope@149-311] derives effective palette, mode, density, motion and surface from local and parent state. [Preset selection][a:!theme/preset_selection] can persist a named presentation choice without freezing inherited axes. These are useful when a compact inspector and an expressive dashboard share a page.
- **Geometry is a real API in ARIADYNE.** The [surface resolver][a:!surface@444-589] handles different corner treatments, role-specific limits, motion compatibility and bridging surfaces across portaled overlays. This creates testing obligations for clipping, focus rings, content clearance and changes of scope. A CSS radius alone cannot describe all of these contracts.

**Motion.** Rust/UI’s [Animate family][r:animate] packages CSS effects, scroll timelines and grouped items. [Pressable][r:pressable] is a small wrapper that toggles scale on pointer changes. ARIADYNE [shares flow, morph, positioning and motion policy][a:!motion/mod@1-48] and offers a [foreground priority mechanism][a:!motion/browser/priority] for yielding decorative work. That is a useful advantage when many moving parts share the screen. It costs more code and lifecycle coordination. The easiest Rust/UI motion wins to adopt are discoverable recipes for common effects and a predictable reduced-motion result for each.

## 5. How the same control behaves

### Button and composition

[Rust/UI Button][r:button@4-117] maps variant and size enums into class strings. It offers success, warning, destructive and link treatments, several icon sizes, an optional string button type and direct pointer callbacks. Passing `href` selects a router `Link`. The link branch forwards a smaller set of props than the native button branch. An adopter relying on disabled navigation or pointer callbacks should check that branch explicitly.

[ARIADYNE Button][a:button@80-173] models the native type, loading, custom progress content, dimensions, shape and `AsChild`. It marks busy state, keeps loading readable and guards activation, including default navigation on a slotted link. The [attribute merger][a:!attributes@1-26] combines classes, filters absent optional attributes and specifies listener ordering. This is powerful, but consumers must understand how their handler composes with internal behavior.

**Verdict.** Rust/UI has the friendlier color-variant and icon-size menu for everyday applications. ARIADYNE has the more explicit action contract for asynchronous work. Add a concise ARIADYNE example covering an icon-only button, a busy submit and a disabled link before considering more variants.

### Select and controlled state

| Stage | Rust/UI | ARIADYNE |
| --- | --- | --- |
| Initialize | `default_value` seeds a signal, context shares state, `on_change` reports the selection. | Both `value` and `open` support external ownership and initial defaults. |
| Open and place | A setup script finds the trigger and content by ID, maintains a local open flag, checks available vertical space and handles outside clicks and Escape. | Rust state coordinates trigger, items and a shared positioning/layer system. |
| Choose | Option click updates the signal and calls the handler. The list and options expose roles and selected state. | Explicit directional navigation, enabled-item search, typeahead, selection callbacks and form integration. |
| Host application concern | Keep local script state and reactive state aligned during remounts and parent updates. | Choose controlled or uncontrolled ownership and update controlled values when callbacks arrive. |

Sources are [Rust/UI Select][r:select@30-75], [content setup][r:select@103-197], [options][r:select@205-259], [ARIADYNE Select][a:select@622-758] and [Controlled][a:!controlled@1-34]. A concrete difference is clearing selection from a parent. In ARIADYNE an explicitly supplied `None::<String>` is a controlled empty value. Omitting the prop grants the child local ownership. Rust/UI’s reviewed Select exposes an initial value and a change callback.

**Mount identity matters.** Rust/UI’s [ID helper][r:#use_random] hashes an incrementing process-level counter. Select calls it in the render body. Dialog stores a different counter-derived ID with `use_hook`. ARIADYNE’s [mount helper][a:!id@1-34] allocates once per mount from a render-tree-local counter. This avoids tying one tree’s sequence to another’s. Matching render order is still important for hydration. A useful regression case for either library is a parent rerender while the menu is open, followed by Escape and reopen.

### Dialog, Sheet and layered interaction

[Rust/UI Dialog][r:dialog@88-177] renders a panel and backdrop, finds them from an injected script, changes state attributes and pointer events, and listens for trigger, close, backdrop and Escape events. Its [host app][r:/src/main.rs@335-350] initializes the richer [global scroll-lock bridge][r:#use_scroll_lock@90-125]. Copying the dialog in isolation loses that integration unless the consumer includes it.

The inspected dialog body does not show a Tab trap, focus restoration, title/description association, or a matching removal for the document key listener. That makes nested dialogs, route changes and repeated mounts important acceptance cases. External code could change the result. This review did not establish a live accessibility failure.

[ARIADYNE Dialog][a:dialog@313-394] delegates to a [shared modal lifecycle][a:modal_shared@71-190]. The latter coordinates top-layer order, captures the opener, focuses content, restores on close or unmount and registers the topmost dismissible layer. Its [scroll guard][a:!motion/browser/overlay@137-186] records prior body styles, increments a count and restores when the last owner releases. Trigger and content communicate through ARIA IDs. Sharing the lifecycle is valuable precisely because the difficult case is a menu inside a modal inside another workflow.

**Acceptance test.** Open a dialog from a scrolled page, open a nested select, press Escape once, then Tab and Shift+Tab. Only the select should close. Close the dialog, verify prior focus and scroll, then unmount while open and repeat. Also try a missing trigger, a second simultaneous instance and a non-default theme scope.

### Combobox, radio groups and notifications

- **Combobox.** The [Rust/UI demo][r:~demo_combobox] combines Command, Popover and a local language enum. It is an effective lesson in composition. [ARIADYNE’s input][a:combobox@746-863] connects autocomplete, expanded state, list ID and active descendant within a dedicated compound widget. A migration should check typing, clearing, no results and focus after selection.
- **Radio.** Rust/UI has both a [signal-backed radio group][r:radio_button] and [segmented labels around native radios][r:radio_button_group]. The latter fixes the input name to `radio`. Two groups sharing a form deserve a specific independence check. [ARIADYNE RadioGroup][a:radio_group@109-151] exposes group ownership, name and orientation. Its grouped API can cover much of the need with an additional example.
- **Toast.** Rust/UI provides a compact [imperative helper][r:toast@29-57] that drives the [JavaScript toast implementation][r:/public/app_components/toast.js]. ARIADYNE exposes [announcement, lifetime and gesture types][a:toast@87-212] and [provider and viewport components][a:toast@321-405]. Rust/UI is easy to call from an action. ARIADYNE gives explicit policy for duration, pause and interaction. A concise convenience recipe would lower the entry cost.

## 6. Forms, tables and editable grids

### Form is a real difference. AutoForm is a different question.

Rust/UI has a [generic form hook][r:#use_form] with string-keyed values, errors and touched fields. [FormProvider, FormField, FormInput and FormError][r:form] connect it to components. This gives application authors a place to coordinate a multistep or settings form instead of rebuilding shared state per screen.

There are limits in the reviewed [conversion path][r:#use_form@98-154]. It starts from a default serialized value, skips empty inputs, attempts integer and floating-point conversion ahead of strings, then deserializes. `validate_and_get` calls the mapper. This is a reason to test postal codes with leading zeroes, optional empty values, decimals, booleans and server errors before depending on it for domain validation.

ARIADYNE’s [Field family][a:field@115-285] handles labels, control descriptions and errors. Its [internal form module][a:!form] handles native association and cancellable reset. The [wizard block][a:%form_wizard] handles progress, review and error presentation. Together they cover important pieces. They do not constitute a public generic form-state hook.

**Correction to the earlier proposal.** The Dioxus [AutoForm implementation][r:auto_form] wraps children and forwards submission. The [demo][r:~demo_auto_form] supplies a submit button and static output text. The repository’s separate [derive macro][r:/crates/autoform/src/lib.rs@250-272] generates Leptos view code. A schema- or derive-generated ARIADYNE form would be a new product capability. It is unnecessary for matching this particular Dioxus component.

### Data Table and Data Grid solve different problems

| Capability | Rust/UI | ARIADYNE |
| --- | --- | --- |
| Conventional record listing | [Data Table][r:data_table] re-exports Table parts with different names. Its [demo][r:~demo_data_table] owns interactive state and data transforms. | [DataTable][a:data_table@348-399] takes rows, typed column callbacks, filters, sort and pagination inputs. [Helpers][a:data_table@195-327] handle ordering, bounds and empty recovery. |
| Long lists | [VirtualizedGrid and VirtualFor][r:data_grid@288-363] compute and render a visible row range from context. | [Virtual window helpers][a:%virtual_table@31-161] expose start/end, overscan, keyboard index and scroll calculations. [Viewport][a:%virtual_table@504-579] and row/cell parts support reusable shells. |
| Spreadsheet behavior | [Column traits and pinning][r:data_grid@45-215], [selection hooks][r:#use_data_grid_state], [cell editing][r:#use_cell_edit] and a [multi-part example][r:~demo_data_grid] provide a substantial foundation. | General table and windowing foundations exist. I found no comparable public edited-cell, pinned-column and range-selection system. |
| Integration burden | The application assembles traits, hooks, editing policy, toolbar and rendering. | The high-level table centralizes common operations. A spreadsheet would require new interaction and focus contracts. |

**Where Rust/UI leads most clearly.** A user selects cells, pins a column and edits a value. These actions require shared row and column identities, selection state and an editing lifecycle. Rendering fewer rows addresses only the rendering portion. Neither the [row window][r:data_grid@337-362] nor the separate [uniform item-grid hook][r:#use_grid_virtual_scroll@13-49] is sufficient evidence of horizontal column virtualization in a spreadsheet. Treat that as a requirement to evaluate.

**Recommended boundary.** Retain `DataTable` for ordinary records. Prototype grid state independently of DOM rendering. Start with stable row and column IDs, active cell, selection range, edit begin/commit/cancel and focus when a row leaves the window. Then add pinned columns and range operations. Verify one editable grid with sorting, scrolling, validation errors and keyboard navigation together before promising a scale or latency target.

## 7. Hooks and browser integration

The [public hooks index](https://rust-ui.com/docs/hooks) features **nine** topics. The [registry exports 35 hook modules][r:#mod], including focused helpers for grids, editing, dates, scroll, workflow state and navigation. ARIADYNE distributes hooks by responsibility. The public API includes [motion hooks][a:!motion/mod@23-47], [theme hooks][a:!theme/scope@74-84] and component-specific helpers. A missing hooks landing page makes existing functionality harder to find.

| Rust/UI topic | What the source does | ARIADYNE position and recommended response |
| --- | --- | --- |
| [Copy Clipboard][r:#use_copy_clipboard] | Returns a copy function and transient copied flag. It sets the flag after dispatching the write without awaiting its result. | The [internal clipboard helper][a:!motion/browser/clipboard@1-35] awaits success and has fallback handling. [CopyButton][a:code_block@40-72] offers a UI. Expose result, failure and reset behavior in a public hook. |
| [History][r:#use_history] | Maintains a URL stack, back/forward state, URL replacement and keyboard shortcuts. | A useful pattern for a configurator. Keep app navigation, text editing and undoable model state separate. Avoid taking global shortcuts by default. |
| [Horizontal Scroll][r:#use_horizontal_scroll] | Tracks start, middle and end. Supplies a scroll callback and delayed updates. | [ScrollArea][a:scroll_area] covers a component-level need. Extract a smaller public hook if multiple carousels or tabs need the same edge logic. Test RTL and resizing. |
| [Is Mobile][r:#use_is_mobile] | A convenience wrapper around a viewport query up to 767px. | Offer an optional breakpoint helper over a general query API. Viewport width alone cannot determine touch capability. |
| [Lock Body Scroll][r:#use_lock_body_scroll] | Sets body overflow from a boolean signal. The application also has a separate [scroll manager][r:#use_scroll_lock]. | **Already public** as [`motion::use_scroll_lock`][a:!motion/hooks@568-580]. Document its guard, nested ownership and restoration behavior. |
| [Locks][r:#use_locks] | Tracks which theme-builder parameters must survive randomization. | Useful inside a future interactive preset editor. No general synchronization or concurrency feature is implied. |
| [Media Query][r:#use_media_query] | Starts false, evaluates `matchMedia` on WASM and registers a change listener. The inspected hook uses `forget` on the closure. | A genuine reusable gap. Define the server value, query replacement, subscriber lifetime and cleanup before exposing it. |
| [Press Hold][r:#use_press_hold] | Exposes pointer-driven progress, holding state and a timed callback, used by [Button Action][r:button_action]. | A meaningful addition beyond [press animation][a:!motion/hooks@115-128]. Include cancellation, disabled changes, keyboard and touch paths, progress announcements and unmount cleanup. |
| [Random][r:#use_random] | Generates counter-derived IDs and view-transition names. | [Mount IDs][a:!id] already cover internal identity. If exposed, document them as stable component IDs with a defined lifetime. |

**The most useful transfer is discoverability.** A hooks page organized around tasks such as copying, media queries, overlay placement and scroll locking can link to the actual exported symbols, target support and lifetime rules. It would also make clear which low-level functions are intentionally private.

## 8. Blocks, charts and workflows

### Layouts versus application behavior

Rust/UI’s [block source index][r:%mod] contains 31 numbered designs across six advertised families, plus supporting modules. ARIADYNE’s [eight catalog block entries][a:/apps/docs/src/inventory.rs@59-408] draw on [seven public block modules][a:%mod@1-45]. Their units differ. An individual Rust/UI layout and a reusable ARIADYNE workflow shell represent different amounts of application logic.

| Rust/UI family | Designs | What ARIADYNE can do now | What would close the practical gap |
| --- | ---: | --- | --- |
| [Login](https://rust-ui.com/blocks/login) | 4 | [LoginBlock][a:%login] includes validation, password display state, authentication states and redacted credential debug output. | Offer split, single-card and provider-button compositions with caller-supplied actions. |
| [Sidenav](https://rust-ui.com/blocks/sidenav) | 11 | [Sidebar][a:sidebar] and navigation components provide the parts. | Ship working compositions with search, collapsible groups, icon-only mode, inset layout and a right-side variant. Demonstrate narrow screens and focus return. |
| [Headers](https://rust-ui.com/blocks/headers) | 1 | Navigation and [scroll effects][a:scroll_reveal] can supply pieces. | Show a sticky responsive header, active link and reduced-motion behavior. |
| [Footers](https://rust-ui.com/blocks/footers) | 5 | Standard fields, buttons and layout components. | Provide newsletter, CTA, language and status layouts with local example state. |
| [FAQ](https://rust-ui.com/blocks/faq) | 3 | [Accordion][a:accordion] and in-page navigation. | Show a numbered grid, sticky index and deep-linkable questions. |
| [Integrations](https://rust-ui.com/blocks/integrations) | 7 | Icons, artwork and optional effects offer visual building blocks. | Publish logo-grid, connected and animated layouts with static fallbacks. These demos do not provide service connectors. |

Rust/UI’s [first login layout][r:%login01] is easy to repurpose. Its block pages mark some install commands as forthcoming. ARIADYNE has a different strength in [order calculation and submit guards][a:%order], [records and capacity views][a:%resources], [dashboard metrics][a:%dashboard] and [virtualized lists][a:%virtual_table]. These run on the primitives tier with richer controls supplied through slots or callbacks. A caller can keep authentication, persistence, networking and domain rules outside the visual layer.

### The word “workflow” hides a major product difference

Rust/UI has a [node and edge state model][r:#use_workflow] with selection, connecting, dragging, snapshots, undo and redo. Its [workflow canvas][r:workflow] and [numbered examples][r:/app_crates/registry/src/workflows/mod.rs] sit beyond the 80-page catalog. This is a meaningful advantage for automation editors and visual pipelines. ARIADYNE’s workflow examples guide people through tasks such as reviewing an order or editing a resource. [Swapy][a:swapy] can reorder cards. Neither a wizard nor card reordering supplies a general graph editor. Evaluate an editor separately if users actually need node authoring.

### Both have charts, with very different rendering dependencies

Rust/UI’s [AreaChart][r:charts] supplies serialized series and options through DOM data attributes. Its [initializer][r:/public/app_components/chart_init.js] binds charts to ApexCharts. The [site explicitly loads the assets][r:/src/main.rs@49-65] and the [example catalog][r:/app_crates/registry/src/charts/mod.rs] offers several chart families. This is a pragmatic route to a mature chart renderer. A copied component must bring its runtime and initializer and account for their packaging and licensing.

ARIADYNE’s [Cartesian renderer][a:chart_cartesian] uses [Rust geometry][a:chart_geometry], theme roles, tooltip formatting and mark animation. [AreaChart][a:area_chart@30-65] exposes keyboard inspection and an optional table. [Circular charts][a:chart_circular] follow their own shared rendering path. This gives ARIADYNE control over semantics and styling at the price of maintaining scales, labeling, clipping and interaction itself.

ARIADYNE also invests in [shader rendering][a:living_shader], [animated presence][a:presence] and typography and background effects. This breadth is relevant to a creative or branded app. It has little bearing on whether a business user can edit a grid, attach a file or finish a form.

## 9. Quality, platforms and cost

| Question | Rust/UI evidence | ARIADYNE evidence | Judgment |
| --- | --- | --- | --- |
| What is checked on changes? | [PR workflow][r:/.github/workflows/code-check.yml] runs typo, formatting and Clippy checks. [Playwright workflow tests][r:/e2e/tests/components/workflow.spec.ts] and [date picker tests][r:/e2e/tests/components/date_picker_navigation.spec.ts] exist separately. | [CI][a:/.github/workflows/ci.yml] defines tier checks, docs builds, root and Pages smoke, performance, gallery and hydration jobs. [Snippet validation][a:/tools/check-displayed-snippets.sh] compiles exported examples. | ARIADYNE shows broader automated evidence in its main checked-in workflow. Test execution outside these workflows is unknown. |
| How are layout and accessibility issues caught? | Semantic native controls in several components, ARIA attributes, focus styling and focused examples. Some complex behaviors depend on scripts and host setup. | Shared overlay lifecycle, form association, keyboard logic, [browser scenarios][a:/tools/smoke/scenarios.mjs] and [verification procedure][a:/docs/DEVELOPER_WORKFLOW.md]. | ARIADYNE has more explicit contracts in the reviewed complex controls. Neither library earns a blanket accessibility certification from source inspection. |
| How portable is it? | [Desktop release workflow][r:/.github/workflows/desktop-release-dx.yml], [Android notes][r:/README_ANDROID.md] and [desktop feature][r:/Cargo.toml@172-176] and [iOS bundle configuration][r:/Dioxus.toml@1-26]. Some hooks are WASM-specific. | Native and WASM checks, hydration specimens and browser-oriented interactions. [Motion hooks][a:!motion/mod@1-8] document resting output outside WASM. | Rust/UI has more packaging guidance. Compiling on a host or rendering HTML cannot demonstrate mobile interaction quality. |
| What affects bundle size? | Copied modules, required helpers, their Cargo dependencies, generated CSS, icons and any external renderer. | Selected Cargo features, CSS tier assets, renderer, used code, fonts and optional WebGL. [Consumer measurement tooling][a:/tools/wasm-budget.mjs] exists. | There is no measured winner. A documentation site carries costs a minimal app may never incur. |

### Risks each design hands to consumers

**Rust/UI** — Confirm the install artifact exists and includes every helper and required stylesheet. Review scripts that register on the document and globals like `window.ScrollLock`. Test them with the application’s script policy, route transitions, multiple independent instances and hydration. A locally edited copy also needs a way to reconcile upstream improvements. The CLI’s [diff functionality][r:/crates/ui-cli/src/command_diff/_diff.rs] is a useful pattern.

**ARIADYNE** — The full default, Git pin, feature combinations, shared runtime and separate docs binaries make build and upgrade behavior harder to explain. A small styling change can affect nested scopes and portaled controls. Extend the [existing workflow][a:/docs/DEVELOPER_WORKFLOW.md] with a clean consumer example, a clear feature selector and visible dependency requirements for each page. Keep the primitives-only path usable without optional graphics.

**Performance comparison worth running.** Use the same content, renderer, optimization policy, target browser and hardware. Measure a basic form, nested modal/select and a fixed-size records table separately. Include all required CSS, fonts and scripts. Record cold and warm builds, compressed transfer, time to first usable control, interaction latency, dropped frames and retained listeners after repeated mount/unmount cycles. Compare ARIADYNE’s smallest valid feature set and full default separately. Repeat on a constrained mobile device and with reduced motion. No speed, memory or package-size ranking is inferred here.

## 10. Component crosswalk

### The 57 identical slugs

Each entry below is a catalog match. The right-hand column gives a useful migration check for each family. These are test suggestions. The source review above goes deeper on representative controls.

| Group | Shared catalog entries | Check before substituting |
| --- | --- | --- |
| Structure | Accordion, Aspect Ratio, Card, Carousel, Collapsible, Scroll Area, Separator | Which element owns overflow, focus, height and nested state? |
| Actions | Button, Button Group, Toggle Group | Check button type, disabled state, busy actions and focus movement. |
| Entry | Checkbox, Date Picker, Dropzone, Field, Input, Input Group, Input OTP, Label, Slider, Switch, Textarea | Check controlled values, association, native submission, reset, paste, file rejection and invalid states. |
| Selection | Combobox, Command, Multi Select, Select | Compare filtering, keyboard navigation, no-results state, portals and clearing. |
| Navigation | Breadcrumb, Dropdown Menu, Menubar, Navigation Menu, Pagination, Tabs | Check links versus actions, current item, roving focus and direction. |
| Overlays | Alert Dialog, Context Menu, Dialog, Drawer, Hover Card, Popover, Sheet, Tooltip | Check nested Escape, focus return, scroll ownership, touch activation and labeling. |
| Display | Avatar, Badge, Data Table, Empty, Item, Kbd, Table | Confirm the data model, fallbacks, interactive descendants and where sorting or filtering lives. |
| Conversation | Attachment, Bubble, Marker, Message | [Rust/UI Attachment][r:attachment] has media, state, trigger and group parts. [ARIADYNE Attachment][a:attachment] emphasizes file metadata and actions. Marker variants differ as well. |
| Feedback | Alert, Progress, Skeleton, Spinner, Toast | Check announcement timing, indefinite progress, lifetime and motion preferences. |
| Presentation | Marquee, Theme Toggle | Check pause behavior, inherited theme, persistence and reduced motion. |

### The 23 Rust/UI names without an exact ARIADYNE slug

The first column links to the Rust/UI implementation. The last column is an engineering recommendation. **Reuse** means an existing export or recipe can address the common need. **Extend** means a meaningful part is absent or the interaction differs. **Build** identifies a distinct reusable capability. **Defer** means the reference alone gives insufficient reason to add a public API.

| Rust/UI | Evidence and closest ARIADYNE capability | Recommendation |
| --- | --- | --- |
| [Animate][r:animate] | Variants for hover, entry and scroll. [MotionSurface and MotionPresence][a:presence@500-567] plus Scroll Reveal cover common effects. | Reuse. Publish a small recipe set. |
| [Animate Group][r:animate@232-261] | Group and item wrappers share the Animate module. [Flow group][a:!motion/hooks@120-137] is a lower-level hook. | Reuse. Show staggered entry, reorder and reduced motion. |
| [Auto Form][r:auto_form] | Dioxus form shell with children and submit handling. A native form plus Field covers this narrow contract. | Defer generation. Treat derive or schema support as its own decision. |
| [Bottom Nav][r:bottom_nav] | Root, grid, label and current-page button. [ActionDock][a:action_dock] is a nearby composition with different semantics. | Build a mobile navigation pattern with links, current state and safe-area handling. |
| [Button Action][r:button_action] | Timed hold confirmation with visible progress. ARIADYNE Button already handles busy and disabled state. | Build one reusable hold interaction plus a button example. |
| [Callout][r:callout] | Default, informational and warning variants overlap [Alert][a:alert@12-27]. | Reuse. Show non-urgent inline guidance without an unnecessary live announcement. |
| [Card Carousel][r:card_carousel] | A particular card frame, overlay and navigation treatment. [Carousel][a:carousel] and Card supply the foundations. | Reuse. Include touch and keyboard alternatives to hover controls. |
| [Chips][r:chips] | Checkbox-backed wrapping labels. [AppliedFilters][a:applied_filters] removes active criteria. [ToggleGroup][a:toggle_group] supports toggling. | Reuse. Distinguish selection from removing an existing filter. |
| [Data Grid][r:data_grid] | Editable and pinnable columns with range-selection helpers. DataTable and VirtualTable cover read-oriented cases. | Build a separate editable grid after validating the state model. |
| [Direction Provider][r:direction_provider] | [DirectionProvider][a:direction@54-96] is already exported under `direction` and supplies subtree direction. | Reuse. Add a search alias and an RTL overlay example. |
| [Drag and Drop][r:drag_and_drop] | Document-level drag events move DOM children vertically. [Swapy][a:swapy] reconciles keyed card order and supports keyboard reordering. | Extend only for a concrete missing interaction such as cross-list transfer. |
| [Form][r:form] | Shared form context, field state, errors and touched tracking. Field and form reset helpers cover part of the contract. | Build public form state with explicit parsing, validation and reset rules. |
| [Image][r:image] | Requires dimensions and alternative text, supports loading, decoding, priority, responsive sources and sizes. | Reuse native `img` in a documented recipe. Consider a wrapper if repeated policy warrants it. |
| [Input Phone][r:input_phone@330-396] | Country metadata, dial-code selection, digit limits and formatting. [Country selector and input][r:input_phone@455-531] combine multiple controls. | Build if international entry is a target. Define metadata updates and separate formatting from number validation. |
| [Input Prompt][r:input_prompt] | Light composer parts with a signal, Enter to submit and Shift+Enter for a newline. [TextareaComposer][a:textarea@184-234] and [AgentChatComposer][a:agent_chat@527-572] already exist. | Reuse. Show a standalone composer and retain the [IME composition guard][a:agent_chat@665-692]. |
| [Mask][r:mask] | Directional gradient edges. [ImageMasking][a:image_masking] clips an image to a shape. | Extend the scroll or media examples with edge fades if needed. These are different effects. |
| [Pressable][r:pressable] | Pointer scale feedback. ARIADYNE’s [press hook][a:!motion/hooks@115-128] already supplies visual feedback. | Reuse on semantic buttons or links. |
| [Radio Button][r:radio_button] | A group with selectable radio-role items. [RadioGroupItem][a:radio_group@362-394] supplies the item API. | Reuse. Show selection, disabled items and labels. |
| [Radio Button Group][r:radio_button_group] | Segmented visual treatment around native inputs. ARIADYNE has orientation, group names and items. | Reuse. Add a segmented form example and verify independent groups. |
| [Shimmer][r:shimmer] | The wrapper emits loading, color, duration and radius attributes. [SkeletonGroup and AsyncContent][a:skeleton@218-298] provide loading composition. | Defer another component. Automatic child-shape inference was not established from this wrapper. |
| [Status][r:status] | A compact status dot with named states. [Badge][a:badge] and status color roles provide a starting point. | Reuse. Pair a dot with text and check contrast. |
| [Stepper][r:stepper@57-132] | Oriented step items, disabled states and triggers. [StepIndicator][a:%form_wizard@107-155] is a progress display. | Extend with optional navigation, guard callbacks and focus rules where a wizard needs it. |
| [Toolbar][r:toolbar] | Toolbar, list, links, separator and pressed toggle items. [DashboardToolbar][a:%dashboard@150-190] is layout-specific. | Build a general action group with an accessible name, orientation and keyboard movement. |

## 11. What to do next

The [consumer release criteria](#reusing-components-in-another-application) come first, including an [optional Tailwind interoperability trial](PHASE_11.md#tailwind-css-4). The six recommendations below record the original research order. The [eight Phase 11 priorities](PHASE_11.md#expansion-after-the-first-consumer) set the delivery order, bring the visual theme studio forward, group the practical controls together and add a scoped workflow editor prototype.

| Order | Deliverable | Why now | Acceptance example |
| --- | --- | --- | --- |
| 1 | Improve the path from docs to a working application | Much of the apparent gap is discovery. | A developer can find Direction Provider, Copy, Prompt and scroll lock, see required features and providers, follow an implementation link and compile the example in a fresh consumer. |
| 2 | Publish reusable recipes and layouts | Fastest way to capture the value of the block library. | A responsive dashboard with sidebar, mobile navigation and login layouts works with keyboard, touch and an alternate theme. Application callbacks own external actions. |
| 3 | Expose a focused group of browser hooks and a general toolbar | These support several other components. | Media-query subscriptions clean up on changes and unmount. Copy reports denied access. Hold cancels on interruption and offers a keyboard path. Toolbar focus skips disabled items. |
| 4 | Add form state before generation | Shared field values, errors and reset semantics solve a real need. | A two-step form preserves `00123` as text, keeps empty optional fields distinct, surfaces server errors and resets predictably. Phone formatting uses documented metadata. |
| 5 | Prototype the editable grid as a separate capability | Highest engineering upside and largest interaction risk. | A keyboard user can edit, cancel, sort and scroll while retaining the intended row ID. Pinned headers and cells stay aligned. Measure with representative data. |
| 6 | Make theme handoff portable | Builds on ARIADYNE’s distinctive runtime. | A supported preset round-trips through an export, resolves in a clean app and reports invalid or unsupported values. |

**Keep** the feature-tier model, accessible interaction contracts, Cojeev attribution, independent ARIADYNE identity and Rust-first chart and motion layers. **Borrow** full-layout examples, source visibility, focused hooks and easy theme sharing. **Defer** a second distribution system, a new styling framework and general form generation until a user workflow warrants their ongoing cost. Decide on a public graph editor after the [prototype](PHASE_11.md#8-visual-workflow-editor).

## 12. Evidence and limits

- **Revisions.** [Rust/UI `18f42479`](https://github.com/rust-ui/ui/tree/18f42479157f57815b716ad6a01f380a7bb561ca) and [ARIADYNE `d2cc3e7f`](https://github.com/runinit/ariadyne-ui/tree/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf). The second is the published main revision checked for this review. The earlier proposal used local `2a9e80b6`. Source links are pinned so later branch changes do not silently change the evidence.
- **Catalog reproduction.** Take the unique component links from Accordion through Tooltip in the Dioxus sidebar. Take the keys from ARIADYNE’s inventory JSON and the names of extension entries whose module path is `ariadyne_ui::ui`. Compare literal lowercase hyphenated slugs. Count the other eight extension entries as blocks. No fuzzy matching, Leptos entries, snippets, variants or roadmap items enter the 80 versus 187 measurement.
- **Source sample reproduction.** Convert each shared slug’s hyphens to underscores and look up `<slug>.rs` in `app_crates/registry/src/ui` and `crates/ariadyne-ui/src/ui`. Exclude the one unmatched file pair, Combobox. Count files containing each listed literal marker once per marker. Helpers outside those files and integration tests remain outside this count.
- **Name and line reproduction.** In each file, collect unique matches for `^pub fn (\w+)` in multiline mode. Sum set sizes and intersections within each pair. For the line comparison, trim both ends of each line, drop empty and `//`-prefixed lines, then compare contiguous windows within each pair. One pair shared a seven-line window. None shared an eight-line window.
- **Published probes.** All requests were read-only. Compare decoded text in each documentation page’s `pre` elements to the corresponding source file, trimming leading and trailing whitespace. Registry URLs follow the inspected Dioxus client. Availability can change independently of these commits.
- **Boundaries.** The consumer checks above exercised Tabs and the ARIADYNE README. Other component comparisons are based on source inspection and live documentation and artifact checks. I did not run the Rust/UI CLI, either full documentation build, assistive-technology or device tests, hosted CI or comparative performance benchmarks. The migration checks are proposed tests.
- **Provenance.** [Rust/UI’s license][r:/LICENSE] names Max Wells. [ARIADYNE’s license][a:/LICENSE] and [Cojeev notices][a:/NOTICES.txt] preserve their own attribution. Both root licenses are MIT. Check third-party scripts, icons, fonts and assets separately before reuse. This report imports no implementation or assets.

[a:!attributes@1-26]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/attributes.rs#L1-L26
[a:!controlled@1-34]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/controlled.rs#L1-L34
[a:!form]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/form.rs
[a:!id]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/id.rs
[a:!id@1-34]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/id.rs#L1-L34
[a:!lib@1-48]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/lib.rs#L1-L48
[a:!motion/browser/clipboard@1-35]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/browser/clipboard.rs#L1-L35
[a:!motion/browser/overlay@137-186]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/browser/overlay.rs#L137-L186
[a:!motion/browser/priority]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/browser/priority.rs
[a:!motion/hooks@115-128]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/hooks.rs#L115-L128
[a:!motion/hooks@120-137]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/hooks.rs#L120-L137
[a:!motion/hooks@568-580]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/hooks.rs#L568-L580
[a:!motion/mod@1-48]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/mod.rs#L1-L48
[a:!motion/mod@1-8]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/mod.rs#L1-L8
[a:!motion/mod@23-47]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/motion/mod.rs#L23-L47
[a:!styles@1-24]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/styles.rs#L1-L24
[a:!styles@1-42]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/styles.rs#L1-L42
[a:!surface@444-589]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/surface.rs#L444-L589
[a:!theme/preset_selection]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/theme/preset_selection.rs
[a:!theme/resolve@415-461]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/theme/resolve.rs#L415-L461
[a:!theme/scope@149-311]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/theme/scope.rs#L149-L311
[a:!theme/scope@74-84]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/theme/scope.rs#L74-L84
[a:!theme/spec@224-275]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/theme/spec.rs#L224-L275
[a:%dashboard]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/dashboard.rs
[a:%dashboard@150-190]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/dashboard.rs#L150-L190
[a:%form_wizard]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/form_wizard.rs
[a:%form_wizard@107-155]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/form_wizard.rs#L107-L155
[a:%login]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/login.rs
[a:%mod@1-45]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/mod.rs#L1-L45
[a:%order]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/order.rs
[a:%resources]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/resources.rs
[a:%virtual_table]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/virtual_table.rs
[a:%virtual_table@31-161]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/virtual_table.rs#L31-L161
[a:%virtual_table@504-579]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/blocks/virtual_table.rs#L504-L579
[a:/.github/workflows/ci.yml]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/.github/workflows/ci.yml
[a:/Cargo.toml@1-21]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/Cargo.toml#L1-L21
[a:/Cargo.toml@5-16]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/Cargo.toml#L5-L16
[a:/LICENSE]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/LICENSE
[a:/NOTICES.txt]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/NOTICES.txt
[a:/README.md@1-28]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/README.md#L1-L28
[a:/README.md@5-40]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/README.md#L5-L40
[a:/apps/docs-embed/src/main.rs@1-23]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/apps/docs-embed/src/main.rs#L1-L23
[a:/apps/docs/src/inventory.rs@59-408]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/apps/docs/src/inventory.rs#L59-L408
[a:/apps/docs/src/inventory.rs@59-409]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/apps/docs/src/inventory.rs#L59-L409
[a:/apps/docs/src/preview.rs@1-41]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/apps/docs/src/preview.rs#L1-L41
[a:/crates/ariadyne-ui/Cargo.toml@15-53]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/Cargo.toml#L15-L53
[a:/crates/ariadyne-ui/styles/base.css@4-15]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/styles/base.css#L4-L15
[a:/crates/ariadyne-ui/styles/button.base.css@1-45]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/styles/button.base.css#L1-L45
[a:/crates/ariadyne-ui/styles/preflight.css@9-39]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/styles/preflight.css#L9-L39
[a:/crates/ariadyne-ui/styles/tokens.css@1-175]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/styles/tokens.css#L1-L175
[a:/docs/DEVELOPER_WORKFLOW.md]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/docs/DEVELOPER_WORKFLOW.md
[a:/docs/inventory.json]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/docs/inventory.json
[a:/tools/check-displayed-snippets.sh]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/tools/check-displayed-snippets.sh
[a:/tools/smoke/scenarios.mjs]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/tools/smoke/scenarios.mjs
[a:/tools/wasm-budget.mjs]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/tools/wasm-budget.mjs
[a:accordion]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/accordion.rs
[a:action_dock]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/action_dock.rs
[a:agent_chat@527-572]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/agent_chat.rs#L527-L572
[a:agent_chat@665-692]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/agent_chat.rs#L665-L692
[a:alert@12-27]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/alert.rs#L12-L27
[a:applied_filters]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/applied_filters.rs
[a:area_chart@30-65]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/area_chart.rs#L30-L65
[a:attachment]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/attachment.rs
[a:badge]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/badge.rs
[a:button@80-173]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/button.rs#L80-L173
[a:carousel]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/carousel.rs
[a:chart_cartesian]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/chart_cartesian.rs
[a:chart_circular]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/chart_circular.rs
[a:chart_geometry]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/chart_geometry.rs
[a:code_block@40-72]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/code_block.rs#L40-L72
[a:combobox@746-863]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/combobox.rs#L746-L863
[a:data_table@195-327]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/data_table.rs#L195-L327
[a:data_table@348-399]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/data_table.rs#L348-L399
[a:dialog@313-394]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/dialog.rs#L313-L394
[a:direction@54-96]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/direction.rs#L54-L96
[a:field@115-285]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/field.rs#L115-L285
[a:image_masking]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/image_masking.rs
[a:living_shader]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/living_shader.rs
[a:mod]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/mod.rs
[a:modal_shared@71-190]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/modal_shared.rs#L71-L190
[a:presence]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/presence.rs
[a:presence@500-567]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/presence.rs#L500-L567
[a:radio_group@109-151]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/radio_group.rs#L109-L151
[a:radio_group@362-394]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/radio_group.rs#L362-L394
[a:scroll_area]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/scroll_area.rs
[a:scroll_reveal]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/scroll_reveal.rs
[a:select@622-758]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/select.rs#L622-L758
[a:separator@5-17]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/separator.rs#L5-L17
[a:sidebar]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/sidebar.rs
[a:skeleton@218-298]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/skeleton.rs#L218-L298
[a:swapy]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/swapy.rs
[a:tabs@170-206]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/tabs.rs#L170-L206
[a:tabs@539-551]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/tabs.rs#L539-L551
[a:tabs@649-705]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/tabs.rs#L649-L705
[a:textarea@184-234]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/textarea.rs#L184-L234
[a:toast@321-405]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/toast.rs#L321-L405
[a:toast@87-212]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/toast.rs#L87-L212
[a:toggle_group]: https://github.com/runinit/ariadyne-ui/blob/d2cc3e7f6fb537a73d6c8f884cd6980285166ebf/crates/ariadyne-ui/src/ui/toggle_group.rs
[r:#mod]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/mod.rs
[r:#use_cell_edit]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_cell_edit.rs
[r:#use_copy_clipboard]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_copy_clipboard.rs
[r:#use_data_grid_state]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_data_grid_state.rs
[r:#use_form]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_form.rs
[r:#use_form@98-154]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_form.rs#L98-L154
[r:#use_grid_virtual_scroll@13-49]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_grid_virtual_scroll.rs#L13-L49
[r:#use_history]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_history.rs
[r:#use_horizontal_scroll]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_horizontal_scroll.rs
[r:#use_is_mobile]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_is_mobile.rs
[r:#use_lock_body_scroll]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_lock_body_scroll.rs
[r:#use_locks]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_locks.rs
[r:#use_media_query]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_media_query.rs
[r:#use_press_hold]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_press_hold.rs
[r:#use_random]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_random.rs
[r:#use_scroll_lock]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_scroll_lock.rs
[r:#use_scroll_lock@90-125]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_scroll_lock.rs#L90-L125
[r:#use_workflow]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/hooks/use_workflow.rs
[r:%login01]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/blocks/login01.rs
[r:%mod]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/blocks/mod.rs
[r:/.github/workflows/code-check.yml]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/.github/workflows/code-check.yml
[r:/.github/workflows/desktop-release-dx.yml]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/.github/workflows/desktop-release-dx.yml
[r:/Cargo.toml@172-176]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/Cargo.toml#L172-L176
[r:/Cargo.toml@2-60]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/Cargo.toml#L2-L60
[r:/Dioxus.toml@1-26]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/Dioxus.toml#L1-L26
[r:/LICENSE]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/LICENSE
[r:/README.md]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/README.md
[r:/README_ANDROID.md]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/README_ANDROID.md
[r:/app_crates/registry/Cargo.toml]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/Cargo.toml
[r:/app_crates/registry/src/charts/mod.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/charts/mod.rs
[r:/app_crates/registry/src/lib.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/lib.rs
[r:/app_crates/registry/src/workflows/mod.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/workflows/mod.rs
[r:/crates/autoform/src/lib.rs@250-272]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/autoform/src/lib.rs#L250-L272
[r:/crates/ui-cli/Cargo.toml]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/ui-cli/Cargo.toml
[r:/crates/ui-cli/src/command_add/registry.rs@27-71]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/ui-cli/src/command_add/registry.rs#L27-L71
[r:/crates/ui-cli/src/command_diff/_diff.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/ui-cli/src/command_diff/_diff.rs
[r:/crates/ui-cli/src/command_mcp/tools.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/ui-cli/src/command_mcp/tools.rs
[r:/crates/ui-cli/src/shared/framework.rs@12-31]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/ui-cli/src/shared/framework.rs#L12-L31
[r:/crates/ui-cli/src/shared/rust_ui_client.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/ui-cli/src/shared/rust_ui_client.rs
[r:/crates/ui-cli/src/shared/rust_ui_client.rs@7-18]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/crates/ui-cli/src/shared/rust_ui_client.rs#L7-L18
[r:/e2e/tests/components/date_picker_navigation.spec.ts]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/e2e/tests/components/date_picker_navigation.spec.ts
[r:/e2e/tests/components/workflow.spec.ts]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/e2e/tests/components/workflow.spec.ts
[r:/public/app_components/chart_init.js]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/public/app_components/chart_init.js
[r:/public/app_components/toast.js]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/public/app_components/toast.js
[r:/public/registry/tree.md]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/public/registry/tree.md
[r:/src/__registry__/demos_sidenav.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/src/__registry__/demos_sidenav.rs
[r:/src/__registry__/source_map.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/src/__registry__/source_map.rs
[r:/src/domain/create/components/customizer.rs@13-50]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/src/domain/create/components/customizer.rs#L13-L50
[r:/src/domain/create/preset.rs]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/src/domain/create/preset.rs
[r:/src/main.rs@335-350]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/src/main.rs#L335-L350
[r:/src/main.rs@49-65]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/src/main.rs#L49-L65
[r:/tailwind.css@188-209]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/tailwind.css#L188-L209
[r:/tailwind.css@51-83]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/tailwind.css#L51-L83
[r:animate]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/animate.rs
[r:animate@232-261]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/animate.rs#L232-L261
[r:attachment]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/attachment.rs
[r:auto_form]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/auto_form.rs
[r:bottom_nav]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/bottom_nav.rs
[r:button@29-89]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/button.rs#L29-L89
[r:button@4-117]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/button.rs#L4-L117
[r:button_action]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/button_action.rs
[r:callout]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/callout.rs
[r:card_carousel]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/card_carousel.rs
[r:charts]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/charts.rs
[r:chips]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/chips.rs
[r:data_grid]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/data_grid.rs
[r:data_grid@288-363]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/data_grid.rs#L288-L363
[r:data_grid@337-362]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/data_grid.rs#L337-L362
[r:data_grid@45-215]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/data_grid.rs#L45-L215
[r:data_table]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/data_table.rs
[r:dialog@88-177]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/dialog.rs#L88-L177
[r:direction_provider]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/direction_provider.rs
[r:drag_and_drop]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/drag_and_drop.rs
[r:form]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/form.rs
[r:image]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/image.rs
[r:input_phone@330-396]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/input_phone.rs#L330-L396
[r:input_phone@455-531]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/input_phone.rs#L455-L531
[r:input_prompt]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/input_prompt.rs
[r:mask]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/mask.rs
[r:mod]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/mod.rs
[r:pressable]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/pressable.rs
[r:radio_button]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/radio_button.rs
[r:radio_button_group]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/radio_button_group.rs
[r:select@103-197]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/select.rs#L103-L197
[r:select@205-259]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/select.rs#L205-L259
[r:select@30-75]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/select.rs#L30-L75
[r:separator@5-14]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/separator.rs#L5-L14
[r:shimmer]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/shimmer.rs
[r:status]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/status.rs
[r:stepper@57-132]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/stepper.rs#L57-L132
[r:tabs@29-54]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/tabs.rs#L29-L54
[r:tabs@82-116]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/tabs.rs#L82-L116
[r:toast@29-57]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/toast.rs#L29-L57
[r:toolbar]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/toolbar.rs
[r:workflow]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/ui/workflow.rs
[r:~demo_auto_form]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/demos/demo_auto_form.rs
[r:~demo_combobox]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/demos/demo_combobox.rs
[r:~demo_data_grid]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/demos/demo_data_grid.rs
[r:~demo_data_table]: https://github.com/rust-ui/ui/blob/18f42479157f57815b716ad6a01f380a7bb561ca/app_crates/registry/src/demos/demo_data_table.rs
