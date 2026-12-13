# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- The native Rust workspace (`crates/`): CLI, daemon, backend, QMP, VNC,
  window, input, guest, share, UI, and xtask, with unit tests for every crate.
- `macxvm doctor` with the kernel, KVM, udmabuf, map-count, Vulkan/NVIDIA,
  kvm-group, session, disk, reims-ctl, and backend checks; table and JSON
  output, plus a global `--backend PATH` override.
- `macxvm backend build|verify|notices` and `macxvm-xtask backend`: immutable
  pins for reims-vgpu `3731afd9...`, QEMU `4571bc5...`, and metal2vulkan
  `0b0ac58...`; seven embedded patches checked with `git apply --check`; a
  SHA-256 lock and a backend `manifest.json`.
- QMP client, RFB client with damage tracking, input translation, guest window
  JSON/JXA reporter, WebDAV share with token auth, daemon state machine, and a
  headless manager state model.
- `macxvm create|start|stop|status|logs|pause|resume|desktop`: the reims-ctl
  lifecycle with a headless `-vnc unix:` socket on a stopped VM, QMP pause and
  resume, log tails, and a GTK4 full-desktop window whose frames come from RFB
  and whose input goes back over QMP.
- `macxvm setup`, `macxvm provision` and `macxvm ssh-key`: the host -> backend
  -> VM -> installer -> provisioning state machine, an idempotent guest script
  that enables Remote Login, installs the Ed25519 key, passwordless sudo,
  auto-login, sleep off, a light backdrop and the JXA reporter, and a key generator.
- `macxvm apps list|launch|windows`: the guest application library and JXA
  window list over SSH, and rootless per-app GTK windows cropped from the
  framebuffer with origin-offset input; closing a host window hides it without
  stopping the guest app or the VM.
- `macxvm share add|remove|show|serve`: opt-in host directories, read-only or
  read-write, served over loopback WebDAV with a per-install token; `serve`
  prints the guest `10.0.2.2` mount command. No SMB and no non-loopback bind.
- `macxvm clipboard get|set` and `macxvm settings show|set`/`macxvm usb`:
  plain-text clipboard over SSH, and reims-ctl-owned vCPU, memory, audio,
  network, SSH, GPU/display and USB settings. Settings apply at the next start.
- `macxvm idle`: QMP pause/resume with the app-window count from the guest JXA
  reporter, an installer guard, a reporter-failure guard, and a stop after the
  idle deadline.
- `macxvm apps list --refresh`: a one-hour app cache, built-in/user
  classification, `apps shortcut` `.desktop` generation with a cached PNG icon
  fetched via `sips`/`qlmanage`, and `apps install` for `.dmg`/`.pkg` copied
  into the guest before `hdiutil`/`installer` runs.
- `macxvm clipboard watch|sync`: loop-suppressed two-way text sync through
  `wl-clipboard`/`xclip`, with a 1 MiB bound and no erase when the host
  clipboard is unavailable.
- `macxvm share mount VM`: stable per-share loopback ports and a guest mount
  at `~/MacXVM/<name>` through `10.0.2.2`.
- `macxvm apps launch` now waits for a window and reports a menu-bar-only or
  still-starting app instead of claiming success.
- `macxvm share login VM`: installs a guest LaunchAgent that mounts the shares
  at login while the host `share serve` is running.
- `macxvm audio status`: guest output and input device verification for the
  reims-ctl PipeWire audio backend.
- `macxvm devices` and the expanded `create`/`settings set` device flags:
  GPU, display count/resolution, NVMe/AHCI/virtio disk controller, audio and
  PipeWire backend, user-mode network and MAC, borderless/capture/logs, stop
  timeout and QEMU environment.
- `macxvm-daemon`: one owner for QMP, VNC and SSH, with a JSON control socket
  and a binary RGBA frame socket. Desktop/app-window hosts and `macxvm idle`
  now consume the broker instead of opening QEMU's sockets.
- `macxvm camera list|attach|detach`: on-demand USB-backed V4L2 camera
  passthrough through reims-ctl, with V4L2-only devices refused explicitly.
- `macxvm audio gui`: a GTK window that selects the host PipeWire/PulseAudio
  default output and input through pactl for the reims-ctl audio backend.
- Broker failure coverage: missing QMP cleans up the daemon files, dead frame
  subscribers are dropped, closed control/frame clients error, and an
  integration test drives control, a frame and shutdown over mock QMP/VNC
  sockets.
- `macxvm accept NAME`: backend, VM, app launch, clipboard, audio and Metal
  support checks with a JSON report, plus explicit skips for the manual Finder
  share and Metal triangle gates.
- Host-sleep recovery: VNC reconnects while the VM socket exists and stops
  after five missing checks; QMP reconnects and retries one command after a
  broken socket.
- `macxvm diagnose`: a redacted host/backend/VM/QEMU/daemon/window archive with
  a SHA-256 file manifest; secrets, OSK, serials, tokens and SSH keys are
  removed before writing.
- Persisted MacXVM settings (`~/.config/macxvm/settings.json`), XDG autostart,
  idle deadlines, Super/Ctrl-to-Command modifier policy, reduce-motion/logging
  flags, and a GTK settings window (`macxvm settings gui`).
- `.rpm` and `.deb` packaging through `macxvm-xtask package`, with a desktop
  entry, icon, Apache/third-party notices and the native documentation. The
  pinned GPU backend remains a setup-time build, not a package payload.
- `macxvm-ui` manager window: VM state, Start/Desktop/Apps/Settings/Stop and
  Refresh, wired as the installed desktop entry.
- Signed self-update (`macxvm update check|apply`) with Ed25519 manifest
  verification, artifact SHA-256, running-VM/daemon refusal, and executable-only
  replacement that preserves the VM disk.
