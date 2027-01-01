# Rust/UI coverage proposal

Research snapshot, 2027-01-01. This initial proposal compared the [Rust/UI Dioxus component catalog](https://rust-ui.com/docs/components), [hooks](https://rust-ui.com/docs/hooks) and [blocks](https://rust-ui.com/blocks/login) with ARIADYNE at `2a9e80b6`. It is a candidate scope. Catalog matches indicate related concepts. Inspect each upstream API and its license before implementation.

The [source and architecture review](RUST_UI_ARCHITECTURE.md) checks published ARIADYNE `d2cc3e7f`, reconciles all 80 Rust/UI component names and revises the priorities below. In particular, reusable form state is a gap. The Dioxus AutoForm is a wrapper. ARIADYNE already exposes a scroll lock and standalone composer parts. [Phase 11](PHASE_11.md) sets the delivery order and acceptance criteria.

## Proposed additions

| Offering | Proposed ARIADYNE scope | Existing starting point |
| --- | --- | --- |
| Form state | Coordinate field values, touched state, validation, errors, reset and submit. Consider generated forms separately if applications need them. | `Field`, form helpers, `FormWizardShell` |
| Data Grid | Virtual rows and columns, pinned columns, cell selection, editing and drag selection with keyboard and touch support. Define data ownership and large-data limits first. | `DataTable`, `VirtualTableShell` |
| Input Phone | Country selection, input formatting and validation with accessible country names. Define international-number metadata and update strategy before adding a dependency. | `Input`, `Select`, `Field` |
| Button Action and press hold | Accessible press-and-hold confirmation with progress, cancellation, pointer and keyboard handling, and reduced-motion support. Expose the interaction as a reusable hook where useful. | `Button`, motion primitives |
| Bottom Nav | Responsive bottom navigation with current-page semantics, keyboard navigation and safe-area handling. | navigation primitives |
| Input Prompt | Document a standalone chat input with growing textarea, actions and submit state. Applications own sending and attachments. | `AgentChatComposer`, `TextareaComposer`, `InputGroup` |
| Toolbar | Composable buttons, toggle groups, separators and links with coherent focus and orientation. | `ToggleGroup`, dashboard toolbar |

## Components to compare before adding APIs

The following Rust/UI entries have related ARIADYNE functionality. Compare props, composition, keyboard behavior, responsive layout and examples before deciding whether to extend an existing component or add one.

| Rust/UI | ARIADYNE starting point | Investigate |
| --- | --- | --- |
| Animate, Animate Group, Pressable | motion hooks, presence and press effects | Reusable child wrappers and grouped animation controls |
| Callout, Status, Chips | `Alert`, `Badge`, `Marker` and toggles | Semantic variants and interaction |
| Card Carousel | `Carousel`, `Card` | Card-specific layout and controls |
| Drag and Drop | `Swapy` and specialized interactions | General drag sources, drop targets and accessible keyboard operation |
| Image, Mask | image effects and `ImageMasking` | Responsive and lazy image API, directional edge fades |
| Radio Button, Radio Button Group | `RadioGroup` | Standalone and group APIs |
| Shimmer | `Skeleton` and its shimmer effect | Automatic adaptation to child structure |
| Stepper | `StepIndicator`, `FormWizardShell` | General-purpose navigation and step states |

The [57 matching catalog names](RUST_UI_ARCHITECTURE.md#the-57-identical-slugs) still need interaction and visual checks before claiming parity. Direction Provider is also available under the ARIADYNE `direction` module.

## Hooks

Compare all nine [Rust/UI hooks](https://rust-ui.com/docs/hooks) with the public ARIADYNE API. Existing private implementation is a starting point, not a public compatibility promise.

| Hook | Proposed capability | Existing starting point |
| --- | --- | --- |
| Copy Clipboard | Copy result, error and temporary copied state | Internal clipboard helper and `CodeBlock` |
| History | Undo and redo with optional keyboard shortcuts and URL state | No corresponding public hook identified |
| Horizontal Scroll | Track position and provide scrolling controls | `ScrollArea` |
| Is Mobile | Reactive configurable viewport breakpoint | No corresponding public hook identified |
| Lock Body Scroll | Document safe nested locks and cleanup | Public `motion::use_scroll_lock` with a reference-counted guard |
| Locks | Lock individual design parameters against randomization | No corresponding public hook identified |
| Media Query | Reactive query matching with SSR and cleanup behavior | No corresponding public hook identified |
| Press Hold | Progress, activation and cancellation across input methods | Proposed Button Action |
| Random | Stable unique IDs for DOM and animation use | Existing ID utilities; compare lifecycle and SSR behavior |

## Blocks

Rust/UI provides 31 named examples across six families. The following is the target catalog to evaluate as reusable, independently branded examples. Applications must own authentication, data, network requests and external integrations.

| Family | Rust/UI examples to cover | Existing starting point |
| --- | --- | --- |
| [Login](https://rust-ui.com/blocks/login) | Form card, split with GitHub, social with email fallback, split with social buttons | `LoginBlock`; compare each layout and provider callback |
| [Sidenav](https://rust-ui.com/blocks/sidenav) | Grouped, collapsible, submenus, floating, collapsible submenus, dropdown, icons, inset, icon collapsible, search, right side | `Sidebar` primitives |
| [Headers](https://rust-ui.com/blocks/headers) | Header with animation on scroll | Navigation and motion primitives |
| [Footers](https://rust-ui.com/blocks/footers) | CTA card, centered, social grid, newsletter with language, newsletter with status | General layout and form components |
| [FAQ](https://rust-ui.com/blocks/faq) | Numbered grid, sticky sidebar, sidebar navigation | Accordion and sidebar primitives |
| [Integrations](https://rust-ui.com/blocks/integrations) | Icon showcase, centered grid, connected lines, orbital rings, 3D grid, scrolling rows, scattered layout | Icon, artwork and motion primitives |

The Rust/UI pages label their block CLI commands as forthcoming. Verify actual availability before relying on an installation path.

## Suggested delivery order

Start with [consumer tests](PHASE_11.md#first-consumer). The [eight Phase 11 priorities](PHASE_11.md#expansion-after-the-first-consumer) cover discovery, layouts, hooks, the theme studio, forms, grid editing, practical controls and a [visual workflow editor prototype](PHASE_11.md#8-visual-workflow-editor). The editor is separate from the original 80-component comparison. Confirm dependency suitability and licenses, preserve ARIADYNE branding and existing APIs, and record intentional differences with their rationale.
