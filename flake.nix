{
  description = "Konayuki - a small and simple music player";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems
        (system: f nixpkgs.legacyPackages.${system});

      # Dependencies shared between the devShell and the package
      deps = pkgs: {
        nativeBuildInputs = with pkgs; [
          pkg-config
          wrapGAppsHook4
          glib # glib-compile-schemas
          desktop-file-utils # desktop-file-validate
        ];
        buildInputs = with pkgs; [
          gtk4
          libadwaita
          gst_all_1.gstreamer
          gst_all_1.gst-plugins-base
          gst_all_1.gst-plugins-good
          gst_all_1.gst-plugins-bad
        ];
      };
    in
    {
      packages = forAllSystems (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "konayuki";
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;

          inherit (deps pkgs) nativeBuildInputs buildInputs;

          postInstall = ''
            install -Dm644 data/io.github.Restoration.Konayuki.desktop \
              -t $out/share/applications
            install -Dm644 data/io.github.Restoration.Konayuki.gschema.xml \
              -t $out/share/glib-2.0/schemas
            glib-compile-schemas $out/share/glib-2.0/schemas
          '';

          postCheck = ''
            desktop-file-validate data/io.github.Restoration.Konayuki.desktop
          '';

          meta = with pkgs.lib; {
            description = "Small and simple music player";
            homepage = "https://github.com/Restoration/konayuki";
            license = licenses.gpl3Plus;
            mainProgram = "konayuki";
            platforms = platforms.linux;
          };
        };
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          inherit (deps pkgs) buildInputs;
          nativeBuildInputs = (deps pkgs).nativeBuildInputs ++ (with pkgs; [
            rustc
            cargo
            rustfmt
            clippy
            rust-analyzer
          ]);

          # Make GSettings schemas resolvable when running via `cargo run`
          shellHook = ''
            export GSETTINGS_SCHEMA_DIR="$PWD/.schemas"
            mkdir -p "$GSETTINGS_SCHEMA_DIR"
            cp data/*.gschema.xml "$GSETTINGS_SCHEMA_DIR/"
            glib-compile-schemas "$GSETTINGS_SCHEMA_DIR"
          '';
        };
      });
    };
}
