import pathlib
import subprocess
import unittest


class RepositoryContractTests(unittest.TestCase):
    def test_manifest_has_no_generic_process_surface(self):
        manifest = pathlib.Path("manifest.toml").read_text()
        self.assertNotIn("argv", manifest)
        self.assertNotIn("shell", manifest)

    def test_protocol_smoke(self):
        binary = pathlib.Path("target/debug/omegon-halo-invader")
        if not binary.exists():
            subprocess.run(["cargo", "build", "--locked"], check=True)
        subprocess.run(["python3", "scripts/protocol-smoke.py", str(binary)], check=True)

    def test_operator_fixture_qualification_is_opt_in(self):
        environment = dict(__import__("os").environ)
        environment.pop("HALO_RESOURCE_ROOT", None)
        result = subprocess.run(
            ["python3", "scripts/qualify-beavercreek.py"],
            check=True,
            capture_output=True,
            text=True,
            env=environment,
        )
        self.assertEqual(result.stdout.strip(), "SKIP: HALO_RESOURCE_ROOT is not set")


if __name__ == "__main__":
    unittest.main()
