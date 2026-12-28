#!/usr/bin/env sh
# Deterministic Linux AppImage builder for PlokPlok.
# Usage:
#   ./scripts/linux/build_appimage.sh [--profile release|debug] [--bin-dir <dir>] [--version <ver>] [--arch x86_64] [--out target/linux-installer] [--appimagetool <path>] [--stage-only]

set -eu

PROFILE="release"
BIN_DIR=""
VERSION=""
ARCH="x86_64"
OUT_DIR="target/linux-installer"
APPIMAGETOOL="appimagetool"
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
        --appimagetool)
            APPIMAGETOOL="${2:?missing value for --appimagetool}"
            shift 2
            ;;
        --stage-only)
            STAGE_ONLY="true"
            shift
            ;;
        -h|--help)
            echo "Usage: $0 [--profile release|debug] [--bin-dir <dir>] [--version <ver>] [--arch x86_64] [--out <dir>] [--appimagetool <path>] [--stage-only]"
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
APPDIR="${OUT_DIR}/PlokPlok.AppDir"
OUT_FILE="${OUT_DIR}/PlokPlok-${VERSION}-linux-${ARCH}.AppImage"

rm -rf "${APPDIR}"
mkdir -p \
    "${APPDIR}/usr/bin" \
    "${APPDIR}/usr/share/applications" \
    "${APPDIR}/usr/share/licenses/plokplok"

cp "${GUI_BIN}" "${APPDIR}/usr/bin/plokplok"
cp "${SCREENSAVER_BIN}" "${APPDIR}/usr/bin/plokplok-screensaver"
chmod 0755 "${APPDIR}/usr/bin/plokplok" "${APPDIR}/usr/bin/plokplok-screensaver"

cp "${REPO_ROOT}/packaging/linux/plokplok.desktop" "${APPDIR}/plokplok.desktop"
cp "${REPO_ROOT}/packaging/linux/plokplok.desktop" "${APPDIR}/usr/share/applications/plokplok.desktop"
chmod 0644 "${APPDIR}/plokplok.desktop" "${APPDIR}/usr/share/applications/plokplok.desktop"

for size in 16x16 32x32 48x48 128x128 256x256 512x512; do
    ICON_DEST="${APPDIR}/usr/share/icons/hicolor/${size}/apps"
    mkdir -p "${ICON_DEST}"
    cp "${REPO_ROOT}/assets/icons/linux/hicolor/${size}/apps/plokplok.png" "${ICON_DEST}/plokplok.png"
    chmod 0644 "${ICON_DEST}/plokplok.png"
done

SCALABLE_DEST="${APPDIR}/usr/share/icons/hicolor/scalable/apps"
mkdir -p "${SCALABLE_DEST}"
cp "${REPO_ROOT}/assets/icons/linux/hicolor/scalable/apps/plokplok.svg" "${SCALABLE_DEST}/plokplok.svg"
chmod 0644 "${SCALABLE_DEST}/plokplok.svg"

# Root AppDir icon and .DirIcon ensure branded icon display before and after desktop integration
cp "${REPO_ROOT}/assets/icons/linux/hicolor/256x256/apps/plokplok.png" "${APPDIR}/plokplok.png"
cp "${REPO_ROOT}/assets/icons/linux/hicolor/256x256/apps/plokplok.png" "${APPDIR}/.DirIcon"
chmod 0644 "${APPDIR}/plokplok.png" "${APPDIR}/.DirIcon"

cp "${REPO_ROOT}/LICENSE-MIT" "${APPDIR}/usr/share/licenses/plokplok/LICENSE-MIT"
cp "${REPO_ROOT}/LICENSE-APACHE" "${APPDIR}/usr/share/licenses/plokplok/LICENSE-APACHE"

cat > "${APPDIR}/AppRun" <<'EOF'
#!/bin/sh
set -eu
HERE="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
export PATH="${HERE}/usr/bin:${PATH}"

PROG_NAME="$(basename -- "${ARGV0:-$0}")"
if [ "${PROG_NAME}" = "plokplok-screensaver" ]; then
    exec "${HERE}/usr/bin/plokplok-screensaver" "$@"
fi

case "${1:-}" in
    --screensaver)
        shift
        exec "${HERE}/usr/bin/plokplok-screensaver" "$@"
        ;;
    --preview|--linux-snippet|--skin|/s|/S)
        exec "${HERE}/usr/bin/plokplok-screensaver" "$@"
        ;;
esac

exec "${HERE}/usr/bin/plokplok" "$@"
EOF
chmod 0755 "${APPDIR}/AppRun"

if [ "${STAGE_ONLY}" = "true" ]; then
    echo "Staged AppImage AppDir: ${APPDIR}"
    exit 0
fi

if [ ! -x "${APPIMAGETOOL}" ] && ! command -v "${APPIMAGETOOL}" >/dev/null 2>&1; then
    echo "error: appimagetool '${APPIMAGETOOL}' not found (or pass --stage-only)" >&2
    exit 1
fi

rm -f "${OUT_FILE}"
ARCH="${ARCH}" "${APPIMAGETOOL}" --no-appstream "${APPDIR}" "${OUT_FILE}"
chmod 0755 "${OUT_FILE}"
echo "Built Linux AppImage: ${OUT_FILE}"
