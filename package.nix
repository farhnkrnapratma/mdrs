{
  lib,
  rustPlatform,
  src,
}:

let
  manifest = (lib.importTOML ./language-server/Cargo.toml).package;
in
rustPlatform.buildRustPackage {
  pname = manifest.name;
  inherit (manifest) version;
  inherit src;

  cargoLock.lockFile = ./Cargo.lock;
  cargoBuildFlags = [
    "-p"
    "mdrs-language-server"
  ];
  cargoTestFlags = [
    "-p"
    "mdrs-language-server"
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
