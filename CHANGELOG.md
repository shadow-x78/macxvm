# Changelog

All notable changes to MacXVM are recorded here.

## [Unreleased]

### Changed

- The Fedora COPR repository `shadow-x78/macxvm` is published for Fedora 43,
  44 and 45.
- The noble source package for MacXVM is uploaded to `ppa:shadow-x78/ppa`; the
  Launchpad build succeeded and the package is awaiting publication.

## [1.2.5] - 2026-12-14

### Added

- Launcher and Settings now use the supplied design icons for navigation,
  quick actions, search, refresh and window controls, with light and dark
  variants and exact 16/20/24 px sizing.
- Motion: mode changes reveal and collapse the hero and quick actions, status
  dots pulse, scanning feedback pulses the rescan control, and hover/focus
  states transition instead of switching instantly.
- Fedora COPR and Debian/Ubuntu packaging definitions: `.packit.yaml`,
  `data/macxvm-copr.spec`, `debian/` and the version-sync scripts.
- `docs/PACKAGING.md` and its Arabic translation.

### Changed

- Documentation pages use the Orbiscreen header, badge and language layout.
- Package metadata installs the architecture, commands and packaging guides.

### Removed

- The archived Go implementation, its documentation, tag and local worktree.

## [1.2.4] - 2026-12-14

### Added

- The Settings window now follows the supplied design: full launcher chrome,
  General, Timing, Input and Storage sections, switches, fields, modifier picker,
  Change/Reveal actions, saved state and Cancel/Apply footer.

### Fixed

- The launcher and settings windows follow the GNOME color scheme at runtime;
  the CSS tokens and all three marks switch between light and dark.

## [1.2.3] - 2026-12-14

### Fixed

- The launcher follows a theme change while it is open: the CSS tokens and the
  header, machine and preview marks switch between light and dark.
- The app-library rescan calls `macxvm apps --name <vm> --refresh list`, the
  order the CLI accepts.

## [1.2.2] - 2026-12-14

### Fixed

- The empty library now uses the designed empty-state card (`No apps found`,
  `Scan library`) instead of bare text, and the app count reads `0 apps`.
- The hero metadata is rendered as the designed chips, and a running guest with
  no cached apps shows `Library is empty` with the scan hint.
- Quick actions use the design label `Two-way sync on`.

### Changed

- GitHub Actions workflows are labelled like the reference project: `CI`,
  `Release Matrix` and `Hardware acceptance`, with named jobs.

## [1.2.1] - 2026-12-14

### Fixed

- The launcher uses the supplied MacXVM marks for the header, machine card and
  desktop preview in both themes.
- The stopped and empty-library hero keeps its designed height instead of
  stretching over the empty content area.

## [1.2.0] - 2026-12-14

### Added

- The launcher design from the supplied FigCraft deliverable: themed custom
  header and sidebar, running/stopped hero with desktop preview, app library
  with search, filters, rescan and the full app grid, quick actions, daemon card
  and status bar, in light and dark.
- Guest app versions (`kMDItemVersion`) are cached and shown on the app tiles.

### Changed

- `zbus` 6.6 replaces the 5.x D-Bus stack; the deprecated
  `zbus_names`/`zvariant`/`zvariant_derive` crates are gone.
- GTK default icon names are set after GTK starts, not before.

### Fixed

- The shared-folder quick action opens `xdg-open` directly instead of passing it
  through the MacXVM CLI.

### Security

- OSV MCP, `cargo audit` and `cargo deny check` cover the 155 locked crates:
  no known vulnerabilities and no unmaintained-crate advisories.

## [1.1.1] - 2026-12-13

### Changed

- Maintenance release: the repository layout, Arabic documentation and release
  assets stay on the 1.1 line; the workspace and packages are 1.1.1.
- Local maintenance: obsolete worktrees and the two stale local branches were
  removed, and the audit working files moved out of the repository tree.

### Fixed

- The backend environment test uses `/bin/sh` instead of `/usr/bin/env`, so the
  CI environment probe is portable and does not depend on argv[0].

### Security

- `cargo audit`, `cargo deny check` and the OSV MCP scan cover 168 locked
  crates: no known vulnerabilities. The three unmaintained `zbus` 5 advisories
  are tracked in `deny.toml` and documented in `SECURITY.md`.
- Release artifacts are published with per-file SHA-256 checksums and verified
  after upload.

## [1.1.0] - 2026-12-13

### Added

- Arabic documentation set: `README_AR.md`, `docs/README_AR.md` and Arabic
  counterparts for architecture, commands, migration, native runtime, release
  and troubleshooting.
- Release presentation assets: English and Arabic banners, social preview,
  mark and app icon under `assets/logo/`.
- `deny.toml` with license, advisory and duplicate-version policy, and
  `rustfmt.toml`.
- A pinned `cargo audit` CI job.

### Changed

