# UsagePage

A `UsagePage` is the number by which an interface of a HID device states its purpose. Only two of the
pages of a Wooting keyboard accept instructions, and `maybe_firmware` returns the family behind them.

| Usage page | Purpose |
|---|---|
| `0x0001` | the keys |
| `0x000C` | the media keys |
| `0xFF54` | the analog values |
| `0x1337` | the instructions of `Standard` |
| `0xFF55` | the instructions of `Arm` |