- `macxvm recover NAME`: stale QMP/VNC/daemon socket and pidfile cleanup after
  a crash, with live QEMU and live daemon protection.
- `macxvm bench` and `macxvm soak`: daemon frame-rate and input-to-frame
  latency measurement, plus a stability report; `accept` carries the 55 fps and
  50 ms gates and optional soak.
- `VmPaths`: the reims-ctl registry, VM directory, QMP/VNC sockets, pidfile,
  logs and SSH port, with the same long-path socket fallback as reims-ctl.
- A `Supervisor` idle-policy adapter and a tested `SetupState` machine.
- WSM Apache-2.0 attribution, `NOTICE`, `THIRD_PARTY_NOTICES.md`, and
  `docs/legacy-go/` for the archived Go implementation.
- A Rust CI job for formatting, clippy, tests, and the release build.

### Changed
- The Makefile builds and tests the Rust workspace; `legacy-go` and
  `legacy-test` keep the archived Go tree buildable during the transition.
- The README now points at `docs/NATIVE.md`; the Go documentation remains under
  `docs/legacy-go/` and the top-level legacy files.

### Known
- The Phase 2 desktop holds the QMP socket while it is open; pause, resume and
  stop cannot connect until it closes. Phase 3 moves the socket behind the
  per-user daemon.
- The first backend build on the reference host needs `libslirp-devel`,
  `libusb1-devel`, `spice-server-devel`, and `meson`, and sudo access to
  install them.
- The reference host's `nvidia-smi` and Vulkan path currently report a
  driver/library mismatch and only llvmpipe; `macxvm doctor` fails those two
  checks until the NVIDIA userspace/kernel versions match and a reboot makes
  the GPU visible to Vulkan.

## [v1.0.0] - 2026-12-11

### Added
- `macxvm host check`, `host prepare` and `host rollback`: IOMMU, vfio, two
  cards, hugepages, QEMU and bridge readiness; persistent `vfio-pci` binding
  and a 1 GiB hugepage reservation with an explicit consent flag.
- The full OpenCore AMD stage configuration: ACPI SSDTs, Lilu, WhateverGreen,
  VirtualSMC, OpenRuntime, HfsPlus and ResetNvramEntry. The image builder now
  copies `Kexts/`, `ACPI/` and `Drivers/` from the pinned assets.
- The daily stage uses an NVMe system disk, virtio-rng and virtio-balloon.
- `V-USB`, `V-CAM`, `V-DISPLAY`, `V-GPU-RESET`, `V-NET-L2`, `V-BACKUP` and
  `V-UPDATE` gates; `kmutil` with a `kextstat` fallback on newer macOS.
- The Apple SMC key is a user asset (`MACXVM_OSK` or `$MACXVM_HOME/osk.txt`),
  not a repository constant.
- `macxvm backup` and `macxvm restore`: a stopped native machine, its identity,
  NVRAM, stages, OpenCore files and flattened disk, with SHA-256 checks.

### Changed
- One supported environment: QEMU/KVM + `vfio` + `amd-native`.
- Schema 4, `workstation` (8 vCPU / 16 GiB / 128 GiB) and `xcode` (12 / 24 / 256)
  profiles, and the audit trail entries are no longer created for legacy VMs.
- `start` refuses a machine without the native AMD environment and requires a
  valid identity.
- `clone` is native-only and validates the daily stage.
- `image prepare` fetches assets and optionally creates the native machine; it
  no longer writes an `args.txt`.

### Removed
- The `reims` and `mxgpu` backends, the MXGPU driver tree, `driver/`, the
  `driver` command, `--gpu-driver`, `--gpu-backend`, `--args-file`,
  `--prepare-single-gpu`, `--prepare-reims`, `--install-driver`,
  `--remove-driver`, the Bochs daily path and `macxvm optimize`.
- The generic `args.txt` machine definition and `docs/ARGS_FILE.md`.
- The MXGPU/Reims OpenCore configurations and the release public key.

## [v0.11.0] - 2026-12-11

### Added
- The native AMD GPU backend: `macxvm create --gpu-backend vfio --gpu-driver
  amd-native` passes a Navi 21/23 or Navi 10/14 card to the guest, which macOS
  drives with its own Metal and VideoToolbox kexts. The supported device IDs are
  data in `resources/amd-gpus.txt`, and a card outside the table is refused.
- The accelerated identity: a MacPro7,1 serial/MLB/UUID per machine, the ROM
  derived from the MAC of en0, an identity registry that refuses a duplicate,
  a new identity for every clone, and `macxvm identity NAME --rotate`.
- `macxvm verify`: host gates (KVM, IOMMU, vfio, two cards, AMD table) and guest
  gates (boot, identity, en0, Metal, AMD media kexts, Xcode, audio, uniqueness),
  the manual iServices gates, a JSON report under `vms/<name>/verify/`, and the
  report as the only acceptance source.
- `resources/opencore-amd/`: the AMD stages with no device spoof and the
  `agdpmod=pikera` boot argument.
- The AMD start preflight: the card and its audio function must be present and
  bound to `vfio-pci`, the host GPU must be alive, and the reset method is
  recorded in `gpu-reset.log`.
- `macxvm gpu --unbind` as the short alias of `--unbind-vfio`.

### Changed
- The configuration schema is 3: `gpu.driver` accepts `amd-native`, and the
  AMD single-gpu mode is refused because the host needs its own display.
- `finish` applies the native accelerators (NVMe, entropy) on an AMD machine.
- The GPU documentation, commands and decisions describe the AMD path; the
  NVIDIA and paravirtual work stays research.

## [v0.10.9] - 2026-11-12

### Fixed
- The full-desktop and rootless window hosts now close when the VNC stream
  ends (a guest reboot or QEMU exit) instead of leaving stale frames on screen.
