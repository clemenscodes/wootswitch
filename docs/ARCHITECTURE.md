# Architecture

Every crate of Wootswitch is built with domain driven design and hexagonal architecture, and the
design runs through every layer, the infrastructure and the presentation included. `docs/STYLE.md`
states how code is written; this page states where it lives and what may reach what.

## The layers

Every type belongs to exactly one layer, and the crate `domain_driven_design_application` makes that
a fact the compiler checks: a type implements `Layer` once, so a second layer on it is a conflicting
implementation that does not compile.

| Layer | What it is |
|---|---|
| domain | the core, the private model of its bounded context: its value objects, entities, aggregates and the rules of the business |
| application | the use cases, each a command or a query with its handler, run by application services that drive the domain and own the order of the steps, and every port of the context |
| infrastructure | the adapters that fill the ports: a database, the file system, the clock, the network, a process |
| presentation | what a person or a program reaches: a command line, a page, the listener of a protocol, a window |

An inner layer never names an outer one, and only the application of a context names its core. The markers of `domain_driven_design_application` label the
seams, and the graph of the crates is the wall, because a crate that is no dependency cannot be
reached at all. moon enforces the layers through the tags of `docs/GATES.md`.

## Every concept is its building block

Every concept is the building block of domain driven design that it is, and implements its trait
from `domain_driven_design_application`. A layer marker alone is never enough.

| What the concept is | Its building block |
|---|---|
| a value without identity | `ValueObject`; an identity is an `Identifier` |
| a thing with identity over time | `Entity`; the root of a consistent whole is an `AggregateRoot`, stored by a `Repository` or `SynchronousRepository` |
| a decision of the domain that belongs to no single entity | `DomainService` |
| the creation of a whole with its invariants | `Factory` |
| a rule that accepts or refuses a candidate | `Specification`, combined with `&`, `\|` and `!` |
| something that happened in the domain | `DomainEvent`; the reaction of the domain to it is a `Policy` |
| a use case that changes state | a `Command`, sent in a `Dispatch` and run by a `Service` or `SynchronousService`, or by a `CommandHandler` |
| a use case that only reads | a `Query` with its `QueryHandler` |
| a reaction of the application to an event | an `EventHandler`; events travel over an `EventBus` and are stored in an `EventStore`, both driven ports |
| a flow over several aggregates | a `Saga`; the changes that commit together are a `WorkUnit` |
| the side that is read | a `ReadModel`, updated by a `Projection` |
| what a presentation shows | a `Presentation` with its `Model` and `View`; a caller hands over the `View`, and only the component makes its `Model` from it |
| the boundary of a domain | the family is the bounded context; its application is what others see of it, and the translation between two contexts is an `AntiCorruptionLayer` in an adapter |

A type that is one of these and does not implement its trait is a defect.

## The families of crates

Every child of `crates` is a family: a product, or a technology products are built from. No directory
groups them, so a path and a name start with the family itself: `crates/ledger/core/account` is the
crate `ledger_core_account`. A technology knows no product.

The family `domain_driven_design` is shared by every project, so it lives in the repository `ddd`, and
the root `Cargo.toml` links the crate `domain_driven_design_application` from there. It brings its own
`vocabulary.toml`, and it is the one crate a core names beside the core of its own family. The gates
live in the repository `rust-harness-gates`, an input of the flake, as `docs/GATES.md` states. Every
member of the workspace is a crate under `crates`.

## The shape of every family

Every family of crates is a bounded context, and every one has the same shape:

- **`core` is the domain** of the family, a directory and not a crate. It has no head type. Every
  concept of a core is a crate of its own, named for its path, its concept in its `lib.rs`,
  reaching only the concepts before it. A concept that only one other concept uses stays inside it
  as a module. A core is private: only the application of the same family names it. It builds without
  the standard library, `#![no_std]`, and names no other crate.
- **`application` is one library, one crate.** It contains only the use cases, each built from the
  core. It publishes every port of the context, and no type of the core crosses one: the application
  translates between the core and its own types. It names no crate but its core, so whatever
  comes from outside, another context included, enters through a port. Its `lib.rs` publishes only its ports and types of its own, and its parts are private
  modules. It is never a bare anti-corruption layer that only passes types along: it implements its
  use cases. Each use case takes the driven ports it needs, runs its steps built from the core, and
  gives back an outcome in the application's own language. Every order of steps, decision, loop or
  composition of concepts of the core found in a presentation or an adapter is a use case and
  belongs to the application.
