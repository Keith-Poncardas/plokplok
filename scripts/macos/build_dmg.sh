#!/usr/bin/env sh
# Builds a branded macOS .dmg disk image carrying PlokPlok.app, PlokPlok.saver,
# an /Applications drag-install symlink, and the official .VolumeIcon.icns.
# Usage:
#   ./scripts/macos/build_dmg.sh [--app <path>] [--saver <path>] [--version <ver>] [--arch universal] [--out target/macos-installer]

set -eu

APP_PATH="target/macos-bundle/PlokPlok.app"
SAVER_PATH="target/macos-bundle/PlokPlok.saver"
OUT_DIR="target/macos-installer"
ARCH="universal"
VERSION=""

while [ "$#" -gt 0 ]; do
    case "$1" in
        --app)
            APP_PATH="${2:?missing value for --app}"
            shift 2
            ;;
        --saver)
            SAVER_PATH="${2:?missing value for --saver}"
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
        -h|--help)
            echo "Usage: $0 [--app <path>] [--saver <path>] [--version <ver>] [--arch <arch>] [--out <dir>]"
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

if [ ! -d "${APP_PATH}" ]; then
    echo "error: PlokPlok.app not found at '${APP_PATH}'" >&2
    exit 1
fi
if [ ! -d "${SAVER_PATH}" ]; then
    echo "error: PlokPlok.saver not found at '${SAVER_PATH}'" >&2
    exit 1
fi

if [ -z "${VERSION}" ]; then
    VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "${REPO_ROOT}/Cargo.toml" | head -n 1)"
fi
if [ -z "${VERSION}" ]; then
    VERSION="0.1.0"
fi

mkdir -p "${OUT_DIR}"
STAGE_DIR="${OUT_DIR}/dmg-stage"
RW_DMG="${OUT_DIR}/PlokPlok-rw.dmg"
FINAL_DMG="${OUT_DIR}/PlokPlok-${VERSION}-macos-${ARCH}.dmg"
MOUNT_DIR=""

cleanup() {
    if [ -n "${MOUNT_DIR}" ] && [ -d "${MOUNT_DIR}" ]; then
        hdiutil detach "${MOUNT_DIR}" -force >/dev/null 2>&1 || true
        rmdir "${MOUNT_DIR}" 2>/dev/null || true
    fi
    rm -rf "${STAGE_DIR}" "${RW_DMG}"
}
trap cleanup EXIT

retry_hdiutil() {
    attempt=1
    while [ "${attempt}" -le 5 ]; do
        if "$@"; then
            return 0
        fi
        rc=$?
        echo "hdiutil attempt ${attempt}/5 failed (exit ${rc}); retrying in 2s..." >&2
        sleep 2
        attempt=$((attempt + 1))
    done
    return "${rc}"
}

rm -rf "${STAGE_DIR}" "${RW_DMG}" "${FINAL_DMG}"
mkdir -p "${STAGE_DIR}"

cp -R "${APP_PATH}" "${STAGE_DIR}/PlokPlok.app"
cp -R "${SAVER_PATH}" "${STAGE_DIR}/PlokPlok.saver"
ln -s /Applications "${STAGE_DIR}/Applications"
cp "${REPO_ROOT}/assets/icons/macos/PlokPlok.icns" "${STAGE_DIR}/.VolumeIcon.icns"

retry_hdiutil hdiutil create \
    -volname "PlokPlok" \
    -srcfolder "${STAGE_DIR}" \
    -fs HFS+ \
    -ov \
    -format UDRW \
    "${RW_DMG}"

MOUNT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/plokplok-dmg-mnt.XXXXXX")"
retry_hdiutil hdiutil attach "${RW_DMG}" -mountpoint "${MOUNT_DIR}" -nobrowse -noautoopen

mdutil -i off "${MOUNT_DIR}" >/dev/null 2>&1 || true

if command -v SetFile >/dev/null 2>&1; then
    SetFile -a C "${MOUNT_DIR}"
    SetFile -a V "${MOUNT_DIR}/.VolumeIcon.icns"
elif [ -x "/usr/bin/SetFile" ]; then
    /usr/bin/SetFile -a C "${MOUNT_DIR}"
    /usr/bin/SetFile -a V "${MOUNT_DIR}/.VolumeIcon.icns"
fi

sync
sleep 1
if ! retry_hdiutil hdiutil detach "${MOUNT_DIR}"; then
    echo "Graceful detach remained busy; forcing hdiutil detach..." >&2
    hdiutil detach "${MOUNT_DIR}" -force
fi
rmdir "${MOUNT_DIR}" 2>/dev/null || true
MOUNT_DIR=""

retry_hdiutil hdiutil convert "${RW_DMG}" -format UDZO -imagekey zlib-level=9 -o "${FINAL_DMG}"

if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
    echo "Codesigning ${FINAL_DMG}..."
    codesign --force --timestamp --sign "${APPLE_SIGNING_IDENTITY}" "${FINAL_DMG}"
else
    echo "Skipping codesign for DMG (APPLE_SIGNING_IDENTITY not set; unsigned open-source build)."
fi

if [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_APP_SPECIFIC_PASSWORD:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ]; then
    echo "Submitting ${FINAL_DMG} for Apple notarization..."
    xcrun notarytool submit "${FINAL_DMG}" \
        --apple-id "${APPLE_ID}" \
        --password "${APPLE_APP_SPECIFIC_PASSWORD}" \
        --team-id "${APPLE_TEAM_ID}" \
        --wait
    xcrun stapler staple "${FINAL_DMG}"
else
    echo "Skipping Apple notarization for DMG (Apple credentials not set)."
fi

echo "Built macOS disk image: ${FINAL_DMG}"
