# Invader 0.55.0 qualification

## Qualified identity

- Release: `0.55.0`
- Source commit: `33518109f2d7d1694a41b4ea7e957d244eb1866f`
- License: GPL-3.0-only

The extension checks fixed executable identities and requires each executable's `--version` output to contain the exact token `0.55.0`. This is an identity gate, not evidence that every binary was built from the qualified commit; provenance must be established during release packaging.

## Current evidence

| Area | Status | Evidence |
|---|---|---|
| Protocol and stdout hygiene | Implemented/tested | `tests/test_protocol.py` |
| Root containment and symlink escape | Implemented/tested | Rust unit tests |
| Exact version rejection | Implemented/tested | Rust and protocol tests |
| Process timeout/output bounds | Implemented | bounded runner; synthetic test coverage pending expansion |
| `invader-info` DTO mapping | Implemented against synthetic output | protocol tests |
| Real map fixtures | Not qualified | requires permitted `HALO_RESOURCE_ROOT` artifacts |
| Cache build apply | Unavailable | plan-only contract |

## Restricted qualification procedure

1. Place legally permitted fixtures beneath `HALO_RESOURCE_ROOT`; never copy them into this repository.
2. Record hashes and provenance outside Git when redistribution is not permitted.
3. Run probe against binaries built or obtained from the qualified release and independently verify package/source provenance.
4. Compare map observations with Ringhopper without either extension invoking the other.
5. Record sanitized outcomes here; never record proprietary content or absolute operator paths.

No real Halo fixture qualification has yet been claimed.
