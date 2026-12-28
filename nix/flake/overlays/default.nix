final: _previous: {
  rust-formatter = final.callPackage ../packages/rustfmt { };

  rust-language-server = final.callPackage ../packages/rust_analyzer {
    nixpkgs-rust-analyzer = final.rust-analyzer-unwrapped;
  };
}
