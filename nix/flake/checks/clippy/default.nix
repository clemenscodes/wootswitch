{
  craneLibrary,
  environment,
  features,
  inputs,
  lib,
  name,
  source,
  tools,
}:
let
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
in
craneLibrary.mkCargoDerivation {
  inherit (workspace) version;
  pname = "clippy-${name}";
  src = source;
  strictDeps = true;
  nativeBuildInputs = tools;
  buildInputs = inputs;
  env = environment;
  cargoArtifacts = null;
  doInstallCargoArtifacts = false;
  buildPhaseCargoCommand =
    "cargo clippy --release --locked --all-targets --package ${name}"
    + lib.optionalString (features != [ ]) " --features ${lib.concatStringsSep "," features}";
  installPhaseCommand = ''
    mkdir --parents "$out"
  '';
}
