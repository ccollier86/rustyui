<!-- Explain how to reproduce native multi-view binary size and build time measurements. -->
# How much does another view add?

This fixture builds a standalone SDL app with one or more HTML/CSS routes. Each route has a keyed button, a bound label and a wrapping paragraph. Font sizes, constraints and the placement of text vary by route. The executable opens a software canvas, visits every route, paints it, focuses its button and checks that Enter returns the expected record key. This keeps the routes reachable under release optimization.

## Why the solver is shared

Rust gives each generated view's text reader a distinct closure type. Passing that type into Taffy's generic layout entry point caused rustc to emit copies of the flex and grid algorithms for individual views. Even a flex-only screen can link grid code when both layout modes are enabled.

Each view still provides a typed reader for its own model. RustyUI passes that reader and the painter's font measurement callback by reference to a shared layout function. The call uses the same font metrics and computes the same boxes for painting, focus and pointer hits. Apps keep their existing HTML, Rust bindings and native painter.

## Run the comparison

On ARM64 Linux, install SDL2 development headers, DejaVu fonts, GNU binutils, Python 3.12 and Rust 1.90.0. Supply an existing scratch directory on a volume with room for a release target. From the repository root, run the following command once with `--views 1` and once with `--views 90`.

```sh
RUSTUP_TOOLCHAIN=1.90.0 PYTHONDONTWRITEBYTECODE=1 python3 benchmarks/many-views/run.py \
  --scratch "$RUNNER_TEMP" --views 90 --require-shared-solver \
  0da07a8389afa0a065846b5a51e29282f085aafb \
  45daf0245b958358e28cc58688397c041a375337 HEAD
```

`RUNNER_TEMP` is set on GitHub Actions. On another machine, substitute your scratch directory. Each revision gets a clean source export and an independent Cargo target. Cargo fetches dependencies before timing starts. The script removes its temporary application, binaries and incremental compilation state on exit.

| Measurement | What it includes |
| --- | --- |
| Stripped bytes | Size of the native executable after GNU `strip --strip-all`. SDL is dynamically linked. |
| ELF `.text` and `.rodata` | Machine code and read-only data measured separately with GNU `size -A`. The symbol report uses the same binary before stripping and counts a shared address once. |
| Cold build | One release build from an empty target, including the HTML/CSS compiler, dependencies, code generation and linking. The downloaded package cache is warm. |
| Release edit | One visible label change followed by an ordinary release rebuild. Compiled dependencies are warm. |
| Incremental edit | Median of three more label edits after priming rustc incremental compilation for the application crate. The report also lists the individual times. |

All revisions use `opt-level=3`, 16 codegen units and Cargo’s default release LTO setting. The app is optimized in both edit modes. The benchmark measures compilation and footprint. Frame latency, memory and power need separate device measurements.

The ARM64 view-bank workflow checks ninety compiled routes on relevant pushes and pull requests. The guard requires one linked copy each of Taffy's flex layout and intrinsic grid-track sizing functions. A manual workflow run also compares the historical revisions at one and ninety routes.
