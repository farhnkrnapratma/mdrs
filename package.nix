{
  lib,
  rustPlatform,
  src,
}:

let
  manifest = (lib.importTOML ./Cargo.toml).package;
in
rustPlatform.buildRustPackage {
  pname = "mdrs-language-server";
  inherit (manifest) version;
  inherit src;

  cargoLock.lockFile = ./Cargo.lock;
  buildFeatures = [ "lsp" ];
  cargoBuildFlags = [
    "--bin"
    "mdrs-language-server"
  ];
  cargoTestFlags = [
    "--bin"
    "mdrs-language-server"
    "--test"
    "language_server"
  ];

  meta = {
    inherit (manifest) description;
    homepage = manifest.repository;
    license = with lib.licenses; [
      mit
      asl20
    ];
    mainProgram = "mdrs-language-server";
  };
}
