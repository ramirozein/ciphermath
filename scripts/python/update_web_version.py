#!/usr/bin/env python3
import json
from pathlib import Path
import re
import tomllib

from versioning import ROOT, read, replace_one, run


def prepare(current: str, target: str) -> dict[Path, str]:
    web = ROOT / "web/package.json"
    workspace = ROOT / "Cargo.toml"
    lockfile = ROOT / "Cargo.lock"
    package = read(web)
    manifest = read(workspace)
    lock = read(lockfile)
    if json.loads(package)["version"] != current or tomllib.loads(manifest)["workspace"]["package"]["version"] != current:
        raise ValueError("The versions in web/package.json, Cargo.toml, and CHANGELOG.md must match.")

    old = re.escape(current)
    package = replace_one(package, rf'^([ \t]*"version":\s*"){old}(?=")', target)
    manifest = replace_one(manifest, rf'^(\[workspace\.package\]\s+version\s*=\s*"){old}(?=")', target)
    packages = tomllib.loads(lock)["package"]
    for path in sorted((ROOT / "core").glob("*/Cargo.toml")):
        crate = tomllib.loads(read(path))["package"]
        if crate.get("version") != {"workspace": True}:
            continue
        name = crate["name"]
        local = [p["version"] for p in packages if p["name"] == name and "source" not in p]
        if local != [current]:
            raise ValueError(f"Check the version of {name} in Cargo.lock.")
        pattern = rf'^(\[\[package\]\]\s+name = "{re.escape(name)}"\s+version = "){old}(?="\r?$)'
        lock = replace_one(lock, pattern, target)
    return {web: package, workspace: manifest, lockfile: lock}


if __name__ == "__main__":
    run("Web", prepare)
