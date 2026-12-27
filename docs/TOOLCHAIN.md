# The toolchain

The dev shell of the flake contains every tool of the repository:

```
nix develop
```

No tool is installed outside it, and no task of moon reaches a tool the dev shell does not contain.

## Rust

`rust-toolchain.toml` pins the toolchain with `clippy`, `llvm-tools`, `rustfmt`, `rust-analyzer` and
`rust-src`, and its targets:

| Target | How it is built |
|---|---|
| `wasm32v1-none` | `cargo check`, for every crate tagged `nostd`, never shipped |
| `x86_64-unknown-linux-gnu` | `cargo build` |

`wasm32v1-none` is WebAssembly without the standard library. No program is built for it. Every
crate tagged `nostd` is checked for it with `cargo check`, so a crate that reaches the standard
library, its own code or a crate from crates.io, is refused, which the tag `nostd` proves only for
the crates of the workspace.

## rustfmt

The rustfmt of the repository is the package `nix/flake/packages/rustfmt`: the rustfmt of the same
release with one patch that adds the option `assignment_rhs_break`. `rustfmt.toml` sets it to
`"SameLine"`, so no line ends right after an `=`, a `=>` or a `:`; each right-hand side starts on the
line of its token and breaks only inside itself.

The dev shell puts this rustfmt first on `PATH` and names it in `RUSTFMT`, so `rustfmt`, `cargo fmt`
and rust-analyzer all use it, and the gate `rustfmt` runs `cargo fmt --all --check` with it. A new
release of Rust needs a new hash of its source tarball in that package and a patch that applies.

## nextest

`.config/nextest.toml` ends every test after 20 seconds. Its default filter leaves out every
end-to-end crate. The profile `debug` fails fast and is what an agent runs; the profile `release` is
what `moon ci --downstream deep --include-relations` runs.
