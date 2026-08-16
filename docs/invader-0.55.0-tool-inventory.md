# Invader 0.55.0 frontend inventory and extension roadmap

## Scope and evidence

This inventory accounts for every user-facing frontend found in the pinned Invader source checkout at commit `33518109f2d7d1694a41b4ea7e957d244eb1866f`.

Evidence sources:

- upstream program documentation in `README.md`;
- frontend entry points under `src/<frontend>/`;
- each frontend's `CommandLineOption` schema and usage text;
- per-frontend CMake files; and
- generated Ninja targets from the qualified Linux build.

The upstream README lists 22 programs. Source inspection adds `invader-crc`, `invader-lightmap`, and `invader-scan`; the generated build also confirms the first two as enabled executable targets. `invader-scan` exists in source but its CMake option defaults to disabled. The complete source inventory is therefore **25 command-line frontends plus one GUI frontend**, for **26 user-facing programs**.

Internal targets such as `invader-header-gen`, `invader-header-version`, `invader-bitmap-p8-palette`, Qt autogen targets, and the `invader` library are build implementation details, not operator tools.

## Classification vocabulary

| Class | Meaning |
|---|---|
| Read-only | Reads maps/tags and reports information without intentionally changing inputs |
| Write-new | Produces a new artifact or staged output tree |
| In-place mutation | Can overwrite or rewrite source content |
| Mixed | Has both read-only and mutating modes that must be separated into different contracts |
| Exclude | Does not fit a bounded non-interactive extension contract |

Extension priority:

- **P0** — implemented initial surface.
- **P1** — next read-only contracts; low mutation risk and high inspection value.
- **P2** — useful plan/apply workflow after fixtures and digest binding exist.
- **P3** — specialized or high-risk workflow requiring staging and stronger qualification.
- **Excluded** — deliberately outside the extension.

## Complete frontend matrix

