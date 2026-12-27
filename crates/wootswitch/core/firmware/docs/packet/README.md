# Packet

A `Packet` is a HID feature report of 8 bytes that sends one instruction.

| Byte | Content |
|---|---|
| 0 | the report identifier of the family |
| 1 | the protocol code of the family |
| 2 | `0xDA`, the mark of the command channel |
| 3 | the instruction code |
| 4 | the slot for `Arm`, otherwise 0 |
| 5 | 0 |
| 6 | 0 |
| 7 | the slot for `Standard`, otherwise 0 |
