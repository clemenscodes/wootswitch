# compilation

The checks `compilation-<target>-<crate>` of a crate whose `nix/default.nix` names the attribute
`compilationTargets`, a set of the name of each target and its triple, such as
`{ web_assembly = "wasm32v1-none"; }`. Each calls `cargo check --release --locked --target <triple>
--package <crate>` with crane over the paths `nix/lib/crate_paths` derives for the crate. A check
links nothing, so it needs no linker of the target. The toolchain of `rust-toolchain.toml` has
the standard library, or for `wasm32v1-none` only `core` and `alloc`, of every target it names, so
a crate that reaches the standard library there, its own code or a crate from crates.io, is
refused.

It runs with the tools and in the environment the attribute `check` of the crate names, as the check
`<crate>` does, so the build script of a dependency finds the compiler and the paths it needs.
