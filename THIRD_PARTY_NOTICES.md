# Third-party notices

MacXVM's host application is Apache-2.0. The virtual GPU, QEMU, and the
Metal-to-Vulkan runtime are separate GPL/LGPL programs built from pinned
source by `macxvm backend build`; they are not linked into, or shipped with,
the Apache-2.0 host binary.

| Component | Pinned revision | License | How it is used |
|---|---|---|---|
| WSM | reference `main`, patches pinned by hash | Apache-2.0 | Product reference; JXA/guest scripts and the Linux QEMU patches are adapted with attribution. |
| reims-vgpu | `3731afd9b13416a24f74ec27a90b3913aef2dcc0` | GPL-2.0-or-later OR LGPL-3.0-or-later | Built from source; provides `reims-ctl` and the virtual GPU library/QEMU device. |
| QEMU | `4571bc5fecb039e8cfd6837e077810fbe074e11b` | GPL-2.0 | Built from source with three Linux latency patches. |
| metal2vulkan | `0b0ac58eb0f69ed3b37007fbdf3b135a46f90699` | GPL-2.0-or-later OR LGPL-3.0-or-later | Built from source with the VK_INCOMPLETE and buffer-offset-carry fixes. |

## Obligations

- Every backend build writes `manifest.json` with the exact revisions, patch
  hashes, build commands, and license obligations.
- A release that distributes a backend binary must also distribute the
  corresponding source (the pinned trees plus the patches) and the GPL/LGPL
  texts. The first release does not ship the backend; setup builds it.
- The patches under `patches/` retain their upstream attribution and license
  notices.
- `macxvm backend notices` prints the obligations for the current pins.

The full texts are in the upstream repositories:

- Apache-2.0: <https://www.apache.org/licenses/LICENSE-2.0>
- GPL-2.0: <https://www.gnu.org/licenses/old-licenses/gpl-2.0.html>
- LGPL-3.0: <https://www.gnu.org/licenses/lgpl-3.0.html>
