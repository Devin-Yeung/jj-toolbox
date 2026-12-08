{
  perSystem =
    {
      pkgs,
      config,
      rustToolchain,
      ...
    }:
    {
      devShells.default = pkgs.mkShell {
        packages = with pkgs; [
          bat
          jujutsu
          jjui
          ripgrep
          rustToolchain
          config.treefmt.build.wrapper
        ];
      };
    };
}
