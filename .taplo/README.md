# Taplo

`.taplo.toml` at the root of the repository makes every editor that runs taplo, such as Even
Better TOML in VS Code, check each `Cargo.toml` against `cargo.schema.json` in this directory.

That file is the Cargo schema of SchemaStore, `https://www.schemastore.org/cargo.json`, with the lint lists it references written into it: `cargo-lints-rust.json`,
`cargo-lints-rustdoc.json`, `cargo-lints-clippy.json` and `cargo-lints-cargo.json` of the same
site. So it references no other file. With those references the editor failed on lint tables of a crate
manifest that Cargo accepts.

To renew it, fetch these files, put each lint schema, without its `$schema`, its
`$id` and its `definitions`, where a reference to it was, and put an object of any content
where the reference to `quikrun.json` was.

The gate `word` leaves the texts of this file unjudged, because it is foreign.
