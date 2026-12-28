{
  cargo-nextest,
  craneLibrary,
  endToEnd,
  environment,
  features,
  gates,
  inputs,
  lib,
  name,
  source,
  stdenv,
  tools,
}:
let
  inherit (stdenv.hostPlatform.rust) cargoEnvVarTarget;
in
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
  // lib.optionalAttrs endToEnd {
    "CARGO_TARGET_${cargoEnvVarTarget}_RUNNER" = "${gates}/bin/gates test";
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
