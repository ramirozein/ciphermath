#!/usr/bin/env python3
from pathlib import Path
import re

from versioning import ROOT, parts, read, replace_one, run


def prepare(current: str, target: str) -> dict[Path, str]:
    major, minor, patch = parts(target)
    if not 1 <= major <= 255 or minor > 255 or patch > 65535:
        raise ValueError("Installer versions must be between 1.0.0 and 255.255.65535.")
    path = ROOT / "app/Version.xcconfig"
    config = read(path)
    config = replace_one(config, rf"^(MARKETING_VERSION=){re.escape(current)}(?=\r?$)", target)
    builds = re.findall(r"^CURRENT_PROJECT_VERSION=([1-9][0-9]*)\r?$", config, re.MULTILINE)
    if len(builds) != 1:
        raise ValueError("Check CURRENT_PROJECT_VERSION in app/Version.xcconfig.")
    build = int(builds[0]) + int(target != current)
    if build > 2_100_000_000:
        raise ValueError("The build number exceeds the Android limit.")
    config = replace_one(config, r"^(CURRENT_PROJECT_VERSION=)[0-9]+(?=\r?$)", str(build))
    return {path: config}


if __name__ == "__main__":
    run("Mobile / Desktop", prepare)
