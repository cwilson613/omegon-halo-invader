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


if __name__ == "__main__":
    unittest.main()
