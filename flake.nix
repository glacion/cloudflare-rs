{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        name = "cloudflare-cli";
        version =
          if self ? rev then
            self.rev
          else if self ? dirtyRev then
            self.dirtyRev
          else
            "dirty";

        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        rust = pkgs.rust-bin.selectLatestNightlyWith (
          toolchain:
          toolchain.default.override {
            extensions = [
              "rust-analyzer"
              "rust-src"
              "rustfmt"
              "clippy"
            ];
          }
        );

        cargo-progenitor = pkgs.rustPlatform.buildRustPackage rec {
          pname = "cargo-progenitor";
          version = "0.13.0";
          src = pkgs.fetchCrate {
            inherit pname version;
            hash = "sha256-JaPDIvsJI2eCnPNPlBnf2BbplOP6ShHtOJy36WLMzOE=";
          };
          cargoHash = "sha256-YkfIgVdvbm7Ib9w7MybDG4n9YwL61JczyY+NRcMO8CA=";
          doCheck = false;
        };
      in
      {
        packages = rec {
          default = pkgs.rustPlatform.buildRustPackage {
            inherit name version;
            cargoLock.lockFile = ./Cargo.lock;
            src = ./.;
          };
          stream = pkgs.dockerTools.streamLayeredImage {
            inherit name;
            tag = version;
            contents = [
              default
              pkgs.dockerTools.caCertificates
              pkgs.dockerTools.fakeNss
            ];
            config = {
              Env = [ "RUST_LOG=info" ];
              Entrypoint = [ "/bin/cloudflare-cli" ];
            };
          };
        };

        devShells = {
          default = pkgs.mkShell {
            packages = [
              rust
              cargo-progenitor
              pkgs.direnv
              pkgs.skopeo
            ];
          };
        };
      }
    );
}
