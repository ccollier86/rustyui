#!/usr/bin/env python3
"""Compare native release size and cold and edited build times for the same app across Git revisions."""

import argparse
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tarfile
import tempfile
import time

from elf import footprint
from fixture import generate

REPO = Path(__file__).resolve().parents[2]


def output(args):
    """Read metadata from a successful command at the repository root."""
    return subprocess.check_output(args, cwd=REPO, text=True).strip()


def timed(args, cwd, env):
    """Return monotonic wall time including the Cargo build script, application compilation and link."""
    start = time.monotonic()
    subprocess.run(args, cwd=cwd, env=env, check=True)
    return round(time.monotonic() - start, 3)


def edit(root, generation):
    """Change a visible authored label, preserving its length and the structure of the native view."""
    path = root / "views/desk_000.html"
    html = path.read_text()
    original = f"Desk {generation - 1:03}"
    if original not in html:
        raise ValueError(f"missing authored edit target {original!r}")
    path.write_text(html.replace(original, f"Desk {generation:03}"))


def prepare(run, sha, count):
    """Export only tracked library source and generate an independent consumer seeded with its package lock."""
    source, app = run / "source", run / "app"
    source.mkdir()
    archive = run / "source.tar"
    subprocess.run(["git", "archive", "-o", archive, sha], cwd=REPO, check=True)
    with tarfile.open(archive) as tar:
        tar.extractall(source, filter="data")
    archive.unlink()
    generate(app, source, count)
    shutil.copyfile(source / "Cargo.lock", app / "Cargo.lock")
    return app


def measure(scratch, rev, count, triple, footprint_only):
    """Build and run one clean revision, cleaning its source, targets and incremental state on exit."""
    sha = output(["git", "rev-parse", "--verify", rev + "^{commit}"])
    with tempfile.TemporaryDirectory(prefix="many-views-", dir=scratch) as tmp:
        run = Path(tmp)
        (run / ".rustyui-owner").write_text(f"many-views {os.getpid()} {sha}\n")
        app = prepare(run, sha, count)
        target = run / "target"
        env = dict(os.environ, CARGO_TARGET_DIR=str(target), SDL_RENDER_DRIVER="software", SDL_VIDEODRIVER="dummy")
        env.pop("CARGO_INCREMENTAL", None)
        subprocess.run(["cargo", "fetch", "--target", triple], cwd=app, env=env, check=True)
        options = ["--locked", "--release", "--target", triple]
        build = ["cargo", "build", *options]
        cold = timed(build, app, env)
        binary = target / triple / "release/view-bank"
        subprocess.run([binary, "7", "North depot"], env=env, check=True)
        record = {"revision": sha, "views": count, "cold_s": cold, **footprint(binary, run)}
        if footprint_only:
            return record
        edit(app, 1)
        record["release_edit_s"] = timed(build, app, env)
        incremental = ["cargo", "rustc", *options, "--", "-C", f"incremental={run / 'incremental'}"]
        timed(incremental, app, env)  # Prime only the application before timing its next three edits.
        samples = []
        for generation in (2, 3, 4):
            edit(app, generation)
            samples.append(timed(incremental, app, env))
        record["incremental_edits_s"] = samples
        record["incremental_median_s"] = statistics.median(samples)
        return record


def main():
    """Run the selected revisions on this Linux host and publish their measurements in the job summary."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--views", type=int, required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--footprint-only", action="store_true", help="skip edit rebuild timings")
    parser.add_argument("--require-shared-solver", action="store_true",
                        help="require exactly one flex and grid implementation in the final revision")
    parser.add_argument("revisions", nargs="+")
    args = parser.parse_args()
    if not 1 <= args.views <= 999:
        parser.error("--views must be 1..999")
    triple = next(line.removeprefix("host: ") for line in output(["rustc", "-vV"]).splitlines() if line.startswith("host: "))
    if "linux" not in triple:
        parser.error("run on Linux with GNU size, nm and strip")
    report = {"rustc": output(["rustc", "-V"]), "target": triple, "views": args.views, "results": []}
    for revision in args.revisions:
        record = measure(args.scratch, revision, args.views, triple, args.footprint_only)
        report["results"].append(record)
        print("MANY_VIEWS", json.dumps(record), flush=True)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a") as out:
            out.write("### Native view-bank measurement\n\n```json\n" + json.dumps(report, indent=2) + "\n```\n")

    if args.require_shared_solver:
        for symbol, copies in report["results"][-1]["solver_copies"].items():
            if copies != 1:
                raise SystemExit(f"{symbol}: expected one implementation, found {copies}")


if __name__ == "__main__":
    main()
