{
  lib,
  aws-lc,
  buildNpmPackage,
  craneLib,
  importNpmLock,
  makeWrapper,
  nodejs_26,
  pkg-config,
  runCommand,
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

  serverArguments = {
    pname = "neural-tutor-server";
    inherit version;
    src = lib.fileset.toSource {
      root = ../backend;
      fileset = lib.fileset.difference (lib.fileset.gitTracked ../backend) ../backend/tests;
    };
    strictDeps = true;
    nativeBuildInputs = [ pkg-config ];
    buildInputs = [ aws-lc ];
    env.SQLX_OFFLINE = "true";
    doCheck = false;
  };

  libraries = craneLib.buildDepsOnly (
    serverArguments // { buildPhaseCargoCommand = "cargoWithProfile build --locked"; }
  );

  server = craneLib.buildPackage (serverArguments // { cargoArtifacts = libraries; });
in
runCommand "neural-tutor-${version}"
  {
    pname = "neural-tutor";
    inherit version;
    nativeBuildInputs = [ makeWrapper ];
    meta = {
      description = "Learn any subject by asking why";
      license = lib.licenses.gpl3Only;
      mainProgram = "neural_tutor";
      platforms = lib.platforms.linux;
    };
  }
  ''
    makeWrapper ${server}/bin/neural_tutor $out/bin/neural_tutor \
      --set-default FRONTEND_DIRECTORY ${frontend}/application \
      --set-default ADMINISTRATION_FRONTEND_DIRECTORY ${frontend}/administration
  ''
