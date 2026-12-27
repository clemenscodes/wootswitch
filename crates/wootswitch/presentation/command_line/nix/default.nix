{
  name = "wootswitch_presentation_command_line";
  check =
    { pkg-config, udev }:
    {
      inputs = [ udev ];
      environment = {
        PKG_CONFIG = "${pkg-config}/bin/pkg-config";
        PKG_CONFIG_PATH = "${udev.dev}/lib/pkgconfig";
      };
    };
}
