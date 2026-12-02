{
  description = "Bomber Jack — Atomic Bomberman-inspired Rust (Bevy) dev shell & wrapped package";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      runtimeLibs = with pkgs; [
        udev
        alsa-lib
        vulkan-loader
        wayland
        libxkbcommon
      ];
    in
    {
      # 1. Fast development shell (`nix develop` -> `cargo run`)
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          pkg-config
        ];
        buildInputs = runtimeLibs;
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
      };

      # 2. Standalone wrapped binary (`nix build` / `nix run`)
      packages.${system}.default = pkgs.rustPlatform.buildRustPackage {
        pname = "bomber-jack";
        version = "0.1.0";
        src = ./.;

        cargoLock = {
          lockFile = ./Cargo.lock;
        };

        nativeBuildInputs = with pkgs; [
          pkg-config
          makeWrapper
        ];

        buildInputs = runtimeLibs;

        # Bake runtime dlopen paths (Vulkan, Wayland, ALSA, udev) into the final binary
        postFixup = ''
          wrapProgram $out/bin/bomber-jack \
            --prefix LD_LIBRARY_PATH : "${pkgs.lib.makeLibraryPath runtimeLibs}"
        '';
      };
    };
}
