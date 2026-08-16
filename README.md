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

## Build and test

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
