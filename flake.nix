{
  description = "DBSutra — Native GPU-accelerated multi-database IDE built with Rust and GPUI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        linuxRuntimeLibs = pkgs.lib.optionals pkgs.stdenv.isLinux (with pkgs; [
          fontconfig
          freetype
          libxkbcommon
          vulkan-loader
          wayland
          xorg.libX11
          xorg.libXcb
          xorg.libXcursor
          xorg.libXi
        ]);
      in
      {
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "dbsutra";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "dbsutra-app" ];

          nativeBuildInputs = with pkgs; [
            cmake
            pkg-config
            makeWrapper
          ] ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
            clang
          ];

          buildInputs = linuxRuntimeLibs ++ pkgs.lib.optionals pkgs.stdenv.isDarwin (with pkgs.darwin.apple_sdk.frameworks; [
            AppKit
            CoreFoundation
            CoreGraphics
            CoreServices
            CoreText
            Metal
            QuartzCore
            Security
          ]);

          postInstall = pkgs.lib.optionalString pkgs.stdenv.isLinux ''
            wrapProgram $out/bin/dbsutra \
              --prefix LD_LIBRARY_PATH : "${pkgs.lib.makeLibraryPath linuxRuntimeLibs}"
            install -Dm644 packaging/linux/dev.dbsutra.DBSutra.desktop $out/share/applications/dev.dbsutra.DBSutra.desktop
            install -Dm644 packaging/linux/dev.dbsutra.DBSutra.metainfo.xml $out/share/metainfo/dev.dbsutra.DBSutra.metainfo.xml
            install -Dm644 packaging/assets/dbsutra.svg $out/share/icons/hicolor/scalable/apps/dev.dbsutra.DBSutra.svg
          '';

          meta = with pkgs.lib; {
            description = "Native GPU-accelerated multi-database IDE built with Rust and GPUI";
            homepage = "https://dbsutra.cc.cd";
            license = licenses.asl20;
            mainProgram = "dbsutra";
          };
        };

        apps.default = flake-utils.lib.mkApp {
          drv = self.packages.${system}.default;
        };

        devShells.default = pkgs.mkShell {
          inputsFrom = [ self.packages.${system}.default ];
          packages = with pkgs; [ rustc cargo rustfmt clippy ];
          LD_LIBRARY_PATH = pkgs.lib.optionalString pkgs.stdenv.isLinux (pkgs.lib.makeLibraryPath linuxRuntimeLibs);
        };
      });
}
