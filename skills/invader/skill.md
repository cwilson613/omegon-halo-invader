# Invader extension usage

Use Invader for legacy Halo construction and transformation workflows. Prefer Ringhopper for structured read-only inspection and verification. Invader 0.55.0 has 26 user-facing programs, but this extension exposes only explicitly modeled and qualified contracts; program existence does not imply tool availability.

Before calling a tool, configure the exact Invader 0.55.0 executable directory and distinct read/write roots. Call `halo_invader_probe` first. Use `halo_invader_map_inspect` only for permitted map files beneath a read root. `halo_invader_build_plan` is read-only and cannot execute a build.

Never request generic arguments, shell commands, arbitrary executables, source overwrites, or paths outside configured roots.
