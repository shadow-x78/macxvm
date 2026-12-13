# Migration from the Go/AMD-VFIO product

The Go implementation is archived at tag `legacy-go-final`. It is not extended
and its VMs are not convertible to the native reims-vgpu runtime.

## What changed

| Old | Native |
|---|---|
| Go binary, AMD GPU via VFIO | Rust binaries, NVIDIA via reims-vgpu + Vulkan |
| `macxvm` managed QEMU directly | `reims-ctl` owns the VM; the daemon owns QMP/VNC/SSH |
| One full desktop | Rootless app windows + full-desktop fallback |
| OpenCore images from the Go tree | reims-ctl/reims-util OpenCore image |
| AMD/VFIO VM disks | Not convertible; create a new VM |

## Recovering the old product

```sh
git switch --detach legacy-go-final
# or: git worktree add /tmp/macxvm-legacy legacy-go-final
```

The tag contains the sources, Go docs, changelog, MIT license, security policy
and contributing guide. Documentation copies are in `docs/legacy-go/`.

## Moving to the native runtime

1. Run `macxvm doctor`; fix kernel, KVM, udmabuf, Vulkan/NVIDIA and map-count
   failures.
2. `macxvm backend build --yes`, then `macxvm backend verify`.
3. `macxvm create mac --macos tahoe --start`.
4. Complete the macOS installer in `macxvm desktop mac`.
5. `macxvm provision mac` and `macxvm apps list --refresh`.
6. `macxvm apps open mac` for rootless windows.
7. Run `macxvm accept mac --perf-seconds 10` before relying on it.

Do not copy an old AMD/VFIO OpenCore image, identity or NVRAM into a reims-ctl
VM. Personal files can be moved through the guest's own file sharing or a fresh
share after the new VM is provisioned.

## Licensing

The old Go product was MIT. The native host code is Apache-2.0. reims-vgpu,
QEMU and metal2vulkan remain separate GPL/LGPL builds from pinned source.
