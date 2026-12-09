{ ... }:
{
  perSystem =
    { pkgs, ... }:
    {
      #: NOTE not needed if you have a package definition, in which case
      #: it will enter a _devShell_ reproducing the package's build environment.
      devShells.default = pkgs.mkShell {

        description = ''
          Shell made to be doing maeth.
        '';
        packages = with pkgs; [
          #: GENERIC
          # treefmt

          #: Rust:
          rustc
          cargo
          rustfmt
          rust-analyzer
          bacon
          clippy
        ];

      };
    };
}
