{
  craneLibrary,
  environment,
  name,
  source,
  targetTriple,
  tools,
}:
let
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
in
craneLibrary.mkCargoDerivation {
  inherit (workspace) version;
  pname = "${name}-${targetTriple}";
  src = source;
  strictDeps = true;
  nativeBuildInputs = tools;
  env = environment;
  cargoArtifacts = null;
  doInstallCargoArtifacts = false;
  buildPhaseCargoCommand = "cargo check --release --locked --target ${targetTriple} --package ${name}";
  installPhaseCommand = ''
    mkdir --parents "$out"
  '';
}