- The installer automation typed the command of the seed correctly and the
  guest showed it, but the font of the Terminal of macOS Recovery is small and
  the reader of the screen confused the letters of the path:
  `volumes/macxvm/setup.sh` arrived as `volunes/macxvn/seotup.sh`. The
  automation compared the screen with the name of the script, so it stopped
  with `the seed command did not reach the Terminal prompt` while the guest
  waited for a key that never came. The command is sent and the result of the
  seed is awaited now, because the result is the authority and the echo of the
  command is not, and the lines of the Terminal are compared with the spaces
  and the punctuation ignored.
- The Terminal is reopened when the guest closed it, the frames of the run are
  kept in the directory of the machine when the run fails, and the error names
  that directory, so a failure can be read instead of guessed.

### Measured
- The installation now runs to the end on the host of the reference: the disk is
  erased and formatted APFS, the licence is accepted, the target is selected
  and the installer of macOS starts.

## [v0.10.8] - 2026-11-11

### Fixed
- The device id of the audio function of every OpenCore configuration held the
  base64 `TVcAAAAAAAAA=`, which carries one `=` too many for the eight bytes it
  encodes, so every machine of the `vfio` and the `reims` backend failed to be
  created with `the plist holds invalid base64 data`. The six configurations
  hold `TVcAAAAAAAA=` now, and a test parses every configuration that the
  project ships.
- The installer of Apple was attached read-only to a disk, and QEMU 10 refuses a
  read-only block node there, so `macxvm autoinstall` could not start at all on
  QEMU 10 and the machine died with `Block node is read-only`. The media is
  attached with a snapshot now, which keeps every write of the guest in a
  throwaway overlay and leaves the shared image intact.
- The ROM of the `reims` runtime is optional now, because the probe device of
  the runtime needs none.

### Added
- The device of `driver/qemu` presents the identity of the Apple paravirtual
  graphics adapter, `0x106b:0xeeee`, answers every register with zero and logs
  every access, and `driver/qemu/build-runtime.sh` builds the QEMU that carries
  it. It measures whether macOS binds the driver of Apple to that identity.

### Measured
- The guest enumerated the function on its bus, at slot 4 with the identity
  `106b:eeee`, the class `0x0380` and a BAR of 4096 bytes, and macOS Recovery
  made **no** access to it. The identity alone does not bind the driver of
  Apple, so the register contract has to come from the traces of a guest that
  binds it, and that guest needs the framework of Apple on the host.

## [v0.10.7] - 2026-11-10

### Added
- The workflow `release` publishes a release for every tag: it builds the
  static binary, checks that the version of the tree is the number of the tag,
  takes the notes from the section of the changelog, and uploads the binary and
  its checksum. A tag that carries no release is invisible on the page of the
  project, and eleven tags from v0.2.2 to v0.10.6 had none while the last
  release was v0.9.0.
- The documentation of the size of the binary names the toolchain: the same
  tree is 8,966,304 bytes with Go 1.27 and 7,209,112 bytes with the Go 1.22
  that `go.mod` declares and that the release workflow uses.

## [v0.10.6] - 2026-11-10

### Fixed
- The job of `v0.10.5` asked for `macos-14`, and the hosted macOS runner does
  not start on this account: the job was cancelled in two seconds without a
  runner and without a step, so the workflow reported a run that never did the
  work. The driver workflow runs a real job on `ubuntu-latest` now, and it
  keeps the kext build on the macOS builder that `macxvm driver build
  --builder` names.

### Changed
- The workflow of the driver checks the syntax of every installer script, runs
  the packaging self-test, and proves that the packager refuses a staging
  directory that carries the signature of another build.

## [v0.10.5] - 2026-11-10

### Changed
- The builder job of the driver workflow ran on `macos-14` on every push
  instead of being skipped.

## [v0.10.4] - 2026-11-10

### Changed
- The README of both languages opens with what the tool is, what the host
  must have, the installation and the five steps of the first machine, and
  every step says what it does and what the user must do by hand. The credits
  that held the first line of the page and the hundred lines of the licence
  and of the args file that came before the first command moved out of the
  way, and the depth lives in the guides.
- The command reference moved out of the README into `docs/COMMANDS.md` and
  `docs/COMMANDS_AR.md`, so the entry page stays short and the reference
  stays complete.

### Fixed
- The documentation said the `cli` profile is 4 vCPU and 8192 MiB, and the
  code raised it to 6 vCPU and 12288 MiB in v0.9.0. The README, both
  architecture guides and the decision A66 name the values of the code now.
- The usage line of `macxvm optimize` did not name the `--width` and
  `--height` flags that the command accepts.

## [v0.10.3] - 2026-11-09

### Fixed
- The installer of the guest, the packager, the hardware integration script
  and the cleanup of the developer load carry the four repairs of the findings
  of the review of the cycle.
- The developer load script unloaded the kexts by bundle identifier but
  recorded the path of the kext, so the cleanup of a failed load unloaded
  nothing. It reads the identifier with `PlistBuddy` and unloads by it.

### Security
- The installer of the guest verifies the Ed25519 signature of the manifest of
  a package before it copies a kext into `/Library/Extensions`, against a
  trust root that the host writes outside the package. The previous pass had
  left the hash comparison alone, and it read the manifest of the package
  itself, so an archive that carried its own manifest passed.
- The hardware integration script creates its machine with the vfio backend
  and stops when the machine does not report it. It created a machine from a
  sealed base, and a clone has no GPU backend, so the only hardware test of
  the passthrough tested the plain path.
- The packager records the hash of the build and refuses to archive a staging
  directory that belongs to another build, so an archive never holds the
  kexts of a previous build under the signature of that build.

## [v0.10.2] - 2026-11-09

