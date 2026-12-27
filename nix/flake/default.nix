{ inputs, ... }:
{
  systems = [ "x86_64-linux" ];

  flake.nixosModules = rec {
    wootswitch = import ./nixosModules/wootswitch { inherit (inputs) self; };
    default = wootswitch;
  };

  perSystem =
    { system, ... }:
    let
      pkgs = import inputs.nixpkgs {
        inherit system;
        overlays = [
          inputs.rust-overlay.overlays.default
          (import ./overlays)
        ];
      };

      inherit (inputs) self;

      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ../../rust-toolchain.toml;

      craneLibrary = (inputs.crane.mkLib pkgs).overrideToolchain rustToolchain;

      crateSource = import ../lib/crate_source {
        inherit (pkgs) lib;
        inherit self;
      };

      cratePaths = import ../lib/crate_paths {
        inherit (pkgs) lib;
        inherit self;
      };

      crateDefinition =
        directory:
        let
          crate = import ../../${directory}/nix // {
            inherit directory;
          };
        in
        crate // { paths = cratePaths crate; };

      crates = map crateDefinition (
        pkgs.lib.filter (pkgs.lib.hasPrefix "crates/") (pkgs.lib.importTOML ../../Cargo.toml)
        .workspace.members
      );

      commandLineCrate = crateDefinition "crates/wootswitch/presentation/command_line";

      formatter = pkgs.nixfmt-tree;

      packages = rec {
        default = wootswitch;
        gates = pkgs.callPackage ./packages/gates {
          inherit craneLibrary;
          lockFile = ../../Cargo.lock;
        };
        wootswitch = pkgs.callPackage ./packages/wootswitch {
          inherit craneLibrary;
          inherit (commandLineCrate) name;
          source = crateSource commandLineCrate;
        };
      };

      devShells = {
        default = pkgs.callPackage ./devShells/wootswitch {
          inherit formatter rustToolchain;
          inherit (packages) gates;
        };
      };

      checks = pkgs.callPackages ./checks {
        inherit
          craneLibrary
          crateSource
          crates
          self
          ;
        inherit (packages) gates;
        outputNames =
          map (name: "${name} package") (pkgs.lib.attrNames packages)
          ++ map (name: "${name} shell") (pkgs.lib.attrNames devShells)
          ++ map (name: "${name} module") (pkgs.lib.attrNames self.nixosModules)
          ++ [ "formatter formatter" ];
      };
    in
    {
      _module.args = { inherit pkgs; };

      inherit
        formatter
        packages
        devShells
        checks
        ;
    };
}
