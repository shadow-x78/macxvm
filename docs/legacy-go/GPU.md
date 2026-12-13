<div align="center">

# Display and GPU - MacXVM

[![Version](https://img.shields.io/badge/version-1.0.0-007AFF?style=flat-square&logo=semver)](../CHANGELOG.md)
[![License](https://img.shields.io/badge/license-MIT-1D1D1F?style=flat-square)](../LICENSE)
![Go](https://img.shields.io/badge/go-1.22%2B-00ADD8?style=flat-square&logo=go)
![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-5E5CE6?style=flat-square&logo=linux)

</div>

---

## Language

<a href="GPU.md">🇬🇧 English</a>

---

## One supported display path

MacXVM 1.0 has one daily display path: an AMD card passed through with
`vfio-pci`, driven by the kexts that ship with macOS. The Bochs framebuffer
remains only in the `install` and `recovery` stages.

| Stage | Guest display | macOS driver | Purpose |
|---|---|---|---|
| `install` | `bochs-display` over VNC | `AppleBochVGAFB` | install before any GPU state exists |
| `daily` | the passed-through AMD card | `AMDRadeonX6000` / `AMDRadeonVCN` | Metal, WindowServer GPU compositing, VideoToolbox, hardware DRM |
| `recovery` | `bochs-display` over VNC | `AppleBochVGAFB` | recover a broken guest without touching the card |

## The AMD accelerated path

macOS ships the drivers. This project does not write a GPU driver, does not
fake a device identity, and does not patch the AMD kexts.

### Supported cards

The table is data in `resources/amd-gpus.txt`; `macxvm create` refuses a device
that is not in it.

| Family | Device IDs | Cards | Notes |
|---|---|---|---|
| Navi 23 | `73FF`, `73E3`, `73E0` | RX 6600 / 6600 XT, Radeon Pro W6600 / W6600X | verified; needs `agdpmod=pikera` |
| Navi 23 | `73EF` | RX 6650 XT | needs a device-id spoof to `73FF` |
| Navi 21 | `73BF`, `73A3`, `73AB`, `73A2` | RX 6800 / 6800 XT / 6900 XT, Radeon Pro W6800 / W6800X / W6900X | verified |
| Navi 21 | `73AF`, `73A5` | RX 6900 XT XTXH, RX 6950 XT | spoof to `73BF` |
| Navi 10 | `731F`, `7310`, `7312` | RX 5600 / 5700, Radeon Pro W5700 / W5700X | verified |
| Navi 14 | `7340`, `7341` | RX 5500 / 5500 XT, Radeon Pro W5500 | verified |

Not supported by macOS: RDNA3 (RX 7000), Navi 22 (RX 6700) without a spoof
kext, and every NVIDIA GeForce card. The tool has no NVIDIA or RDNA3 path.

### The host

1. A second PCIe slot for the guest card, and a host GPU for the desktop.
2. VT-d enabled in the firmware, `intel_iommu=on iommu=pt` (or
   `amd_iommu=on iommu=pt`) on the kernel command line.
3. `vfio-pci` loaded and bound to the AMD card and its audio function.
4. A dedicated USB controller for input, webcam and Bluetooth.
5. A supported Broadcom Wi-Fi/BT card for Continuity, passed through.

```bash
macxvm host check
macxvm host prepare --vfio 0000:01:00.0,0000:01:00.1 --hugepages 16 --accept-host-changes
```

The tool refuses to bind the only display device of the host. The lease in the
run directory keeps one card from being claimed by two machines.

### The machine

```bash
macxvm create macos-amd --assets DIR --nvram-template DIR/OVMF_VARS-1920x1080.fd \
  --gpu 0000:01:00.0 --audio 0000:01:00.1 --host-gpu 0000:02:00.0 \
  --usb-controller 0000:03:00.0
```

The daily stage uses the AMD card and its audio function, NVMe, virtio-net,
virtio-rng and virtio-balloon. Install and recovery use Bochs over VNC and do
not pass the GPU.

The daily OpenCore configuration carries `agdpmod=pikera`; most Navi 21/23
cards need it for a display output. Lilu and WhateverGreen are listed in
`Kernel/Add` and copied into the OpenCore image from the pinned assets.

The reset method of the card is read from `reset_method` and recorded in
`gpu-reset.log` on every start. If the guest does not come back after a stop,
the card did not reset: power-cycle the host or load `vendor-reset` for the
card. A failed reset is evidence in the log, not a guess.

### Identity

The guest presents a MacPro7,1, which has no T2 and expects an AMD GPU. The
serial, MLB and UUID are generated for the model, the ROM is the MAC of en0,
and the pair is reserved in `$MACXVM_HOME/identities.json` so two machines
never share an identity. A clone gets a new identity; `macxvm identity NAME
--rotate` regenerates one after an iServices failure.

### The acceptance gates

```bash
macxvm verify NAME
macxvm verify NAME --gate V-METAL --json
macxvm verify --host
```

The host gates check KVM, IOMMU, vfio, the two cards and the AMD table. The
guest gates check boot, identity, en0, Metal (a probe renders one frame), the
AMD media kexts plus the VideoToolbox hardware-encoder flag, Xcode and the
Simulator, audio, USB, camera, display, GPU reset history, Continuity hardware,
and identity uniqueness. The iServices and desktop gates are manual:
`--confirm V-ICLOUD,V-IMSG` records the operator confirmation in the report.
Every report goes to `$MACXVM_HOME/vms/<name>/verify/`.

## What actually makes the guest faster

Measured on the reference host with the guest under the same workload:

| Change | Effect |
|---|---|
| 4 to 8 vCPU | a parallel workload dropped from 18.4 s to 6.3 s, about 2.9x |
| 8 to 12 GiB RAM | no guest swap at idle |
| `slim --level 1` | less motion, transparency and Dock animation |
| AHCI to NVMe | write 694 to 984 MiB/s, read 6.6 to 10.1 GiB/s, TRIM on |
| AMD passthrough | Metal and VideoToolbox on the GPU instead of the CPU |

`-cpu host` was measured and does not boot macOS on the reference host; the
named model in `resources/cpu-models.txt` stays the default.

## Commands

```bash
macxvm host check                    # KVM, IOMMU, vfio, hugepages, cards
macxvm host prepare --vfio BDF,BDF --accept-host-changes
macxvm gpu macos                     # host IOMMU/GPU plus the guest kext
macxvm gpu --unbind --gpu BDF        # give the card back
macxvm accel macos --re              # the device map of the guest
macxvm accel macos --apply           # NVMe, entropy, balloon
macxvm verify macos                  # the acceptance gates
macxvm identity macos --rotate       # a new serial/MLB/UUID
```

## Honest summary

- The daily display is an AMD card that macOS already drives; no driver of this
  project is involved and no device identity is faked.
- The Bochs framebuffer is an install/recovery console, not a desktop path.
- RDNA3 and NVIDIA are not paths.
- T2/Secure Enclave features and Apple Intelligence are not available.
- The acceptance harness, not prose, decides whether the path works.
