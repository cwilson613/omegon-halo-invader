#!/usr/bin/env python3
"""Opt-in compatibility check using an operator-supplied Halo map.

The fixture remains outside this repository. Set HALO_RESOURCE_ROOT to the
acquisition root or a directory containing beavercreek.map, and optionally set
HALO_INVADER_BIN_DIR and HALO_INVADER_EXTENSION_BIN.
"""

import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile

EXPECTED_MAP_SHA256 = "fcbcf73a22fd2e819c5f670edb333eff529ca1b7980ebbffbf6b21cf12b56db4"
EXPECTED_MAP_SIZE = 13_097_000
EXPECTED_SCENARIO = "beavercreek"
EXPECTED_ENGINE = "Halo Custom Edition (Gearbox)"
EXPECTED_BUILD = "01.00.00.0609"


def locate_map(root: pathlib.Path) -> pathlib.Path:
    direct = root / "beavercreek.map"
    if direct.is_file():
        return direct
    matches = list(root.rglob("beavercreek.map"))
    if len(matches) != 1:
        raise RuntimeError(f"expected exactly one beavercreek.map beneath HALO_RESOURCE_ROOT, found {len(matches)}")
    return matches[0]


def rpc(proc: subprocess.Popen, request: dict) -> dict:
    assert proc.stdin is not None and proc.stdout is not None
    proc.stdin.write(json.dumps(request) + "\n")
    proc.stdin.flush()
    line = proc.stdout.readline()
    if not line:
        stderr = proc.stderr.read() if proc.stderr else ""
        raise RuntimeError(f"extension exited before responding: {stderr}")
    response = json.loads(line)
    if "error" in response:
        raise RuntimeError(response)
    return response["result"]


def main() -> int:
    resource_root_text = os.environ.get("HALO_RESOURCE_ROOT")
    if not resource_root_text:
        print("SKIP: HALO_RESOURCE_ROOT is not set")
        return 0

    resource_root = pathlib.Path(resource_root_text).resolve(strict=True)
    map_path = locate_map(resource_root).resolve(strict=True)
    if not map_path.is_file() or map_path.stat().st_size != EXPECTED_MAP_SIZE:
        raise RuntimeError("Beaver Creek fixture size does not match the qualified fixture")
    if hashlib.sha256(map_path.read_bytes()).hexdigest() != EXPECTED_MAP_SHA256:
        raise RuntimeError("Beaver Creek fixture digest does not match the qualified fixture")

    extension = pathlib.Path(os.environ.get("HALO_INVADER_EXTENSION_BIN", "target/release/omegon-halo-invader")).resolve(strict=True)
    invader_bin = pathlib.Path(os.environ.get("HALO_INVADER_BIN_DIR", "/home/wilson/.local/opt/invader/0.55.0/bin")).resolve(strict=True)

    with tempfile.TemporaryDirectory(prefix="omegon-halo-invader-qualification-") as write_root:
        proc = subprocess.Popen(
            [extension],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
        )
        try:
            rpc(proc, {
                "jsonrpc": "2.0", "id": 1, "method": "bootstrap_config",
                "params": {
                    "invader_bin_dir": str(invader_bin),
                    "read_roots": str(resource_root),
                    "write_roots": write_root,
                },
            })
            probe = rpc(proc, {"jsonrpc": "2.0", "id": 2, "method": "execute_halo_invader_probe", "params": {}})
            result = rpc(proc, {
                "jsonrpc": "2.0", "id": 3, "method": "execute_halo_invader_map_inspect",
                "params": {"map_path": str(map_path)},
            })
        finally:
            assert proc.stdin is not None
            proc.stdin.close()
            proc.wait(timeout=5)

        assert proc.returncode == 0
        assert proc.stdout is not None and proc.stdout.read() == "", "non-protocol stdout detected"
        assert probe["qualified_release"]["commit"] == "33518109f2d7d1694a41b4ea7e957d244eb1866f"
        assert result["map"]["scenario_name"] == EXPECTED_SCENARIO
        assert result["map"]["engine"] == EXPECTED_ENGINE
        assert result["map"]["build_string"] == EXPECTED_BUILD
        assert result["observations"]["integrity"] == "Clean"
        assert result["observations"]["crc32"] == "0x07B3876A (matches header)"
        assert result["observations"]["map_type"] == "Multiplayer (matches header)"
        assert result["observations"]["stock_tag_order"] == "Matched"

    print(json.dumps({
        "fixture_sha256": EXPECTED_MAP_SHA256,
        "scenario_name": EXPECTED_SCENARIO,
        "engine": EXPECTED_ENGINE,
        "build_string": EXPECTED_BUILD,
        "integrity": "Clean",
        "crc32": "0x07B3876A (matches header)",
    }, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