### Changed
- The CI checks the workflow files with `actionlint`, so a file that GitHub
  refuses is caught by the CI and not by the next push, and the check of the
  syntax of the shell scripts quotes the name of every file.
- The section of every release of this file holds one block per section, and
  the entries of the audit cycle live only in v0.10.1. The section of v0.10.0
  repeated twenty of them, and it stacked three `Fixed` blocks, two `Changed`
  blocks and two `Audit` blocks.

### Fixed
- The workflow of the driver called `hashFiles` at the level of the job, where
  GitHub does not allow it, so GitHub refused the whole file and every run of
  it failed in zero seconds without a single job. The sources of the kext are
  looked for in a job of their own now, which hands the answer to the builder
  through `needs`, so the macOS runner is not started while the sources are
  missing.
- Seventeen pages of the documentation named the version 0.9.0 in their badge,
  and one named 0.5.3, while the tool is at 0.10.1. Every badge carries the
  version of the release now.
- The Arabic README named a binary of 7.8 MB, and the binary is 8,966,304
  bytes, which is the 8.55 MB that the English README names.

## [v0.10.1] - 2026-11-08

### Fixed
- The name of the machine of the destination of `macxvm migrate` is validated
  like every other name of the tool, so a value that carries a shell
  metacharacter cannot run a command on the destination host.
- `macxvm migrate --live` sends the plan of the migration to the destination
  next to the checkpoint of the guest, and the destination reads the plan from
  the path of `--plan`. The path of the destination follows the environment of
  the destination, so the two hosts agree without a helper that the project
  does not ship. The destination refuses a plan that does not match its
  session.
- `macxvm gpu --unbind-vfio ADDRESS --restore-host` refuses to give the card
  back to a driver that the state of the host does not name, instead of
  binding it to the `nvidia` module whatever driver the card had. The card
  stays bound to `vfio-pci` in that case.
- The paths of the builder are quoted for its shell, in the commands that read
  the checksum and the list of the packages and in the build of the driver.
- The tool writes the address of a card into the file of its driver with an
  argument vector, and not with a shell, as the rule 5 of the contribution
  guide asks.
- `macxvm gpu --passthrough` reports the readiness of the passthrough of the
  host, and not only the one of a machine.
- A failed upgrade of the schema of a machine is reported, instead of leaving
  the old schema on the disk without a word.
- The package of the driver is signed the way the tool reads it: the signature
  covers the separator and the canonical form of the bytes of the manifest
  file. Before this change every package that the project signed was refused
  by the project itself.
- `driver/installer/package.sh` writes the archive of the package
  (`driver/dist/mxgpu-<key id>.tar.gz`), keeps a staging that holds a
  signature, and keeps the SBOM of a signed staging so that the hash of the
  manifest still matches it.
- `macxvm driver build --builder` fetches the archive of the builder and not
  its staging directory.
- The tool reads the public key of the release with the banner and the notes
  that the file carries, so `macxvm driver verify` and `macxvm driver build`
  work again.
- The package of the driver holds the three scripts that the guest runs, and
  the scripts take the directory of the staging that the caller passes. The
  manifest of the install is built by the JSON module, and the components that
  the new package does not hold are removed from the guest.
- The guest records the version of the driver that it installed, and the host
  collects that manifest after the installation, so `macxvm migrate` reads the
  version of the driver of the destination.

### Audit
- The doc comments of the five files that the GPU cycle added are removed, so
  every code file carries only the credit banner of the project and the
  directives of the tools, as the decision A50 asks.
- The dead branch of the host report of the card and the unused helper of the
  addresses are removed.
- The three helpers that only a test called are removed, and their tests moved
  to the functions that the code really calls. The parity test of the policy
  of the applications moved next to the allowlist that it checks.
- The output of the build of the driver is ignored, so a build leaves the
  working tree clean.
- The script of the hardware integration of the driver creates its machine
  from the base alone, and removes it with the flag that the command knows.
  The scripts of the test leave on a signal instead of continuing against a
  machine that the cleanup already deleted.
- The two makefiles carry the section titles of the project, like every other
  configuration file of the repository.
- The documentation names the resolution of 1440x900 that the tool uses by
  default, and the size that the binary of this cycle has.

## [v0.10.0] - 2026-11-08

### Added
- The schema of a machine grew a `gpu` section (schema 2) with the backend
  (`none`, `vfio`, `reims`), the driver, the addresses of the card, of its
  audio function and of the host card, the ROM file, the USB controller and
  its devices, the display stage, the number of heads, the HDR, the ReBAR,
  the single GPU mode and the runtime of the shared backend. A missing
  section stays `none`, so the old machines keep their behaviour.
- `macxvm create NAME --gpu-backend vfio|reims --gpu BDF [--audio BDF]
  [--host-gpu BDF] [--single-gpu] [--rom FILE] [--reims-runtime PATH]
  [--reims-resolution WxH] [--cpu MODEL]`: a machine that owns a passed
  through card writes three stage files and three private OpenCore images,
  one per stage, with its own identity.
- `macxvm start NAME --display install|daily|recovery`: the stage of the
  machine. The install and the recovery stages use `bochs-display` over VNC,
  the daily stage of a passed through card has no virtual display at all.
- `macxvm gpu --prepare-vfio`, `--prepare-single-gpu`, `--unbind-vfio` and
  `--prepare-reims`: the host side of the ownership of a card. The tool
  refuses a group that holds a device the host still needs, and it prints
  the conflicting devices.
- `macxvm gpu NAME --install-driver PACKAGE --accept-driver-changes`,
  `--remove-driver` and `--recover`: the installation of the MXGPU package
  in the guest as a transaction, with a signed backup manifest and a
  rollback that restores exactly what the transaction found.
