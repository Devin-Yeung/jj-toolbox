{ inputs, ... }:

{
  # Per-system package set shared by every other part.
  perSystem =
    { system, ... }:
    let
      pkgs = import inputs.nixpkgs {
        inherit system;
        config.allowUnfree = true;
        overlays = [ inputs.rust-overlay.overlays.default ];
      };
    in
    {
      _module.args.pkgs = pkgs;
      # The same toolchain the repo's rust-toolchain.toml names, for devshell and builds.
      _module.args.rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ../rust-toolchain.toml;
    };
}
