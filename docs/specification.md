<!-- Normative product, architecture and delivery specification for RustyUI. -->
# RustyUI product specification

**Implementation status.** The [frontend delivery plan](frontend-roadmap.md) separates verified capabilities from remaining qualification.

**Design revision 1.** RustyUI translates authored HTML and CSS into ordinary, inspectable Rust UI code. Its customer is a Rust app developer who can design a polished screen in markup faster than they can build it widget by widget. Desktop media cards motivate the first proof. The library has no dependency on a particular product, device model or video stack.

## The product contract

- A component has a plain Rust API. The host lends it data and receives typed actions. The host retains the window, event loop, domain state and lifetime of resources.
- The build produces deterministic Rust source. Each component can be compiled as a regular module using its declared backend dependency. A generated component has no link-time dependency on RustyUI's compiler or an interpreter for component instructions.
- The build owns markup parsing, stylesheet parsing, class detection, style resolution and asset preparation. The shipped app owns the work whose inputs arrive at runtime, including text measurement, responsive layout, keyboard focus, input and drawing.
- The app developer can inspect, debug and profile the native calls. Build-time diagnostics point back to the author file. One Cargo invocation builds the app. A separate preview service and hot reload are optional future tooling.
- Quality includes focus, keyboard activation, readable text, consistent spacing and native-scale artwork. Every advertised feature needs a passing fixture. Each release publishes its supported HTML/CSS surface and measured native costs.

## Native target and cost model

The first code generator targets egui 0.31.1. It has widgets that a developer can handwrite, allowing a direct reference implementation. The proof uses eframe and its Glow renderer to open a desktop window. An existing egui app needs only the generated module and its normal dependencies. Pinning the proof backend makes the comparison reproducible. The version pin is a project choice.

For a focused example, the compiler lowers an HTML progress element to `egui::ProgressBar::new(...).desired_height(6.0).fill(...)`. The source color becomes a numeric constant. Its bound percentage reads a typed Rust field. A conditional element becomes an `if`. No runtime code reads a selector or searches nodes for a binding. Native widgets still measure content and paint on a requested frame. An immediate-mode backend does real work on every submitted frame. The host controls frame scheduling.

The implemented canvas target emits direct geometry, text and interaction calls. Its SDL2 host supports multi-page apps. Responsive pages generate native Grid and Flexbox constraints. Custom GPU backends remain a further target. It earns inclusion by compiling the same public component contract and passing its own native comparison. Dependency costs are charged to the target that uses them. The absolute size of a new host matters alongside the incremental size in an existing app.

## Developer workflow

For the native canvas backend, a page lives under `views/`, and reusable components live under `views/components/` or in a Cargo kit. `Views::build` emits both a browser preview and a native Rust module per page. The local Signal Desk components, shared button and popover, and counter app exercise this path. [Component authoring and integration](components.md)

| Step | Contract |
| --- | --- |
| Author | Put one page in `views/<page>.html`. Compose local tags under `views/components/` and register optional Cargo kits. Each component declares its props and owns its scoped CSS. |
| Build | Call `rustyui_kit::build()` or register kits with `rustyui_kit::views().library(...).build()` in the app's build script. A normal Cargo build compiles authored sources under `OUT_DIR/rustyui/`. |
| Embed | Import `rustyui_sdl2::views!();`. The app selects a generated page, lends its model to the paint function, and matches typed actions in Rust. An existing host can implement the canvas painter and forward input itself. |
| Update | Borrow application strings or row slices each time the app requests a redraw. The row key identifies a selection across sorting and deletion. Domain services, persistence and navigation stay in the app. |
| Debug | Use editor-located diagnostics, the standalone HTML preview and the emitted Rust. A sibling `<page>.preview.json` can supply example rows for responsive page previews. |
| Distribute | Build with `cargo build --release`. Include the executable, assets and target-specific host dependencies in the deployment budget. |

See the [component guide](components.md) for app and kit conventions and the [frontend roadmap](frontend-roadmap.md) for release gates. The earlier [egui proof](authoring.md) has its own component format and integration API.

