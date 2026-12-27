{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.neural-tutor;
  name = "neural-tutor";
  directory = "/var/lib/${name}";

  start = pkgs.writeShellScript "start-${name}" ''
    set -euo pipefail
    if [ -z "''${ENCRYPTION_KEY:-}" ]; then
      if [ ! -s ${directory}/encryption-key ]; then
        umask 077
        ${lib.getExe pkgs.openssl} rand -hex 32 > ${directory}/new-encryption-key
        mv ${directory}/new-encryption-key ${directory}/encryption-key
      fi
      ENCRYPTION_KEY="$(< ${directory}/encryption-key)"
      export ENCRYPTION_KEY
    fi
    exec ${lib.getExe cfg.package} "$@"
  '';

  serviceIdentity = {
    User = name;
    Group = name;
    StateDirectory = name;
    StateDirectoryMode = "0700";
    WorkingDirectory = directory;
  }
  // lib.optionalAttrs (cfg.environmentFile != null) { EnvironmentFile = cfg.environmentFile; };

  command = pkgs.writeShellScriptBin name ''
    exec ${config.systemd.package}/bin/systemd-run --pty --wait --collect --quiet \
      ${
        lib.escapeShellArgs (
          lib.mapAttrsToList (key: value: "--property=${key}=${value}") serviceIdentity
          ++ lib.mapAttrsToList (key: value: "--setenv=${key}=${value}") cfg.settings
        )
      } \
      ${start} "$@"
  '';
in
{
  options.services.neural-tutor = {
    enable = lib.mkEnableOption "Neural Tutor";

    package = lib.mkOption {
      type = lib.types.package;
      description = "The package to run.";
    };

    domain = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "learn.example.com";
      description = "Serve this domain with nginx and a certificate from Let's Encrypt.";
    };

    settings = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = {
        AUTOMATIC_SOURCES = "disabled";
      };
      description = "The settings of docs/production.md. They are readable by every user of the server.";
    };

    environmentFile = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "/run/secrets/neural-tutor";
      description = ''
        File with secret settings, such as SPEECH_API_KEY. Without an ENCRYPTION_KEY in it, a key
        is made in ${directory}/encryption-key.
      '';
    };

    createDatabase = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Use PostgreSQL on this server. Otherwise, set DATABASE_URL.";
    };

    claudeCode = {
      enable = lib.mkEnableOption "Claude Code as a language model for every user";
      package = lib.mkPackageOption pkgs "claude-code" { };
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion =
          !cfg.createDatabase || lib.versionAtLeast config.services.postgresql.package.version "15";
        message = "Neural Tutor needs PostgreSQL 15 or newer. Set services.postgresql.package.";
      }
      {
        assertion = cfg.createDatabase || cfg.environmentFile != null || cfg.settings ? DATABASE_URL;
        message = "Set DATABASE_URL in services.neural-tutor.environmentFile, or enable createDatabase.";
      }
    ];

    services.neural-tutor.settings = lib.mkMerge [
      { HOME = directory; }
      (lib.mkIf cfg.createDatabase {
        DATABASE_URL = lib.mkDefault "postgres:///${name}?host=/run/postgresql&user=${name}";
      })
      (lib.mkIf cfg.claudeCode.enable { CLAUDE_CODE = "enabled"; })
    ];

    users.users.${name} = {
      isSystemUser = true;
      group = name;
      home = directory;
    };
    users.groups.${name} = { };

    environment.systemPackages = [ command ];

    services.postgresql = lib.mkIf cfg.createDatabase {
      enable = true;
      ensureDatabases = [ name ];
      ensureUsers = [
        {
          inherit name;
          ensureDBOwnership = true;
        }
      ];
    };

    systemd.services.${name} = {
      description = "Neural Tutor";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [ "network-online.target" ] ++ lib.optional cfg.createDatabase "postgresql.target";
      requires = lib.optional cfg.createDatabase "postgresql.target";
      environment = lib.mapAttrs (_: lib.replaceStrings [ "%" ] [ "%%" ]) cfg.settings;
      path = lib.optional cfg.claudeCode.enable cfg.claudeCode.package;
      serviceConfig = serviceIdentity // {
        ExecStart = start;
        Restart = "on-failure";
        RestartSec = 5;
        CapabilityBoundingSet = "";
        LockPersonality = true;
        NoNewPrivileges = true;
        PrivateDevices = true;
        PrivateTmp = true;
        ProtectControlGroups = true;
        ProtectHome = true;
        ProtectKernelModules = true;
        ProtectKernelTunables = true;
        ProtectSystem = "strict";
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
          "AF_UNIX"
          "AF_NETLINK"
        ];
        RestrictSUIDSGID = true;
      };
    };

    services.nginx = lib.mkIf (cfg.domain != null) {
      enable = true;
      recommendedProxySettings = true;
      commonHttpConfig = ''
        limit_req_zone $binary_remote_addr zone=${name}:10m rate=30r/m;
      '';
      virtualHosts.${cfg.domain} = {
        enableACME = lib.mkDefault true;
        forceSSL = lib.mkDefault true;
        locations =
          let
            address = cfg.settings.LISTEN_ADDRESS or "127.0.0.1:3000";
            proxy = {
              proxyPass = "http://${address}";
              extraConfig = ''
                client_max_body_size 32m;
                proxy_read_timeout 15m;
              '';
            };
            limitedProxy = proxy // {
              extraConfig = ''
                ${proxy.extraConfig}
                limit_req zone=${name} burst=20 nodelay;
              '';
            };
          in
          {
            "/" = proxy;
            "/api/session" = limitedProxy;
            "/api/account" = limitedProxy;
          };
      };
    };
  };
}