- Repository layout aligned with the project convention: `data/` holds the
  desktop entries, icons and RPM spec, `debian/` holds the DEB control and
  maintainer scripts, and `packaging/` is gone.
- The workspace version is 1.1.0 across the manifests, badges, docs and
  packages.
- The backend build identity is a digest of every pinned build component, so a
  QEMU or metal2vulkan bump never reuses an older tree.
- Patch ownership now follows the pin lists; `assert_pinned` compares the patch
  list, and the patch lock must cover every embedded patch.
- One `VmFlags` builder owns the reims-ctl flag vocabulary; protocol command
  and argument names are constants shared by the client, broker and D-Bus.
- Settings load with per-field defaults; the settings window mutates the loaded
  values instead of rebuilding the struct.
- The idle supervisor, benchmark, doctor and acceptance checks share one error
  path instead of swallowing failures.

### Fixed

- Pointer motion is sent as the absolute QMP axis events the pinned QEMU
  accepts, scaled from the last framebuffer size.
- Daemon control and frame sockets are created `0600`; other local users can no
  longer drive the VM.
- Autostart refuses unsafe VM names, resolves the absolute binary path and
  quotes it.
- Update artifacts must use `https`, `file` or a local path; plaintext URLs are
  refused.
- Share mounts work (`MOUNTED` marker), `next_port` reuses freed ports, and
  writes through symlinked directories or dangling symlinks are refused;
  request headers are read with a hard cap.
- Header reads, clipboard and installer replies, and broker arguments are
  validated instead of defaulting silently.
- The app library deduplicates by bundle ID, F11/F12 map to their evdev codes,
  manager buttons carry real labels, and the DMG installer uses portable BSD
  `find`.
- `ed25519-dalek` 3 and `curve25519-dalek` 5.1.0 remove `RUSTSEC-2026-0620`.

### Removed

- Dead daemon registry scaffolding, unused UI state types, the window-host
  abstraction, VNC damage tracking, unused input builders and wire methods.
- Stored settings that were never applied (`reduce_motion`, `logs`,
  `audio_enabled`, `audio_backend`); live `settings set` flags remain.

## [1.0.0] - 2026-12-12

### Added

- Rust workspace: CLI, daemon, backend, QMP, VNC, window, input, guest, share,
  UI and xtask.
- Pinned reims-vgpu, QEMU and metal2vulkan revisions with seven embedded,
  hash-locked patches; a backend build plan, manifest and `backend verify`.
- Host doctor, host prerequisites and backend dependency checks.
- Per-VM daemon that owns QMP/VNC/SSH, with a JSON control socket, binary RGBA
  frame socket, input dispatch, frame broadcast and host-sleep reconnect.
- VM lifecycle through reims-ctl: create/start/stop/status/logs, headless VNC,
  pause/resume and crash recovery for stale sockets.
- GTK4 full-desktop window and rootless per-app windows with cropped frames,
  origin-mapped pointer input, keyval/evdev/QKeyCode translation and a
  Super/Ctrl-to-Command policy.
- App library cache, built-in/user classification, launch diagnostics, icons,
  `.desktop` shortcuts and `.dmg`/`.pkg` install by copy.
- Clipboard get/set/watch/sync with loop suppression, opt-in loopback WebDAV
  shares with stable ports, guest mount and login agent, USB-backed V4L2 camera
  passthrough, and host audio device selection.
- Settings persistence, XDG autostart, idle supervisor, GTK settings and
  manager windows.
- Bench/soak measurement, acceptance harness, redacted diagnostics, RPM/DEB
  packaging, Ed25519-signed self-update and stale-state recovery.
- WSM attribution, NOTICE and third-party notices.

- Source archive task and release workflow: `xtask source` uses `git archive`
  from the release commit; the release job publishes RPM/DEB, source and
  checksums after the hardware gate.
- Acceptance now compiles and runs an offscreen Metal triangle, checks Xcode
  plus an available simulator, and automates a read-write WebDAV guest/host
  roundtrip.
- `org.macxvm.Daemon` session-bus control surface (status, pause, resume,
  powerdown, input, windows, apps, clipboard, audio, installer and latency)
  proxying to the broker; frames remain on the binary socket.
- MacXVM branding in the reims-vgpu window and process name: the supplied
  logo SVG/PNG, `REIMS_VGPU_WINDOW_ICON`, the `MacXVM` executable name, and the
  `[Ctrl+Alt+Super to release]` title hint.
- `macxvm auto`: waits for SSH, then provisions, starts the daemon and opens
  the app-window host.
### Changed

- Documentation is rewritten for the native runtime.
- CI now runs Rust formatting, clippy, tests, package builds, patch verification
  and document presence checks.

### Known

- Hardware acceptance on the reference NVIDIA host is pending: macOS install,
  Metal, Safari, Xcode, iOS Simulator, 55 fps/50 ms streaming, 4-hour soak,
  Wayland GNOME/KDE and X11.
- The optional StatusNotifierItem tray and the broker's D-Bus transport swap are
  future work.