| Frontend | Purpose and principal inputs | Outputs / mutation | Class | Dependencies or constraints | Extension disposition | Current qualification |
|---|---|---|---|---|---|---|
| `invader-archive` | Resolve the dependency closure of a scenario or single tag; accepts engine, ordered tag roots, exclusions, and archive format | Archive file or copied tag directory; optional overwrite in copy mode | Write-new / overwrite-capable | LibArchive is optional at build time; several archive formats; dependency traversal | **P2** plan/apply. Fixed formats, staged destination, no overwrite, typed included/omitted manifest | Not built or exercised in current qualification |
| `invader-bitmap` | Compile bitmap tags from TIFF/TIFF/PNG/TGA/BMP source data; controls format, type, mipmaps, sprites, bump maps, dithering | Creates or modifies `.bitmap` tags | In-place mutation | LibTIFF; image decoding; data and tags roots; many content-dependent settings | **P2** staged compiler contract, one explicit source/tag mapping per request | Not qualified |
| `invader-bludgeon` | Repair selected classes of malformed tags, individually or in batches | Rewrites tags, potentially broad batch mutation | In-place mutation | Parallel batch operation; many repair modes; source behavior can be lossy | **P3** copy-to-stage plan/apply only; never source-root mutation | Not qualified |
| `invader-build` | Compile a scenario and tag dependency graph for Xbox, Gearbox PC/CE, MCC CEA, or native targets | Cache/map file; optional CRC forging and compression | Write-new | Engine-specific limits; optional resource maps/index/data/scripts; potentially long-running | **P0 plan implemented**; apply remains **P2** pending digest semantics and fixtures | Binary identity and plan normalization qualified; apply unavailable |
| `invader-collection` | Compile a `.tag_collection` from a text file containing tag paths | Creates/modifies tag collection | In-place mutation | Data and tags roots | **P2** staged compiler; bounded text input and typed diagnostics | Not qualified |
| `invader-compare` | Compare tag trees, maps, or map/tag combinations; path, functional, precision, search, and display modes | Report only | Read-only | Multiple logical inputs; can load resource maps; output may be large | **P1** typed comparison contract with 2–4 inputs, bounded searches/results, no arbitrary option surface | Not qualified |
| `invader-convert` | Convert supported tag groups, useful for cross-engine porting; supports single or batch selection | Writes converted tags and can overwrite outputs | Write-new / overwrite-capable | Conversion matrix is tag-class-specific; batch scope can be broad | **P2** plan/apply to clean output root; expose an enumerated conversion matrix | Not qualified |
| `invader-crc` | Calculate map CRC32; optionally fix header or forge a requested CRC | Report only, or rewrites map | Mixed | Explicitly rejects Xbox cache files according to source | **P1 inspect-only** CRC DTO; repair/forge split into **P3** copy-to-stage apply contracts | Not built or qualified |
| `invader-dependency` | Find tags that directly depend on a specified tag | Report only | Read-only | Tag-root search and tag path parsing | **P1** typed reverse-dependency query with bounded results | Not qualified |
| `invader-edit` | Read or assign tag fields using expression syntax; supports batch operations and scripting | Rewrites tags | In-place mutation | Expression language and broad field/type surface; batch selection | **P3** narrowly modeled operations only, staged copies, explicit before/after DTO; never expose raw expressions | Not qualified |
| `invader-edit-qt` | Interactive Qt GUI for browsing and editing tags | Interactive tag mutation | In-place mutation / GUI | Qt6, SDL2, display server, human interaction | **Excluded.** A GUI process is not a bounded JSON-RPC tool | Build target exists; not extension-qualified |
| `invader-extract` | Extract tags from a cache file; supports filtering and resource-map behavior | Writes a tag tree and can overwrite | Write-new / overwrite-capable | Map engine/protection/resource availability; large output sets | **P2** plan/apply with clean staging, typed manifest, limits, and atomic promotion | Not qualified |
| `invader-font` | Compile font tags from OTF/TTF source | Creates/modifies font tags | In-place mutation | FreeType is optional at build time; data and tags roots | **P2** staged compiler with explicit font source and output tag | Not qualified |
| `invader-index` | Export a map's tag order for use by `invader-build --with-index` | Writes a text index | Write-new | Map parser; output is deterministic text | **P1** read-only semantic projection returning ordered tag DTO; optional **P2** file export | Not qualified |
| `invader-info` | Display cache metadata through query types such as overview | Report only | Read-only | Query-specific output schemas; map parser | **P0 overview implemented. P1** add separately typed query contracts after enumerating and qualifying every output schema | Exact CLI mapping and Beaver Creek overview qualified |
| `invader-lightmap` | Export BSP lightmap meshes for external baking or import baked meshes into tags | Export files or mutate BSP/lightmap tags | Mixed, multi-stage | Blender/Cycles is external to Invader; scenario/BSP pairing; round-trip state | **P3** workflow with export manifest, external-artifact digest, import plan/apply, and staged tags | Built target exists; not qualified |
| `invader-model` | Compile `.model` or `.gbxmodel` tags from JMS source files | Creates/modifies model tags | In-place mutation | Data/tags roots; model type and geometry diagnostics | **P2** staged compiler with explicit model target and bounded JMS set | Not qualified |
| `invader-recover` | Recover source assets from bitmap/model/string/tag-collection/scenario-script tags | Writes data-tree artifacts | Write-new | Supported recovery methods differ by tag class; batch mode | **P2** staged recovery contract with enumerated method and output manifest | Not qualified |
| `invader-refactor` | Find and replace, move, or rename tag references across a tag tree | Broad tag-tree rewrites | In-place mutation | Potentially many dependents; collision and broken-reference risk | **P3** mandatory dry-run graph and digest-bound staged apply; no direct source mutation | Not qualified |
| `invader-resource` | Build bitmap, sound, or localization resource maps for supported engines | Writes resource map files | Write-new | CE stock tags/order requirements; outputs may not work with existing maps | **P2/P3** plan/apply only after stock-tag and compatibility fixtures exist | Not qualified |
| `invader-scan` | Scan maps for unknown hidden values in tags | Report only | Read-only diagnostic | Source frontend exists but CMake default is disabled; absent from current generated targets | **Deferred P1** only if deliberately enabled, reviewed, built, and output schema qualified | Not built; upstream-disabled by default |
| `invader-script` | Compile HSC scripts from data or tags into a scenario | Modifies scenario tag | In-place mutation | Engine-specific script semantics; data/tags source selection | **P2/P3** staged scenario compiler with explicit engine and source mode | Not qualified |
| `invader-sound` | Compile sound tags from WAV/FLAC permutations; controls encoding, sample rate, channels, split behavior | Creates/modifies sound tags | In-place mutation | libvorbis/libsamplerate; audio codecs; input constraints | **P2** staged compiler with enumerated encoding profile and bounded source set | Not qualified |
| `invader-string` | Compile string-list or Unicode string-list tags from source text | Creates/modifies string tags | In-place mutation | Data/tags roots and string-list type | **P2** staged compiler with explicit output type and encoding validation | Not qualified |
| `invader-strip` | Remove hidden data and recalculate tag CRC32 values, singly or in batches | Rewrites tags | In-place mutation | Broad batch capability; intentionally discards data | **P3** staged-copy plan/apply with before/after size/hash report | Not qualified |

## Capability families and ownership boundaries

### Map inspection and diagnostics

Frontends: `invader-info`, read-only `invader-crc`, `invader-index`, `invader-scan`, and map modes of `invader-compare`.

