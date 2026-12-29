"""Shared release and changelog operations for the two version commands."""

import argparse
from collections.abc import Callable
from datetime import date
from pathlib import Path
import re
from tempfile import NamedTemporaryFile

ROOT = Path(__file__).resolve().parents[2]
CHANGELOG = ROOT / "CHANGELOG.md"
BUMP = ("major", "minor", "patch")


def read(path: Path) -> str:
    return path.read_bytes().decode("utf-8")


def parts(version: str) -> tuple[int, ...]:
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", version):
        raise ValueError(f"Invalid version {version!r}. Use X.Y.Z without leading zeros.")
    values = tuple(map(int, version.split(".")))
    if max(values) >= 2**64:
        raise ValueError("Version component out of range.")
    return values


def next_version(current: str, request: str) -> str:
    old = parts(current)
    if request in BUMP:
        index = BUMP.index(request)
        new = (*old[:index], old[index] + 1, *([0] * (2 - index)))
        request = ".".join(map(str, new))
    if parts(request) <= old:
        raise ValueError(f"The new version must be greater than {current}.")
    return request


def replace_one(text: str, pattern: str, value: str) -> str:
    result, count = re.subn(pattern, lambda m: m[1] + value, text, flags=re.MULTILINE)
    if count != 1:
        raise ValueError(f"Expected exactly one match for {pattern!r}.")
    return result


def insert_entry(log: str, product: str, version: str, notes: list[str]) -> str:
    header = f"## {product}"
    if log.splitlines().count(header) != 1:
        raise ValueError(f"Check the {product} section in CHANGELOG.md.")
    start = log.index(header) + len(header)
    newline = "\r\n" if "\r\n" in log else "\n"
    entry = [f"### {version} — {date.today().isoformat()}", ""]
    for note in notes or ["Updated the version number."]:
        if not note.strip() or note.splitlines() != [note]:
            raise ValueError("Provide one line of text per --note.")
        entry.append(f"- {note.strip()}")
    return log[:start] + newline * 2 + newline.join(entry) + log[start:]


def write_file(path: Path, content: str) -> None:
    stream = NamedTemporaryFile(dir=path.parent, delete=False)
    temp = Path(stream.name)
    try:
        with stream:
            stream.write(content.encode("utf-8"))
        temp.chmod(path.stat().st_mode)
        temp.replace(path)
    finally:
        temp.unlink(missing_ok=True)


def save(updates: dict[Path, str]) -> None:
    originals = {path: read(path) for path in updates}
    written = []
    try:
        for path, content in updates.items():
            write_file(path, content)
            written.append(path)
    except OSError:
        for path in reversed(written):
            write_file(path, originals[path])
        raise


def run(product: str, prepare: Callable[[str, str], dict[Path, str]]) -> None:
    parser = argparse.ArgumentParser(description=f"Update the Ciphermath {product} version.")
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("version", nargs="?", help="X.Y.Z, major, minor, or patch")
    action.add_argument("--check", action="store_true", help="Validate and print the current version")
    parser.add_argument("--note", action="append", default=[], help="Add a changelog entry in English (repeatable)")
    parser.add_argument("--dry-run", action="store_true", help="Preview changes without writing files")
    args = parser.parse_args()
    if args.check and (args.note or args.dry_run):
        parser.error("Use --check on its own.")

    guard = ROOT / ".update-version"
    writing = not (args.check or args.dry_run)
    if writing:
        try:
            guard.mkdir()
        except FileExistsError:
            parser.error(f"Another version update is in progress ({guard}).")
        except OSError as error:
            parser.error(str(error))
    try:
        log = read(CHANGELOG)
        match = re.search(rf"^## {re.escape(product)}\r?\n\r?\n### (\S+) ", log, re.MULTILINE)
        if not match:
            raise ValueError(f"The {product} version is missing from CHANGELOG.md.")
        current = match[1]
        parts(current)
        target = current if args.check else next_version(current, args.version)
        updates = prepare(current, target)
        if args.check:
            print(current)
            return
        updates[CHANGELOG] = insert_entry(log, product, target, args.note)
        if writing:
            save(updates)
        print(f"{product} {current} -> {target}" + (" (dry run)" if args.dry_run else ""))
        for path in updates:
            print(path.relative_to(ROOT))
    except (OSError, ValueError, KeyError) as error:
        parser.error(str(error))
    finally:
        if writing:
            guard.rmdir()
