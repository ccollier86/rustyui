"""Measure a stripped ELF and attribute code bytes using symbols from its unstripped twin."""

from collections import defaultdict
import subprocess

# These non-inlined routines identify each linked copy of the pinned flex and grid implementations.
SOLVER_SYMBOLS = (
    "taffy::compute::flexbox::compute_flexbox_layout",
    "taffy::compute::grid::track_sizing::resolve_intrinsic_track_sizes",
)


def sections(binary):
    """Read the linked ELF sections in bytes using GNU size."""
    values = {}
    output = subprocess.check_output(["size", "-A", binary], text=True)
    for line in output.splitlines():
        fields = line.split()
        if len(fields) >= 2 and fields[0] in (".text", ".rodata"):
            values[fields[0]] = int(fields[1])
    return {section: values[section] for section in (".text", ".rodata")}


def symbol_groups(binary):
    """Count distinct text addresses per demangled function, including separately compiled specializations."""
    groups = defaultdict(list)
    used = set()
    output = subprocess.check_output(["nm", "-C", "-S", "--defined-only", binary], text=True)
    for line in output.splitlines():
        fields = line.split(maxsplit=3)
        if len(fields) == 4 and fields[2] in ("t", "T") and fields[0] not in used:
            used.add(fields[0])
            groups[fields[3]].append(int(fields[1], 16))
    return [
        {"name": name, "copies": len(sizes), "bytes": sum(sizes)}
        for name, sizes in sorted(groups.items(), key=lambda pair: sum(pair[1]), reverse=True)
    ]


def footprint(binary, scratch):
    """Strip a copy of the executable, report file and section sizes, and retain the largest symbol groups."""
    stripped = scratch / "view-bank.stripped"
    subprocess.run(["strip", "--strip-all", "-o", stripped, binary], check=True)
    groups = symbol_groups(binary)
    copies = {group["name"]: group["copies"] for group in groups}
    return {
        "stripped_bytes": stripped.stat().st_size,
        **sections(stripped),
        "solver_copies": {name: copies.get(name, 0) for name in SOLVER_SYMBOLS},
        "symbols": groups[:15],
    }
