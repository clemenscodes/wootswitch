# wootswitch_application

The use cases of Wootswitch: the listing of the profiles and the switch to one of them. The crate states
the ports it needs, the keyboard and the clock, and never names an adapter. Its own `Profile` and
`ProfileListing` are what the presentation sees, so the presentation depends on no type of the core.

The feature `fixture` exposes a keyboard in memory that behaves like the firmware, a clock without real
time and a listing. The tests of the crates above use them.

Its tests run with `cargo nextest run --profile debug -p wootswitch_application`.

## The book

- [The crate](docs/README.md)
- [Clock](docs/clock/README.md)
- [SwitcherError](docs/error/README.md)
- [Keyboard](docs/keyboard/README.md)
- [Connection](docs/keyboard/connection/README.md)
- [Profile](docs/profile/README.md)
- [ProfileActivity](docs/profile/activity/README.md)
- [ProfileSwitch](docs/profile/switch/README.md)
- [ProfileListing](docs/listing/README.md)
- [ListingQuery](docs/listing/query/README.md)
- [ProfileSwitcher](docs/switcher/README.md)
- [Session](docs/switcher/session/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
