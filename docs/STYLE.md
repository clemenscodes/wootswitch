# Style

## The first rule

**Every identifier says WHAT it is, never HOW it came to be.** This rule ranks above every other
rule of this repository, by far, and it is not negotiable.

Every identifier and every term of a vocabulary contains a noun, the thing it names. A participle,
an adjective or an adverb comes only in front of the noun it qualifies and never alone, and a word
that only reports an act or a state names nothing. `whole`, `written` and `own` are no names, and no
`vocabulary.toml` ever admits a term without a noun. Where no noun fits, the name in the code is
wrong and the code is renamed, and the word is never admitted.

## Words that are always wrong

Some words are wrong in every technical text. `words.toml` of `rust-harness-gates` lists
every form of them, and it is the one file that spells them. No identifier, string, comment, test, document
or commit message contains one. Every other rule of naming applies to names alone, and to every name,
the names of tests included.

## The other rules

These rules are binding, always. They are neither reminders nor preferences. Code that breaks one
of them is not finished. Where a rule names a gate, the gate is listed in `docs/GATES.md`.

They bind every language of this repository, not only Rust. The examples are Rust, and the section
"Every language" at the end states how each rule applies to Nix, shell and SQL. They bind code. A
document is prose and is free.

`docs/ARCHITECTURE.md` states the architecture these rules serve.

## Names

Every identifier is English. Every identifier states its full meaning. No abbreviations, no single
letters, no shortened forms.

```rust
struct KeyValue { }
let account_state = account.state();
let hardware_address = interface.address;
```

An acronym is spelled out, always, wherever it appears: `DomainDrivenDesign`,
`UniversallyUniqueIdentifier`. A proper name that is only ever spelled as letters is no acronym and
stays as it is.

The axes of a space are the `x_axis`, the `y_axis` and the `z_axis`. A single letter is no word, so
the letter of an axis appears only in front of `axis`.

A name is what a reader receives instead of a comment, so it has to suffice on its own.

**Every identifier contains a noun, at least one.** That is true of a type, a field, a variable, a
constant, a variant of an enum, a module, a crate and a free function, and of every key, setting
and name of a configuration. An identifier without a noun is valid only as a method of a type,
because there the type is the noun, so `entry.term()` and `lexer.next()` are names and a field
`wipe`, a variant `Absent` and a setting `unreadable` are not. A word that is a noun and also a verb
counts as a noun only where the identifier means the noun.

## No value is named for an act

No variable is ever named `written`, `taken`, `waiting` or any other participle alone. A participle
appears in a name only in front of the noun it qualifies.

**Every value is a noun for what it is, and never for what an action left behind.** A method may be
a verb in the present tense, `read_file`, `parse_instruction`, because a method acts. A value never
acts. The deciding question is whether the sentence "this value is a ..." can be completed with the
name alone. Where it needs a verb to be completed, the name is wrong.

```rust
let text = fs::read_to_string(path)?;
let finding_count = findings.len();
let addresses = location.try_addresses()?;
```

Nothing in this repository speaks. A program does not say, tell, speak, ask or answer. It requests
and it responds. A name states a meaning, a type constrains a value, a test proves a behavior, and
a gate refuses.

Every word of an identifier belongs to the language of its context, or the identifier is wrong.

## Domain types instead of primitives

A primitive never represents a domain concept across a function boundary or in a struct field. If
a value has a meaning, it is a named type, and that type is what is passed, stored and returned.

```rust
fn bind(&self, port: Port) -> Listener { }
struct Endpoint { host: Hostname, port: Port }
```

The primitive appears in exactly one location, inside the type that gives it meaning, in its
constructor and its accessor. The test is whether a caller can pass the wrong number for the concept
and it still compiles. Where it can, the type is missing.

A `bool` that names a domain state is a primitive too. It becomes a two-variant enum,
`DiskPresence::{Presence, Absence}` rather than `disk_exists: bool`. A `bool` stays where its
domain is exactly the domain of `bool`, and as a flag on a clap `Args` struct, which is clap's
interface.

The exception is a primitive used in arithmetic. An offset, an index or a count may stay `usize`.

## A type admits exactly its concept

A type admits exactly the values of its concept, and a constructor that can produce a value outside
it is wrong however convenient it is.

A thing knows exactly as much as its task needs, and no more. A layer does its own work, publishes
the one result of that work, and hides everything it needs for the work.

