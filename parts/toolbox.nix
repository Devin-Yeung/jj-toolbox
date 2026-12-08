{
  perSystem =
    {
      pkgs,
      config,
      rustToolchain,
      ...
    }:
    let
      rustPlatform = pkgs.makeRustPlatform {
        cargo = rustToolchain;
        rustc = rustToolchain;
      };
    in
    {
      packages.jj-toolbox = rustPlatform.buildRustPackage {
        pname = "jj-toolbox";
        version = "0.1.0";

        src = pkgs.lib.fileset.toSource {
          root = ./..;
          fileset = pkgs.lib.fileset.unions [
            ../Cargo.toml
            ../Cargo.lock
            ../src
            ../tests
          ];
        };
        cargoLock.lockFile = ../Cargo.lock;

        nativeBuildInputs = [ pkgs.makeWrapper ];

        # The integration tests drive the real jj, rg, and bat.
        nativeCheckInputs = [
          pkgs.jujutsu
          pkgs.ripgrep
          pkgs.bat
        ];

        # The tools call jj, rg, and bat by name, so the installed binary must find them.
        postInstall = ''
          wrapProgram $out/bin/jj-toolbox \
            --prefix PATH : ${
              pkgs.lib.makeBinPath [
                pkgs.jujutsu
                pkgs.ripgrep
                pkgs.bat
              ]
            }
        '';

        meta = {
          description = "Personal jj tools behind one entry point";
          mainProgram = "jj-toolbox";
        };
      };

      packages.default = config.packages.jj-toolbox;

      apps.jj-toolbox = {
        type = "app";
        program = pkgs.lib.getExe config.packages.jj-toolbox;
      };
    };
}
