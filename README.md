# omegon-halo-invader

A GPL-3.0-only Omegon extension exposing typed, bounded workflows from Invader **0.55.0** (`33518109f2d7d1694a41b4ea7e957d244eb1866f`). Invader remains a separately installed process suite; no Invader or Halo content is vendored here.

## Supported contracts

- `halo_invader_probe` verifies exact executable names and release version.
- `halo_invader_map_inspect` executes an explicit `invader-info --type overview <map>` query and returns extension-owned JSON.
- `halo_invader_build_plan` validates a scenario and tags directory, maps the high-level Xbox/PC/MCC selection to an explicit Invader target, and previews the complete normalized invocation without mutation.

Build apply and extraction are unavailable. Ringhopper remains the preferred structured read-only inspector; this extension owns legacy construction and transformation workflows.

Invader 0.55.0 contains 26 user-facing programs. The initial three extension contracts are a deliberately narrow qualified subset, not an accounting of the suite. See [`docs/invader-0.55.0-tool-inventory.md`](docs/invader-0.55.0-tool-inventory.md) for the complete frontend matrix, mutation classification, qualification state, and prioritized contract roadmap.

## Configuration

`invader_bin_dir` is an absolute directory containing qualified executables. `read_roots` and `write_roots` are newline-separated absolute directories. They must exist, be canonicalizable, and not overlap. Inputs resolve beneath read roots; future outputs resolve beneath distinct write roots.

## Build and install

```sh
cargo build --locked --release
omegon extension install .
```

During installation, configure `invader_bin_dir` with the directory containing the separately installed, qualified Invader executables. Configure `read_roots` and `write_roots` as distinct absolute directory sets. The extension package includes its Invader workflow skill and registers it automatically.

Invader binaries are not bundled. Build or obtain Invader 0.55.0 from the qualified source commit `33518109f2d7d1694a41b4ea7e957d244eb1866f`, then independently establish binary provenance appropriate to your environment. The extension's exact identity probe is a compatibility boundary, not cryptographic proof that an executable came from that source.

## Validation

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
python3 -m unittest discover -s tests -v
python3 scripts/protocol-smoke.py target/release/omegon-halo-invader
```

Tests use synthetic executables and project-authored files by default. An operator-supplied Beaver Creek compatibility fixture can be checked without copying it into the repository:

```sh
HALO_RESOURCE_ROOT=/path/to/acquisition \
HALO_INVADER_BIN_DIR=/path/to/invader/bin \
python3 scripts/qualify-beavercreek.py
```

The opt-in script verifies the qualified fixture SHA-256 before invoking the release extension and checks only sanitized overview metadata. Restricted qualification artifacts must remain under `HALO_RESOURCE_ROOT` and must never be committed.

## Release and qualification status

Version 0.1.0 is an initial, deliberately narrow extension release. It qualifies the three contracts listed above, including Beaver Creek overview inspection on the documented external fixture. It does not qualify every Invader frontend, universal map compatibility, cache-build apply, extraction, or mutation. See [`docs/invader-0.55.0-qualification.md`](docs/invader-0.55.0-qualification.md) for the evidence and [`docs/release-policy.md`](docs/release-policy.md) for provenance boundaries.

The `v0.1.0` release tag and artifacts are unsigned. Published checksums establish artifact identity only; they do not prove the provenance of separately installed Invader binaries.

## Support and security

Report ordinary defects through the repository issue tracker. Report suspected vulnerabilities privately according to [`SECURITY.md`](SECURITY.md). Include the extension version, operating system, Invader identity, affected tool, and the smallest synthetic reproduction. Do not attach proprietary Halo content.

## License and content

This extension is licensed under GPL-3.0-only. Invader 0.55.0 is GPL-3.0-only and remains a separate process and installation. No Invader binaries, Halo executables, maps, tags, textures, sounds, HEK packages, or unclear-rights derivatives are bundled or relicensed. Operators must supply content and executables they are authorized to use.
