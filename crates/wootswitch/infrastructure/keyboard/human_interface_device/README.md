# wootswitch_infrastructure_keyboard_human_interface_device

The adapter of the port `Keyboard` of `wootswitch_application` over hidapi, whose C library reaches
the keyboard through hidraw and lists the devices through libudev.

The tests of this crate read the profiles of the keyboard connected to the machine, so they are
end-to-end tests. They change nothing on the keyboard. The default filter of nextest leaves the crate out,
the flake has no check of it, and its task `cargo/crate` runs them. To run them alone:

```sh
cargo nextest run --profile debug --ignore-default-filter \
  -p wootswitch_infrastructure_keyboard_human_interface_device
```

## The book

- [The crate](docs/README.md)
- [Connection](docs/connection/README.md)
- [KeyboardError](docs/error/README.md)
- [KeyboardLock](docs/lock/README.md)
- [LockPath](docs/lock/path/README.md)
- [UsagePage](docs/usage_page/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
