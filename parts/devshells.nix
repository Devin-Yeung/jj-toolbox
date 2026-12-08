{
  perSystem =
    { pkgs, config, ... }:
    {
      devShells.default = pkgs.mkShell {
        packages = with pkgs; [
          jujutsu
          jjui
          config.treefmt.build.wrapper
        ];
      };
    };
}
