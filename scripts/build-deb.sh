#!/usr/bin/env bash
# CardputerZero 向けの arm64 の .deb を、Docker で build に作る。
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
grep -q "\"version\": \"$VERSION\"" app-builder.json || { echo "Cargo.toml と app-builder.json の版が違います" >&2; exit 1; }
DEB="butt-bump_${VERSION}_arm64.deb"
./build-arm64.sh
mkdir -p build
docker run --rm -i --platform linux/arm64 -v "$PWD:/w" -w /w rust:1-bookworm bash -s "$VERSION" "$DEB" <<'IN'
set -euo pipefail
P=/tmp/pkg
D=$P/usr/share/doc/butt-bump
install -d "$P/DEBIAN" "$D"
install -Dm 0755 target-arm64/release/butt-bump "$P/usr/bin/butt-bump"
install -Dm 0644 packaging/butt-bump.desktop "$P/usr/share/APPLaunch/applications/butt-bump.desktop"
install -Dm 0644 packaging/butt-bump.png "$P/usr/share/APPLaunch/share/images/butt-bump.png"
{ cat LICENSE; echo; cat packaging/THIRD-PARTY.txt; } > "$D/copyright"
chmod 0644 "$D/copyright"
cat > "$P/DEBIAN/control" <<CTRL
Package: butt-bump
Version: $1
Section: games
Priority: optional
Architecture: arm64
Installed-Size: $(du -sk "$P/usr" | cut -f1)
Maintainer: lafine1211 <lafine1211@users.noreply.github.com>
Depends: libc6 (>= 2.34), pipewire-bin, fonts-noto-cjk
Homepage: https://github.com/lafine1211/butt-bump
Description: Butt Bump, a turn-based 3D puzzle game with a wombat
 Guide a wombat one step at a time, put cubes on every mark and open
 the exit. Foes always show their next move. 30 stages in 6 lands.
CTRL
dpkg-deb --build --root-owner-group "$P" "build/$2"
dpkg-deb -I "build/$2"
dpkg-deb -c "build/$2"
IN
echo "作成: build/$DEB"
