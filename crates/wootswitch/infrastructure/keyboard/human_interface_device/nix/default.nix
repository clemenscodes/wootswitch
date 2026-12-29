{
  name = "wootswitch_infrastructure_keyboard_human_interface_device";
  connectedDevice = true;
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
