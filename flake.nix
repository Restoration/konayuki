{
  description = "Konayuki - a small and simple music player";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # For macOS dev hosts only: unstable's GTK stack is currently broken on
    # aarch64-darwin (appstream fails to build, blocking libadwaita), so the
    # darwin devShells pull from the darwin-gated stable branch instead.
    nixpkgs-darwin.url = "github:NixOS/nixpkgs/nixpkgs-25.11-darwin";
  };

  outputs = { self, nixpkgs, nixpkgs-darwin }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      # The app targets Linux; the devShell additionally works on macOS.
      darwinSystems = [ "aarch64-darwin" "x86_64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems
        (system: f nixpkgs.legacyPackages.${system});
      forAllDevSystems = f: nixpkgs.lib.genAttrs (systems ++ darwinSystems)
        (system: f (
          if builtins.elem system darwinSystems
          then nixpkgs-darwin.legacyPackages.${system}
          else nixpkgs.legacyPackages.${system}
        ));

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
            install -Dm644 data/icons/hicolor/scalable/apps/io.github.Restoration.Konayuki.svg \
              -t $out/share/icons/hicolor/scalable/apps
            install -Dm644 data/icons/hicolor/symbolic/apps/io.github.Restoration.Konayuki-symbolic.svg \
              -t $out/share/icons/hicolor/symbolic/apps
          '';

          # cargo test runs in the sandbox, which has neither the compiled
          # GSettings schema nor a GStreamer plugin registry — provide both.
          preCheck = ''
            export HOME="$TMPDIR"
            export GSETTINGS_SCHEMA_DIR="$TMPDIR/schemas"
            mkdir -p "$GSETTINGS_SCHEMA_DIR"
            cp data/*.gschema.xml "$GSETTINGS_SCHEMA_DIR/"
            glib-compile-schemas "$GSETTINGS_SCHEMA_DIR"
            export GST_PLUGIN_SYSTEM_PATH_1_0="${pkgs.lib.makeSearchPath "lib/gstreamer-1.0" (with pkgs.gst_all_1; [ gstreamer gst-plugins-base gst-plugins-good gst-plugins-bad ])}"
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

      devShells = forAllDevSystems (pkgs:
        let
          # Rust toolchain always comes from unstable (MSRV tracks unstable's
          # rustc), even where the GTK stack comes from the darwin branch.
          rustPkgs = nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
        in
        {
        default = pkgs.mkShell {
          inherit (deps pkgs) buildInputs;
          nativeBuildInputs = (deps pkgs).nativeBuildInputs ++ (with rustPkgs; [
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
