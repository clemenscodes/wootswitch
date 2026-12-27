{
  craneLibrary,
  installShellFiles,
  name,
  pkg-config,
  source,
  udev,
}:
let
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
in
craneLibrary.buildPackage {
  inherit (workspace) version;
  pname = "wootswitch";
  src = source;
  strictDeps = true;
  doCheck = false;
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
