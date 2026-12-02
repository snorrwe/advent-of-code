{
  description = "advent of code devshell";

  # `tack init` populates ./.tack with your pins
  outputs =
    { self, ... }@args:
    let
      inputs = (import ./.tack) { overrides = args.tackOverrides or { }; };
      inherit (inputs) nixpkgs flake-utils fenix;
    in
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [
            fenix.overlays.default
          ];
        };

        python = pkgs.python314;
      in
      {
        devShells.default = pkgs.mkShell {
          packages =
            with pkgs;
            [
              git
              just
              cookiecutter
              hyperfine
              lldb

              cmake
              ninja

              ocaml
              ocamlformat

              (pkgs.fenix.complete.withComponents [
                "cargo"
                "clippy"
                "rust-src"
                "rustc"
                "rustfmt"
              ])
              pkgs.rust-analyzer-nightly
            ]
            ++ (with pkgs.ocamlPackages; [
              re2
              stdint
              ocaml-lsp
            ])
            ++ (with python.pkgs; [
              venvShellHook
              uv
            ]);

          venvDir = ".venv";
        };
      }
    );
}
