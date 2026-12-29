{
  check,
  kernelModules,
  vmTools,
}:
let
  machineTools = vmTools.override {
    rootModules = [
      "crc32c"
      "ext4"
      "virtio_balloon"
      "virtio_blk"
      "virtio_mmio"
      "virtio_pci"
      "virtio_rng"
      "virtiofs"
    ]
    ++ kernelModules;
  };
  machineCheck = check.overrideAttrs { memSize = 8192; };
in
machineTools.runInLinuxVM machineCheck
