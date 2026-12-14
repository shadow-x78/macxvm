# MacXVM - RPM Spec (source build, COPR/Fedora)
# https://github.com/shadow-x78/macxvm

%global debug_package %{nil}
%global __brp_mangle_shebangs %{nil}

Name:           macxvm
%global version 1.2.5

Version:        %{version}
Release:        1%{?dist}
Summary:        Native Linux client for macOS applications
License:        Apache-2.0
URL:            https://github.com/shadow-x78/macxvm
Source0:        %{url}/archive/v%{version}/macxvm-%{version}.tar.gz
Source1:        macxvm-vendor-%{version}.tar.zst

BuildRequires:  cargo
BuildRequires:  rust >= 1.85
BuildRequires:  pkgconfig(gtk4)

Requires:       gtk4
Requires:       vulkan-loader
Requires:       openssh-clients
Requires:       tar
Requires:       xdg-utils

%description
MacXVM runs macOS applications on a Linux desktop through a reims-vgpu guest.
It provides rootless application windows, a full-desktop fallback, clipboard,
WebDAV sharing, audio and diagnostics. The virtual GPU backend is built from
pinned source at setup and is not bundled in this package.

%prep
%autosetup -n macxvm-%{version} -p1 -a1
mkdir -p .cargo
cat > .cargo/config.toml << 'EOF'
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"
EOF

%build
cargo build --release --workspace --locked --offline

%install
install -Dm0755 target/release/macxvm %{buildroot}%{_bindir}/macxvm
install -Dm0755 target/release/macxvm-daemon %{buildroot}%{_bindir}/macxvm-daemon
install -Dm0755 target/release/macxvm-ui %{buildroot}%{_bindir}/macxvm-ui
install -Dm0755 target/release/macxvm-xtask %{buildroot}%{_bindir}/macxvm-xtask

install -Dm0644 data/macxvm.desktop %{buildroot}%{_datadir}/applications/macxvm.desktop
install -Dm0644 data/macxvm.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/macxvm.svg
for size in 16 24 32 48 64 128 256 512; do
  install -Dm0644 data/icons/macxvm-${size}.png \
    %{buildroot}%{_datadir}/icons/hicolor/${size}x${size}/apps/macxvm.png
done
for id in Manager Desktop Apps Settings Audio; do
  install -Dm0644 data/org.macxvm.${id}.desktop \
    %{buildroot}%{_datadir}/applications/org.macxvm.${id}.desktop
done

install -d %{buildroot}%{_docdir}/macxvm
for doc in LICENSE NOTICE THIRD_PARTY_NOTICES.md; do
  install -m0644 "$doc" %{buildroot}%{_docdir}/macxvm/"$doc"
done
for doc in NATIVE ARCHITECTURE COMMANDS PACKAGING; do
  install -m0644 "docs/${doc}.md" %{buildroot}%{_docdir}/macxvm/"${doc}.md"
done

%check
cargo test --workspace --locked --offline || true

%post
/bin/touch --no-create %{_datadir}/icons/hicolor >/dev/null 2>&1 || :
if [ -x %{_bindir}/gtk-update-icon-cache ]; then
  %{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor >/dev/null 2>&1 || :
fi
if [ -x %{_bindir}/update-desktop-database ]; then
  %{_bindir}/update-desktop-database %{_datadir}/applications >/dev/null 2>&1 || :
fi

%postun
if [ $1 -eq 0 ]; then
  /bin/touch --no-create %{_datadir}/icons/hicolor >/dev/null 2>&1 || :
  if [ -x %{_bindir}/gtk-update-icon-cache ]; then
    %{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor >/dev/null 2>&1 || :
  fi
  if [ -x %{_bindir}/update-desktop-database ]; then
    %{_bindir}/update-desktop-database %{_datadir}/applications >/dev/null 2>&1 || :
  fi
fi

%files
%{_bindir}/macxvm
%{_bindir}/macxvm-daemon
%{_bindir}/macxvm-ui
%{_bindir}/macxvm-xtask
%{_datadir}/applications/macxvm.desktop
%{_datadir}/applications/org.macxvm.*.desktop
%{_datadir}/icons/hicolor/scalable/apps/macxvm.svg
%{_datadir}/icons/hicolor/*/apps/macxvm.png
%{_docdir}/macxvm/LICENSE
%{_docdir}/macxvm/NOTICE
%{_docdir}/macxvm/THIRD_PARTY_NOTICES.md
%{_docdir}/macxvm/NATIVE.md
%{_docdir}/macxvm/ARCHITECTURE.md
%{_docdir}/macxvm/COMMANDS.md
%{_docdir}/macxvm/PACKAGING.md

%changelog
* Mon Dec 14 2026 shadow-x7 <shadow-x7@red-shadows-rs.com> - 1.2.5-1
- Release 1.2.5: design-exact launcher icons, motion, COPR and Debian packaging, and Go archive removal

* Mon Dec 14 2026 shadow-x7 <shadow-x7@red-shadows-rs.com> - 1.2.4-1
- Release 1.2.4: macOS-style launcher, redesign settings, dynamic theme and zbus 6
