# Invader 0.55.0 qualification

## Qualified identity

- Release: `0.55.0`
- Source commit: `33518109f2d7d1694a41b4ea7e957d244eb1866f`
- License: GPL-3.0-only

The extension checks fixed executable identities and invokes each executable with Invader's documented `-i` identity option. It requires the exact first line `Invader 0.55.0.r4134.33518109`, binding the release, revision count, and abbreviated qualified commit. This is stronger than a release-number-only check, but the locally built executable hashes below remain host/build-environment specific rather than portable release identities.

## Current evidence

| Area | Status | Evidence |
|---|---|---|
| Protocol and stdout hygiene | Implemented/tested | `tests/test_protocol.py` |
| Root containment and symlink escape | Implemented/tested | Rust unit tests |
| Exact source identity rejection | Implemented/tested | exact `0.55.0.r4134.33518109` match in Rust and protocol tests |
| Linux source build | Locally qualified | pinned source/submodule build and real protocol probe described below |
| `invader-info` overview CLI mapping | Implemented/tested | explicit `--type overview`; protocol fixture asserts the complete argument sequence |
| Build-plan CLI normalization | Implemented/tested | Xbox → `xbox-ntsc`, PC → `gbx-retail`, MCC → `mcc-cea`; scenario is normalized relative to the selected tags directory |
| Process timeout/output bounds | Implemented/tested | synthetic executables cover timeout/kill, stdout overflow, non-UTF-8 output, and bounded failure diagnostics |
| Executable identity and containment | Implemented/tested | fixed names, regular-file requirement, and executable-root symlink escape rejection |
| `invader-info` DTO mapping | Implemented against synthetic output | protocol tests |
| Real map fixtures | Not qualified | requires permitted `HALO_RESOURCE_ROOT` artifacts |
| Cache build apply | Unavailable | plan-only contract |

## Local Linux build evidence

On 2026-08-16, the two executables required by the initial extension surface were built on x86_64 NixOS from a detached checkout of the qualified source commit. The recursively initialized `ext/riat` submodule was pinned at `c1380cbfc708d89a3713af57b48d3f4368c34f8a`. CMake generated a Release Ninja build using a Nix-provided C/C++20, Rust, Corrosion, Qt6, SDL2, image, compression, and audio dependency environment.

Only `invader-info`, `invader-build`, and their shared `libinvader.so` were installed into an operator-local, versioned directory; no binaries or build products are committed to this repository. Both installed executables returned:

```text
Invader 0.55.0.r4134.33518109
```

The installed, runtime-patched executable hashes from this build are:

```text
invader-info   657b32b209488bed928e46ffe1b93800841428cdf5399a0203878577d3afebd3
invader-build  216c1c8a3e0e6f4d77006c589ce74ff3031adf1fbc94e814882e2fbda69293e8
```

These hashes document this local build; they are not yet a cross-platform signed allowlist. The release extension was exercised through JSON-RPC against these actual binaries. `halo_invader_probe` accepted both, returned the qualified full source commit, and emitted no non-protocol stdout.

CMake's unrestricted install target expected every Invader frontend and therefore stopped at an unbuilt unrelated target. The controlled installation deliberately copied only the two built frontends and `libinvader.so`, then set runtime search paths for the local library and immutable Nix dependencies. This does not affect the successful compilation or execution evidence for the supported surface.


## Restricted qualification procedure

1. Place legally permitted fixtures beneath `HALO_RESOURCE_ROOT`; never copy them into this repository.
2. Record hashes and provenance outside Git when redistribution is not permitted.
3. Run probe against binaries built or obtained from the qualified release and independently verify package/source provenance.
4. Compare map observations with Ringhopper without either extension invoking the other.
5. Record sanitized outcomes here; never record proprietary content or absolute operator paths.

No real Halo fixture qualification has yet been claimed. The local Linux executable build and real-binary probe are qualified only for executable identity and protocol integration; they do not qualify map parsing or cache construction against restricted content.
