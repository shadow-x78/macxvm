# MacXVM - Native Acceleration

This page records the reverse engineering of the guest drivers, the native
accelerators that macOS can drive, the measured effect of switching a machine
to them, and the acceleration targets that are still open.

## The guest kexts are the contract

macOS can only drive a virtual device when the guest ships a driver for it.
The drivers are kernel extensions, and every extension publishes its matching
rules in `Contents/Info.plist` under `IOKitPersonalities`. Those rules name
the PCI identities, the PCI class codes and the virtio device types that the
driver claims.

MacXVM reads that file from the running guest:

```bash
macxvm accel macos --re          # the map of the running guest
macxvm accel macos               # the map against the machine
macxvm accel macos --apply       # switch the machine to the native path
```

The command reads `/System/Library/Extensions/<kext>.kext/Contents/Info.plist`
in the guest, converts it to XML with `plutil`, and parses the personalities.
The evidence below comes from macOS Sonoma 14.8 (build 23J619) on the
reference host.

## The complete map

### PCI identities that macOS claims

| PCI identity | Driver | Kext | What it provides |
|---|---|---|---|
| `0x1234:0x1111` | `AppleBochVGAFB` | `AppleVirtualGraphics` | 2D frame buffer |
| `0x1013:0x0000` | `AppleCirrusGD5446FB` | `AppleVirtualGraphics` | 2D frame buffer |
| `0x106b:0xeeee` | `AppleParavirtGPUControl` | `AppleParavirtGPU` | **Metal GPU**, `IOAccelerator` and `IOFramebuffer` |
| `0x106b:0x1a00` | `AppleVirtIOStorageDevice` | `AppleVirtIOStorage` | Apple block storage |
| `0x106b:0x1a03` | `AppleVideoToolboxParavirtualizationDriver` | `AppleVideoToolboxParavirtualization` | video decode and encode |
| `0x106b:0x2002` | `AppleEmbeddedNVMeController` | `IONVMeFamily` | Apple NVMe |

### PCI class codes that macOS claims

| Class code | Driver | Kext | What it provides |
|---|---|---|---|
| `0x01080200` | `IONVMeController` | `IONVMeFamily` | **NVMe storage**, any vendor |

The `GenericNVMeSSD` personality of `IONVMeFamily` matches the class code
`0x01080200&0xffffff00`, so macOS claims every standard NVMe controller,
including the one of QEMU.

### virtio device types that macOS claims

The transport is the standard virtio one: the personality
`AppleVirtIOPCITransport` matches the PCI vendor `0x1af4`, and the drivers
below match the virtio device type.

| Virtio type | Driver | What it provides |
|---|---|---|
| `0x01` | `AppleVirtIONetwork` | ethernet |
| `0x02` | `AppleVirtIOBlockStorageDevice` | block storage |
| `0x03` | `AppleVirtIOConsole` | serial console |
| `0x04` | `AppleVirtIOEntropy` | entropy |
| `0x05` | `AppleVirtIOBalloon` | memory balloon |
| `0x09` | `AppleVirtIO9P` | 9p share |
| `0x12` (18) | `AppleVirtIOInput` | keyboard, mouse, trackpad |
| `0x13` (19) | `AppleVirtIOSocket` | vsock socket |
| `0x19` (25) | `AppleVirtIOSound` | audio |
| `0x1a` (26) | `AppleVirtIOFS` | virtio-fs share |

The virtio GPU type `0x10` (16) is **not** in the list. macOS ships no driver
for a virtio GPU, so `virtio-gpu` in QEMU is invisible to the guest. The
display therefore stays on `bochs-display`, which is the frame buffer that
`AppleBochVGAFB` claims.

## What the map changed

The project already used `virtio-net` and knew that `vmware-svga` has no
driver. The map adds the facts that were missing:

1. **NVMe is a native path.** `IONVMeFamily` claims every NVMe controller, so
   the system disk does not need the AHCI stack of macOS.
2. **The entropy and the balloon have drivers.** `AppleVirtIOEntropy` and
   `AppleVirtIOBalloon` are available, so both devices can be exposed.
3. **Apple ships a Metal capable paravirtual GPU.** The identity is
   `0x106b:0xeeee` and the driver is `AppleParavirtGPUControl`, with the Metal
   plugin `AppleParavirtGPUMetal`. QEMU has no device with that identity, so
   the guest cannot use it yet. It is not a virtio device: the personality
   binds it straight to `IOPCIDevice`, and the companion kexts match the
   device names `paravirtualizedgraphics,gpu` and
   `paravirtualizedgraphics,iosurface`.
4. **macOS ships Intel display drivers.** `AppleIntelKBLGraphicsFramebuffer`
   claims the Intel identities `0x8086:0x5912`, `0x5916`, `0x591b`, `0x591c`,
   `0x591e`, `0x5923`, `0x5926`, `0x5927` and `0x87c0`. They need the real
   Intel hardware behind them, so they are not a path for a host with an
   NVIDIA card.

