# with-flake

A Nix flake project template using [flake-parts](https://flake.parts), a native dev shell, [treefmt-nix](https://github.com/numtide/treefmt-nix), and multi-arch CI.

## Use as a template

```sh
nix flake init -t github:Devin-Yeung/with-flake
# or create a new directory
nix flake new my-project -t github:Devin-Yeung/with-flake
```

## Development

```sh
nix develop       # enter the dev shell
nix fmt           # format the project with treefmt
nix flake check   # check the flake and formatting for the current system
```

## Example package and app

`parts/apps.nix` defines a minimal `hello` package and exposes the same executable
as a flake app. Replace it with your own package and app:

```sh
nix run .#hello    # run the app
nix build .#hello  # build the package; executable is result/bin/hello
```

Another flake can use the package as `inputs.<input-name>.packages.${system}.hello`.

