# checks

The checks of the flake. `docs/GATES.md` states what each refuses.

| Check | What it is |
|---|---|
| `<crate>` | builds a crate and runs its tests |
| `coverage-<crate>` | runs `gates coverage` for a crate |
| `clippy-<crate>` | runs `cargo clippy` for a crate and its tests |
| `compilation-<target>-<crate>` | compiles a crate whose `nix/default.nix` names `compilationTargets` for each of them, as `compilation/README.md` states |
| `gates` | runs `gates check` over the tree |

The crates are the members of the root `Cargo.toml` under `crates`, and nothing lists them again. The
paths the checks of a crate read come from Cargo: `nix/lib/crate_paths` follows the path dependencies
of its `Cargo.toml` and takes the manifest and the sources of every crate it reaches. The
`nix/default.nix` of a crate names by hand only what Cargo does not name: `compilationPaths`, what
compiling the crate reads besides its sources, such as a `build.rs`, which every crate that reaches it
receives too, and `testPaths`, what its own tests read, such as `tests/assets`.

`nextest` runs pure unit tests, which start no program and touch no infrastructure. A crate whose
tests reach a browser, an X server, a compositor, a GPU driver, a database or the input devices has
end-to-end tests. The `default-filter` of `.config/nextest.toml` leaves it out as
`package(=<crate>)`, so `cargo nextest run` on a machine never reaches it, and both checks of the
crate read that filter and run its tests through `cargo test` instead.

A crate whose tests need more than Rust names it in the attribute `check` of its `nix/default.nix`: a
function of the packages it names, called with `callPackage`, that yields the `inputs` its tests link
and load, the `environment` they run in, the Cargo `features` they are built with and the `tools`
its build and its tests run, such as
`{ postgresql }: { inputs = [ postgresql ]; environment = { DATABASE_PROGRAM = "${postgresql}/bin/postgres"; }; }`,
which starts a real PostgreSQL for the tests of an adapter.

Where the tests of a crate need a device of the kernel, the same function yields `kernelModules`, and
both checks of the crate run in a virtual machine, as `virtual_machine/README.md` states.

A crate whose tests need a device connected to the machine, such as a keyboard, sets
`connectedDevice = true` in its `nix/default.nix`, because the sandbox of Nix reaches no device. The
flake then has no check of the crate that runs its tests, only `clippy-<crate>`. Its `moon.yml` leaves
the tasks of the other checks out through `workspace.inheritedTasks.exclude`, and its tasks
`cargo/crate` and `cargo/coverage` alone judge its tests.