## The measured effect

Measured on the reference host with the same guest and the same workload.
The numbers are the output of `dd` inside the guest.

| Path | Write, 512 MiB with `fsync` | Read, 512 MiB |
|---|---|---|
| AHCI (`ide-hd`, before) | 727,538,340 B/s = 694 MiB/s | 6,963,396,568 B/s = 6.6 GiB/s |
| NVMe (`nvme`, after) | 1,032,100,690 B/s = **984 MiB/s** | 10,796,149,292 B/s = **10.1 GiB/s** |

That is 1.42x on the write and 1.55x on the read. The guest confirms the
driver and the feature:

```text
$ system_profiler SPNVMeDataType
NVMExpress:
    Generic SSD Controller:
        QEMU NVMe Ctrl:
          TRIM Support: Yes
          Serial Number: macxvm
          BSD Name: disk0
```

`kextstat` shows `com.apple.iokit.IONVMeFamily (2.1.0)` loaded, and the disk
is `disk0` with its GPT partition map intact. The volume is the same volume:
the APFS container and the EFI partition moved with the disk.

`macxvm accel macos --apply` performs exactly this change:

- the system disk moves from `-device ide-hd` to `-device nvme,drive=...`;
- `-device virtio-rng-pci` is added for `AppleVirtIOEntropy`;
- `-device virtio-balloon-pci` is added for `AppleVirtIOBalloon`;
- the boot loader disk stays on AHCI, so the boot path of the firmware does
  not change;
- `args.txt` is copied to `args.txt.bak-accel-<time>` before the write.

## The accelerated path: an AMD card

The supported acceleration is an AMD card in the guest, because macOS ships
the driver for it. The host needs two cards (one for its own desktop), VT-d and
`vfio-pci`:

```bash
macxvm gpu --passthrough                    # what the host still needs
macxvm gpu --enable-iommu                   # turn VT-d on in the kernel command line
macxvm gpu --prepare-vfio --gpu BDF --audio BDF --host-gpu BDF --accept-host-changes
macxvm gpu --bind-vfio 0000:02:00.0         # hand the AMD card to vfio-pci
```

`--enable-iommu` adds `intel_iommu=on iommu=pt` to every kernel entry with
`grubby` and asks for a reboot. `--bind-vfio` unloads the host driver, unbinds
the card and binds it to `vfio-pci`. The command refuses to bind the only
display device of the host, because that would remove the desktop of the host
itself. The supported device IDs are in `resources/amd-gpus.txt`; the tool
refuses a card that macOS does not drive (RDNA3, NVIDIA, Navi 22 without a
spoof).

The guest presents a MacPro7,1 and runs the three stages:

```bash
macxvm create macos-amd --assets DIR --nvram-template DIR/OVMF_VARS-1920x1080.fd \
  --gpu 0000:02:00.0 --audio 0000:02:00.1 --host-gpu 0000:01:00.0
```

`install` and `recovery` keep the Bochs display over VNC; `daily` uses the AMD
card with `-display none`. The daily OpenCore configuration carries
`agdpmod=pikera`, which is required by most Navi 21/23 cards.

The acceptance gates, not prose, decide the path:

```bash
macxvm verify macos-amd
macxvm verify macos-amd --gate V-METAL --json
```

V-METAL compiles and runs a Metal probe that renders one frame; V-VT checks the
AMD media kexts and the hardware-encoder flag of VideoToolbox; V-ID, V-NET and
V-UNIQ check the MacPro identity, en0 and uniqueness. The iServices gates are
manual and need `--confirm`.

The NVIDIA card of the reference host remains a non-path: macOS has no driver
for it. The `mxgpu`, `reims` and Bochs-daily paths were removed in 1.0.

## Commands

```bash
macxvm accel macos --re               # the reverse engineering map of the guest
macxvm accel macos                    # the map against the machine
macxvm accel macos --check            # the report, with a failure when a gain is missing
macxvm accel macos --apply            # stopped VM: switch to the native accelerators
macxvm accel macos --json             # the same report as JSON
macxvm gpu --passthrough              # the readiness of the host for a passthrough
macxvm gpu --bind-vfio BDF            # hand the AMD card to vfio-pci
macxvm verify macos                   # the acceptance gates
```

## Honest summary

- The kexts of the guest are the source of truth, and MacXVM reads them.
- macOS drives NVMe natively, and the system disk now uses it: 1.42x on the
  write, 1.55x on the read, with TRIM.
- macOS drives the standard virtio transport for ten device types, and the
  entropy and the balloon are exposed now.
- The accelerated display is an AMD card that macOS already drives; the tool
  does not write a GPU driver for that path and does not fake a device.
- There is no card-less daily environment: install and recovery use the 2D
  Bochs console, and daily requires the passed-through AMD card.
- NVIDIA, RDNA3 and the Apple paravirtual identity are not acceleration paths
  on this host.
