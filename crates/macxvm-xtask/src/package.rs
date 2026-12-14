// MacXVM - package builders (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const BINARIES: &[(&str, &str)] = &[
    ("macxvm-cli", "macxvm"),
    ("macxvm-daemon", "macxvm-daemon"),
    ("macxvm-ui", "macxvm-ui"),
    ("macxvm-xtask", "macxvm-xtask"),
];

pub fn run(format: &str, out: Option<PathBuf>) -> Result<()> {
    let root = crate::repo_root()?;
    ensure_binaries(&root)?;
    let out = out.unwrap_or_else(|| root.join("target/package"));
    fs::create_dir_all(&out)?;
    match format {
        "rpm" => build_rpm(&root, &out),
        "deb" => build_deb(&root, &out),
        "all" => {
            build_rpm(&root, &out)?;
            build_deb(&root, &out)
        }
        other => bail!("format must be rpm, deb, or all (not {other})"),
    }
}

fn ensure_binaries(root: &Path) -> Result<()> {
    let mut command = Command::new("cargo");
    command.args(["build", "--release"]);
    for (package, _) in BINARIES {
        command.args(["-p", package]);
    }
    let status = command
        .current_dir(root)
        .status()
        .context("run cargo build")?;
    if !status.success() {
        bail!("cargo build --release failed");
    }
    for (_, binary) in BINARIES {
        let path = root.join("target/release").join(binary);
        if !path.is_file() {
            bail!("missing release binary {}", path.display());
        }
    }
    Ok(())
}

fn copy(source: &Path, target: &Path) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, target)
        .with_context(|| format!("copy {} to {}", source.display(), target.display()))?;
    Ok(())
}

fn common_files(root: &Path, bin: &Path, docs: &Path) -> Result<()> {
    for (_, name) in BINARIES {
        copy(&root.join("target/release").join(name), &bin.join(name))?;
    }
    copy(
        &root.join("data/macxvm.desktop"),
        &docs.join("macxvm.desktop"),
    )?;
    copy(&root.join("data/macxvm.svg"), &docs.join("macxvm.svg"))?;
    copy(&root.join("data/macxvm.png"), &docs.join("macxvm.png"))?;
    for size in [16, 24, 32, 48, 64, 128, 256, 512] {
        let name = format!("macxvm-{size}.png");
        copy(
            &root.join("data").join("icons").join(&name),
            &docs.join(&name),
        )?;
    }
    for id in ["Manager", "Desktop", "Apps", "Settings", "Audio"] {
        let name = format!("org.macxvm.{id}.desktop");
        copy(&root.join("data").join(&name), &docs.join(&name))?;
    }
    for name in ["LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md"] {
        copy(&root.join(name), &docs.join(name))?;
    }
    for name in [
        "NATIVE.md",
        "ARCHITECTURE.md",
        "COMMANDS.md",
        "PACKAGING.md",
    ] {
        copy(&root.join("docs").join(name), &docs.join(name))?;
    }
    Ok(())
}

fn build_rpm(root: &Path, out: &Path) -> Result<()> {
    let top = root.join("target/package/rpmbuild");
    if top.exists() {
        fs::remove_dir_all(&top)?;
    }
    for dir in ["BUILD", "RPMS", "SOURCES", "SPECS", "SRPMS", "BUILDROOT"] {
        fs::create_dir_all(top.join(dir))?;
    }
    let bin = top.join("SOURCES/bin");
    let docs = top.join("SOURCES");
    common_files(root, &bin, &docs)?;
    let template = fs::read_to_string(root.join("data/macxvm.spec.in"))?;
    let spec = top.join("SPECS/macxvm.spec");
    fs::write(&spec, template.replace("@VERSION@", VERSION))?;
    let status = Command::new("rpmbuild")
        .arg("-bb")
        .arg("--define")
        .arg(format!("_topdir {}", top.display()))
        .arg("--define")
        .arg("_build_id_links none")
        .arg(&spec)
        .status()
        .context("run rpmbuild")?;
    if !status.success() {
        bail!("rpmbuild failed");
    }
    let rpm_dir = top.join("RPMS/x86_64");
    let mut built = None;
    for entry in fs::read_dir(&rpm_dir)? {
        let entry = entry?;
        if entry.path().extension().and_then(|e| e.to_str()) == Some("rpm") {
            built = Some(entry.path());
            break;
        }
    }
    let built = built.context("rpmbuild produced no RPM")?;
    let target = out.join(built.file_name().unwrap());
    copy(&built, &target)?;
    println!("{}", target.display());
    Ok(())
}

