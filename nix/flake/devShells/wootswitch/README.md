# wootswitch

The dev shell of the repository, entered with `nix develop`. It has the Rust toolchain of
`rust-toolchain.toml`, moon, nextest, LLVM for the coverage, the formatter of the flake, jq, and
`gates` with every tool `gates check` calls: nixfmt, statix, deadnix, shellcheck and mdbook.
It also has `libudev` with pkg-config, which hidapi links, and `lsusb` of usbutils, which lists the
keyboards.

On every entry it installs `gates commit` as the hook `commit-msg` of git, and it runs
`moon sync`, because `.moon/workspace.yml` turns the sync of the pipeline off: so the schemas under
`.moon/cache/schemas` that every configuration of moon names in its `$schema` exist.

It puts the rustfmt of `nix/flake/packages/rustfmt` before the toolchain on `PATH` and names it in
`RUSTFMT`, so `rustfmt`, `cargo fmt` and rust-analyzer know the option `assignment_rhs_break` that
`rustfmt.toml` sets, as `docs/TOOLCHAIN.md` states.

It names `gates test`, which runs every test in a process of its own within a bound of time, in
`NATIVE_TEST_RUNNER`, which the `moon.yml` of every native end-to-end crate hands to cargo as its
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER`, the runner its check names in Nix.

`.envrc` at the root enters this shell through nix-direnv and watches every `.nix` file under `nix`.
