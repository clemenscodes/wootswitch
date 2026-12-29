# coverage

The check `coverage-<crate>` of every crate. It runs `gates coverage <crate>`, which builds the tests
with `-Cinstrument-coverage`, runs them through nextest, or through `cargo test` for an end-to-end
crate, and refuses every region of the `src` of the crate that no test reaches, outside its test
module and the entry of a program, its `src/main.rs` or the `src/lib.rs` of a `cdylib`. A crate
without a region, such as one that only declares traits, passes. The tests run with the inputs and
in the environment the attribute `check` of the crate names, as for the check `<crate>`.
