# virtual_machine

Runs a check of a crate in a virtual machine with a kernel of its own, because the sandbox of Nix has
no device of the kernel, such as `/dev/uinput`. The attribute `kernelModules`, which the function
`check` in the `nix/default.nix` of a crate yields, names the modules this kernel loads. Without the
attribute the checks of a crate run in the sandbox alone. The machine needs the system feature `kvm`.
