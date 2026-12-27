# SlotOccupancy

A `SlotOccupancy` is what the metadata of a slot says: a profile with its name, or a vacancy. The payload
is a protocol buffer with the name in its field 1.

| Byte of the payload | Content |
|---|---|
| 0 | the length of the metadata, 0 for a slot without a profile |
| 1 | 0 |
| 2 | `0x0A`, the tag of field 1 |
| 3 | the length of the name in bytes |
| from 4 | the name in UTF-8 |

Metadata without a name that can be read is a vacancy as well.
