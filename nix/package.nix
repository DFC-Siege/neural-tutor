{
  lib,
  aws-lc,
  buildNpmPackage,
  importNpmLock,
  makeWrapper,
  nodejs_26,
  pkg-config,
  rustPlatform,
}:
let
  version = (lib.importTOML ../backend/Cargo.toml).package.version;

  frontend = buildNpmPackage {
    pname = "neural-tutor-frontend";
    inherit version;
    src = lib.fileset.toSource {
      root = ../frontend;
      fileset = lib.fileset.gitTracked ../frontend;
    };
    nodejs = nodejs_26;
    npmDeps = importNpmLock { npmRoot = ../frontend; };
    npmConfigHook = importNpmLock.npmConfigHook;
    installPhase = ''
      runHook preInstall
      mkdir $out
      cp -r dist $out/application
      cp -r dist-administration $out/administration
      runHook postInstall
    '';
  };
in
rustPlatform.buildRustPackage {
  pname = "neural-tutor";
  inherit version;
  src = lib.fileset.toSource {
    root = ../backend;
    fileset = lib.fileset.gitTracked ../backend;
  };
  cargoLock.lockFile = ../backend/Cargo.lock;
  nativeBuildInputs = [
    makeWrapper
    pkg-config
  ];
  buildInputs = [ aws-lc ];
  env.SQLX_OFFLINE = "true";
  cargoTestFlags = [ "--lib" ];
  postInstall = ''
    wrapProgram $out/bin/neural_tutor \
      --set-default FRONTEND_DIRECTORY ${frontend}/application \
      --set-default ADMINISTRATION_FRONTEND_DIRECTORY ${frontend}/administration
  '';
  meta = {
    description = "Learn any subject by asking why";
    license = lib.licenses.gpl3Only;
    mainProgram = "neural_tutor";
    platforms = lib.platforms.linux;
  };
}
