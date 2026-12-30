{
  description = "id_vweb: Web search and fetch for agents: SearXNG results and readable, redacted Markdown pages, over MCP";

  # Consumers set `inputs.nixpkgs.follows`, so this pin only matters for
  # building the repository on its own. The flake takes nothing from devenv:
  # devenv.nix is the development environment, this file is what consumers get.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  # The coverage gate's tool, for devenv.nix's `coverage` script, which reads
  # this input's pin from flake.lock. It is here, tag-pinned, so equilibrium
  # moves it like any other id_v* pin; the outputs below never use it.
  inputs.id_vcov = {
    url = "github:Industrial/id_vcov/v0.1.1";
    inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = {
    self,
    nixpkgs,
    ...
  }: let
    systems = ["x86_64-linux" "aarch64-linux"];
    forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
  in {
    packages = forAllSystems (pkgs: rec {
      id_vweb = pkgs.callPackage ./nix/package.nix {};
      default = id_vweb;
    });

    overlays.default = final: _prev: {
      id_vweb = final.callPackage ./nix/package.nix {};
    };

    # The package builds with its tests on (nix/package.nix: doCheck).
    checks = forAllSystems (pkgs: {
      package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
    });

    formatter = forAllSystems (pkgs: pkgs.alejandra);
  };
}
