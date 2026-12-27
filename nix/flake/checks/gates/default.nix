{
  craneLibrary,
  deadnix,
  gates,
  lib,
  mdbook,
  nixfmt,
  outputNames,
  rust-formatter,
  self,
  shellcheck,
  statix,
  writeText,
}:
craneLibrary.mkCargoDerivation {
  pname = "gates";
  version = "0.0.0";
  src = self;
  cargoArtifacts = null;
  strictDeps = true;
  doInstallCargoArtifacts = false;
  nativeBuildInputs = [
    deadnix
    gates
    mdbook
    nixfmt
    rust-formatter
    shellcheck
    statix
  ];
  env = {
    FLAKE_OUTPUTS = writeText "outputs" (lib.concatLines outputNames);
    RUSTFMT = lib.getExe rust-formatter;
  };
  buildPhaseCargoCommand = "cd ${self} && gates check";
  installPhaseCommand = ''
    touch "$out"
  '';
}
