# Release policy

Only Invader 0.55.0 at source commit `33518109f2d7d1694a41b4ea7e957d244eb1866f` is qualified.

A version change requires all of the following before merge or release:

1. source/release and GPL dependency review;
2. fixed executable identity and version-probe review;
3. native dependency and supported-platform review;
4. protocol/DTO compatibility review;
5. synthetic fixture and permitted qualification-fixture execution;
6. timeout, output-bound, containment, and symlink-escape testing;
7. an explicit documented release decision.

Floating branches, newer versions, and merely compatible output are rejected. Extension releases must not bundle Invader binaries or restricted Halo content. Release artifacts must preserve the independent-process licensing boundary and document how operators obtain qualified Invader binaries.

Mutation capabilities require separate plan/apply contracts, digest binding to the normalized request, clean staging, bounded execution, post-operation verification, and atomic promotion where possible. Until each requirement is implemented and qualified, apply remains unavailable.

## Potential signed-release and binary-provenance path

A future release may provide cryptographic evidence for two separate supply-chain identities. These claims must remain distinct:

1. **Extension provenance** proves which repository revision produced an extension artifact.
2. **Invader binary provenance** proves which reviewed Invader source revision produced each executable accepted by the extension.

Signing an extension tag or artifact alone does not establish the provenance of an operator-installed Invader executable. The current exact `-i` identity probe binds the reported release and abbreviated source commit, but it is not a cryptographic source-provenance proof.

### Signed extension release

A release pipeline should:

- build only from a protected, signed `vX.Y.Z` tag;
- run the complete validation suite before packaging;
- publish source archives and platform-specific extension binaries;
- publish SHA-256 checksums, an SBOM, and build metadata;
- sign artifacts and attestations with Sigstore keyless signing bound to the repository's GitHub Actions identity, or an equivalently auditable signing identity;
- pin workflow actions by immutable commit and grant the workflow minimum permissions; and
- record the extension commit, Rust toolchain, locked dependency graph, target triple, and workflow identity in the attestation.

An initial release may be labeled **synthetic-contract qualification only**. It must not imply that real Halo fixtures or externally supplied Invader binaries were qualified.

### Qualified Invader binary manifest

For each supported operating system and architecture, a separately signed manifest should contain:

- exact executable name;
- SHA-256 digest and file size;
- Invader release `0.55.0` and source commit `33518109f2d7d1694a41b4ea7e957d244eb1866f`;
- source archive digest;
- compiler, linker, dependency, target, and build-option identities;
- build-recipe revision and provenance attestation reference; and
- qualification evidence and approval date.

The preferred evidence is a reproducible build from the pinned source plus a SLSA-style provenance attestation. If reproducibility is unavailable, the release must state that limitation and retain an auditable trusted-builder attestation rather than claiming source equivalence.

### Future probe enforcement

Once qualified manifests exist, `halo_invader_probe` should require all of the following before advertising an executable as qualified:

1. the fixed expected executable name;
2. exact self-reported version `0.55.0`;
3. a SHA-256 digest present in the signed platform manifest; and
4. successful verification of the manifest against a pinned release identity or trust policy.

Manifests should be bundled with a signed extension release or fetched only through an authenticated, digest-pinned update mechanism. Verification failure must fail closed. Operator overrides, if ever introduced, must be explicit and must report the executable as unqualified.

Invader binaries and restricted Halo content remain outside extension release artifacts. This path is a future design direction, not a current qualification claim.
