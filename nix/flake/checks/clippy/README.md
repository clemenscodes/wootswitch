# clippy

The check `clippy-<crate>` of every crate. It calls `cargo clippy --release --locked --all-targets
--package <crate>` with crane over the paths `nix/lib/crate_paths` derives for the crate, its tests
included. The root `Cargo.toml` denies every warning, those of clippy too, so a finding fails the
check. It links nothing and runs no test.

It runs with the inputs, the features, the tools and in the environment the attribute `check` of the
crate names, as the check `<crate>` does.