## Compiler pipeline

| Stage and owner | Inputs and output | Invariants |
| --- | --- | --- |
| Cargo integration | Source paths → emitted files and diagnostics | Track every direct and transitive input, including imported theme files and icons. Build tools run for the host architecture during a cross-compile. |
| Markup front end | Located source → component tree | Validate element, nesting, attributes and every binding before lowering. The proof uses a well-formed HTML subset. The larger grammar retains spans even when an HTML parser would repair input. |
| Interface checking | Prop uses → typed public fields and event symbols | A single type per prop. No embedded Rust, JS, closures, arbitrary attribute code or dynamic class construction. Escape all authored text when emitting source. |
| CSS front end | Source CSS and optional Tailwind output → located style rules | The proof accepts local single-class rules. Production records origin, layer, importance, specificity and source order per declaration. |
| Style planning | Element plus relevant rules → concrete native properties and bounded conditions | Fold constants once. Preserve runtime-dependent operands such as window width, current color and model values as typed Rust expressions. |
| Native lowering | Checked component → native view operations | Check widget and target capabilities before emission. Identical helper values can be shared across views. The intermediate model stays in the compiler. |
| Rust emission | Native operations → component module | Stable order for names and declarations, source order for children, module purpose comment, documented public signatures, constant assets deduplicated by content. |

The proof files already separate markup validation, binding validation, stylesheet resolution, the typed model, diagnostics and Rust emission. As features grow, split stages when they acquire different reasons to change. Introduce a backend trait only when there is a second real implementation. Keep window creation, sample data and measurement in the consumer. A backend must satisfy every capability it advertises for the same fixtures and semantics.

## Authoring beyond the proof

The intended production syntax keeps the common path short. This example specifies P1 behavior. A theme supplies the colors, the host lends the cover texture and title, and the generated event enum exposes `Resume`.

```html
<!-- A production component using the shared Tailwind theme. -->
<article class="flex flex-col gap-2 rounded-xl bg-slate-900 p-4">
  <img src="{cover}" alt="{title}" class="aspect-square w-full rounded-lg" />
  <p class="truncate text-lg text-white">{title}</p>
  <button data-if="started" data-on-click="resume"
          class="rounded-md bg-amber-300 px-3 py-2 text-slate-950">Resume</button>
</article>
```

For a class-only edit the Rust call site stays identical. Changing the title updates the text through the existing `Props` field. Removing or renaming the event changes the generated enum, so the host's match expression catches the contract change at compile time. An author must be able to reproduce this component in a clean consumer with one manifest edit, one build-script call, one module inclusion and their normal app code.

**Components and model state.** Support explicit prop and event interfaces when inference stops being unambiguous. Scalar conditions compile into ordinary branches. Child components compile into function calls. A slot lowers to a typed child-content callback with the lexical bindings of its author. Explicit stable keys give repeated components persistent native widget IDs under insertion, reordering and filtering. Virtualization is an opt-in list contract with measured row heights or a declared fixed row height. Mutation of business data happens in the host.

**Tailwind.** Pin the official standalone CLI per host and verify its digest at acquisition. Production builds use a local pinned tool and can run offline after provisioning. Collect complete utility names from template literals and conditional class bindings. Generate a temporary entry under `OUT_DIR` with explicit sources, run the CLI, and send its CSS through the same resolver as authored CSS. Track the shared theme, CLI identity and all imports. Fold custom properties, registered initial values, nested rules, layer precedence, colors, transparency and spacing math for the supported utilities. Maintain a corpus from real screens. An unresolved construct gets a located diagnostic linked to the requesting class. The proof compiler does not implement Tailwind.

**Layout and typography.** Start production support with nested rows, columns, overlays, padding, gap, min/max dimensions, percentages and aspect ratios. Define logical CSS px as backend points at scale 1 and convert at the host's device scale. Publish the root font size. Resolve `em`, percentages and wrapping against the actual font and containing box. Introduce a layout dependency only for targets and features that use it. Bundle and identify the same font bytes in conformance tests. Add shaping, wrapping, truncation, line height and fallback coverage one feature at a time. A target that cannot implement a declaration reports it during the build.

