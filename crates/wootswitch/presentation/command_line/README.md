# wootswitch_presentation_command_line

The program `wootswitch`. It parses the command line, connects the adapters with the application and
prints the result. A report goes to the standard output. An error goes to the standard error output as
`Error: ...`, and the exit code is then 1.

Its tests run with `cargo nextest run --profile debug -p wootswitch_presentation_command_line`.

## The book

- [The crate](docs/README.md)
- [Arguments](docs/arguments/README.md)
- [Request](docs/arguments/request/README.md)
- [CommandLine](docs/command_line/README.md)
- [CommandLineError](docs/command_line/error/README.md)
- [ListingText](docs/listing/README.md)
- [WaybarModule](docs/waybar/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
