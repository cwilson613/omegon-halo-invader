#!/usr/bin/env python3
import json
import os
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
    path.write_text("#!/bin/sh\n" + body)
    path.chmod(path.stat().st_mode | stat.S_IXUSR)


def main():
    binary = pathlib.Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as root:
        root = pathlib.Path(root)
        bins, reads, writes = root / "bin", root / "read", root / "write"
        for directory in (bins, reads, writes):
            directory.mkdir()
        executable(bins / "invader-info", 'if [ "$1" = "-i" ]; then echo "Invader 0.55.0.r4134.33518109"; else echo "Name: synthetic"; echo "Engine: pc"; echo "Build: test"; fi\n')
        executable(bins / "invader-build", 'echo "Invader 0.55.0.r4134.33518109"\n')
        map_path = reads / "synthetic.map"
        scenario_path = reads / "tutorial.scenario"
        map_path.write_bytes(b"project-authored synthetic fixture")
        scenario_path.write_text("synthetic")
        proc = subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, bufsize=1)
        try:
            config = {"invader_bin_dir": str(bins), "read_roots": str(reads), "write_roots": str(writes)}
            proc.stdin.write(json.dumps({"jsonrpc":"2.0", "id":0, "method":"bootstrap_config", "params":config}) + "\n")
            proc.stdin.flush()
            configured = json.loads(proc.stdout.readline())
            assert configured["result"] == {}
            tools = rpc(proc, {"jsonrpc":"2.0", "id":1, "method":"get_tools", "params":{}})
            assert len(tools["result"]) == 3
            probe = rpc(proc, {"jsonrpc":"2.0", "id":2, "method":"execute_halo_invader_probe", "params":{}})
            assert probe["result"]["qualified_release"]["version"] == "0.55.0"
            inspect = rpc(proc, {"jsonrpc":"2.0", "id":3, "method":"execute_halo_invader_map_inspect", "params":{"map_path":str(map_path)}})
            assert inspect["result"]["map"]["name"] == "synthetic"
            plan = rpc(proc, {"jsonrpc":"2.0", "id":4, "method":"execute_halo_invader_build_plan", "params":{"scenario_path":str(scenario_path), "output_path":str(writes / "tutorial.map"), "engine":"pc"}})
            assert plan["result"]["apply_available"] is False
            malformed = rpc(proc, {"jsonrpc":"2.0", "id":5, "method":"execute_halo_invader_map_inspect", "params":{"map_path":str(map_path), "argv":[]}})
            assert malformed["error"]["code"] in (-32602, "InvalidParams")
        finally:
            proc.stdin.close()
            proc.wait(timeout=5)
        assert proc.stdout.read() == "", "non-protocol stdout detected"
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