## Wrapping results and intermediate values

The result of a computation is a named struct, even with one field. It costs nothing, and it is
what lets the value implement `From`, `Display`, `IntoIterator` and `FromStr`. This matters most for
a `Vec` and for any foreign type, where wrapping is the only way to implement a trait at all.

## No tuples

No plain tuples, no tuple structs, no newtype wrappers. A named struct with named fields, always.

```rust
struct MemoryRange { start: u64, length: u64 }
```

The one exception is the argument of `From` or `TryFrom`, which may be a tuple, destructured in the
signature so the parts are named where they are read.

```rust
impl TryFrom<(Spelling, Definition)> for Term {
    fn try_from((spelling, definition): (Spelling, Definition)) -> Result<Self, Self::Error> { }
}
```

A tuple that a std or third-party API returns, such as the pair of `.enumerate()`, is destructured
into named variables on the spot and never stored, returned or built by hand.

## Files and modules

Every file of Rust is `lib.rs`, `main.rs` or `mod.rs`, and the build script of a crate is
`build.rs`. There is no other name. A concept is a directory, and the concept lives in the `mod.rs`
of that directory. No module inside a crate repeats the name of the crate.

A `mod.rs` defines exactly one concept: one struct, or one enum, or one trait. Its inherent impls,
its trait impls and its tests belong in that same file. A second struct means a second directory.

Every line of code about one field of a struct belongs in the module of the concept of that field,
and the module of the struct only composes its fields.

Two siblings whose names begin with the same word are two parts of one concept, and that concept is
missing as their parent. `session_key` beside `session_request` is wrong; they are `session/key`
and `session/request`. The same applies to crates. Where a sibling already is that concept, the
others become its children. Where the shared word is no noun, the names change, never the rule. The
gate `sibling` refuses such a pair. The rule does not apply to the families directly under `crates`:
each is a concept of its own, so `account` beside `account_supervision` is correct.

Every child of a directory is the same kind of thing as its siblings. If the sentence that names
the children needs "and also", something belongs one level down.

There is no module called `util`, `utils`, `helpers`, `common`, `misc` or `shared`. Those names mark
a concept that was not found.

## Crates

The code is split into many small crates, and new ones are created often. A concept that more than
one crate needs becomes a crate of its own, with one purpose and no dependency that purpose does not
need. There are never too many crates, only too few. A crate never contains another crate, so crates
that belong together are directories side by side below a directory that is no crate.

A crate is named for its full path under `crates`, every segment joined by an underscore:
`crates/ledger/core/account` is `ledger_core_account`. Its project of moon
has the same `id`. The gate `crate-name` refuses every other name.

The root of a crate contains the directories `docs`, `assets`, `nix`, `src` and `tests` and no other,
beside its files `Cargo.toml`, `moon.yml`, `book.toml`, `README.md` and `build.rs`.

A dependency is added with `cargo add`, never by editing `Cargo.toml` by hand, and every version in
`[workspace.dependencies]` is pinned exactly, `=x.y.z`.

## The tree follows the domain

A subconcept of a concept is a directory inside that concept. This binds the directories under
`crates`, the crates, the modules inside a crate and every directory of the repository alike.

A directory, a crate and a module are named for what they are in the domain, never for an activity.
`strip`, `parse`, `load` and `sync` are activities and no names. `binary_stripper`, `overlay` and
`entry` are names. An agent noun such as `stripper` names a thing that does the activity.

A module of the infrastructure is named for the adapter it is, such as `postgres` or `file_system`,
and a module of the presentation for what it presents.

Whether a word is an activity or a thing is a question no search answers. So every name of a module,
a crate and a directory is proposed and approved before it is created.

## Layers publish, modules do not

A layer publishes the types that leave it, one `pub(crate) use` per type, in the `mod.rs` of the
layer and nowhere else.

```rust
mod error;
mod language;
mod port;

pub(crate) use error::Error;
pub(crate) use language::Language;
pub(crate) use port::Reader;
```

Every other module hides its children, and when it does publish, it reaches no further
than its own child. There is no glob import anywhere, and no prelude.

`lib.rs` follows the same rule: it publishes its own children and reaches no further. What a library
publishes leaves the crate, so it publishes with `pub`.

No crate passes an item of another crate along. An application translates the values of its core
into types of its own, an anti-corruption layer, so the core can change without breaking a
presentation. The gate `interface` refuses every `pub use` of an item of another crate.

