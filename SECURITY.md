# Security policy

## Supported versions

Security fixes are applied to the current `main` branch and latest published extension release. Historical Git revisions are not maintained as separate supported release lines.

## Reporting a vulnerability

Do not open a public issue for a suspected vulnerability.

Use GitHub private vulnerability reporting for the repository. If private reporting is unavailable, contact the maintainer through the public address on the repository owner's GitHub profile with only a request for a private channel; do not include exploit details in that initial message.

Include:

- affected extension and Invader revisions;
- operating system and Omegon version;
- reachable tool/RPC method and configuration;
- impact and minimal reproduction steps;
- whether a malformed map, tag, or synthetic executable is required;
- any proposed mitigation.

Do not submit proprietary Halo maps, tags, executables, credentials, or unrelated personal data. Prefer a project-authored synthetic fixture or a precise description of the malformed input.

## Security boundaries

Security-sensitive areas include executable identity and provenance, child-process timeouts and output bounds, JSON-RPC stdout hygiene, filesystem-root containment, symlink handling, malformed Invader output, plan/apply request binding, output staging, and unintended mutation. Invader is executed as a separate process with explicit argument arrays and bounded captured output; the extension must never expose generic shell or argv passthrough.

A signed or checksummed extension release does not establish the provenance of a separately installed Invader executable. The currently qualified identity is Invader 0.55.0 at source commit `33518109f2d7d1694a41b4ea7e957d244eb1866f`; see `docs/release-policy.md` for the distinction between extension and Invader provenance.
