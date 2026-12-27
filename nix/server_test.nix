module: {
  name = "neural-tutor";

  nodes.server = {
    imports = [ module ];
    services.neural-tutor = {
      enable = true;
      domain = "learn.example.com";
      settings = {
        AUTOMATIC_SOURCES = "disabled";
        SPEECH_URL = "http://localhost:8880/a%20b";
      };
    };
    services.nginx.virtualHosts."learn.example.com" = {
      enableACME = false;
      forceSSL = false;
    };
    networking.hosts."127.0.0.1" = [ "learn.example.com" ];
  };

  testScript = ''
    server.wait_for_unit("neural-tutor.service")
    server.wait_for_open_port(3000)
    server.wait_for_unit("nginx.service")
    server.succeed("curl --fail http://learn.example.com/ | grep 'Neural Tutor'")
    server.succeed("curl --fail http://localhost:3001/ | grep -i '<div id='")
    server.succeed("curl --silent --include http://learn.example.com/api/account | grep 401")
    server.succeed("stat --format '%a %U' /var/lib/neural-tutor/encryption-key | grep '600 neural-tutor'")
    server.succeed("tr '\\0' '\\n' < /proc/$(systemctl show --property MainPID --value neural-tutor)/environ | grep a%20b")
    key = server.succeed("cat /var/lib/neural-tutor/encryption-key")
    server.succeed(
        "(sleep 3; echo 'a long password') | script --quiet --command "
        "'neural-tutor create-administrator admin@example.com' /dev/null"
    )
    server.succeed(
        "curl --fail http://localhost:3001/api/session --header 'content-type: application/json' "
        """--data '{"email": "admin@example.com", "password": "a long password"}'"""
    )
    server.systemctl("restart neural-tutor.service")
    server.wait_for_open_port(3000)
    assert key == server.succeed("cat /var/lib/neural-tutor/encryption-key")
  '';
}