A private `use` is ordinary Rust and is used freely.

## Visibility belongs on the type, not on the module

A type receives the visibility it needs. A `pub(crate)` type inside a private module is ordinary
and correct.

A module is opened only to preserve its name in the path of the caller. When a caller writes
`languages::Rust`, the name reveals which module the type came from, and the module is opened so
that it can. When a caller would write `Rust` alone, the module was opened to flatten a type out of
it, and that is the mistake.

Where a caller cannot name what it needs, the caller is in the wrong location: move it under
whatever owns the thing, or let the owner publish it.

## A layer publishes concepts, not individual types

What leaves a layer is a concept. The layer opens each of its leading concepts as a module and lets
the concept publish its own types.

```rust
pub mod generation;
pub mod service;

mod error;

pub use error::Error;
```

**The leading concept is a namespace, and the type at the head of it is named for that concept.**
`service::Service` is correct and no repetition. The error is the only thing a layer publishes as a
bare type, because it belongs to no concept and leaves every one of them.

## Visibility

Every type is private until something outside it fails to compile. Then it widens by exactly one
step, `pub(super)` first, `pub(crate)` next, bare `pub` only at the crate edge.

## Fields and accessors

Struct fields are private. Read access is a getter, named for the thing it returns and nothing
more. Write access is a setter or a builder.

## Calls

Assign any expression to a variable before passing it. A call receives plain variables, never
inline expressions, however short.

```rust
let virtual_base = table.virtual_base(region);
let page_size = table.page_size(region);
let translation = table.translate(virtual_base, page_size);
```

Where the compiler needs a type it cannot infer, the variable has it as an annotation, and the
call has no turbofish: `let client: Client<Composition> = Client::from(arguments);`.

## Variables are nouns, functions are verbs

**Every variable is a noun**, because a variable is named for what it is. A variable named with a
verb is wrong, and one named with an adjective is worse.

**Every function is a verb**, because a function is named for what it does. The only exception is a
getter, which is a noun and returns the thing it names.

**A verb acts on a noun, and a word that only asserts something about an argument is not one.**
`describes`, `covers` and `readable` name no work and no thing. Return what was asked about and let
the caller read it.

**A preposition is no name.** `at`, `of`, `over` and `behind` never state what a thing is.

**Replacing a refused word with another empty one is not a rename.** A rename is finished when the
sentence "this value is a ..." can be completed with the name.

**An adjective is allowed only in front of a noun.** `decrypted_asset` is a name; `decrypted` alone
is not.

**A name is never shadowed by a second value.** Where no name comes to mind, the value has a role in
whatever is being computed, and that role is its name: a dividend, a divisor and a remainder rather
than three shadows of `bytes`.

The words this repository refuses outright in every name are `written`, `given`, `at`, `of`, `over`,
`wrote`, `number`, `found`, `one`, `other` and `later`. The name of a test is a sentence and may
contain them. A number is refused as a name of its own; an ordinal before a noun stays.

A refusal in this code is an error. The type is `Error`, the field is `error`, and a test that
proves one ends in `is_an_error`. `say`, `speak` and `aim` are refused in every form.

## Functions

A free function named `verb_noun` is a design mistake. The noun is a type and the verb is a method
on it.

A function whose name begins with `print` is a design mistake. Implement `Display` and let the call
site print.

The name of a function states exactly what that function does. A name that fits any function fits
none.

Only a getter returns an `Option`, and its name is `maybe_` and the noun it may yield. A function
that computes never returns an `Option`. It returns a `Result`, its error states why there is no
value, and its name is `try_` and its verb and noun, as `try_count_block_comment_bytes()`. A name a
trait dictates stays as the trait declares it. The gate `signature` refuses a function that returns
a `Result` and is not named `try_`.

A function is named for what a program does, never for what a person does. A program does not take,
find or collect. It lexes, parses, resolves, counts, strips, decodes and compares.

There is no `get_` prefix and no verb on something that only yields a field. `of`, `get`, `make`,
`build`, `run`, `do`, `handle`, `process`, `execute`, `apply` and `perform` are banned outright as
names of functions. Wherever one of them seems fitting, the work has a real verb.

A name a trait or a framework dictates belongs to it, as the flag of a clap `Args` struct does.

## Constructors

