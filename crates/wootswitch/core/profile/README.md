# wootswitch_core_profile

The profiles of a keyboard. A keyboard stores several profiles, each one in a numbered slot and with a
name a person gave it. This crate states what a listing of them is and which profile a person means
with a number, a name, `next` or `previous`. It knows nothing of the bytes a keyboard sends.
It builds without the standard library, and only `wootswitch_application` names it.

Its tests run with `cargo nextest run --profile debug -p wootswitch_core_profile`.

## The book

- [The crate](docs/README.md)
- [ProfileSlot](docs/slot/README.md)
- [ProfileName](docs/name/README.md)
- [ProfileSelection](docs/selection/README.md)
- [SelectionError](docs/selection/error/README.md)
- [ProfileListing](docs/listing/README.md)
- [ListingError](docs/listing/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
