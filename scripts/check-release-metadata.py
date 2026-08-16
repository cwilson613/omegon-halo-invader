#!/usr/bin/env python3
"""Validate synchronized, publishable extension metadata."""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXPECTED_BINARY = "target/release/omegon-halo-invader"
EXPECTED_LICENSE = "GPL-3.0-only"
EXPECTED_NAME = "omegon-halo-invader"
EXPECTED_SKILL = ("invader", "skills/invader/skill.md")
EXPECTED_VERSION = "0.1.0"
EXPECTED_REPOSITORY = "https://github.com/cwilson613/omegon-halo-invader"


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def main() -> int:
    try:
        with (ROOT / "Cargo.toml").open("rb") as source:
            cargo = tomllib.load(source)
        with (ROOT / "manifest.toml").open("rb") as source:
            manifest = tomllib.load(source)

        package = cargo["package"]
        extension = manifest["extension"]
        require(package["name"] == extension["name"] == EXPECTED_NAME, "name mismatch")
        require(package["version"] == extension["version"] == EXPECTED_VERSION, "version mismatch")
        require(package["description"] == extension["description"], "description mismatch")
        require(package["license"] == EXPECTED_LICENSE, "unexpected package license")
        require(package.get("publish") is False, "extension crate must not be published")
        require(package.get("repository") == EXPECTED_REPOSITORY, "unexpected repository URL")
        require(package.get("homepage") == EXPECTED_REPOSITORY, "unexpected homepage URL")
        require(package.get("documentation") == f"{EXPECTED_REPOSITORY}#readme", "unexpected documentation URL")
        require(manifest["runtime"]["binary"] == EXPECTED_BINARY, "unexpected binary path")
        require(extension["sdk_version"] == "0.25", "unexpected SDK compatibility version")

        config = manifest["config"]
        require(config["invader_bin_dir"]["required"] is True, "invader_bin_dir must be required")
        require(config["read_roots"]["required"] is True, "read_roots must be required")
        require(config["write_roots"]["required"] is True, "write_roots must be required")

        skills = manifest.get("skills", [])
        require(len(skills) == 1, "exactly one embedded skill is required")
        require((skills[0].get("name"), skills[0].get("path")) == EXPECTED_SKILL, "unexpected embedded skill")
        require((ROOT / EXPECTED_SKILL[1]).is_file(), "embedded skill file is missing")
        for required_file in ("LICENSE", "README.md", "SECURITY.md", "docs/release-policy.md"):
            require((ROOT / required_file).is_file(), f"{required_file} is missing")
    except (OSError, KeyError, TypeError, ValueError, tomllib.TOMLDecodeError) as error:
        print(f"release metadata invalid: {error}", file=sys.stderr)
        return 1

    print(f"release metadata valid: {package['version']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
