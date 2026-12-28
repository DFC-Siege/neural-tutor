{
  description = "Learn any subject by asking why";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    crane.url = "github:ipetkov/crane/v0.24.0";
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
    }:
    let
      forEachSystem =
        build:
        nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (
          system: build nixpkgs.legacyPackages.${system}
        );
    in
    {
      packages = forEachSystem (pkgs: {
        default = pkgs.callPackage ./nix/package.nix { craneLib = crane.mkLib pkgs; };
      });

      nixosModules.default =
        { pkgs, lib, ... }:
        {
          imports = [ ./nix/module.nix ];
          services.neural-tutor.package = lib.mkDefault (
            self.packages.${pkgs.stdenv.hostPlatform.system}.default
          );
        };

      checks = forEachSystem (pkgs: {
        server = pkgs.testers.runNixOSTest (import ./nix/server_test.nix self.nixosModules.default);
      });

      formatter = forEachSystem (pkgs: pkgs.nixfmt-tree);
    };
}
