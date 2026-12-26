# Prebuilt release binaries, for consumers who want clocr without a Rust toolchain
# entering their build closure.
#
# The pinned version names the last tag whose artifacts are published, not whatever
# the working tree happens to claim. Bump it once a tag's Release workflow has
# finished; `just release-hashes <tag>` prints the SRI hashes.
#
# The hashes are of the tarballs the release publishes, so they can be checked against
# the .sha256 assets rather than taken on faith. Systems absent from `hashes` do not get
# the package, which keeps it off Darwin since the release builds only Linux.
{ ... }:
{
  perSystem =
    {
      system,
      pkgs,
      lib,
      ...
    }:
    let
      release = {
        version = "0.1.0";
        hashes = {
          "x86_64-linux" = "sha256-F3fdrLp+mOCuEQucOW/MIggURTCUj5PrrRR/xrQkHJo=";
          "aarch64-linux" = "sha256-CZjfdr98uFLfX3cJl7YuRIWj00eTyHs4y8bFfZBmQFE=";
        };
      };

      triple = {
        "x86_64-linux" = "x86_64-unknown-linux-musl";
        "aarch64-linux" = "aarch64-unknown-linux-musl";
      };

      tag = "v${release.version}";

      tarball = pkgs.fetchurl {
        url = "https://github.com/sshine/clocr/releases/download/${tag}/clocr-${tag}-${triple.${system}}.tar.gz";
        hash = release.hashes.${system};
      };
    in
    lib.optionalAttrs (release.hashes ? ${system}) {
      packages.clocr-bin =
        pkgs.runCommand "clocr-bin-${release.version}"
          {
            meta = {
              description = "Count code, comment, and blank lines by language (prebuilt)";
              mainProgram = "clocr";
              license = lib.licenses.mit;
              platforms = lib.attrNames release.hashes;
              sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
            };
          }
          ''
            tar -xzf ${tarball}
            install -Dm755 clocr $out/bin/clocr
          '';
    };
}
