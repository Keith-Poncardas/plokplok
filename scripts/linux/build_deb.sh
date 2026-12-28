#!/usr/bin/env sh
# Deterministic Debian/Ubuntu .deb package builder for PlokPlok.
# Usage:
#   ./scripts/linux/build_deb.sh [--profile release|debug] [--bin-dir <dir>] [--version <ver>] [--arch amd64] [--out target/linux-installer] [--stage-only]

set -eu

PROFILE="release"
BIN_DIR=""
VERSION=""
ARCH="amd64"
OUT_DIR="target/linux-installer"
STAGE_ONLY="false"

while [ "$#" -gt 0 ]; do
    case "$1" in
        --profile)
            PROFILE="${2:?missing value for --profile}"
            shift 2
            ;;
        --bin-dir)
            BIN_DIR="${2:?missing value for --bin-dir}"
            shift 2
            ;;
        --version)
            VERSION="${2:?missing value for --version}"
            shift 2
            ;;
        --arch)
            ARCH="${2:?missing value for --arch}"
            shift 2
            ;;
        --out)
            OUT_DIR="${2:?missing value for --out}"
            shift 2
            ;;
        --stage-only)
            STAGE_ONLY="true"
            shift
            ;;
        -h|--help)
            echo "Usage: $0 [--profile release|debug] [--bin-dir <dir>] [--version <ver>] [--arch amd64] [--out <dir>] [--stage-only]"
            exit 0
            ;;
        *)
            echo "error: unknown argument '$1'" >&2
            exit 1
            ;;
    esac
done

SCRIPT_DIR="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
REPO_ROOT="$(CDPATH='' cd -- "${SCRIPT_DIR}/../.." && pwd)"
cd "${REPO_ROOT}"

if [ -z "${BIN_DIR}" ]; then
    if [ "${PROFILE}" = "release" ]; then
        BIN_DIR="${REPO_ROOT}/target/release"
    elif [ "${PROFILE}" = "debug" ]; then
        BIN_DIR="${REPO_ROOT}/target/debug"
    else
        echo "error: --profile must be 'release' or 'debug'" >&2
        exit 1
    fi
fi

GUI_BIN="${BIN_DIR}/plokplok"
SCREENSAVER_BIN="${BIN_DIR}/plokplok-screensaver"

if [ ! -f "${GUI_BIN}" ]; then
    echo "error: missing GUI binary '${GUI_BIN}'" >&2
    exit 1
fi
if [ ! -f "${SCREENSAVER_BIN}" ]; then
    echo "error: missing screensaver binary '${SCREENSAVER_BIN}'" >&2
    exit 1
fi

if [ -z "${VERSION}" ]; then
    VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "${REPO_ROOT}/Cargo.toml" | head -n 1)"
fi
if [ -z "${VERSION}" ]; then
    VERSION="0.1.0"
fi

mkdir -p "${OUT_DIR}"
STAGE_DIR="${OUT_DIR}/deb-root"
DEB_FILE="${OUT_DIR}/plokplok_${VERSION}_${ARCH}.deb"

rm -rf "${STAGE_DIR}"
mkdir -p \
    "${STAGE_DIR}/DEBIAN" \
    "${STAGE_DIR}/usr/bin" \
    "${STAGE_DIR}/usr/share/applications" \
    "${STAGE_DIR}/usr/share/doc/plokplok"

cp "${GUI_BIN}" "${STAGE_DIR}/usr/bin/plokplok"
cp "${SCREENSAVER_BIN}" "${STAGE_DIR}/usr/bin/plokplok-screensaver"
chmod 0755 "${STAGE_DIR}/usr/bin/plokplok" "${STAGE_DIR}/usr/bin/plokplok-screensaver"

cp "${REPO_ROOT}/packaging/linux/plokplok.desktop" "${STAGE_DIR}/usr/share/applications/plokplok.desktop"
chmod 0644 "${STAGE_DIR}/usr/share/applications/plokplok.desktop"

for size in 16x16 32x32 48x48 128x128 256x256 512x512; do
    ICON_DEST="${STAGE_DIR}/usr/share/icons/hicolor/${size}/apps"
    mkdir -p "${ICON_DEST}"
    cp "${REPO_ROOT}/assets/icons/linux/hicolor/${size}/apps/plokplok.png" "${ICON_DEST}/plokplok.png"
    chmod 0644 "${ICON_DEST}/plokplok.png"
done

SCALABLE_DEST="${STAGE_DIR}/usr/share/icons/hicolor/scalable/apps"
mkdir -p "${SCALABLE_DEST}"
cp "${REPO_ROOT}/assets/icons/linux/hicolor/scalable/apps/plokplok.svg" "${SCALABLE_DEST}/plokplok.svg"
chmod 0644 "${SCALABLE_DEST}/plokplok.svg"

cat > "${STAGE_DIR}/usr/share/doc/plokplok/copyright" <<'EOF'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: PlokPlok
Source: https://github.com/Keith-Poncardas/plokplok

Files: *
Copyright: 2026 Keith Poncardas and PlokPlok Contributors
License: MIT or Apache-2.0
 PlokPlok is dual-licensed under the MIT License or the Apache License,
 Version 2.0, at your option.
 .
 Full license texts are distributed in the upstream repository as
 LICENSE-MIT and LICENSE-APACHE.
EOF
chmod 0644 "${STAGE_DIR}/usr/share/doc/plokplok/copyright"

INSTALLED_SIZE="$(du -sk "${STAGE_DIR}/usr" | awk '{print $1}')"

cat > "${STAGE_DIR}/DEBIAN/control" <<EOF
Package: plokplok
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Installed-Size: ${INSTALLED_SIZE}
Maintainer: Keith Poncardas <keith@users.noreply.github.com>
Homepage: https://keith-poncardas.github.io/plokplok
Depends: libc6 (>= 2.31), libx11-6, libxkbcommon0
Recommends: libwayland-client0
Description: Minimalist pure-Rust flip clock screensaver and settings app
 PlokPlok is a lightweight, CPU-first clock screensaver inspired by Fliqlo,
 featuring six curated clock styles, smooth split-flap animations, live
 embedded and fullscreen previews, and minimal idle CPU usage.
EOF
chmod 0644 "${STAGE_DIR}/DEBIAN/control"

cat > "${STAGE_DIR}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t /usr/share/icons/hicolor >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
fi
EOF
chmod 0755 "${STAGE_DIR}/DEBIAN/postinst"

cat > "${STAGE_DIR}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t /usr/share/icons/hicolor >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
fi
EOF
chmod 0755 "${STAGE_DIR}/DEBIAN/postrm"

if [ "${STAGE_ONLY}" = "true" ]; then
    echo "Staged Debian package directory: ${STAGE_DIR}"
    exit 0
fi

if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "error: dpkg-deb is required to build .deb packages (or pass --stage-only)" >&2
    exit 1
fi

rm -f "${DEB_FILE}"
dpkg-deb --root-owner-group --build "${STAGE_DIR}" "${DEB_FILE}"
echo "Built Debian package: ${DEB_FILE}"
