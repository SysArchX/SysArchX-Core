#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="/tmp/sysarchx-pkg"
BIN="$ROOT/target/x86_64-unknown-linux-gnu/release"
VER="0.1.0"
ARCH_DEB="amd64"
ARCH_RPM="x86_64"

rm -rf "$OUT"
mkdir -p "$OUT"

# ---------- .deb ----------
DEB="$OUT/deb"
mkdir -p "$DEB/DEBIAN" "$DEB/usr/bin" "$DEB/usr/share/applications" "$DEB/usr/share/icons/hicolor/512x512/apps" "$DEB/usr/share/doc/sysarchx" "$DEB/lib/systemd/system"
install -m 755 "$BIN/sysarch-desktop" "$DEB/usr/bin/sysarch-desktop"
install -m 755 "$BIN/sysarch-server" "$DEB/usr/bin/sysarch-server"
install -m 644 "$ROOT/assets/sysarchx.desktop" "$DEB/usr/share/applications/sysarchx.desktop"
sed -i 's|Exec=/home/lazaro/SysArchX-Core/target/release/sysarch-desktop|Exec=/usr/bin/sysarch-desktop|; s|Icon=/home/lazaro/SysArchX-Core/assets/icon.png|Icon=sysarchx|' "$DEB/usr/share/applications/sysarchx.desktop"
install -m 644 "$ROOT/assets/icon-256.png" "$DEB/usr/share/icons/hicolor/512x512/apps/sysarchx.png"
install -m 644 "$ROOT/README.md" "$DEB/usr/share/doc/sysarchx/README.md"
cat > "$DEB/DEBIAN/control" << EOF
Package: sysarchx
Version: $VER
Section: utils
Priority: optional
Architecture: $ARCH_DEB
Depends: libc6 (>= 2.34), libgcc-s1
Maintainer: Lazaro <lazaro@local.host>
Description: SysArchX - ambiente pessoal nativo em Rust
 App desktop nativo (egui/GPU), backend Axum/SQLite, integracao Gitea
 e coletor YouTube Music OAuth.
EOF
dpkg-deb --build --root-owner-group "$DEB" "$OUT/sysarchx_${VER}_${ARCH_DEB}.deb"

# ---------- .rpm ----------
RPMROOT="$OUT/rpmbuild"
mkdir -p "$RPMROOT"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
cp "$BIN/sysarch-desktop" "$BIN/sysarch-server" "$ROOT/assets/icon-256.png" "$ROOT/README.md" "$RPMROOT/SOURCES/"
sed 's|Exec=/home/lazaro/SysArchX-Core/target/release/sysarch-desktop|Exec=/usr/bin/sysarch-desktop|; s|Icon=/home/lazaro/SysArchX-Core/assets/icon.png|Icon=sysarchx|' "$ROOT/assets/sysarchx.desktop" > "$RPMROOT/SOURCES/sysarchx.desktop"
cat > "$RPMROOT/SPECS/sysarchx.spec" << EOF
Name:           sysarchx
Version:        $VER
Release:        1%{?dist}
Summary:        SysArchX - ambiente pessoal nativo em Rust
License:        MIT
URL:            https://127.0.0.1:3000/lazaro/SysArchX-Core
Source0:        sysarch-desktop
Source1:        sysarch-server
Source2:        sysarchx.desktop
Source3:        icon-256.png
Source4:        README.md
BuildArch:      $ARCH_RPM
Requires:       glibc >= 2.34

%description
App desktop nativo (egui/GPU), backend Axum/SQLite, integracao Gitea e coletor YouTube Music OAuth.

%install
mkdir -p %{buildroot}/usr/bin %{buildroot}/usr/share/applications %{buildroot}/usr/share/icons/hicolor/512x512/apps %{buildroot}/usr/share/doc/sysarchx
install -m 755 %{SOURCE0} %{buildroot}/usr/bin/sysarch-desktop
install -m 755 %{SOURCE1} %{buildroot}/usr/bin/sysarch-server
install -m 644 %{SOURCE2} %{buildroot}/usr/share/applications/sysarchx.desktop
install -m 644 %{SOURCE3} %{buildroot}/usr/share/icons/hicolor/512x512/apps/sysarchx.png
install -m 644 %{SOURCE4} %{buildroot}/usr/share/doc/sysarchx/README.md

%files
/usr/bin/sysarch-desktop
/usr/bin/sysarch-server
/usr/share/applications/sysarchx.desktop
/usr/share/icons/hicolor/512x512/apps/sysarchx.png
/usr/share/doc/sysarchx/README.md

%changelog
* Thu Dec 24 2026 Lazaro <lazaro@local.host> - 0.1.0-1
- Release inicial
EOF
cp /usr/lib/rpm/rpmrc "$OUT/rpmrc.x86_64"
echo 'buildarch_compat: aarch64: x86_64 noarch' >> "$OUT/rpmrc.x86_64"
rpmbuild --rcfile "$OUT/rpmrc.x86_64" --define "_topdir $RPMROOT" --target x86_64 -bb "$RPMROOT/SPECS/sysarchx.spec" >/dev/null
cp "$RPMROOT/RPMS/$ARCH_RPM/sysarchx-${VER}-1.${ARCH_RPM}.rpm" "$OUT/sysarchx-${VER}-1.${ARCH_RPM}.rpm" 2>/dev/null || \
cp "$(find "$RPMROOT/RPMS" -name '*.rpm' | head -1)" "$OUT/sysarchx-${VER}-1.${ARCH_RPM}.rpm"

