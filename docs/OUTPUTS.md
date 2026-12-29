# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`, and one whose name contains `<core>` is a row for every core.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `clippy-<crate>` | check | the lints of clippy over the crate and its tests |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `compilation-web_assembly-<core>` | check | the core, compiled for a target without the standard library |
| `gates` | check | every gate that judges the tree |
| `wootswitch` | package | the program `wootswitch` with its completions |
| `default` | package | the package `wootswitch` |
| `wootswitch` | module | the NixOS module `programs.wootswitch` |
| `default` | module | the NixOS module `wootswitch` |
| `default` | shell | the dev shell `wootswitch` |
| `formatter` | formatter | the formatter of `nix fmt` |

A crate that sets `connectedDevice` in its `nix/default.nix` has no check but `clippy-<crate>`, as
`nix/flake/checks/README.md` states.

Another crate that builds without the standard library adds a row of its own,
`compilation-web_assembly-<name of the crate>`.
