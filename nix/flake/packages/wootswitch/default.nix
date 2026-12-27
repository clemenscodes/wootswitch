{
  craneLibrary,
  installShellFiles,
  lib,
  name,
  pkg-config,
  source,
  udev,
}:
let
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
  separator = "\n[[package]]\n";
  isPublic = section: !(lib.hasInfix "git+ssh://" section);
  lockSections = lib.splitString separator (builtins.readFile "${source}/Cargo.lock");
  publicLock = lib.concatStringsSep separator (lib.filter isPublic lockSections);
in
craneLibrary.buildPackage {
  inherit (workspace) version;
  pname = "wootswitch";
  src = source;
  strictDeps = true;
  doCheck = false;
  cargoArtifacts = null;
  cargoVendorDir = craneLibrary.vendorCargoDeps { cargoLockContents = publicLock; };
  postPatch = ''
    sed -i '/^  "gates",$/d' Cargo.toml
  '';
  cargoExtraArgs = "--package ${name}";
  nativeBuildInputs = [
    installShellFiles
    pkg-config
  ];
  buildInputs = [ udev ];
  env.CARGO_BUILD_RUSTFLAGS = "-C strip=symbols";
  postInstall = ''
    installShellCompletion --cmd wootswitch \
      --bash <("$out/bin/wootswitch" completions bash) \
      --zsh <("$out/bin/wootswitch" completions zsh) \
      --fish <("$out/bin/wootswitch" completions fish)
  '';
  meta.mainProgram = "wootswitch";
}