- **`infrastructure` contains the adapters**, each a crate beneath the directory named for the port it fills,
  `infrastructure/<port>/<tool>`. An adapter knows the port and the types that cross it, never a
  core. An adapter that asks another context names the application of that context.
- **`presentation` contains the programs**, each running the application in one setting. A presentation
  is always a program and a library is never a presentation. A crate whose only `crate-type` is
  `cdylib` is a program too: a foreign program loads it and enters it, such as a layer of Vulkan.
  A library that serves a program, such as a composition of ports, is an adapter. No presentation
  reaches another presentation, and a presentation reaches the application of its family and the
  adapters it composes, never a crate of the core.
- **A port takes care of one concept of its context**, with as many methods as that concept needs.

The layer of a crate follows from its path alone: below `core` the domain, below `application` the
application, below `infrastructure` the infrastructure, below `presentation` the presentation. A family that
needs an exception changes its tree, never this rule.

## The domain is its model and nothing else

A crate of the domain contains data types, structures, enums and the rules of the business.
It does no IO and has no state between two calls. What it knows arrives as an input and leaves as
an output, and the same inputs yield the same output every time. So a test of the domain needs no
world, and every line of the domain is read through by its tests.

## State lives in the infrastructure

The program avoids state wherever a value can be computed or read again instead. Where state is
unavoidable, an adapter owns it behind a port, and the domain only computes the next state
from the current one. Shared state is owned by exactly one adapter, an actor, and reached through
messages or a database, never through a lock a caller acquires.

## Many threads from the first day

Every type of the domain is `Send` and `Sync`. A port a service awaits returns a future that is
`Send`, so the services run on a runtime with many threads. Work that can run in parallel does, and
a program whose throughput one thread caps while the other cores idle has a defect.

## Every tool is an adapter beneath its port

No crate outside an adapter names a technology. A second tool for the same port is a second adapter
beside the first, and no caller changes.

The async runtime is the one exception, because everything asynchronous builds on it. It appears
only in adapters and in the entry that composes a program. The domain and the application know only
`Future`.

## Ports and adapters

A port is a trait. A driving port is what the presentation calls to drive the application, and a
driven port is what the application needs from the world.

A type that fills a driven port is always an adapter, because `DrivenPort` requires `Adapter`, so
any other is a compiler error. The crate of an adapter is named for what it is, the last segment of
its path below the directory of its port. In the code the adapter is named for the port it fills and
lives in the `lib.rs` of its crate, because the crate already says which adapter it is.

A program composes its adapters. A composition is a trait whose associated types name the adapter of
every port, one trait for every concern, so a composition is a list of types and contains no code.
Every adapter starts itself from what it needs, through a `From` or a `TryFrom` of its own
configuration type, of the runtime it runs on, of both, or of `()`. No core contains the configuration
of an adapter.

Where a port has several adapters, the person who runs the program chooses one at run time, such as
with an option of the command line, and the presentation composes the application over it.

The command line is a presentation: only a program declares arguments, with clap, and turns them
into the plain values of the configuration of its composition.

A test of the application fills a port with a fixed implementation of its own. An adapter is tested
against the real thing in its own end-to-end tests.

## A feature is an adapter

Only a program declares Cargo features, and every feature takes one adapter into the composition of
that program. No library declares a feature or a `#[cfg(feature = ...)]`, so every library is always
compiled and tested whole. A capability a release leaves out is an adapter of a port, never a branch
inside the code that contains the port. The one exception is the feature `fixture`, which only
publishes the fixtures of a crate to the tests of another, as `docs/STYLE.md` states.

## Every product runs headless

The application of a product runs without its presentation. A scenario drives the application, not
the presentation, so an agent tries scenarios headless and on its own, and a headless run behaves
exactly as the real program does. A change of what a person sees still lives the real path.

## Who knows whom

The tag relationships of moon in `.moon/workspace.yml` enforce who knows whom, and `docs/GATES.md`
lists them with an edge each refuses. Every crate has the tag of its layer and the tag of its
family, and the tags of the families encode only what the layers cannot. A product knows the
technologies it composes, and no technology knows a product, so a second product reuses them
unchanged.

## The implementation is never visible from outside

A caller reaches a type through its conversions, its getters, its methods and the standard traits it
implements, never through its fields. Value objects compose through the operators and standard
traits of Rust.