Every constructor is `From`, and where it can fail, `TryFrom`. There is no `new`, no `of`, no
`with_something` and no free constructor function.

A constructor that needs several values takes one named struct made of them, and that struct is
what `From` receives. A constructor that needs nothing is `From<()>`.

**Only `From` and `TryFrom` return `Self`, and only they take one.**

The one exception is a `const` that has to exist at compile time: a type that is a constant has a
`const fn new` beside its conversions, and that is the only location the name `new` appears.

## Traits

`derive` names every trait the type mechanically supports, in the order `Clone`, `Debug`,
`PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Copy`, `Default`. `Hash` always accompanies `Eq`.

If a standard trait exists for what you are doing, implement it.

| Concept | Trait |
|---|---|
| Human readable text | `Display` |
| Infallible conversion | `From` |
| Fallible conversion | `TryFrom` |
| Zero or empty value | `Default` |
| Equality | `PartialEq`, `Eq` |
| Ordering | `PartialOrd`, `Ord` |
| Iteration | `Iterator`, `IntoIterator`, `FromIterator` |
| Parsing from text | `FromStr` |
| Errors | `core::error::Error` |
| Indexing | `Index`, `IndexMut` |

Inside an `impl` block the type is `Self`.

## Errors

Every error is information, and destroying information is forbidden. A failure contains the reason,
the location and the context of what is broken.

A `Result` is propagated with `?` or handled in a branch that converts or reports the error.
`let _ = ...` and `.ok()` on a `Result` are forbidden, and so are `unwrap_or(false)`,
`unwrap_or(true)` and `unwrap_or_default()` on one. Where a missing file means absence rather than
failure, `ErrorKind::NotFound` is matched explicitly and every other kind is still an error.

A subprocess that exits with a status other than zero is a failure. Its standard error is inherited
or forwarded, never sent to `Stdio::null()`.

The only tolerated suppression is inside `Drop`, and there the error is still reported.

An error is called an error in every name, never a failure: a type is `Error` or names its concept
before `Error`, and its module is `error`.

## Matches are exhaustive

A `match` names every variant of an enum of this repository, and no arm is the wildcard `_`. A
struct whose fields are all read is destructured, `let Endpoint { host, port } = endpoint;`, and `..`
appears only where a field is deliberately left unread.

## Nothing remains for later

The code states what is, now. No shim for an older caller, no re-export of an item that moved, no
`#[deprecated]` stub, no item that remains in case it is needed again. Code that nothing reaches is removed,
and git has what it was.

## Numbers

No type suffix on a numeric literal; annotate the variable instead. No underscore inside a numeric
literal. No `as` cast outside the body of a `From` or `TryFrom` impl. Hexadecimal this repository
forms is upper case, `0x6A90`; hexadecimal another tool produces stays as that tool produces it.

## Composition

When every field of a struct comes from another struct unchanged, embed that struct as a named
field rather than copying its fields.

## Purity

Deciding and doing are two functions. A decision takes what it needs as an argument, returns what
it produced, reads no clock and no file, has no state between calls, and yields the same result
every time. Doing what that decision states touches the world and decides nothing.

`main.rs` parses the command line, delegates, reports and sets the status. It only wires: it contains no
`impl`, no function besides `main`, no type of its own and no decision. The gate `test` refuses a
`match` or an `if` in a `main.rs`.

The `lib.rs` of a `cdylib` is the entry of a program that a foreign program loads, and it only wires
as well: its exported functions turn what they are given into safe types and delegate. The gate
`test` refuses a decision there too.

**A function is pure and immutable.** It takes its inputs as owned values or shared references, as
one named struct where there is more than one input, and returns what it computed. A `&mut`
parameter, a method on `&mut self`, a `static mut`, interior mutability and a global are absent from
the domain. Where a value changes, the function returns the new value. A local `let mut` inside a
body is allowed.

## Ports

Every external dependency is reached through a port: the file system, the network, the database,
the clock, randomness, the environment and processes. A port is a trait the application declares,
never a closure, and an adapter of the infrastructure implements it. A test of the application hands
it a fixed implementation of the port and never touches the world.

A type that needs many adapters takes one trait whose associated types name them, split into one
trait for every concern, never one type parameter for every adapter.

Real infrastructure is tested where it lives: an adapter against the real thing in its own
end-to-end tests.

## State and threads