fn build_deb(root: &Path, out: &Path) -> Result<()> {
    let stage = root.join("target/package/deb");
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    let data = stage.join("data");
    let control = stage.join("control");
    fs::create_dir_all(&data)?;
    fs::create_dir_all(&control)?;
    for (_, name) in BINARIES {
        copy(
            &root.join("target/release").join(name),
            &data.join("usr/bin").join(name),
        )?;
    }
    copy(
        &root.join("data/macxvm.desktop"),
        &data.join("usr/share/applications/macxvm.desktop"),
    )?;
    copy(
        &root.join("data/macxvm.svg"),
        &data.join("usr/share/icons/hicolor/scalable/apps/macxvm.svg"),
    )?;
    for size in [16, 24, 32, 48, 64, 128, 256, 512] {
        let name = format!("macxvm-{size}.png");
        copy(
            &root.join("data").join("icons").join(&name),
            &data.join(format!(
                "usr/share/icons/hicolor/{size}x{size}/apps/macxvm.png"
            )),
        )?;
    }
    for id in ["Manager", "Desktop", "Apps", "Settings", "Audio"] {
        let name = format!("org.macxvm.{id}.desktop");
        copy(
            &root.join("data").join(&name),
            &data.join("usr/share/applications").join(&name),
        )?;
    }
    let doc = data.join("usr/share/doc/macxvm");
    for name in ["LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md"] {
        copy(&root.join(name), &doc.join(name))?;
    }
    for name in [
        "NATIVE.md",
        "ARCHITECTURE.md",
        "COMMANDS.md",
        "PACKAGING.md",
    ] {
        copy(&root.join("docs").join(name), &doc.join(name))?;
    }

    let size = dir_size(&data)? / 1024;
    let template = fs::read_to_string(root.join("debian/control.in"))?;
    fs::write(
        control.join("control"),
        template
            .replace("@VERSION@", VERSION)
            .replace("@SIZE@", &size.to_string()),
    )?;
    for (source, target) in [("macxvm.postinst", "postinst"), ("macxvm.prerm", "prerm")] {
        copy(&root.join("debian").join(source), &control.join(target))?;
        let path = control.join(target);
        let mut perms = fs::metadata(&path)?.permissions();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            perms.set_mode(0o755);
            fs::set_permissions(&path, perms)?;
        }
    }

    let control_tar = stage.join("control.tar.gz");
    tar(&control_tar, &control)?;
    let data_tar = stage.join("data.tar.gz");
    tar(&data_tar, &data)?;
    let debian_binary = stage.join("debian-binary");
    fs::write(&debian_binary, "2.0\n")?;
    let target = out.join(format!("macxvm_{VERSION}_amd64.deb"));
    let _ = fs::remove_file(&target);
    let status = Command::new("ar")
        .arg("rcs")
        .arg(&target)
        .arg(&debian_binary)
        .arg(&control_tar)
        .arg(&data_tar)
        .status()
        .context("run ar")?;
    if !status.success() {
        bail!("ar failed");
    }
    println!("{}", target.display());
    Ok(())
}

fn tar(target: &Path, dir: &Path) -> Result<()> {
    let status = Command::new("tar")
        .arg("-czf")
        .arg(target)
        .arg("-C")
        .arg(dir)
        .arg(".")
        .status()
        .context("run tar")?;
    if !status.success() {
        bail!("tar failed for {}", target.display());
    }
    Ok(())
}

fn dir_size(path: &Path) -> Result<u64> {
    let mut size = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        if meta.is_dir() {
            size += dir_size(&entry.path())?;
        } else {
            size += meta.len();
        }
    }
    Ok(size)
}
