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
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
in
craneLibrary.buildPackage {
  inherit (workspace) version;
  pname = name;
  src = source;
  strictDeps = true;
  doCheck = true;
  preCheck = lib.optionalString endToEnd ''
    export HOME="$TMPDIR"
  '';
  nativeBuildInputs = lib.optional (!endToEnd) cargo-nextest ++ tools;
  buildInputs = inputs;
  cargoExtraArgs =
    "--package ${name}"
    + lib.optionalString (features != [ ]) " --features ${lib.concatStringsSep "," features}";
  env = {
    NEXTEST_SHOW_PROGRESS = "counter";
  }
  // lib.optionalAttrs endToEnd {
    "CARGO_TARGET_${cargoEnvVarTarget}_RUNNER" = "${gates}/bin/gates test";
  }
  // environment;
  cargoTestCommand =
    if endToEnd then
      "cargoWithProfile test --tests"
    else
      "cargo nextest run --cargo-profile release --profile release \${cargoArtifacts:+--no-tests=warn}";
  extraDummyScript = ''
    mkdir --parents "$out/.config"
    cp "${source}/.config/nextest.toml" "$out/.config/nextest.toml"
  '';
}