- `macxvm driver verify PACKAGE`, `info PACKAGE [--json]` and
  `build --builder USER@HOST`: the verification of a package against the
  release key, and the remote build on a macOS builder with a check of the
  hash of the archive on both sides.
- `macxvm migrate NAME --to USER@HOST [--check|--live|--cancel]`: the
  compatibility report, the live migration and the cancel of a session, with
  the states of the plan and the rules of the rollback.
- `macxvm accel NAME [--check] [--apply] [--re] [--json]`: reads the IOKit
  personalities of the running guest, compares them with the devices of the
  machine, and reports what macOS drives natively and what it ignores. The
  reverse engineering map is the evidence, not the names of the kexts.
- `macxvm accel NAME --apply` moves the system disk to NVMe
  (`IONVMeFamily` claims every NVMe controller), and exposes `virtio-rng` and
  `virtio-balloon`, for which macOS ships `AppleVirtIOEntropy` and
  `AppleVirtIOBalloon`. The boot loader disk stays on AHCI, and `args.txt` is
  backed up before the write.
- `macxvm gpu NAME --passthrough`, `--enable-iommu` and `--bind-vfio ADDRESS`:
  the host side of a device passthrough. `--enable-iommu` adds
  `intel_iommu=on iommu=pt` to every kernel entry and asks for a reboot;
  `--bind-vfio` unloads the NVIDIA modules and binds the card to `vfio-pci`.
  The tool refuses to bind the only display device of the host.
- `macxvm doctor` reports the IOMMU state of the host and the command that
  fixes it.
- The host wide leases of the cards: a lock on every address and on every
  IOMMU group of a machine, handed to QEMU so that it lives as long as the
  machine runs. Two machines can never own the same card, and the stale
  lease of a dead process is taken over.
- `driver/`: the tree of the driver with its lock file of the third party
  components, the notes of the research, the interface of the kernel
  extension, the scripts of the installer and the matrix of the tests.
- `docs/DRIVER.md`, `docs/DRIVER_AR.md`, `docs/MIGRATION.md` and
  `docs/MIGRATION_AR.md`: the package of the driver and the migration, with
  the state of the work and the evidence that is still missing.
- `docs/ACCELERATION.md` and `docs/ACCELERATION_AR.md`: the complete map of
  the guest kexts, the native accelerators, the measured effect and the open
  acceleration targets.
- `artifacts/mxgpu/execution-ledger.json`: the state of every task of the
  plan with its dependencies, its evidence and the reason of its failure.

### Changed
- The `accel`, `optimize` and `finish` commands refuse a machine that owns
  a passed through card, and they write the stage file of the current stage
  instead of the old `args.txt`. The virtio balloon is never added to a
  machine that owns a card.
- `docs/GPU.md` and `docs/GPU_AR.md` now state that macOS claims Apple's
  paravirtual GPU at `0x106b:0xeeee` with an `IOAccelerator` and the Metal
  plugin `AppleParavirtGPUMetal`, and that the absence of a virtio GPU driver
  is proven by the missing virtio device type `0x10` in `AppleVirtIO.kext`.
- The CI checks the credit banner of the sources of the driver, the syntax of
  every tracked shell script, and the lock file of the third party components
  through `make -C driver test-host`.

### Fixed
- The addresses of the PCI devices of the host are read with their real form
  `0000:01:00.0`, so the discovery of the cards finds them again.
- `macxvm gpu NAME --bind-vfio ADDRESS` no longer fails on a host that has no
  NVIDIA module loaded. The removal of the modules of the driver of the card
  is best effort, the unbind and the bind keep failing hard, and the driver
  comes from the host, so a card of another vendor is handled too.
- The unbind step reports that the device has no driver, instead of writing
  into the empty path `/sys/bus/pci/drivers//unbind`.
- The JSON of `macxvm accel NAME --json` uses lower case keys, like every
  other JSON output of the tool.
- The validator of an args file rejects the forbidden flags with one dash and
  with two dashes, so `--display` cannot pass a check that rejects `-display`.

### Measured
- The system disk on NVMe instead of AHCI: a 512 MiB write with `fsync` went
  from 694 MiB/s to 984 MiB/s (1.42x) and a 512 MiB read from 6.6 GiB/s to
  10.1 GiB/s (1.55x). The guest reports `IONVMeFamily` loaded and
  `TRIM Support: Yes`.

### Audit
- The doc comments and the inline comments of the seven files that the
  acceleration cycle added are removed, so every code file carries only the
  credit banner of the project, as the decision A50 asks.
- The dead `KindOther` constant and the dead `&& false` of the VFIO check are
  removed.
- `resources/args-template.txt` and `scripts/screenshot.sh` carry the header
  block of the project, like every other file of the repository.
- The size gate of the CI moves from 8 MiB to 10 MiB, and the documented size
  of the binary follows it.

## [v0.9.0] - 2026-10-27

This release follows v0.8.0 and holds the full audit, cleanup and the verified
end-to-end installer run.

### Added
- `macxvm autoinstall NAME --yes [--accept-license]`: automates OpenCore,
  Recovery Terminal, exact-size disk selection and erase, license (explicit
  flag only), target disk and Install, then stops at the first Setup Assistant
  page before any user account.
- `macxvm finish NAME [--password-stdin] [--apps] [--seal]`: post-Setup key,
  sudoers, Dark, power, slim level 1, Bochs display, app preview/removal,
  verification and optional seal.
- `macxvm gpu NAME [--json]` and `macxvm optimize NAME`: host IOMMU/GPU report
  plus the real macOS display kext, and a stopped-VM switch to Bochs VGA.
- The VNC viewer opens automatically after `start --vnc`, `autoinstall` and
  `finish`. `--no-open` or `MACXVM_NO_OPEN=1` keeps it manual; a missing viewer
  only warns and prints the loopback address.

