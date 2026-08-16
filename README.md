# omegon-halo-invader

[![CI](https://github.com/cwilson613/omegon-halo-invader/actions/workflows/ci.yml/badge.svg)](https://github.com/cwilson613/omegon-halo-invader/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/cwilson613/omegon-halo-invader)](https://github.com/cwilson613/omegon-halo-invader/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](LICENSE)

A work-in-progress [Omegon](https://github.com/styrene-lab/omegon) extension that exposes selected [Invader](https://github.com/SnowyMouse/invader) workflows through typed, bounded contracts.

This project is usable for the contracts listed below, but it is not a complete wrapper around Invader. `main` stays live, and release tags mark working checkpoints as the extension grows.

## What works now

| Tool | Status | Behavior |
|---|---|---|
| `halo_invader_probe` | Implemented and tested | Verifies fixed executable names and the exact qualified Invader release identity. |
| `halo_invader_map_inspect` | Implemented and fixture-qualified | Runs the fixed `invader-info --type overview <map>` query and returns extension-owned JSON. |
| `halo_invader_build_plan` | Implemented and tested | Validates an Xbox, PC, or MCC cache-build request and previews the complete normalized invocation without executing it. |

The qualified Invader baseline is **0.55.0** at source commit `33518109f2d7d1694a41b4ea7e957d244eb1866f`.

Build apply, extraction, and mutating workflows are not exposed yet. Invader 0.55.0 contains 26 user-facing programs; the current three contracts are the first useful slice, not the intended final surface. The [complete frontend inventory and roadmap](docs/invader-0.55.0-tool-inventory.md) records what exists, its mutation risk, and likely implementation order.

Ringhopper remains the preferred structured read-only Halo inspector. This extension focuses on Invader-specific compatibility, construction, and transformation workflows.

## Install a release

Download the archive and `SHA256SUMS` from the [latest release](https://github.com/cwilson613/omegon-halo-invader/releases/latest), then verify and install it:

```sh
sha256sum -c SHA256SUMS
tar -xzf omegon-halo-invader-0.1.0-x86_64-unknown-linux-gnu.tar.gz
omegon extension install ./omegon-halo-invader-0.1.0
```

The published binary currently targets `x86_64-unknown-linux-gnu`. You can build from source on other supported Rust platforms.

Invader is a separate installation and is **not bundled**. Build or obtain Invader 0.55.0 from the qualified source revision above and place the required executables in a dedicated directory.

## Build from source

Requires Rust 1.82 or newer.

```sh
git clone https://github.com/cwilson613/omegon-halo-invader.git
cd omegon-halo-invader
cargo build --locked --release
omegon extension install .
```

The extension package includes its Invader workflow skill and registers it automatically.

## Configure

Installation requires three settings:

- `invader_bin_dir` — absolute directory containing the qualified Invader executables;
- `read_roots` — one absolute input root per line; and
- `write_roots` — one absolute output or staging root per line.

All roots must exist and be canonicalizable. Read and write roots must not overlap. Inputs must resolve beneath a read root; future mutating operations will resolve outputs beneath a distinct write root. Escaping symlinks and unexpected executable names are rejected.

## Development status and releases

This repository is intentionally iterative:

- `main` is the live development line;
- release tags identify tested, useful checkpoints;
- a release only claims the contracts documented for that version; and
- unfinished Invader coverage does not block improvements to working functionality.

Version `v0.1.0` qualifies the three current contracts, including an end-to-end `invader-info` overview check against the documented external Beaver Creek fixture. It does **not** claim universal map compatibility or qualify cache-build apply, extraction, mutation, or every Invader frontend.

Read the [qualification record](docs/invader-0.55.0-qualification.md) for exact evidence and limitations. The [release policy](docs/release-policy.md) explains why extension artifact identity and separately installed Invader binary provenance are distinct claims.

## Validate

```sh
python3 scripts/check-release-metadata.py
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
python3 -m unittest discover -s tests -v
python3 scripts/protocol-smoke.py target/release/omegon-halo-invader
```

Ordinary tests use synthetic executables and project-authored files. A legally held Beaver Creek fixture can be checked without copying it into this repository:

```sh
HALO_RESOURCE_ROOT=/path/to/acquisition \
HALO_INVADER_BIN_DIR=/path/to/invader/bin \
python3 scripts/qualify-beavercreek.py
```

The script verifies the known fixture SHA-256 before invoking the extension and records only sanitized overview metadata. Restricted qualification artifacts must remain outside Git beneath `HALO_RESOURCE_ROOT`.

## Security and process boundaries

Each tool owns its executable and complete argument schema. The extension provides no generic executable selector, argv passthrough, or shell surface. Child processes use argument arrays, null stdin, piped and bounded output, and operation-specific timeouts. Unknown JSON fields are rejected.

Report ordinary defects through the [issue tracker](https://github.com/cwilson613/omegon-halo-invader/issues). Report suspected vulnerabilities privately according to [SECURITY.md](SECURITY.md). Do not attach proprietary Halo content.

## License and content

This extension is GPL-3.0-only. Invader 0.55.0 is also GPL-3.0-only and remains an independently installed process suite.

No Invader binaries, Halo executables, maps, tags, textures, sounds, HEK packages, or unclear-rights derivatives are bundled or relicensed. Operators must supply content and executables they are authorized to use.
