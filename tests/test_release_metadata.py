#!/usr/bin/env python3

import subprocess
import sys
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class ReleaseMetadataTests(unittest.TestCase):
    def test_metadata_checker_passes(self) -> None:
        subprocess.run(
            [sys.executable, ROOT / "scripts/check-release-metadata.py"],
            cwd=ROOT,
            check=True,
        )

    def test_versions_are_v0_1_0_and_synchronized(self) -> None:
        with (ROOT / "Cargo.toml").open("rb") as source:
            cargo = tomllib.load(source)
        with (ROOT / "manifest.toml").open("rb") as source:
            manifest = tomllib.load(source)
        self.assertEqual(cargo["package"]["version"], "0.1.0")
        self.assertEqual(manifest["extension"]["version"], "0.1.0")
        self.assertEqual(cargo["package"]["description"], manifest["extension"]["description"])
        self.assertEqual(
            cargo["package"]["repository"],
            "https://github.com/cwilson613/omegon-halo-invader",
        )
        self.assertFalse(cargo["package"]["publish"])

    def test_ci_runs_locked_release_validation(self) -> None:
        workflow = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        self.assertIn("permissions:\n  contents: read", workflow)
        self.assertIn("scripts/check-release-metadata.py", workflow)
        self.assertIn("cargo test --locked", workflow)
        self.assertIn("cargo clippy --locked --all-targets -- -D warnings", workflow)
        self.assertIn("cargo build --locked --release", workflow)
        self.assertIn("cargo install cargo-audit --version 0.22.2 --locked", workflow)
        self.assertIn("cargo audit", workflow)
        self.assertIn("scripts/protocol-smoke.py", workflow)


if __name__ == "__main__":
    unittest.main()