### Changed
- The default `cli` profile is now 4 vCPUs / 8192 MiB / 64 GiB. There is one
  default VM; the `xcode` profile remains an explicit option.
- New VMs use `-vga none` plus `bochs-display,vgamem=256M,xres=1920,yres=1080`,
  so macOS loads `AppleBochVGAFB` instead of “No Kext Loaded”.
- Application set defaults are now `default`; `personal` remains accepted as a
  compatibility alias. `apps-default.txt` replaces the old policy file name.

### Performance
- The CPU model now exposes `avx2`, `fma`, `bmi1`, `bmi2` and `sha-ni`. A live
  check confirms the guest CPUID lists AVX2, FMA, BMI1/2 and SHA.
- The default `cli` profile is 6 vCPU / 12 GiB / 64 GiB. A parallel workload
  dropped from 18.4 s at 4 vCPU to 6.3 s at 8 vCPU.
- The default display is 1440x900 instead of 1920x1080: idle `WindowServer` CPU
  fell from 7.5% to 2.5%. `optimize --width/--height` chooses another mode.
- `-cpu host` was tested and fails to boot on this host; it is documented as
  unsupported rather than recommended.

### Audit
- Moved the default macOS machine template, CPU models and pinned asset URLs
  from Go constants into reviewed data resources.
- `list` and `base list` now warn about an unreadable VM instead of hiding it.
- Removed unreferenced installer helpers, the level 3 shell stub, an unused
  screenshot and six unused logo files.
- `start --vnc`, `autoinstall` and `finish` open the VNC viewer automatically.
  Use `--no-open` or `MACXVM_NO_OPEN=1` to keep it manual; a missing viewer only
  warns and prints the loopback address.
- The shared `BaseSystem.img` is mounted `readonly=on` and validated; a guest
  could otherwise corrupt the verified installer for every VM.
- `autoinstall` records `manual-setup` and a visible readiness state on resume,
  not only on the first pass.
- Hardened installer disk selection against the real `diskutil` fields, Setup
  detection, resume behavior, process ownership, share locking, glob excludes
  and rsync quoting.
- A literal `NAME` argument is now rejected with a message that points at
  `macxvm list`, instead of a generic invalid-name error.

### CI
- Split the opt-in KVM test into its own `integration` workflow. Push and pull
  request runs now show one `test` job instead of a green job beside a skipped
  one, which looked like a cancelled build.

### Verified
- A temporary VM was installed from scratch with `autoinstall --yes
  --accept-license`: OpenCore, Recovery, Terminal, exact-size disk erase,
  license, target disk, Install, then a stop at the first Setup Assistant page.
  The guest was then deleted and the main VM restarted and re-verified.

### Notes
- `AppleVirtualGraphics.kext` matches only Bochs and Cirrus. There is no Metal
  or 3D acceleration, and NVIDIA RTX passthrough is unavailable on a host with
  no IOMMU groups and no macOS driver for the card.
- `autoinstall` temporarily uses `vmware-svga` because Recovery accepts reliable
  absolute pointer input with it; `finish` switches to Bochs afterwards.

## [v0.8.0] - 2026-10-27

This release is the audit of the project of October 2026 and the fixes that
came out of it. It holds the state of the tree between the tag `v0.7.0` and
the tag `v0.8.0`.

### Added
- The tests of the owned process marker stand alone from the other packages, so
  the marker of a machine is never confused with another one.
- The policy of the applications of the guest stays in sync with the code by a
  test of the resources.
- The viewer of the VNC display opens by itself after the start of a machine.

### Changed
- The check of the banner of the project quotes its expansions, so a path with
  a space does not break it.
- The template of macOS lives in the reviewed resources of the project, and
  the args file stays one executable command.
- The contributor badges and the limit of the size of the binary follow the
  state of the project.
- The default workflow of the host is printed after the installation.
- The decisions of the audit are recorded, and the template is validated.

### Removed
- The installer and the helper code that nothing referenced, the stub of the
  level 3 of the slimming, and a screenshot that nothing used.

### Fixed
- The installer selects only the whole internal disks of the guest.
- The applications of the system are never removed, whatever the state of SIP
  is, and only the process of the machine is signalled.
- A configuration that names another machine is refused, and a machine never
  falls back to the identity of another one.
- The installer waits for the Terminal to close, stops only on a real Setup
  Assistant screen, resumes without erasing the disk twice, and mounts the
  shared installer read only.
- A missing installer seed is reported instead of timing out, and the disk of
  the installer is selected with the real values of `diskutil`.
- The share of the host follows the patterns of the exclusion as globs, and
  the shares are updated under the lock of the operation.
- The compaction of the disk of a stopped machine uses a unique temporary
  file, and `down --delete` works on a machine that is already stopped.
- The options of the transport of rsync are quoted, so a path with a space
  works.
- The integration and the benchmarks run against the built binary.
- The key of the host that the TOFU trust keeps is preserved, and the menu
  bar is preferred for a target of a single word.
- A machine does not start when no viewer of the VNC display is available,
  and a failed benchmark is reported instead of a timing.
- A machine whose configuration cannot be read is warned about instead of
  being hidden.
- `NAME` is documented as a placeholder.

## [v0.7.0] - 2026-10-26

### Added
- CLI profile defaults at the time: 2 vCPUs, 4096 MiB RAM and a 64 GiB logical
  qcow2 disk. `create NAME --base BASE` clones a sealed default base without
  reinstalling; `resize` grows stopped disks and changes stopped VM resources.
- `base bootstrap` with resumable, non-secret stages, local VNC, TOFU SSH trust,
  key-only SSH and validated sudo bootstrap.
