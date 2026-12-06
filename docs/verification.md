<!-- Define reproducible correctness, footprint and performance evidence for each release. -->
# Verification and release evidence

A generator earns a speed claim by comparison with equivalent native code. The reference is an independently written egui card. Both executables use the same host, versions, release profile, renderer, font, texture, theme, props and input sequence. Keep the baseline code independently readable. Changing it to make a failing comparison pass requires a reviewed change to the visual contract.

## Evidence currently available

The [SDL2 proof](native-screen.md) has measured release sizes, frame times and framebuffer parity. The original egui poster's compiler tests and native interaction/geometry comparison also passed. The following table tracks the independent egui poster measurements.

| Quantity | Generated | Handwritten | Evidence required |
| --- | --- | --- | --- |
| Stripped executable bytes | pending | pending | Linked file size from the same target/profile |
| Steady and changing frame CPU p50/p95 | pending | pending | Five fresh-process trials per implementation |
| Startup to first presented frame | pending | pending | Instrumented native window on a named display |
| Idle and peak resident memory | pending | pending | Same process sampling tool, same test duration |
| GPU/presentation time and idle redraws | pending | pending | Instrumented host or device trace |
| Rendered output and click | passed | passed | Tessellated geometry and an action on actual pointer release |

The ARM64 view-bank benchmark builds and runs the same standalone app with one and ninety compiled routes. It reports stripped executable size, machine-code bytes and the time to rebuild an HTML edit. [Measurements and reproduction](../benchmarks/many-views/README.md)

## Reproduce the poster comparison

1. Record commit (or source snapshot), OS, machine, architecture, Rust version, lockfile, CPU/power mode, viewport, DPI and backend. Keep other load low. Write reports outside the source tree.
2. Run `cargo test --locked --workspace`. The compiler suite covers deterministic output, source order, unsupported inputs, text escaping and type conflicts. The native parity fixture runs both functions with identical inputs and compares clipped geometry plus action sequences across hidden, shown, hover, down and release frames.
3. Run `cargo run --release --locked -p poster` and activate Resume with the pointer and with keyboard focus. Confirm the progress changes, artwork renders and focus is visible. Sample a window screenshot when reviewing visual fidelity.
4. Run `scripts/compare`. The script builds both feature selections under the same stripped release profile. It alternates order across five paired trials. Each process performs 120 warm-up frames then 600 timed frames per scenario. It includes CPU widget work, text lookup, mesh tessellation and disposal. It excludes application startup, texture upload, GPU submission, vsync and OS presentation. A forced steady redraw measures the cost of servicing such a frame. Idle power needs a separate observation.
5. Record the absolute and delta bytes, raw trials, median p95 ratios and command output. Investigate environmental variance by repeating the entire paired run on a quiet host. Shared build-cache hits and compiler execution time are outside the measurement window. The script writes results to stdout and reuses the ordinary Cargo target directory.
6. Review `cargo tree --locked -p poster -e normal --target <host-triple>`. The build compiler and its HTML/CSS parsers must be absent from normal target edges. Inspect the actual artifact and dynamic libraries with the platform's native binary tools. Record bundled assets and any separately distributed libraries in the total shipping size. An empty native shell provides an additional baseline for new apps.

**Provisional P0 acceptance.** Require identical reference geometry and actions. On the named test host, allow at most 64 KiB extra stripped size for the generated single card. For both steady and changing workloads, the median generated p95 across trials must be within the larger of 10% or 5 microseconds of the handwritten p95. Keep both absolute times visible. These are proposed engineering thresholds, not measurements. Failures trigger inspection of generated calls, dependency features, allocations and duplicated work. The benchmark script reports data. Promotion remains a reviewed decision until a stable CI runner is established.

## Production conformance

| Area | Fixture and oracle | Gate |
| --- | --- | --- |
| Layout and CSS | Fixed fonts and DPI, narrow and wide viewports, flex shrink, nested clips, class precedence and state transitions. Compare supported element bounds and computed properties with headless Chromium. | Bounds within one logical px, resolved discrete values exact. Publish explicit backend-specific differences. |
| Visual quality | Chromium and native screenshots of poster shelves and settings, matched fonts, theme and assets. Test hover, keyboard focus, selected and disabled states. | Identical assets and state. Define measured per-region tolerances with reviewed examples before approving pixel diffs. |
| Typed interactions | Tab, Enter, pointer drag/cancel, disabled controls, removal of focused items, repeated instantiation and reorder. | A single intended action with the correct stable key. No duplicate action or transfer of focus to another row on reorder. |
| Emission | Snapshot source for representative components, change file discovery order, compile maliciously quoted text and unusual names. Fuzz malformed markup and CSS. | Same bytes for identical inputs, every generated fixture compiles, unsupported input gives located errors and the compiler stays responsive. |
| Tailwind coverage | Pin CLI, run real project inputs, classify every emitted utility referenced by the fixtures and compare forced states in Chromium. | Report supported, partial and rejected counts with examples. Unknown syntax fails the build. |
| Scale and idle | One card, a 100-item shelf, a virtualized 5,000-item list and multiple distinct screens. Trace startup, resident memory, paint count and CPU/GPU presentation time. | Publish absolute and incremental budgets per supported host before promotion. Host settles to zero continuous UI redraw requests with no active interaction or animation. |
| Portability | Fresh consumer crate, cross-build with host compiler, offline rebuild using provisioned tools, host resize and scale change. | No build tool on deployed devices. Verify source maps, asset lifetimes and focus in each advertised environment. |

## Measuring what the headless run misses

Add a monotonic timestamp before native host initialization and another on the first successful presentation. Report at least 20 fresh-process warm launches, median and p95. Label cold-cache launches separately. For memory, sample the same OS resident-set metric after a settled 30-second idle and under a repeatable scrolling workload. For GPU time, use a supported GPU timer or a documented synchronized diagnostic path. Count presented frames, UI-requested repaints and OS wakeups separately. Keep asset sizes and host backend fixed across pairs.

Record the compiler's own costs separately with an uncached build, a no-change rebuild and a one-component edit. Compare generated source size and linked executable growth for distinct components versus repeated instances. A release report names the target, exact feature set, measurements, limitations and each remaining unverified claim.

## Check the starter before publishing a CLI change

Build the CLI, then pass its executable to the starter check. The script uses Python 3.11 or later, Cargo and the same SDL2 development dependencies as the examples. Cargo needs access to GitHub for a revision it has not fetched yet.

```sh
cargo build --locked -p cargo-rustyui
python3 scripts/check-starters target/debug/cargo-rustyui
```

Use the executable under your configured Cargo target directory if you override the default. The check moves a generated responsive app, verifies one public RustyUI revision across both app variants and both kinds of kit, runs the consumer’s native tests and TV remote scenario, locates the HTML and Rust output, and rebuilds the moved app from its lockfile offline. The applications share a fixture-owned Cargo target. The fixture and its builds are removed on exit.

When a bundled template starts using a new RustyUI API, land that API first. Update the [starter revision](../tools/cargo-rustyui/src/scaffold/dependency.rs) and the [existing-app instructions](getting-started.md#add-one-view-to-an-existing-crate) to its published commit. Run this check against the new revision before shipping the updated CLI.
