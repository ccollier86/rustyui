<!-- Explain how to reproduce native multi-view binary size and build time measurements. -->
# How much does another view add?

This fixture builds a standalone SDL app with one or more HTML/CSS routes. Each route has a keyed button, a bound label and a wrapping paragraph. Font sizes, constraints and the placement of text vary by route. The executable opens a software canvas, visits every route, paints it, focuses its button and checks that Enter returns the expected record key. This keeps the routes reachable under release optimization.

## ARM64 results

Each row uses the same authored application for its view count. The three revisions ran on one Ubuntu 24.04 ARM64 runner per view count using Rust 1.90.0. Times are wall seconds. Cold and ordinary edit timings are single observations. Incremental edit timings are medians of three. [Full comparison, symbols and individual trials](https://github.com/ccollier86/rustyui/actions/runs/47586373486)

| Views | Revision | Stripped bytes | ELF `.text` bytes | ELF `.rodata` bytes | Cold build (s) | Release edit (s) | Incremental edit (s) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Earlier baseline `0da07a8` | 1,053,400 | 783,224 | 77,896 | 10.34 | 0.57 | 0.39 |
| 1 | Per-view solver `45daf02` | 1,381,080 | 1,055,224 | 82,448 | 16.65 | 3.83 | 2.20 |
| 1 | Shared solver `c106d41` | 1,118,936 | 798,616 | 81,008 | 13.19 | 0.62 | 0.41 |
| 90 | Earlier baseline `0da07a8` | 1,905,368 | 1,456,744 | 107,864 | 18.28 | 8.50 | 4.94 |
| 90 | Per-view solver `45daf02` | 21,041,880 | 19,745,688 | 108,224 | 426.01 | 416.47 | 164.07 |
| 90 | Shared solver `c106d41` | 2,101,976 | 1,568,872 | 112,752 | 22.01 | 9.29 | 7.09 |

At 90 routes, the affected build had 91 copies each of Taffy's flexbox layout and intrinsic grid-track sizing routines. The shared build had one of each and saved 18,176,816 bytes of machine code. Each grid-track sizing copy alone occupied 51,896 bytes. The fixed fixture is 196,608 stripped bytes larger than the earlier baseline, which predates native content measurement. The qualified revision `aa7c0b1` has the same library source and independently reproduced the fixed stripped size and machine-code size. [90-route qualification](https://github.com/ccollier86/rustyui/actions/runs/47588871989)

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
