# wootswitch_core_firmware

The protocol of the firmware of a Wooting keyboard: which instructions it knows, which bytes a packet
consists of and what a response means. The crate is pure. It sends nothing and opens no device.

## The firmware families

Every Wooting keyboard has the vendor `0x31E3` and exposes several HID interfaces. Two families of
firmware exist, and the usage page of the interface that accepts instructions tells them apart.

| Family | Usage page | Keyboards |
|---|---|---|
| `Standard` | `0x1337` | Wooting One, Wooting Two, the original 60HE |
| `Arm` | `0xFF55` | Wooting 60HE+, Two HE ARM and later |

The families differ in these values.

| Value | `Standard` | `Arm` |
|---|---|---|
| Report identifier | `0x00` | `0x01` |
| Protocol code | `0xD0` | `0xD1` |
| Length of a response | 256 bytes | 33 bytes |
| Byte of the slot in a packet | 7 | 4 |
| Byte of the active slot in the payload | 0 | 2 |

## The switch of a profile

1. `SessionStart` opens the session. The firmware ignores an activation without it.
2. `ProfileActivation` makes the profile of a slot the active one, in memory alone.
3. `ProfileReload` loads the keys and lights of the same slot.
4. `ActiveProfile` reports the active slot. The firmware needs a moment until it reports the new one, so
   the program asks again until it does.

The protocol follows the notes at
<https://gist.github.com/BigBrainAFK/0ba454a1efb43f7cb6301cda8838f432> and measurements on a 60HE+.

Its tests run with `cargo nextest run --profile debug -p wootswitch_core_firmware`.

## The book

- [The crate](docs/README.md)
- [UsagePage](docs/usage_page/README.md)
- [Instruction](docs/instruction/README.md)
- [Packet](docs/packet/README.md)
- [Response](docs/response/README.md)
- [SlotOccupancy](docs/occupancy/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
