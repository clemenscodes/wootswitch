# ProfileSlot

A `ProfileSlot` is the position of a profile in the memory of the keyboard. The firmware counts slots
from 0, a person counts profiles from 1. `slot_index` returns the number of the firmware, `ordinal`
the one of the person, and only the ordinal is ever shown.
