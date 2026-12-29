# The gates

Every gate is a task of moon, and `moon ci --downstream deep --include-relations` is the gate of the
tree. Only its exit code says whether the tree is green: no single crate, no single gate and no run
of tests replaces it. It runs locally in the dev shell, and nowhere else:

```
nix develop --command moon ci --downstream deep --include-relations
```

The gate is this command with both flags and nothing less. Every page names it with both flags, and
the hook `gates hook` stops a run without them, because without them
the gate passes without the tests of the crates a change reaches.

The gate runs a task only where a changed file affects it. A task is affected by a file its own
inputs name, and through its relations: a task whose dependency is affected is affected as well,
and so on to every task that depends on it, however deep. moon follows the relations only with
`--downstream deep`, since without that flag it stops at the direct dependents, and only with
`--include-relations`, since moon without it ignores every task an affected dependency marks. The
flag is no variable of the dev shell: `MOON_INCLUDE_RELATIONS` would reach every `moon run` as
well, and `moon run` stops with an error on it without `--affected`. A change of the sources of one
crate thus runs the tests of that crate and of every crate that depends on it, and the cache decides
which of them has to work again: a task whose hash is unchanged returns its cached result, and the
hash reaches every crate it depends on through `deps` with the cache strategy `hash`. A task whose
inputs are empty is never affected by a file, only through its relations. The gate compares a
revision with its base, which takes the whole history.

## Where the gates come from

No gate lives in this repository. The repository `rust-harness-gates` contains them, as rules and
words in data files and one program that reads them, and it is the input `rust-harness-gates` of the
flake. `flake.lock` pins the commit, and the dev shell puts the program on `PATH` as `gates`. No
crate, no member and no directory of this repository belongs to the gates:

| Command | What it does |
|---|---|
| `gates check` | judges the tree and prints every finding |
| `gates book` | prints the book of terms of every crate |
| `gates coverage <crate>` | runs the tests of the crate and judges the regions they reach, with every further argument passed to cargo |
| `gates commit <file>` | judges the message of a commit |
| `gates hook` | judges the call of a tool an agent is about to make: it refuses a command that breaks a rule and repeats the rule of the nouns on every change of a vocabulary |
| `gates test <program>` | runs every test of a program of tests in a process of its own, each within a bound of time |

`.claude/settings.json` calls `gates hook` through `direnv exec`, so the hook binds a session that was
not started in the dev shell as well. direnv has to be allowed in the repository once, with
`direnv allow`. Where the dev shell does not evaluate, the hook cannot start and lets every call
pass: a hook that refused then would also block the repair of `flake.nix`.

`nix flake update rust-harness-gates` takes the newest gates. A rule that is wrong is changed
in `rust-harness-gates`, for every project at once, and never circumvented here.

`gates.toml` at the root contains what only this repository needs. The owner decides each entry but
those of `languages`, which list what a foreign crate declares and which whoever uses a name adds:

```toml
nouns = ["posting"]
texts = ["foo"]

[admissions]
unsafe-code = ["crates/memory/infrastructure/mapping"]

[foreign_names]
"packages/git/configuration" = ["fooBar"]

[languages]
rust = ["Vec", "push"]
std = ["TcpListener", "bind"]
wgpu = ["Device", "create_buffer"]
```

`nouns` lists nouns in -ing and -ed, `texts` more words no text may contain, `admissions` the paths a
gate does not judge, `foreign_names` for one file the exact names another program reads, although they
contain a refused word, and `languages` the foreign names the code uses: `rust` and `std` for the
language and its standard library, which every crate speaks, and one key for every dependency as
`Cargo.toml` writes it, which counts for every crate that depends on it directly. The gates contain no
such name themselves. Where `language` refuses a foreign name, it joins the list of its crate here. `gates coverage`
reads `admissions` as well: `coverage` lists the code no test can reach, such as the code that opens a
real device.

A gate of Nix is a check of the flake, so `nix flake check` runs the same gates.

## How a crate is gated

Every crate is a project of moon with a `moon.yml` that names it, tags it `crate`, the tag of its
family and the tag of its layer, and declares the crates it depends on in `dependsOn`. It inherits
its gates from `.moon/tasks/crate.yml`:

| Task | What it does |
|---|---|
| `sources` | lists what compiling the crate reads, `Cargo.toml`, `build.rs` and `src`, and reaches the `sources` of its production dependencies |
| `documents` | lists everything else of the crate, its README, `book.toml`, `docs`, `moon.yml`, `nix`, `tests` and `assets`, for the gates of the root |
| `package_definition` | lists `Cargo.toml` and `nix` of the crate and reaches those of its dependencies |
| `cargo/build/crate`, `cargo/crate` | build with the profile `release` and run the tests through nextest, in `target/moon/crate` |
| `cargo/coverage` | runs `gates coverage`, which measures the region coverage and judges it, in `target/moon/coverage` |
| `cargo/clippy` | runs `cargo clippy` over the crate and its tests, in `target/moon/clippy`; the root `Cargo.toml` denies every warning, so a finding fails it |
| `ci` | the three above, in `moon ci --downstream deep --include-relations` |
| `nix/build/crate`, `nix/build/coverage`, `nix/build/clippy` | the same gates pure, over a copy of the tree, outside `moon ci --downstream deep --include-relations`; `<crate>:pure` runs them |

