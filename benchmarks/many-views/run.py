#!/usr/bin/env python3
"""Measure native release size, duplicate code and edit rebuild time for the same app across Git revisions."""
import argparse
import collections
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tarfile
import tempfile
import time

from fixture import generate

REPO = Path(__file__).resolve().parents[2]


def output(args, cwd=REPO):
    """Read a successful command's output without writing generated evidence into the repository."""
    return subprocess.check_output(args, cwd=cwd, text=True).strip()


def timed(args, cwd, env):
    """Return monotonic wall time including the Cargo build script, application compilation and link."""
    start = time.monotonic()
    subprocess.run(args, cwd=cwd, env=env, check=True)
    return round(time.monotonic() - start, 3)


def sections(binary):
    """Read the linked ELF section sizes before any pretty-print or unit conversion."""
    values = {f[0]:int(f[1]) for row in output(["size", "-A", binary]).splitlines()
              if len(f := row.split()) >= 2 and f[0].startswith(".") and f[1].isdigit()}
    return {k:values[k] for k in [".text", ".rodata"]}


def symbols(binary):
    """Group text symbols by demangled name, counting a shared address once even when it has aliases."""
    groups = collections.defaultdict(list)
    used = set()
    for line in output(["nm", "-C", "-S", "--defined-only", binary]).splitlines():
        fields = line.split(maxsplit=3)
        if len(fields) == 4 and fields[2] in ("t", "T") and fields[0] not in used:
            used.add(fields[0])
            groups[fields[3]].append(int(fields[1], 16))
    ordered = sorted(groups.items(), key=lambda pair:sum(pair[1]), reverse=True)
    return [{"name":name, "copies":len(sizes), "bytes":sum(sizes)} for name,sizes in ordered[:15]]


def edit(root, generation):
    """Change an actual authored label while preserving the size and structure of the fixture."""
    path = root / "views/desk_000.html"
    s = path.read_text()
    original = f"Desk {generation-1:03}" if generation > 1 else "Desk 000"
    assert original in s
    path.write_text(s.replace(original, f"Desk {generation:03}"))


def measure(scratch, rev, count, triple):
    """Build and exercise a clean Git snapshot, then remove its owned checkout, artifacts and incremental state."""
    sha = output(["git", "rev-parse", "--verify", rev+"^{commit}"])
    with tempfile.TemporaryDirectory(prefix="many-views-", dir=scratch) as tmp:
        run = Path(tmp)
        (run / ".rustyui-owner").write_text(f"many-views {os.getpid()} {sha}\n")
        source, root = run/"source", run/"app"
        source.mkdir()
        archive = run/"source.tar"
        subprocess.run(["git","archive","-o",archive,sha],cwd=REPO,check=True)
        with tarfile.open(archive) as tar:
            tar.extractall(source, filter="data")
        archive.unlink()
        generate(root, source, count)
        shutil.copyfile(source/"Cargo.lock", root/"Cargo.lock")
        env = dict(os.environ, CARGO_TARGET_DIR=str(run/"target"), SDL_RENDER_DRIVER="software", SDL_VIDEODRIVER="dummy")
        env.pop("CARGO_INCREMENTAL", None)
        subprocess.run(["cargo","fetch","--target",triple],cwd=root,env=env,check=True)
        opts = ["--locked","--release","--target",triple]
        cold = timed(["cargo","build",*opts],root,env)
        elf = run/"target"/triple/"release/view-bank"
        subprocess.run([elf,"7","North depot"],env=env,check=True)
        stripped = run/"view-bank.stripped"
        subprocess.run(["strip","--strip-all","-o",stripped,elf],check=True)
        record = {"revision":sha,"views":count,"stripped_bytes":stripped.stat().st_size,**sections(stripped),
                  "symbols":symbols(elf),"cold_s":cold}
        edit(root,1)
        record["release_edit_s"] = timed(["cargo","build",*opts],root,env)
        inc = ["cargo","rustc",*opts,"--","-C",f"incremental={run/'incremental'}"]
        timed(inc, root, env)  # Prime rustc's app-only incremental state outside the edit timer.
        samples = []
        for generation in [2,3,4]:
            edit(root,generation)
            samples.append(timed(inc,root,env))
        record["incremental_edits_s"] = samples
        record["incremental_median_s"] = statistics.median(samples)
        return record


def main():
    """Compare the selected revisions on one runner and publish only the numeric report and leading symbols."""
    args = argparse.ArgumentParser()
    args.add_argument("--views",type=int,required=True)
    args.add_argument("--scratch",type=Path,required=True)
    args.add_argument("revisions",nargs="+")
    opts=args.parse_args()
    if opts.views<1 or opts.views>999:
        args.error("--views must be 1..999")
    triple = next(line.split(": ")[1] for line in output(["rustc","-vV"]).splitlines() if line.startswith("host: "))
    if "linux" not in triple:
        args.error("run on Linux with GNU size, nm and strip")
    report={"rustc":output(["rustc","-V"]), "target":triple, "views":opts.views,"results":[]}
    for rev in opts.revisions:
        record=measure(opts.scratch,rev,opts.views,triple)
        report["results"].append(record)
        print("MANY_VIEWS",json.dumps(record),flush=True)
    if summary:=os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary,"a") as out:
            out.write("### Native view-bank measurement\n\n```json\n"+json.dumps(report,indent=2)+"\n```\n")


if __name__ == "__main__":
    main()
