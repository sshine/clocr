{
  lib,
  rustPlatform,
}:
let
  workspace = lib.importTOML ../Cargo.toml;
  version = workspace.workspace.package.version;
in
rustPlatform.buildRustPackage {
  pname = "clocr";
  inherit version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      ../README.md
      ../LICENSE
    ];
  };

  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [ "--workspace" ];
  doCheck = true;

  installPhase = ''
    runHook preInstall
    target_dir="target/''${CARGO_BUILD_TARGET:-x86_64-unknown-linux-gnu}/release"
    if [ ! -x "$target_dir/clocr" ]; then target_dir="target/release"; fi
    install -Dm755 "$target_dir/clocr" $out/bin/clocr
    runHook postInstall
  '';

  meta = {
    description = "Count code, comment, and blank lines by language";
    mainProgram = "clocr";
    license = lib.licenses.mit;
  };
}
