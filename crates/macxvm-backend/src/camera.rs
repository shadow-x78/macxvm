// MacXVM - V4L2 camera discovery (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Camera {
    pub device: String,
    pub name: String,
    pub usb_id: Option<String>,
}

pub fn list() -> Vec<Camera> {
    list_from(Path::new("/sys/class/video4linux"))
}

fn list_from(root: &Path) -> Vec<Camera> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut cameras = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("video") {
            continue;
        }
        let dir = entry.path();
        let label = std::fs::read_to_string(dir.join("name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| name.clone());
        cameras.push(Camera {
            device: name,
            name: label,
            usb_id: usb_id(&dir.join("device")),
        });
    }
    cameras.sort_by(|a, b| a.device.cmp(&b.device));
    cameras
}

fn usb_id(device: &Path) -> Option<String> {
    let mut path = std::fs::canonicalize(device).ok()?;
    loop {
        let vendor = std::fs::read_to_string(path.join("idVendor")).ok();
        let product = std::fs::read_to_string(path.join("idProduct")).ok();
        if let (Some(vendor), Some(product)) = (vendor, product) {
            return Some(format!(
                "{}:{}",
                vendor.trim().to_ascii_lowercase(),
                product.trim().to_ascii_lowercase()
            ));
        }
        if !path.pop() {
            return None;
        }
    }
}

pub fn find<'a>(cameras: &'a [Camera], device: &str) -> Option<&'a Camera> {
    let wanted = device.trim_end_matches('/');
    cameras
        .iter()
        .find(|camera| camera.device == wanted || format!("/dev/{}", camera.device) == wanted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn camera_tree() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let usb = dir.path().join("devices/usb1/1-1/1-1:1.0");
        std::fs::create_dir_all(&usb).unwrap();
        std::fs::write(dir.path().join("devices/usb1/1-1/idVendor"), "046D\n").unwrap();
        std::fs::write(dir.path().join("devices/usb1/1-1/idProduct"), "C52B\n").unwrap();
        let video = dir.path().join("video4linux/video0");
        std::fs::create_dir_all(&video).unwrap();
        std::fs::write(video.join("name"), "HD Webcam\n").unwrap();
        symlink(&usb, video.join("device")).unwrap();
        let other = dir.path().join("video4linux/video1");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("name"), "Virtual Camera\n").unwrap();
        dir
    }

    #[test]
    fn usb_backed_cameras_carry_their_ids() {
        let dir = camera_tree();
        let cameras = list_from(&dir.path().join("video4linux"));
        assert_eq!(cameras.len(), 2);
        assert_eq!(cameras[0].device, "video0");
        assert_eq!(cameras[0].usb_id.as_deref(), Some("046d:c52b"));
        assert_eq!(cameras[1].usb_id, None);
    }

    #[test]
    fn find_accepts_the_node_or_dev_path() {
        let dir = camera_tree();
        let cameras = list_from(&dir.path().join("video4linux"));
        assert!(find(&cameras, "video0").is_some());
        assert!(find(&cameras, "/dev/video0").is_some());
        assert!(find(&cameras, "video9").is_none());
    }
}
