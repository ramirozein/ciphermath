import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[3]


class VersionCommands(unittest.TestCase):
    def setUp(self):
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for pattern in (
            "CHANGELOG.md", "Cargo.toml", "Cargo.lock", "core/*/Cargo.toml",
            "web/package.json", "app/Version.xcconfig", "scripts/python/*.py",
        ):
            for source in ROOT.glob(pattern):
                destination = self.root / source.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source, destination)

    def command(self, product, *args, success=True):
        script = self.root / f"scripts/python/update_{product}_version.py"
        result = subprocess.run(
            [sys.executable, "-B", script, *args], cwd=self.root / "web",
            capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0 if success else 2, result.stderr)
        return result.stdout.strip()

    def snapshot(self):
        return {p: p.read_bytes() for p in self.root.rglob("*") if p.is_file()}

    def test_web_updates_workspace_and_only_local_packages(self):
        app = self.root / "app/Version.xcconfig"
        native = app.read_bytes()
        old = self.command("web", "--check")
        major, minor, _ = map(int, old.split("."))
        target = f"{major}.{minor + 1}.0"
        self.command("web", "minor", "--note", "Added a new page.", "--note", "Improved navigation.")
        self.assertEqual(self.command("web", "--check"), target)
        self.assertEqual(json.loads((self.root / "web/package.json").read_text())["version"], target)
        packages = tomllib.loads((self.root / "Cargo.lock").read_text())["package"]
        original = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
        for before, after in zip(original, packages, strict=True):
            expected = before if "source" in before else dict(before, version=target)
            self.assertEqual(after, expected)
        self.assertEqual(app.read_bytes(), native)
        log = (self.root / "CHANGELOG.md").read_text()
        self.assertIn(f"### {old} —", log.split("## Mobile / Desktop")[0])
        self.assertIn("- Added a new page.\n- Improved navigation.", log)

    def test_native_build_and_changelog_are_independent(self):
        web = self.command("web", "--check")
        before = self.command("app", "--check")
        major, minor, patch = map(int, before.split("."))
        target = f"{major}.{minor}.{patch + 1}"
        config = self.root / "app/Version.xcconfig"
        build = int(dict(line.split("=") for line in config.read_text().splitlines())["CURRENT_PROJECT_VERSION"])
        self.command("app", target, "--note", "Improved the native file picker.")
        self.assertEqual(self.command("app", "--check"), target)
        self.assertIn(f"CURRENT_PROJECT_VERSION={build + 1}\n", config.read_text())
        self.assertEqual(self.command("web", "--check"), web)
        log = (self.root / "CHANGELOG.md").read_text().split("## Mobile / Desktop")[1]
        self.assertIn(f"### {before} —", log)
        self.assertIn("- Improved the native file picker.", log)

    def test_simulation_and_invalid_versions_leave_files_intact(self):
        original = self.snapshot()
        for product in ("app", "web"):
            self.command(product, "major", "--dry-run")
            for version in ("0.0.1", "01.2.3", "2.0", "1.2.3-beta", self.command(product, "--check")):
                self.command(product, version, success=False)
        self.command("app", "256.0.0", success=False)
        self.assertEqual(self.snapshot(), original)

    def test_default_changelog_entries_are_in_english(self):
        for product in ("web", "app"):
            self.command(product, "patch")
        log = (self.root / "CHANGELOG.md").read_text(encoding="utf-8")
        for heading in ("Web", "Mobile / Desktop"):
            latest = log.split(f"## {heading}\n", 1)[1].split("### ", 2)[1]
            self.assertIn("- Updated the version number.", latest)

    def test_mismatched_lockfile_aborts_before_writing(self):
        path = self.root / "Cargo.lock"
        path.write_text(path.read_text().replace('name = "ciphermath-core"', 'name = "missing"'))
        original = self.snapshot()
        self.command("web", "patch", success=False)
        self.assertEqual(self.snapshot(), original)

