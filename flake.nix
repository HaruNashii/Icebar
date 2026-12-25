{
  description = "Icebar, a Wayland status bar written in Rust";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = f:
        nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      mkIcebar = pkgs:
        pkgs.rustPlatform.buildRustPackage {
          pname = "icebar";
          version = (nixpkgs.lib.importTOML ./Cargo.toml).package.version;
          src = self;

          cargoLock = {
            lockFile = ./Cargo.lock;
            # hyprland-rs is a git dependency
            allowBuiltinFetchGit = true;
          };

          nativeBuildInputs = with pkgs; [ pkg-config makeWrapper patchelf ];

          buildInputs = with pkgs; [
            dbus
            libpulseaudio
            libxcb
            libxkbcommon
            wayland
          ];

          # NixOS has no /usr/share; look in the system profile instead
          postPatch = ''
            substituteInPlace src/helpers/icons.rs \
              --replace-fail '"/usr/share/' '"/run/current-system/sw/share/'
          '';

          postInstall = ''
            mkdir -p $out/share/icebar
            cp -r themes $out/share/icebar/
          '';

          postFixup = ''
            # These libraries are loaded at run time, so the linker misses them
            patchelf --add-rpath ${pkgs.lib.makeLibraryPath (with pkgs; [
              libGL
              libxkbcommon
              vulkan-loader
              wayland
            ])} $out/bin/icebar

            # Programs icebar calls; --suffix lets your own versions win
            wrapProgram $out/bin/icebar \
              --suffix PATH : ${pkgs.lib.makeBinPath (with pkgs; [
                curl
                fontconfig
                playerctl
                power-profiles-daemon
                pulseaudio
                wireplumber
                wl-clipboard
              ])}
          '';

          meta = {
            description = "Wayland status bar powered by iced and iced-layer-shell";
            platforms = pkgs.lib.platforms.linux;
            mainProgram = "icebar";
          };
        };
    in
    {
      packages = forAllSystems (pkgs: { default = mkIcebar pkgs; });
    };
}