A crate of the layer `presentation` inherits `.moon/tasks/presentation.yml` too. Its task
`nix/build/presentation` is part of its `ci` and builds the check `<crate>`, and with it everything
the program is compiled from. It runs when the `package_definition` of the program, the toolchain,
the setting of Cargo or a check of the flake changes, and not when a source changes, so a file or a
tool that a `nix/default.nix` does not name is found where the manifest changes. A source that starts
to need such a file while every manifest stays as it is shows only in `nix flake check`, which runs
before the commit that ends a larger piece of work.

A task lists only the files of its own project as its inputs, and every one of them it reads, so the
gate never does any work twice: every task that compiles a crate lists its `Cargo.toml`, `*.rs` and
`src`, and every task that builds, runs or judges its tests adds its `tests`. Everything else reaches the hash of a task through `deps` with the cache
strategy `hash`: the `sources` of every crate it depends on, `workspace:toolchain`,
`workspace:cargo_setting` and `workspace:flake`. A project reads no file of another project; a crate
tests against fixtures of its own.

The gates of the tree are one task of the root, `nix/build/gates`, which lists every entry of the
root as an input. It takes seconds, so nothing divides it, and the gate `pipeline` refuses a task of
the root that leaves an entry out. A project beside the crates, such as a package of
foreign code, names its own `sources` and `documents` in its own `moon.yml`, as the tracked entries
of its directory and never as `**/*` of the directory: a glob over a directory with build output
walks every file of that output whenever moon hashes, and the hashing of the cache then takes
seconds. A task that drives a program of the workspace depends on the task `cargo/build/crate` of
that crate and runs `target/moon/crate/release/<program>`, which Cargo builds incrementally, never
`nix build` of the package, which builds every crate again on every change. A task names the
environment of its command in its `env`, never inline in the command.

The environment the tests of a crate need is set in the `env` of its tasks in its `moon.yml`, and is
the environment its `nix/default.nix` names in its attribute `check`. An end-to-end crate is one the
`default-filter` of `.config/nextest.toml` leaves out as `package(=<crate>)`. Only that filter
states it: the checks of the flake, the coverage and the gates `test` and `pipeline` read it there. The shared
task `cargo/crate` passes for such a crate and runs no test, so its `moon.yml` names the command
of that task itself. The runner `NATIVE_TEST_RUNNER` of the dev shell bounds the time of every test,
and `mergeArgs: 'replace'` drops the arguments of the shared command:

```yaml
tasks:
  cargo/crate:
    command: 'cargo test --release --locked --tests --package $project'
    env:
      CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER: '${NATIVE_TEST_RUNNER}'
    options:
      mergeArgs: 'replace'
```

Every crate built without the standard library, so every core, has the tag `nostd`. With the tag it
inherits `.moon/tasks/nostd.yml`. The task `cargo/compilation/web_assembly` is part of its `ci` and
runs `cargo check --release --locked --target wasm32v1-none --package <crate>` with the target
directory `target/moon/compilation`. The task `nix/build/compilation/web_assembly` is part of its
`pure` and builds the check `compilation-web_assembly-<crate>`, which the attribute
`compilationTargets` of its `nix/default.nix` names. A check links nothing.

## The commit message

