# wootswitch

The NixOS module `programs.wootswitch`. `enable` installs the package `package` with its completions
and adds the udev rules that grant the person logged in access to the raw HID devices of a Wooting
keyboard, through the tag `uaccess`, without root and without a group. `31e3` is the vendor of every
current keyboard, `03eb` the one of the first models. The flake also names the module `default`.
