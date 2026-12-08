{
  perSystem =
    { pkgs, config, ... }:
    {
      # A minimal package and app backed by the same executable.
      packages.hello = pkgs.writeShellApplication {
        name = "hello";
        text = ''
          echo "Hello, world!"
        '';
      };

      apps.hello = {
        type = "app";
        program = pkgs.lib.getExe config.packages.hello;
      };
    };
}
