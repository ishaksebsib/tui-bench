{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      fenix,
    }:
    let
      forAllSystems =
        fn:
        let
          systems = [
            "x86_64-linux"
            "aarch64-darwin"
          ];
        in
        nixpkgs.lib.genAttrs systems (
          system:
          fn (
            import nixpkgs {
              inherit system;
              overlays = [ fenix.overlays.default ];
            }
          )
        );
    in
    {
      devShells = forAllSystems (
        pkgs:
        let
          toolchain = pkgs.fenix.stable.withComponents [
            "cargo"
            "clippy"
            "rust-src"
            "rustc"
            "rustfmt"
          ];

          # The official native library for the pinned `opentui` crate. Keep in step with
          # scripts/fetch-opentui.sh.
          opentui =
            {
              aarch64-darwin = {
                platform = "darwin-arm64";
                sha256 = "101f670350c17bce1d6c286feb1ea6cc3ca537527bb0673b08755f272bebdf7b";
              };
              x86_64-linux = {
                platform = "linux-x64";
                sha256 = "0605fc5730ecfbd6a115ae339e1a149c03f6f65df0e3b47304d502f3110d90f3";
              };
            }
            .${pkgs.stdenv.hostPlatform.system};
          opentui-native = pkgs.runCommand "opentui-native-0.9.19" { nativeBuildInputs = [ pkgs.unzip ]; } ''
            unzip -q ${
              pkgs.fetchurl {
                url = "https://github.com/anomalyco/opentui/releases/download/v0.9.19/opentui-native-v0.9.19-${opentui.platform}.zip";
                inherit (opentui) sha256;
              }
            } -d $out
          '';
        in
        {
          default = pkgs.mkShell {
            packages = [
              toolchain
              pkgs.rust-analyzer
            ];

            env.RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
            env.OPENTUI_LIB_DIR = "${opentui-native}";
          };
        }
      );

      formatter = forAllSystems (
        pkgs:
        pkgs.treefmt.withConfig {
          runtimeInputs = [
            pkgs.nixfmt
            pkgs.fenix.stable.rustfmt
          ];
          settings = {
            on-unmatched = "info";
            formatter.nixfmt = {
              command = "nixfmt";
              includes = [ "*.nix" ];
            };
            formatter.rustfmt = {
              command = "rustfmt";
              options = [
                "--edition"
                "2024"
              ];
              includes = [ "*.rs" ];
            };
          };
        }
      );
    };
}
