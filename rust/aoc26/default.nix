{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
    packages = with pkgs; [
        bacon
        cargo
        rustc
        rustfmt
    ];
}
