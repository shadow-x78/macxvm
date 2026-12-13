// MacXVM - embedded backend patches (Apache-2.0)
// https://github.com/shadow-x78/macxvm

pub struct EmbeddedPatch {
    pub path: &'static str,
    pub content: &'static str,
}

pub const PATCHES: &[EmbeddedPatch] = &[
    EmbeddedPatch {
        path: "patches/reims-vgpu/reims-vgpu-headless-mode.patch",
        content: include_str!("../../../patches/reims-vgpu/reims-vgpu-headless-mode.patch"),
    },
    EmbeddedPatch {
        path: "patches/reims-vgpu/reims-vgpu-window-title.patch",
        content: include_str!("../../../patches/reims-vgpu/reims-vgpu-window-title.patch"),
    },
    EmbeddedPatch {
        path: "patches/reims-vgpu/reims-vgpu-window-icon.patch",
        content: include_str!("../../../patches/reims-vgpu/reims-vgpu-window-icon.patch"),
    },
    EmbeddedPatch {
        path: "patches/qemu/qemu-vnc-60hz-refresh.patch",
        content: include_str!("../../../patches/qemu/qemu-vnc-60hz-refresh.patch"),
    },
    EmbeddedPatch {
        path: "patches/qemu/qemu-display-latency.patch",
        content: include_str!("../../../patches/qemu/qemu-display-latency.patch"),
    },
    EmbeddedPatch {
        path: "patches/qemu/qemu-usb-kbd-1ms.patch",
        content: include_str!("../../../patches/qemu/qemu-usb-kbd-1ms.patch"),
    },
    EmbeddedPatch {
        path: "patches/metal2vulkan/metal2vulkan-vk-incomplete.patch",
        content: include_str!("../../../patches/metal2vulkan/metal2vulkan-vk-incomplete.patch"),
    },
    EmbeddedPatch {
        path: "patches/metal2vulkan/metal2vulkan-buffer-offset-carry.patch",
        content: include_str!(
            "../../../patches/metal2vulkan/metal2vulkan-buffer-offset-carry.patch"
        ),
    },
    EmbeddedPatch {
        path: "patches/metal2vulkan/reims-vgpu-use-patched-metal2vulkan.patch",
        content: include_str!(
            "../../../patches/metal2vulkan/reims-vgpu-use-patched-metal2vulkan.patch"
        ),
    },
];

pub const SHA256SUMS: &str = include_str!("../../../patches/SHA256SUMS");

pub fn get(path: &str) -> Option<&'static EmbeddedPatch> {
    PATCHES.iter().find(|p| p.path == path)
}

pub fn verify_lock() -> Result<(), String> {
    let mut locked = std::collections::HashSet::new();
    for line in SHA256SUMS.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let expected = parts.next().ok_or("missing hash")?;
        let path = parts.next().ok_or("missing path")?;
        locked.insert(path);
        let patch = get(path).ok_or_else(|| format!("no embedded patch for {path}"))?;
        let actual = crate::manifest::sha256_hex(patch.content.as_bytes());
        if actual != expected {
            return Err(format!("{path}: embedded {actual}, locked {expected}"));
        }
    }
    for patch in PATCHES {
        if !locked.contains(patch.path) {
            return Err(format!("{} has no line in SHA256SUMS", patch.path));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pinned_patch_is_embedded() {
        let pins = crate::pins::Pins::embedded().unwrap();
        for (_, pin) in pins.build_components() {
            for path in &pin.patches {
                assert!(get(path).is_some(), "missing embedded patch {path}");
            }
        }
    }

    #[test]
    fn the_repository_lock_matches_the_embedded_bytes() {
        verify_lock().expect("patches/SHA256SUMS matches the embedded patches");
    }
}
