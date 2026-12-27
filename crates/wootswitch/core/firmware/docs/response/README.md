# Response

A `Response` is the HID input report in which the keyboard replies. Its header repeats the packet, and
the payload follows.

| Byte | Content |
|---|---|
| 0 | the report identifier |
| 1 | the protocol code |
| 2 | `0xDA` |
| 3 | the code of the instruction it replies to |
| 4 | the status, `0x88` for success and `0x66` for an unsupported instruction |
| from 5 | the payload |

A response without a byte means that the keyboard sent nothing within the time limit.

- `maybe_active_slot` reads the active slot. The payload of `Arm` begins with the slot stored in flash
  memory, which no switch changes, so the active one is read from its byte 2.
- `maybe_profile_count` accepts a number from 1 to the number of slots. `Arm` does not support the
  instruction, so its profiles are found by reading the slots in order.
