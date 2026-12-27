# wootswitch

The package `wootswitch`, the program of the crate `wootswitch_presentation_command_line`, built
with crane from the sources that crate reaches. It links `libudev`, through which hidapi lists the
devices, and installs the completions for bash, zsh and fish, which the program prints itself. The
flake also names it `default`.

The build leaves the workspace member `gates` out and vendors no source that needs SSH, because
`rust-harness-gates` is private and the package must build for everyone.