The message of a commit is judged when the commit is made, by the hook `commit-msg`. The dev shell
installs `gates commit` as that hook. It refuses a subject that is no Conventional Commit
of the types `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `style`
and `test`, a message that has a trailer, and a message that contains a word
that is wrong in every technical text.

## The tags

Every crate has the tag of its layer, which the check `layer` derives from its path:

| Tag | Crates |
|---|---|
| `domain` | every crate under a `core` |
| `application` | every crate named `application` |
| `infrastructure` | every crate under an `infrastructure` |
| `presentation` | every crate under a `presentation` |

and the tag of its family:

| Tag | Crates |
|---|---|
| the name of a product | every crate under `crates/<product>`, one tag for every product |
| `nostd` | every crate built without the standard library |

`.moon/workspace.yml` admits for a crate of each tag only the dependencies tagged as follows, and
moon refuses to build its graph where a dependency breaks that. A dependency with the same tag is
always admitted:

| A crate tagged | may depend only on a crate tagged |
|---|---|
| `domain` | `domain` |
| `application` | `domain` |
| `infrastructure` | `infrastructure`, `application` |
| `presentation` | `presentation`, `application`, `infrastructure` |
| `wootswitch` | `wootswitch` |
| a product | the product itself and the technologies it composes |
| `nostd` | `nostd`, so a crate built without the standard library never reaches a crate built with it |

A technology never admits the tag of a product. The dependencies of the scopes
`development` and `build` count as well, so a test of the domain names no adapter.

A linked crate, such as `domain_driven_design_application`, is no project of moon. The gates `layer`
and `adapter` read its layer from its name, so a linked core and a linked adapter are refused like
those of this repository.

## What each gate refuses

`gates check` prints one line for every finding, `[GATE] path:line:column: what is wrong`:

| Gate | What it refuses |
|---|---|
| `format`, `statix`, `deadnix`, `rustfmt`, `shell` | what `nixfmt`, `statix`, `deadnix`, `cargo fmt` and `shellcheck` report |
| `comment` | a comment in Nix, shell, Python or Rust, the shebang excepted, test modules included |
| `unsafe-code` | `unsafe`, the lint `unsafe_code` set in the manifest of a crate, and a workspace manifest that does not forbid it |
| `lint` | a crate without `[lints]` with `workspace = true`, and a crate with an admitted `unsafe` whose own lints lack `warnings = "deny"` |
| `language` | an identifier not made, without a gap, of whole terms of its languages: its own `vocabulary.toml`, those of the crates it depends on, linked crates included, the foreign crates its manifest names, and Rust; an identifier with letters outside ASCII. A name the code declares, a binding, a field or an item, passes only on terms; a name a foreign language lists may be used but not declared again, so a parameter `runtime` needs the term `Runtime` |
| `ubiquitous-language` | a book `docs/UBIQUITOUS_LANGUAGE.md` that differs from what `gates book` prints from the `vocabulary.toml` |
| `participle` | a term whose head, its last word, is a participle; a noun of a product that ends in -ing or -ed, such as `Posting`, joins `nouns` in `gates.toml` |
| `unused-term` | a term no package name and no identifier of production code spells |
| `embedding` | a file outside `src` that a source embeds with `include_str!` or its like and that the `nix/default.nix` of the crate names neither in `compilationPaths` nor, where only a test embeds it, in `testPaths`; Cargo finds such a file and the build of Nix does not |
| `sibling` | sibling directories, crates or modules whose names begin with the same word, but for the families directly under `crates` |
| `verb` | a function named for a thing whose body is no getter |
| `word` | in every file of the tree but the foreign schemas in `.taplo`, a text or a name that contains a word that is wrong in every technical text, and in Rust, Nix and shell a name, the names of tests included, that contains a word `docs/STYLE.md` refuses |
| `error` | a type named `Error`, `use crate::Error`, a text field such as `reason` in an error, an opaque `Box<dyn Error>`, a text made from an error and stored |
| `signature` | an `as` cast outside `From` or `TryFrom`, a function that returns a `Result` and is not named `try_`, a numeric literal with a suffix or underscores, lower-case hexadecimal |
| `interface` | a glob import, a `pub use` past its own child, a `pub use` of another crate's item, a second publication of what a child published |
| `model` | a struct named `..Model` that derives `Props`, which a caller fills past its view; the view derives `Props`, and the component makes its model from it |
| `test` | a source that starts a program or names a library behind infrastructure in a crate that is not end-to-end, a test attribute anywhere but in front of the module `tests` at the bottom, a file under `tests` outside `tests/assets` and the suites a profile of `.config/nextest.toml` selects by `binary(~<suite>)`, a decision inside the entry of a program, its `src/main.rs` or the `src/lib.rs` of a `cdylib`, a module that reaches the `tests` of the crate root, the feature `fixture` enabled outside `[dev-dependencies]` |
| `layer` | a type whose `type Layer` is not the layer its path gives, a tag of moon that is not that layer, a production dependency that points outward, a core named by anyone but the application of its own family, a core or an application that names another crate than its core and `domain_driven_design_application`, and a core without `#![no_std]` |
| `adapter` | a production dependency on an adapter from a crate that is neither an adapter nor a program |
| `dependencies` | a member of the workspace that is no crate, a crate that is no member, a crate without a `moon.yml`, a `dependsOn` that does not name exactly the path dependencies of its `Cargo.toml` with their scope |
| `crate-name` | a package name or a moon `id` that is not the path under `crates` with `/` replaced by `_` |
| `pipeline` | a check of the flake no task builds, a task that names a check the flake does not have, a root task missing from the root `ci` or one that leaves out an entry of the root, an end-to-end crate whose task `cargo/crate` runs no test |
| `outputs` | an output of the flake `docs/OUTPUTS.md` does not state, and a row of an output that is gone |
| `book` | a book that does not build or draws a warning, a page its summary names that does not exist, a page its summary leaves out or names twice |

The tasks of a crate refuse the rest:

| Task | What it refuses |
|---|---|
| `<crate>:cargo/crate` | a crate that does not build, and a test of it that fails |
| `<crate>:cargo/clippy` | what `cargo clippy` reports for the crate, its tests included |
| `<crate>:cargo/coverage` | a region of production code under the `src` of the crate that no test reaches; `src/main.rs`, the `src/lib.rs` of a `cdylib` and the test module are not judged |
| `<crate>:cargo/compilation/<target>` | for a crate whose `nix/default.nix` names the attribute `compilationTargets`, a crate that does not compile for that target |

Every rule has a case that breaks it in the tests of `rust-harness-gates`, with the finding it prints.

## Running one by hand

A single gate is a way to look at one failure and says nothing about the tree.

```
nix develop --command gates check
nix develop --command gates coverage <crate>
nix build --print-build-logs .#checks.x86_64-linux.gates
```
