{
  craneLibrary,
  lib,
  lockFile,
}:
let
  package = lib.findFirst (
    entry: entry.name == "rust_harness_gates"
  ) (throw "Cargo.lock does not pin rust_harness_gates") (lib.importTOML lockFile).package;
  location = lib.splitString "#" (lib.removePrefix "git+" package.source);
in
craneLibrary.buildPackage {
  inherit (package) version;
  pname = "gates";
  src = builtins.fetchGit {
    url = lib.head (lib.splitString "?" (lib.head location));
    rev = lib.last location;
    allRefs = true;
  };
  strictDeps = true;
  doCheck = false;
  meta.mainProgram = "gates";
}