**Styles and interaction.** Local styles are component-scoped. Global theme tokens and inherited text properties have documented precedence. Production supports type/class/child selectors first, then focus, hover, active, enabled state, theme and viewport predicates. Resolve the winner per property before emitting Rust branches. Cap specialization at 64 outcomes per property group. When over budget, emit a diagnostic that identifies the responsible rules and asks for simplification, pending evidence for a compact lowering. Never insert a selector interpreter to get a build through.

**Painting and assets.** Translate supported colors, borders, clipping and image sizing to backend operations. Preserve paint order and clip ownership. The host can supply existing image handles or external surfaces. Static assets can be decoded or rasterized once at build time and shared by hash. Runtime network access and video decoding belong to the app. Add gradients, layered composition and transitions when the backend reproduces the declared semantics. Resource lifetimes include texture destruction and cache eviction when the owning host drops an asset.

**Input and accessibility.** Preserve native buttons, focus and keyboard activation from the start. Production controls emit roles, accessible names, values and focus order for the target accessibility adapter. Support pointer capture, scroll and touch cancellation before claiming mobile fidelity. Test changing a conditional or removing a keyed item while it owns focus. The app receives a stable typed action and item key. Build text editing and IME on the selected native backend's editing support.

**Distribution and evolution.** Ship compiler and generated-API versions together with a declared backend compatibility range. Lock host and target dependency graphs in release CI and distinguish build edges from normal target edges. Integrating apps choose asset packaging, renderer features and OS targets. Dev preview, if added, can rebuild a sample host. Hot reload, Pi device support and a new GPU renderer are independent enhancements.

## Performance and quality gates

Measure two different costs. The first is **incremental cost** against a handwritten screen in the same host. The second is **total cost** of the executable, dependencies, assets, memory and frames for a new application. A favorable incremental result can coexist with a host too large for a target. Choose the second backend using that evidence.

Proposed initial budgets and repeatable measurement steps are in the [verification protocol](verification.md). Publish the underlying numbers with platform, build flags, backend and workload. Expand the comparison from one card to a screen with hundreds of instances and then several distinct screens. Compare source growth, linked bytes, startup and CPU/GPU work separately. A supported CSS row is promoted only when its conformance and cost are recorded.

## Delivery sequence

| Milestone | Deliverable | Exit condition |
| --- | --- | --- |
| P0 · native source proof | One compiled poster card, one independent handwritten card, one app integration, source diagnostics and measurement harness | Build and run both, activate Resume, pass geometry and event parity, inspect emitted Rust and record first release measurements. Poster geometry and action parity passed. The separate [SDL2 screen](native-screen.md) has a working desktop release and measured section comparison. |
| P1 · everyday authoring | Typed components, slots, scoped CSS, shared tokens and build-only Cargo kits work on the fixed-coordinate canvas. Cue Library adds responsive grid and flex with a build-only component kit. The official Tailwind CLI and authored image assets are pending. | Signal Desk's composed and standalone pages must emit identical Rust and pass native framebuffer and action comparisons. Focus Sessions checks reuse in a second app. Settings exercises focus, layers and sliders. Large collections and utility coverage remain open. |
| P2 · interaction and fidelity | Keyboard navigation, keyed lists, responsive states, transitions, text wrapping and accessibility | Pass state, focus, text, pixel and idle-frame fixtures at multiple sizes and scales. Publish the supported matrix. |
| P3 · release hardening | Reproducible builds, offline provisioning, growing-screen benchmarks, diagnostics, release profiles and integration guide | Complete a clean consumer build on each advertised OS. Publish absolute costs, reference deltas and remaining differences. |
| P4 · portability | A second native host or backend driven by an actual consumer | Integrate the same component source without altering its app-facing types apart from a documented resource adapter. Prove lifecycle, input and rendering in that host. |

The native canvas is the primary app target. A second host qualifies against the same component, model and action contracts. Ship each backend with its measured dependencies and behavior matrix.