- `open`, `start --wait`, readiness states, independent per-VM NVRAM and
  per-version asset manifests with pinned boot references and SHA-256 checks.
- Selective `apps` removal with the default allowlist, dry-run, confirmation,
  `--keep`, SIP/symlink/bundle protection and recoverable-space manifests.
- `scripts/integration.sh` for explicitly opted-in KVM guest testing and a
  benchmark that reports `start_to_ssh_seconds` and cleans up on failure.

### Changed
- `image prepare` uses the same resource defaults as `create`; disks are built
  in staging, converted once to qcow2 and checked before atomic publication.
- `--replace` replaces stopped VMs; `--force` only overrides experimental
  resource limits. Base/overlay deletion and resize protection is enforced.
- SSH uses a per-VM `known_hosts` with a stable VM identity alias and strict
  verification after local TOFU; bootstrap never stores passwords.
- Level 3 is now the selective application engine, not a bulk deletion script.
  Restore covers services and update policy only, never removed applications.

### Fixed
- Interrupted downloads and failed conversions no longer publish final assets.
- Process ownership is checked before stop/kill and after operation locks.
- Missing pid files no longer hide a running VM, and readiness is not inferred
  from a QMP socket alone.

## [v0.6.0] - 2026-10-24

### Added
- `scripts/screenshot.sh NAME [OUT.png]`: takes the screen of a running guest
  over the QMP socket of MacXVM, for fresh screenshots at every stage
- `macxvm start --install` prints the steps of the installation after the
  start, with the erase of the disk as APFS first, because the installer and
  the Startup Disk panel show no target disk before that

### Changed
- the console design follows the reference CLIs: no frames, dim uppercase
  section headers, aligned tables with a header row, one-line banner and
  status symbols in their own colours; the help groups the commands under
  headers and the `list` output is a real table
- every long operation (`slim`, `tools`, `xcode`, `build`, `share`) holds one
  SSH connection for its whole run, so the many remote steps of an operation
  ride one handshake instead of paying one per command
- the history carries one commit style: every subject reads
  `macxvm | v<version> | <type>: <summary>`; the forty-nine older subjects
  that wrote `0.2.2` without the `v`, or no version at all, were rewritten to
  the same style and the tags follow them

### Fixed
- the partition of the prepared disk starts and ends on the 1 MiB boundary,
  the layout the partitioning tools of the big systems write, and `sgdisk`
  reports no problem on it

## [v0.5.3] - 2026-10-23

### Changed
- the mark of the help is smaller, seven lines, with the version, the tagline
  and the usage beside it, and the cards are 66 columns wide
- the checks of `macxvm doctor` carry short names, so that every line of the
  report holds one check

## [v0.5.2] - 2026-10-23

### Fixed
- fix: the mark of the help is the logo of the banner: the screen with its
  bezel, the window of the guest inside it and the stand below, in the blue and
  the purple of the logo
- fix: the code carries no comment except the credit header and the directives
  of the toolchain, and the configuration files carry the credit header only
- fix: the guest of the example is dark everywhere: the login window and the
  desktop are black, and Terminal, Safari and Xcode use their dark theme. A
  LaunchAgent of the guest puts the black wallpaper back at every login,
  because macOS 14 resets a wallpaper that was set outside System Settings

## [v0.5.1] - 2026-10-23

### Fixed
- fix: the mark of the help is the logo of the project, a ring in the blue of
  macOS with a window of the guest on its lower right edge, and the colours of
  the console come from the logo, not from another project
- fix: every card of the console is 74 columns wide, with a border on both
  sides, and a line that is too long is wrapped at the column of its value
- fix: `macxvm start` on a machine that is already running says so and exits
  with 0, instead of failing
- fix: `macxvm share sync` and `share push` work on every shared folder when
  no `--id` names one, and a folder that cannot be copied does not stop the
  others

## [v0.5.0] - 2026-10-23

### Added
- feat: the help opens with the mark of the project and lists the commands in
  the groups Machines, Boot assets, The guest, Projects and This host, with a
  card frame and the colours of the terminal. The colours are turned off by
  `NO_COLOR` and by a terminal that is not a TTY
- feat: `macxvm doctor` and `macxvm list` use the same frame and the same badges

### Changed
- the tagline of the tool carries no em dash, and the sources carry none

## [v0.4.1] - 2026-10-23

### Added
- feat: a share measures the folder and the free space of the guest, and it
  refuses a copy that does not fit, because a copy that fills the disk of the
  guest leaves a machine that does not boot
- feat: `share add --exclude PATTERN` adds a pattern to leave out

### Fixed
- fix: a share leaves out the caches, the build trees, the repositories of git
  and the images of a machine, and it always leaves out the state directory of
  MacXVM, so that a copy of a home directory cannot copy the disk of the
  machine into the guest
- fix: `share sync` and `share push` start a machine that is stopped

## [v0.4.0] - 2026-10-23

### Added
- feat: `macxvm share` keeps a folder of the host in step with a folder of the
  guest, both ways, over the SSH of the machine. `share sync --watch` repeats
  the sync, `share push` and `share pull` copy one way, and `--delete` makes a
  deletion explicit

## [v0.3.1] - 2026-10-23

### Changed
- the desktop and the login window of the guest of the example are black, and
  the guest uses the dark appearance, because a guest without a GPU draws the
  video wallpaper of Sonoma as a white surface
- the screenshots of the README show the dark guest

## [v0.3.0] - 2026-10-22

### Added
- feat: the guest of the example comes with the dark appearance, and the
  background of the login window is the black colour of the system instead of
  a wallpaper
- feat: `macxvm image prepare` fetches the installer of Apple and the OpenCore
  boot loader, writes an args file for macOS and registers the machine. The
  chunk list and the signature of Apple are checked before the image is used,
  and the image is converted into a raw disk with `dmg2img`
