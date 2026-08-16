#!/usr/bin/env python3
import json
import pathlib
import stat
import subprocess
import sys
import tempfile


def rpc(proc, request):
    proc.stdin.write(json.dumps(request) + "\n")
    proc.stdin.flush()
    line = proc.stdout.readline()
    if not line:
        raise AssertionError(f"extension exited; stderr={proc.stderr.read()}")
    return json.loads(line)


def executable(path, body):
    path.write_text("#!/bin/sh\nset -eu\n" + body)
    path.chmod(path.stat().st_mode | stat.S_IXUSR)


def successful(response):
    assert "error" not in response, response
    return response["result"]


def main():
    binary = pathlib.Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as root_text:
        root = pathlib.Path(root_text)
        bins, reads, writes = root / "bin", root / "read", root / "write"
        tags = reads / "tags"
        for directory in (bins, tags, writes):
            directory.mkdir(parents=True)
        executable(
            bins / "invader-info",
            'if [ "$1" = "-i" ]; then\n'
            '  echo "Invader 0.55.0.r4134.33518109"\n'
            'else\n'
            '  test "$1" = "--type" && test "$2" = "overview" && test "$3" = "$EXPECTED_MAP"\n'
            '  echo "Scenario name: synthetic"\n'
            '  echo "Engine: gbx-retail"\n'
            '  echo "Build string: test"\n'
            'fi\n',
        )
        executable(bins / "invader-build", 'test "$1" = "-i"\necho "Invader 0.55.0.r4134.33518109"\n')
        map_path = reads / "synthetic.map"
        scenario_path = tags / "levels" / "tutorial.scenario"
        scenario_path.parent.mkdir()
        map_path.write_bytes(b"project-authored synthetic fixture")
        scenario_path.write_text("synthetic")
        environment = dict(**__import__("os").environ, EXPECTED_MAP=str(map_path.resolve()))
        proc = subprocess.Popen(
            [binary],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
            env=environment,
        )
        try:
            config = {
                "invader_bin_dir": str(bins),
                "read_roots": str(reads),
                "write_roots": str(writes),
            }
            successful(rpc(proc, {"jsonrpc": "2.0", "id": 0, "method": "bootstrap_config", "params": config}))
            tools = successful(rpc(proc, {"jsonrpc": "2.0", "id": 1, "method": "get_tools", "params": {}}))
            assert len(tools) == 3
            probe = successful(rpc(proc, {"jsonrpc": "2.0", "id": 2, "method": "execute_halo_invader_probe", "params": {}}))
            assert probe["qualified_release"]["commit"].startswith("33518109")
            inspect = successful(rpc(proc, {"jsonrpc": "2.0", "id": 3, "method": "execute_halo_invader_map_inspect", "params": {"map_path": str(map_path)}}))
            assert inspect["source"]["query"] == "overview"
            assert inspect["map"] == {
                "path": str(map_path.resolve()),
                "scenario_name": "synthetic",
                "engine": "gbx-retail",
                "build_string": "test",
            }
            plan = successful(rpc(proc, {"jsonrpc": "2.0", "id": 4, "method": "execute_halo_invader_build_plan", "params": {
                "scenario_path": str(scenario_path),
                "tags_directory": str(tags),
                "output_path": str(writes / "tutorial.map"),
                "engine": "pc",
            }}))
            assert plan["apply_available"] is False
            assert plan["normalized_request"]["relative_scenario"] == "levels/tutorial"
            assert plan["normalized_request"]["invader_target"] == "gbx-retail"
            assert plan["invocation_preview"] == [
                "invader-build", "--game-engine", "gbx-retail", "--tags", str(tags.resolve()),
                "--output", str((writes / "tutorial.map").resolve()), "levels/tutorial",
            ]
            malformed = rpc(proc, {"jsonrpc": "2.0", "id": 5, "method": "execute_halo_invader_map_inspect", "params": {"map_path": str(map_path), "argv": []}})
            assert "error" in malformed
            outside_tags = rpc(proc, {"jsonrpc": "2.0", "id": 6, "method": "execute_halo_invader_build_plan", "params": {
                "scenario_path": str(map_path), "tags_directory": str(tags),
                "output_path": str(writes / "bad.map"), "engine": "pc",
            }})
            assert "error" in outside_tags
        finally:
            proc.stdin.close()
            proc.wait(timeout=5)
        assert proc.stdout.read() == "", "non-protocol stdout detected"
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
