{
  cargo-nextest,
  deadnix,
  formatter,
  gates,
  git,
  jq,
  llvmPackages_22,
  mdbook,
  mkShellNoCC,
  moon,
  nil,
  nixfmt,
  pkg-config,
  rust-formatter,
  rust-language-server,
  rustToolchain,
  shellcheck,
  statix,
  test-processes,
  udev,
  usbutils,
}:
mkShellNoCC {
  name = "wootswitch";

  packages = [
    rust-formatter
    rust-language-server
    cargo-nextest
    jq
    deadnix
    formatter
    gates
    git
    llvmPackages_22.llvm
    mdbook
    moon
    nil
    nixfmt
    pkg-config
    rustToolchain
    shellcheck
    statix
    usbutils
  ];

  buildInputs = [ udev ];

  RUSTFMT = "${rust-formatter}/bin/rustfmt";

  NATIVE_TEST_RUNNER = "${test-processes}/bin/test-processes";

  shellHook = ''
    git config hook.commit_gate.event commit-msg
    git config hook.commit_gate.command "${gates}/bin/gates commit"
    moon sync > /dev/null
  '';
}