The domain has no state of its own between two calls. Where state is unavoidable, an adapter
owns it behind a port, and the domain computes the next state from the current one.

Every type of the domain is `Send` and `Sync`. `Rc` and `thread_local!` are absent from it. A port a
service awaits returns a future that is `Send`. Shared state is owned by exactly one adapter and
reached through messages or a database, never through a lock a caller acquires.

**An adapter that owns state is an actor.** The actor is a task that owns the state and the
receiving end of a channel. The handle owns the sending end, implements the port, and is cloned
freely. The handle starts the task where it is constructed. A request that needs a response contains
the sending end of a `oneshot` channel.

Every channel between actors is bounded. No cycle of bounded channels connects actors; where two
need each other, the path back is a `oneshot` or a `try_send`. The task ends when the last handle is
dropped. A handle that can outlive the owner of the actor has a weak sender. A send that fails is
information like every other error.

## The implementation is never visible from outside

A caller cannot tell whether a value contains a `Vec`, a map or a computed field. A value object that
combines with another of its kind implements the operator or the standard trait for it, `Add`,
`BitOr`, `FromIterator`, `Ord`.

## One function, one task

A function prepares and then performs its one task. Where a second task begins, a second function
begins with it.

**A function aims at 25 lines** of body. It is a direction and no limit; a longer function has a
reason, and the review asks for it. Test functions are free.

**A module has up to 500 lines** before its test module. A longer module likely contains a concept of
its own that moves into a module beneath it.

**A parameter a function only passes on is forbidden.** The sequence belongs to whoever already has
the argument.

**Two functions with the same body and the same signature are one operation.**

**A function whose body is one operator does not exist.**

## Types name concepts, not containers for values

A value between two states is not a type. Where a type really is missing, its word is usually
already in the language of the context.

## Tests

Tests come first. A behavior is expressed as a failing test, the test is made to pass, and the code
that resulted is what stays.

A test lives inline in the file of the thing it proves, in a `#[cfg(test)] mod tests` at the bottom,
and nowhere else. The directory `tests` of a crate contains only `tests/assets`, the data its tests
read, such as fixtures under `tests/assets/fixtures`.

A unit test starts no program and touches no infrastructure. A test that does is an end-to-end test
under its own runner.

A test module may use `use super::*;`. Every function of a test module that is no test is in a
submodule: `fixture` contains the factories, named for what they build, such as `account_factory`, and
`helper` whatever else only tests need. A test calls them by their path.

A fixture or a helper lives in the `tests` of the module whose concept it builds, exactly as an error
lives with its concept. Another module that needs it imports it from its owner, and the `tests` of
the owner is then `pub(crate)`:

```rust
use crate::identifier::tests::fixture::Identity;
```

No module reaches the `tests` of the crate root, which would collect the fixtures of every concept in
one flat module. The gate `test` refuses it.

Another crate that needs a fixture never copies it. The owner publishes the fixture under the feature
`fixture`. The fixture stays in `tests`, always: the feature makes `tests` and `fixture` public, and an
import only the tests need is `#[cfg(test)]`:

```rust
#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::Account;
        use crate::name::AccountName;

        pub fn account_factory() -> Account {
            let account_name = AccountName::from(String::from("cash"));
            Account::from(account_name)
        }
    }
}
```

The owner declares `fixture = []` under `[features]`, and a library only its fixture needs is an
optional dependency the feature enables. The consumer enables the feature in `[dev-dependencies]` and
nowhere else, and its tests import the fixture by the path it has in the owner:

```toml
[dev-dependencies]
ledger_core_account = { workspace = true, features = ["fixture"] }
```

```rust
use ledger_core_account::tests::fixture::account_factory;
```

So no build of a program contains a fixture. The gate `test` refuses the feature in `[dependencies]`,
in the root `Cargo.toml` and behind any other feature. A fixture nobody outside needs stays private.

A string a test writes out that contains a quote or a line break is a raw string, `r#"..."#`.

A name in a test is made of terms that production code spells somewhere in the tree. The gate
`language` judges the names of a test against the terms of its crate, and the gate `unused-term`
refuses a term that only a test spells. So a fixture is named for a concept the production code
already has, such as `product_factory`, never for a word of a made-up domain.

Every crate is read through by its tests, every region and every line of production code. The gate
`coverage` refuses a region no test reaches. The entry of a program, its `src/main.rs` or the
`src/lib.rs` of a `cdylib`, is not measured, because it only wires.

