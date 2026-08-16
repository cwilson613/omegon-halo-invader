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
