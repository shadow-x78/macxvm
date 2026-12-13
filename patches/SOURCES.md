# Patch sources and order

All patches are copied from WSM (`https://github.com/mxhm11cr/WSM`,
`packaging/patches/`, Apache-2.0) and keep their attribution comments. They
are applied only after `git apply --check` succeeds; the build records the
SHA-256 of every patch in the backend manifest.

## reims-vgpu (`3731afd9...`)

1. `reims-vgpu/reims-vgpu-headless-mode.patch` — adds
   `REIMS_VGPU_HEADLESS_MODE=<w>x<h>` for a display with no window.
2. `reims-vgpu/reims-vgpu-window-title.patch` — names the window MacXVM,
   removes the click-to-capture hint and shows the release chord while captured.
3. `reims-vgpu/reims-vgpu-window-icon.patch` — loads the MacXVM PNG icon from
   `REIMS_VGPU_WINDOW_ICON` and sets it on the SDL window.

## QEMU (`4571bc5f...`), in order

1. `qemu/qemu-vnc-60hz-refresh.patch`
2. `qemu/qemu-display-latency.patch`
3. `qemu/qemu-usb-kbd-1ms.patch`

The WHPX/Windows patches in WSM are intentionally not carried.

## metal2vulkan (`0b0ac58e...`)

1. `metal2vulkan/metal2vulkan-vk-incomplete.patch` — accepts `VK_INCOMPLETE`
   from the physical-device count query.
2. `metal2vulkan/metal2vulkan-buffer-offset-carry.patch` — carries the biased
   buffer offset into the address high word (upstream `0c6981dd`).
3. `metal2vulkan/reims-vgpu-use-patched-metal2vulkan.patch` — `[patch]`
   entries in the reims-vgpu workspace pointing at the local patched checkout
   at `../metal2vulkan-wsm`.

Verified with `git apply --check` against the pinned trees during
`macxvm backend build`. A patch that no longer applies stops the build; the
previous backend remains intact.