These are the strongest candidates for typed read-only tools. Ringhopper remains the preferred structured inspector. Invader contracts should be added only where Invader provides a distinct compatibility result, build-oriented diagnostic, or canonical behavior needed to qualify later mutation workflows. The extension must return DTOs rather than exposing raw text as its only contract.

### Dependency and comparison analysis

Frontends: `invader-dependency`, `invader-compare`, and dependency resolution within `invader-archive`.

These can support migration planning without mutation. Contracts need canonical tag identifiers, bounded result counts, explicit input roots, and stable comparison categories. An archive plan may reuse dependency analysis internally but must not become generic argument passthrough.

### Cache and resource construction

Frontends: `invader-build`, `invader-resource`, and `invader-index` as an ordering input.

These are high-value Invader-owned workflows. Apply operations require normalized plans, request digests, clean staging directories, operation-specific timeouts, validated outputs, and atomic promotion. Engine-specific behavior must be represented by enums and constraints rather than arbitrary flags.

### Tag extraction and source recovery

Frontends: `invader-extract` and `invader-recover`.

Both write potentially large trees. Plans must enumerate selected content, estimate or cap output counts/bytes where possible, define resource-map handling, reject protected or unsupported maps explicitly, and never merge into an existing source tree by default.

### Asset compilers

Frontends: `invader-bitmap`, `invader-collection`, `invader-font`, `invader-model`, `invader-script`, `invader-sound`, and `invader-string`.

Each compiler needs its own typed schema. Sharing a generic “compile” tool would violate the executable/argument ownership policy and erase materially different inputs, dependencies, and validation rules. Compilers should write to staging copies or clean output roots, then return diagnostics and artifact hashes.

### Tag transformation and repair

Frontends: `invader-bludgeon`, `invader-convert`, `invader-edit`, `invader-refactor`, and `invader-strip`.

These have the highest source-loss risk. Batch expressions and raw edit expressions must not cross the extension boundary. Every operation requires an enumerated transformation, a read-only impact plan, an exact input snapshot or digest, staged application, before/after manifests, and explicit promotion. Direct writes to read roots remain prohibited.

### Multi-stage external workflow

Frontend: `invader-lightmap`.

Lightmapping crosses Invader, exported mesh artifacts, and an external Blender/Cycles bake. It should be modeled as a workflow with provenance-bearing export and import stages, not as two boolean flags on a generic tool. The extension cannot qualify Blender output merely because Invader accepts it.

## Prioritized contract roadmap

### P1 — bounded read-only expansion

1. **Map information query family** — enumerate Invader 0.55.0 query types from source, define one DTO per stable output, and qualify each against synthetic maps plus permitted real fixtures.
2. **Map CRC inspection** — calculate/header comparison only; no repair or forge option.
3. **Map tag index** — return ordered typed entries and map identity; file export can follow separately.
4. **Tag reverse dependencies** — one canonical tag and one or more configured tag roots, with bounded results.
5. **Comparison plan/run** — exactly 2–4 typed inputs, explicit comparison mode, bounded searches and output, no mutation.

These contracts expand useful coverage without weakening the filesystem model.

### P2 — staged write-new workflows

1. Cache-build apply, after digest-bound plan semantics and synthetic build fixtures.
2. Archive plan/apply with fixed formats and no overwrite.
3. Extraction plan/apply into clean staging.
4. Recovery plan/apply into clean staging.
5. Individual asset compiler plan/apply contracts.
6. Resource-map plan/apply only after engine-specific fixtures.
7. Conversion into a distinct output tag root.

### P3 — destructive or multi-stage workflows

1. Bludgeon staged-copy repair.
2. Strip staged-copy cleanup.
3. Refactor graph plan and staged apply.
4. Narrow field-edit operations; never raw expression passthrough.
5. CRC repair/forge on staged map copies.
6. Script compilation into staged scenario copies.
7. Lightmap export/import workflow with external artifact digests.

### Deliberate exclusions

- `invader-edit-qt`: interactive GUI and display lifecycle.
- Generic executable, argv, shell, batch-expression, or edit-expression tools.
- Direct mutation of configured read roots.
- Build-internal generators and library targets.
- `invader-scan` until its disabled-by-default status and diagnostic stability receive an explicit decision.

## Qualification gaps

The current evidence qualifies only:

- exact `invader-info` and `invader-build` executable identities;
- `invader-info --type overview` argument mapping and DTO parsing;
- overview inspection of the identified Beaver Creek fixture;
- cache-build request planning and target normalization; and
- process/root safety behavior exercised by existing tests.

It does **not** qualify the other frontends merely because they exist in the same source tree. Each added contract requires executable build identity, strict schema review, synthetic fixture tests, path and process-bound tests, stable DTO qualification, and—where content behavior matters—permitted real fixture evidence.
