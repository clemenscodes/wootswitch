{
  cargo-nextest,
  craneLibrary,
  environment,
  features,
  gates,
  inputs,
  lib,
  name,
  source,
  tools,
}:
craneLibrary.mkCargoDerivation {
  inherit (craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; }) version;
  pname = "coverage-${name}";
  src = source;
  cargoArtifacts = null;
  strictDeps = true;
  doInstallCargoArtifacts = false;
  nativeBuildInputs = [
    cargo-nextest
    gates
  ]
  ++ tools;
  buildInputs = inputs;
  env = {
    NEXTEST_SHOW_PROGRESS = "counter";
  }
  // environment;
  buildPhaseCargoCommand = ''
    export HOME="$TMPDIR"
    gates coverage "${name}"${
      lib.optionalString (features != [ ]) " --features ${lib.concatStringsSep "," features}"
    }
  '';
  installPhaseCommand = ''
    touch "$out"
  '';
}