- feat: `macxvm image link` prints the addresses of the boot assets without
  downloading anything. No Apple software is ever stored in the repository or
  in a release of the project
- feat: the slim level 3 removes the applications that a build machine does not
  need, the leftovers of the installation, the updates, the caches, the logs
  and the simulator runtimes. Safari and Xcode stay
- feat: the args file of the tool carries the flags that make the guest fast:
  the timer of the guest without the lag, the table of ACPI that macOS needs,
  the shape of the processors and the model of the processor of the host
- feat: `macxvm image prepare --cpu host` uses the processor of the host, which
  is the fastest, and `macxvm xcode install` leaves out the platform runtime
  unless it is asked for
- feat: `macxvm xcode install` runs the first launch of Xcode with `sudo`, which
  the installation of the additional components needs. Without it the install
  failed at the last step with exit code 75
- feat: `macxvm image prepare` writes a GUID partition table on the disk of the
  machine, so that the firmware and the installer of Apple see the disk. A disk
  of QEMU starts as a file of zeros and the installer does not list it

### Changed
- the binary is 7.20 MB now, because the command `image prepare` needs a client
  of HTTP and the arithmetic of big numbers. The limit of the CI moves from
  6 MB to 8 MB

### Fixed
- fix: the request to the recovery service of Apple sends the parameters
  separated by lines, which is the form the service accepts. The form of the
  query string was refused with "Request parameters malformed", so the tool
  could never fetch an installer by itself
- fix: the example of the args file attaches the network card to the network of
  QEMU with `netdev=net0`. Without it the card stays outside the network, the
  port of SSH is never forwarded, and every command that needs the guest fails
- fix: the example names the accelerator of QEMU with `-accel kvm`, so that a
  machine that asks for the host processor does not fall back to the software
  emulation of the processor

## [v0.2.2] - 2026-10-22

### Changed
- The version of the tool is 0.2.2, and the documents of the slimming and of
  the troubleshooting name it.

### Fixed
- The args file of the guest names the accelerator and attaches the network card
  of the machine, and the documents of the args file follow it.
- The fixes of the suite of the tests move into the release of 0.2.0.

## [v0.2.1] - 2026-10-22

### Changed
- the version of the tool and the badges of the documents are 0.2.1

## [v0.2.0] - 2026-10-22

### Added
- feat: `macxvm doctor` reports whether QEMU can use the KVM accelerator and
  whether it selects KVM on its own, and it names the accelerator to add when
  it does not

### Changed
- the console log of a machine is written with the mode 0600
- `macxvm down --delete` names the base of the project file in its message

### Fixed
- fix: a trailing backslash at the end of a line of the args file is dropped
  instead of becoming an argument, so that the example of the README and the
  boot script of another project work as they are
- fix: the SSH step of a stop is bounded on its own, so that a guest that does
  not answer no longer uses the whole timeout before the other steps run
- fix: the full copy of a machine is a standalone disk, so that it keeps
  working when the base image is deleted
- fix: a configuration whose name leaves the state directory is refused, so
  that a broken file cannot make a delete reach outside of it
- fix: a rejected memory size or a refused host no longer leaves a temporary
  virtual machine behind
- fix: the refusal of the host protection exits with the usage code, like
  every other wrong argument
- fix: the public key is added to the guest only once
- fix: the console log of a machine holds the messages of the last start only
- fix: the check of the KVM accelerator of `macxvm doctor` does not depend on
  the host that runs the tests. The check of the binary and the probe of the
  accelerator are replaced by the tests, so that the suite passes on a host
  without QEMU

### Security
- the name of a stored configuration is validated when it is read, so that a
  broken or hand-edited file cannot make a delete reach outside of the state
  directory

## [v0.1.0] - 2026-10-22

### Added
- feat: the first release of MacXVM, a launcher for slim macOS guests on a Linux host

MacXVM registers, starts, stops, clones and deletes macOS guests that run under
QEMU/KVM, and it manages the tools inside them. The machine definition is never
built into the tool: the user brings an args file, MacXVM substitutes a handful
of placeholders into it and starts QEMU with the result.

- `macxvm create` registers a machine, creates a sparse qcow2 disk, validates the
  args file and writes the configuration.
- `macxvm start` and `macxvm stop` manage the QEMU process, over the QMP
  socket and, when possible, over SSH.
- `macxvm clone` and `macxvm base seal` provide sealed base images with qcow2
  overlays: a fresh machine costs a few hundred kilobytes and a second.
- `macxvm run` builds a throwaway machine, runs one command in it and removes it
  again, including when the command is interrupted.
- `macxvm slim` trims the guest in two levels, with a deny list that protects
  SSH and the network, and a restore that undoes the change.
- `macxvm tools` installs the Command Line Tools and Homebrew, `macxvm xcode`
  installs Xcode inside the guest.
- `macxvm build` copies the project over SSH and runs `xcodebuild` or
  `swift build` in the guest, with the derived data kept between the builds.
- `macxvm doctor` checks the host and ends with the legal notice.
- `macxvm init`, `macxvm up` and `macxvm down` drive a project from its
  `macxvm.json` file.

### Security
- The QMP socket lives in a directory that is checked for ownership and mode,
  because the protocol itself is not authenticated.
- A machine that does not become ready is stopped again, so that a retry can
  never start a second QEMU on the same disk.
- The paths of a fetch must stay inside the project, so that a project file of
  a cloned repository cannot write anywhere else on the host.
- The arguments of the SSH commands are built as vectors, and every value that
  comes from the user is quoted for the remote shell.

### Documentation
- The documentation is bilingual: every guide exists in English and in Arabic.
- The legal notice, the host requirements and the limits of the project are
  stated in the README, in `macxvm doctor` and in `SECURITY.md`.
