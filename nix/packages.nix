{ ... }:
{
  perSystem =
    { pkgs, lib, ... }:
    let
      clocr = pkgs.callPackage ./_package.nix { };
    in
    {
      packages.default = clocr;
      packages.clocr = clocr;

      checks.default = clocr;
      checks.clocr = clocr;

      apps.default = {
        type = "app";
        program = lib.getExe clocr;
        meta.description = "Count code, comment, and blank lines by language";
      };
      apps.clocr = {
        type = "app";
        program = lib.getExe clocr;
        meta.description = "Count code, comment, and blank lines by language";
      };
    };
}
