"""Resolve an optional workstation's configured build or scratch path for verification tools."""
from pathlib import Path

CONFIG = Path(__file__).resolve().parents[1] / ".project-storage.toml"


def managed_path(key):
    """Return the configured absolute directory, or None in a standard public checkout."""
    if not CONFIG.is_file():
        return None
    import tomllib

    with CONFIG.open("rb") as config:
        path = Path(tomllib.load(config)["paths"][key])
    if not path.is_absolute():
        raise ValueError(f"{CONFIG}: expected an absolute {key} path")
    return path


if __name__ == "__main__":
    import sys

    print(managed_path(sys.argv[1]) or "")