Every `?` and every closure is a region of its own, and the error path of a `?` counts as one. A
fallible step whose error no test can bring about is chained with `map`, `map_err` and `and_then`
over function paths, so it adds no region, and the arm that reports an error is a function a test
calls with an error.

Every test is three blocks in this order, the arrangement, the act and the assertion, separated by
exactly one blank line and by nothing else. A test with nothing to arrange starts with its act, so
it has two blocks, the act and the assertion.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_in_lower_case() {
        let spelling = "Kernel";

        let word = Word::from(spelling);

        let text = word.to_string();
        let expectation = "kernel";
        assert_eq!(text, expectation);
    }
}
```

## Finding the module tree

A tree is not designed once but found, by one question asked repeatedly:

> Which concept uses this concept?

Ask it of every module. If there is an answer, the module belongs inside that answer. Ask it again
of the result, until the question has no answer left anywhere.

Only two kinds of module remain at the root of a layer: what leaves the layer, and what two
independent concepts share.

Moving a concept inward makes it unnameable from outside. That compiler error is the same question
asked a second time. Either the caller was in the wrong location, or the type should not exist.
Hoisting it back is never the answer.

## Comments

Crates contain no comments. Not doc comments, not line comments, not module prose. A name states
what a thing is, a type constrains what it is, and a test proves what it does. Where none of these
conveys the meaning, the design is wrong. The gate `comment` refuses every comment, in tests too.

What a crate does for a reader lives in its `README.md` and its book. The `README.md` is its
overview: what the crate is for, its layer, the ports it declares or fills, how it is built and
tested, and the chapters of its book. It fits on a screen. Everything else is a chapter of the book
under `docs`, one page for every concept, following the module tree: the module `scene::terrain` is
described by `docs/scene/terrain/README.md`. `docs/SUMMARY.md` lists them. The gate `book` refuses a
book that does not build.

## What a search cannot check

A rule that a search can check has already been checked, by the gate that runs the search. What
remains is naming, in its entirety. Every name is read as the sentence it forms. The test is whether
somebody who reads one line knows what it is and what it does without a second line.

## Lints

No `#[allow(...)]` and no `#![allow(...)]` anywhere, for any lint. A lint that fires is the tool
pointing out that the code is wrong, so the code changes.

The workspace forbids `unsafe_code` in every crate. Where the owner admits `unsafe` for one crate,
its manifest names lints of its own with `warnings = "deny"`, its `unsafe` is in one module that
wraps every unsafe call in a safe function, no raw handle leaves that module, and the conditions
that make each call sound are written in its book. The gate `unsafe-code` refuses `unsafe` anywhere
else.

`clippy::module_inception` is fixed by not nesting. `clippy::too_many_arguments` is fixed by a named
struct. `dead_code` is fixed by removing the item or wiring it in. If a lint genuinely cannot be
satisfied, stop and ask.

## Every language

### Nix

- A Nix file is a module, `<name>/default.nix`, never `<name>.nix`. The structure of the outputs of
  the flake is the structure of the directories: an output lives at `nix/flake/<output>`.
- Every derivation is a real derivation, called through `callPackage`. `runCommand` is not used. A
  shell script is `writeShellApplication`.
- Every input is an argument, so every derivation can be overridden.
- `inherit` is used wherever it applies, and `with` is never used.
- Attributes, arguments and bindings are nouns.
- A Nix file contains no comment. What a derivation is for is in the `README.md` beside it.
- No underscore in an integer literal.

### Shell

- A variable is a noun for what it contains, and a function is a verb with its noun.
- Control flow is `if`. `&&` and `||` are never used for control flow.
- An error is never destroyed. No `2>/dev/null`, no `|| true`, no status left unchecked.
- An option is written in its long form where the program has one, `--recursive`, not `-r`.
- Every expansion is quoted, and shellcheck refuses what is not.
- A script contains no comment. What it is for is in the `README.md` beside it.

### SQL

- A table is named for the thing it stores, a column for what the value is, and no name is shortened.
- A domain type of Rust is a type or a constraint of the database.
- A value always reaches a statement as a bound parameter.
- The schema changes only through a versioned migration, which contains no comment.

### Markdown

- A Markdown file is named in upper snake case, such as `README.md` and `UBIQUITOUS_LANGUAGE.md`.
