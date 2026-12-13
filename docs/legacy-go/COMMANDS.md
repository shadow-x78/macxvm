# Command Reference

Every command of `macxvm`, with the flags it accepts. The [README](../README.md)
shows the short list of the commands you will actually use; this page is the
reference.

Run `macxvm <command> --help` for the same information from the tool itself,
and `macxvm` alone for the grouped list.

---

## Contents

- [Machines](#machines)
- [Boot assets](#assets)
- [The guest](#guest)
- [Projects](#projects)
- [The host](#host)
- [Exit codes](#exit-codes)

---

<a id="machines"></a>
## Machines

| Command | What it does |
|---------|--------------|
| `macxvm create NAME (--base BASE \| --assets DIR --gpu BDF --host-gpu BDF)` | register a native virtual machine |
| `macxvm list [--json]` | list the registered machines |
| `macxvm status NAME [--json]` | show the state of a machine |
| `macxvm start NAME [--display install\|daily\|recovery] [--vnc] [--wait] [--force]` | start the machine |
| `macxvm stop NAME [--force] [--timeout SECONDS]` | stop the machine |
| `macxvm open NAME [--restart]` | open the loopback VNC display without waiting for SSH |
| `macxvm resize NAME [--cpus N] [--ram SIZE] [--disk GiB] [--force]` | resize a stopped machine; the disk only grows |
| `macxvm autoinstall NAME --yes [--accept-license] [--timeout MINUTES]` | install macOS through Recovery and stop at the first Setup Assistant page |
| `macxvm finish NAME [--password-stdin] [--apps] [--keep APP ...] [--seal]` | after Setup Assistant: SSH key, sudo, Dark mode, slim, optional seal |
| `macxvm accel NAME [--check] [--apply] [--re] [--json]` | compare the machine with the devices macOS drives natively |
| `macxvm gpu [NAME] [--status] [--json]` | report the GPU state of the host or of a machine |
| `macxvm host check\|status [--json]` | check KVM, IOMMU, vfio, the cards, hugepages and QEMU |
| `macxvm host prepare --vfio BDF[,BDF] [--hugepages N] --accept-host-changes` | persist the vfio binding and the hugepage reservation |
| `macxvm host rollback` | remove the files written by `host prepare` |
| `macxvm verify [NAME] [--host] [--gate ID] [--confirm ID] [--json]` | run the host and guest acceptance gates |
| `macxvm identity NAME [--rotate] [--json]` | show or rotate the MacPro identity of a machine |
| `macxvm migrate NAME --to USER@HOST [--check\|--live] [--dest NAME]` | check or run the migration of a machine |
| `macxvm migrate NAME --cancel` | cancel a running migration |
| `macxvm backup NAME --to DIR [--force]` | write a stopped native machine and its disk to a backup |
| `macxvm restore NAME --from DIR [--force]` | restore a backed-up machine under the same name |
| `macxvm delete NAME [--yes]` | delete a machine |
| `macxvm clone SRC DST [--full]` | clone a machine; by default as an overlay of a sealed base |
| `macxvm compact NAME` | shrink the disk of a stopped machine |
| `macxvm prune [--all]` | delete the leftovers of temporary machines |

### Creating a machine

```bash
macxvm create NAME --base BASE
macxvm create NAME --assets DIR --nvram-template FILE --gpu BDF --host-gpu BDF [--audio BDF]
```

`--base` and the hardware flags cannot be combined: a clone inherits the
verified hardware of the base. A fresh machine needs two display devices, the
AMD card for macOS and a separate card for the Linux desktop.

| Flag | Meaning |
|------|---------|
| `--profile workstation\|xcode` | the resource profile: `workstation` is 8 vCPU, 16 GiB and 128 GiB; `xcode` is 12 vCPU, 24 GiB and 256 GiB |
| `--cpus N` | the number of virtual CPUs |
| `--ram SIZE` | the memory, with a suffix: `8G`, `12GiB`, `16384M` |
| `--disk GiB` | the size of the logical disk |
| `--user NAME` | the local administrator of the guest, `admin` by default |
| `--cpu MODEL` | the processor model of the guest, `skylake` by default |
| `--nvram-template FILE` | the Vars.fd written by `image prepare` |
| `--gpu BDF` | the AMD card passed to macOS |
| `--audio BDF` | the audio function of the AMD card |
| `--host-gpu BDF` | the card that drives the Linux desktop |
| `--usb-controller BDF` | a dedicated USB controller passed to macOS |
| `--usb VID:PID[,VID:PID]` | USB devices passed to macOS |
| `--network slirp\|bridge` | the guest network; `slirp` is the SSH-safe default |
| `--bridge NAME` | the host bridge for `--network bridge` |
| `--rom FILE` | an optional vBIOS for the AMD card |
| `--macos-version V` | the macOS version, taken from the assets when it is not given |
| `--replace` | replace a stopped machine of the same name |
| `--force` | override the host limits; never replaces an existing machine |

### The GPU and the display

The supported accelerated path passes a real AMD card to the guest. macOS
ships the driver for Navi 21/23 (RX 6000) and Navi 10/14, so Metal and
VideoToolbox work without a driver of this project.

```bash
macxvm gpu                                      # the host: IOMMU, the cards, the display
macxvm gpu NAME                                 # a machine: the driver, the kext, the readiness
macxvm gpu NAME --status                        # the same, as a short report
macxvm gpu NAME --passthrough                   # what the host still needs for a passthrough
macxvm gpu --enable-iommu                       # turn VT-d on in the kernel command line
macxvm gpu --prepare-vfio --gpu BDF --audio BDF --host-gpu BDF --accept-host-changes
macxvm gpu --bind-vfio BDF                      # hand one card to vfio-pci
macxvm gpu --unbind --gpu BDF --restore-host    # give it back
macxvm create NAME --assets DIR --gpu BDF --audio BDF --host-gpu BDF
macxvm verify NAME                              # the acceptance gates of the machine
```

There is one supported GPU environment: `vfio` with the `amd-native` driver.
`mxgpu`, `reims` and the Bochs daily path were removed in 1.0. The details,
the measured numbers and the limits are in [GPU.md](GPU.md).

### Verification and identity

```bash
macxvm verify --host                       # KVM, IOMMU, vfio, the two cards, the AMD table
macxvm verify NAME                         # the host gates and the guest gates
macxvm verify NAME --gate V-METAL --json   # one gate, as JSON
macxvm verify NAME --services                 # the services parity gates
macxvm verify NAME --confirm V-ICLOUD,V-IMSG

macxvm identity NAME                       # the serial, MLB, UUID and ROM of the guest
macxvm identity NAME --rotate              # a new serial, MLB and UUID; the MAC stays
```

The report is written to `$MACXVM_HOME/vms/<name>/verify/<utc>.json` and is the
only source of acceptance. A manual gate passes only with `--confirm`; a
hand-copied duplicate identity is refused at start, and `--rotate` fixes it.

### Host preparation

```bash
macxvm host check                         # read-only readiness report
macxvm host prepare --vfio BDF[,BDF] --hugepages 16 --accept-host-changes
macxvm host rollback                      # remove the written configuration
```

`host prepare` writes `99-macxvm-vfio.conf`, a bootloader argument
`vfio-pci.ids=...`, and a tmpfiles rule for 1 GiB hugepages. Run
`dracut -f` or `update-initramfs -u` if your distro needs the vfio modules in
the initramfs, reboot the host, and run `macxvm host check` again.

### Backup and restore

```bash
macxvm stop macos
macxvm backup macos --to /backup/macos-2026-12-11
macxvm restore macos --from /backup/macos-2026-12-11 --force
```

The backup contains the configuration, the three stage files, the OpenCore
stages, the NVRAM, the identity and a flattened copy of the disk, with a
SHA-256 for every file. Restore checks every hash before it publishes the
machine. Restore uses the same machine name so the identity is never duplicated.

<a id="assets"></a>
## Boot assets

| Command | What it does |
|---------|--------------|
| `macxvm image link` | print where the boot assets come from, without downloading anything |
| `macxvm image prepare NAME [--macos VERSION] [--profile workstation\|xcode] [--gpu BDF --host-gpu BDF]` | fetch the boot assets and optionally create the machine |

```bash
export MACXVM_OSK="$(cat "$HOME/.local/share/macxvm/osk.txt")"
macxvm image prepare macos --profile workstation --gpu BDF --host-gpu BDF
```

The tool downloads about 1 GB into the state directory: the macOS installer
from the recovery service of Apple, the OpenCore boot loader and the firmware
of QEMU. Every file is checked against the hash of its manifest before it is
used, and nothing of Apple is stored in this repository.

The supported macOS names are `high-sierra`, `mojave`, `catalina`, `big-sur`,
`monterey`, `ventura`, `sonoma`, `sequoia` and `tahoe`.

<a id="guest"></a>
## The guest

| Command | What it does |
|---------|--------------|
| `macxvm ssh NAME` | an interactive SSH session |
| `macxvm ssh-key [--install NAME]` | show the SSH key, or install it in a guest |
| `macxvm exec NAME -- CMD ...` | run a command; the exit code is passed through |
| `macxvm cp SRC DST` | copy files; a guest path is `NAME:/path` |
| `macxvm share add NAME --host DIR [--guest DIR]` | share a folder between the host and the guest |
| `macxvm share list NAME` | show the shared folders |
| `macxvm share sync NAME [--id ID] [--watch]` | copy both ways and keep the newer file |
| `macxvm share push NAME [--id ID] [--delete]` | copy the host folder into the guest |
| `macxvm share pull NAME [--id ID] [--delete]` | copy the guest folder onto the host |
| `macxvm share remove NAME --id ID` | stop sharing a folder and keep the files |
| `macxvm slim NAME [--level 1\|2\|3] [--keep APP ...] [--dry-run] [--yes] [--measure] [--restore]` | trim the machine |
| `macxvm apps list NAME` | show the applications of the guest |
| `macxvm apps remove NAME --set default [--dry-run] [--yes]` | remove the allowlisted applications |
| `macxvm tools install NAME clt\|brew` | install the Command Line Tools or Homebrew |
| `macxvm tools brew NAME PKG ...` | install Homebrew packages |
| `macxvm tools list NAME` | show the installed tools |
| `macxvm xcode install NAME --xip PATH [--platform iOS]` | install Xcode |
| `macxvm xcode clean NAME` | remove the caches of Xcode |

```bash
macxvm exec macos -- swift --version
macxvm exec macos -- sh -c 'cd /tmp && ls'
macxvm cp ./local.txt macos:/Users/admin/remote.txt
macxvm cp macos:/Users/admin/remote.txt ./local.txt
```

The two-way sync of `share` keeps the newer file of the two and never deletes a
file, because a file that one side does not have may be a new file of the
other side. A deletion is copied only when `push` or `pull` runs with
`--delete`.

<a id="projects"></a>
## Projects

| Command | What it does |
|---------|--------------|
| `macxvm init [--profile P] [--force]` | write a `macxvm.json` in the project directory |
| `macxvm up` | create and start the machine of the project |
| `macxvm down [--delete] [--yes]` | stop the machine of the project |
| `macxvm build [--vm NAME] [--project DIR] [--scheme S] [--configuration Debug\|Release] [--destination D] [--ephemeral --from BASE] [--keep] [--fetch REMOTE=LOCAL] [--jobs N] [-- ARGS]` | build a project in a guest |
| `macxvm run --from BASE [--cpus N] [--ram SIZE] [--project DIR] [--fetch REMOTE=LOCAL] [--keep] -- CMD ...` | run a command in a temporary machine |

```bash
macxvm init --profile workstation
macxvm up
macxvm build --scheme MyApp
macxvm down --delete --yes
```

The project file and the build flow are in [BUILDING.md](BUILDING.md).

<a id="host"></a>
## The host

| Command | What it does |
|---------|--------------|
| `macxvm doctor` | check whether this host can run macOS guests |
| `macxvm version` | print the version |
| `macxvm completion bash\|zsh` | print the shell completion script |

```bash
macxvm doctor
macxvm completion zsh > ~/.zsh/completions/_macxvm
```

<a id="exit-codes"></a>
## Exit codes

| Code | Meaning |
|------|---------|
| 0 | success |
| 1 | error |
| 2 | wrong usage |
| 3 | not found |
| 4 | already running |
| 5 | not running |
| 6 | unsupported host |
| 7 | timeout |
| 8 | invalid stage file |
| 9 | profile or tooling mismatch |

Every error message on stderr names the command that fixes it.

---

The documentation of this project is in English.