# ---------- AppImage x86_64 ----------
AI="$OUT/AppDir"
mkdir -p "$AI/usr/bin" "$AI/usr/share/applications" "$AI/usr/share/icons/hicolor/512x512/apps"
install -m 755 "$BIN/sysarch-desktop" "$AI/usr/bin/sysarch-desktop"
install -m 755 "$BIN/sysarch-server" "$AI/usr/bin/sysarch-server"
install -m 644 "$ROOT/assets/sysarchx.desktop" "$AI/sysarchx.desktop"
install -m 644 "$ROOT/assets/icon-256.png" "$AI/usr/share/icons/hicolor/512x512/apps/sysarchx.png"
ln -sf usr/share/icons/hicolor/512x512/apps/sysarchx.png "$AI/sysarchx.png"
ln -sf usr/bin/sysarch-desktop "$AI/AppRun"
ARCH=x86_64 /tmp/squashfs-root/AppRun "$AI" "$OUT/SysArchX-${VER}-x86_64.AppImage" >/dev/null

# ---------- Arch Linux .pkg.tar.zst ----------
ARCHDIR="$OUT/arch"
mkdir -p "$ARCHDIR/usr/bin" "$ARCHDIR/usr/share/applications" "$ARCHDIR/usr/share/icons/hicolor/512x512/apps"
install -m 755 "$BIN/sysarch-desktop" "$ARCHDIR/usr/bin/sysarch-desktop"
install -m 755 "$BIN/sysarch-server" "$ARCHDIR/usr/bin/sysarch-server"
install -m 644 "$ROOT/assets/sysarchx.desktop" "$ARCHDIR/usr/share/applications/sysarchx.desktop"
sed -i 's|Exec=/home/lazaro/SysArchX-Core/target/release/sysarch-desktop|Exec=/usr/bin/sysarch-desktop|; s|Icon=/home/lazaro/SysArchX-Core/assets/icon.png|Icon=sysarchx|' "$ARCHDIR/usr/share/applications/sysarchx.desktop"
install -m 644 "$ROOT/assets/icon-256.png" "$ARCHDIR/usr/share/icons/hicolor/512x512/apps/sysarchx.png"
cat > "$ARCHDIR/.PKGINFO" << EOF
pkgname = sysarchx
pkgver = ${VER}-1
pkgdesc = SysArchX - ambiente pessoal nativo em Rust
url = http://127.0.0.1:3000/lazaro/SysArchX-Core
license = MIT
arch = x86_64
depends = glibc
packager = Lazaro <lazaro@local.host>
EOF
(cd "$ARCHDIR" && tar --zstd -cf "$OUT/sysarchx-${VER}-1-x86_64.pkg.tar.zst" .PKGINFO usr)

# ---------- tar.gz (x86_64) ----------
TGZ="$OUT/stage-tgz"
mkdir -p "$TGZ"
install -m 755 "$BIN/sysarch-desktop" "$BIN/sysarch-server" "$TGZ/"
install -m 644 "$ROOT/assets/icon.png" "$ROOT/assets/sysarchx.desktop" "$ROOT/README.md" "$TGZ/"
tar -czf "$OUT/sysarchx-${VER}-x86_64-linux-gnu.tar.gz" -C "$TGZ" .

# ---------- Alpine Linux .apk (x86_64) ----------
APKDIR="$OUT/apk"
mkdir -p "$APKDIR/usr/bin" "$APKDIR/usr/share/applications" "$APKDIR/usr/share/icons/hicolor/512x512/apps"
install -m 755 "$BIN/sysarch-desktop" "$APKDIR/usr/bin/sysarch-desktop"
install -m 755 "$BIN/sysarch-server" "$APKDIR/usr/bin/sysarch-server"
install -m 644 "$ROOT/assets/sysarchx.desktop" "$APKDIR/usr/share/applications/sysarchx.desktop"
sed -i 's|Exec=/home/lazaro/SysArchX-Core/target/release/sysarch-desktop|Exec=/usr/bin/sysarch-desktop|; s|Icon=/home/lazaro/SysArchX-Core/assets/icon.png|Icon=sysarchx|' "$APKDIR/usr/share/applications/sysarchx.desktop"
install -m 644 "$ROOT/assets/icon-256.png" "$APKDIR/usr/share/icons/hicolor/512x512/apps/sysarchx.png"
cat > "$APKDIR/.PKGINFO" << EOF
pkgname = sysarchx
pkgver = ${VER}-r0
pkgdesc = SysArchX - ambiente pessoal nativo em Rust
url = http://127.0.0.1:3000/lazaro/SysArchX-Core
arch = x86_64
license = MIT
origin = sysarchx
packager = Lazaro <lazaro@local.host>
size = $(du -sb "$APKDIR/usr" | cut -f1)
EOF
(cd "$APKDIR" && tar -czf "$OUT/sysarchx-${VER}-r0-x86_64.apk" .PKGINFO usr)

# ---------- individual binaries/resources ----------
install -m 755 "$BIN/sysarch-desktop" "$OUT/sysarch-desktop-x86_64"
install -m 755 "$BIN/sysarch-server" "$OUT/sysarch-server-x86_64"
install -m 644 "$ROOT/assets/icon.png" "$OUT/icon.png"
install -m 644 "$ROOT/assets/sysarchx.desktop" "$OUT/sysarchx.desktop"

ls -lh "$OUT"/*.{deb,rpm,AppImage,zst,tar.gz,apk} "$OUT"/sysarch-*-x86_64
