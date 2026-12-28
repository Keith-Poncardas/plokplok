#!/usr/bin/env sh
# Deterministic assembler for the pure-Rust macOS PlokPlok.saver bundle.
# Usage:
#   ./scripts/macos/build_saver_bundle.sh [--profile release|debug] [--dylib <path>] [--version <ver>] [--out target/macos-bundle]

set -eu

PROFILE="release"
OUT_DIR="target/macos-bundle"
DYLIB_PATH=""
VERSION=""

while [ "$#" -gt 0 ]; do
    case "$1" in
        --profile)
            PROFILE="${2:?missing value for --profile}"
            shift 2
            ;;
        --dylib)
            DYLIB_PATH="${2:?missing value for --dylib}"
            shift 2
            ;;
        --version)
            VERSION="${2:?missing value for --version}"
            shift 2
            ;;
        --out)
            OUT_DIR="${2:?missing value for --out}"
            shift 2
            ;;
        -h|--help)
            echo "Usage: $0 [--profile release|debug] [--dylib <path>] [--version <ver>] [--out <dir>]"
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

if [ -z "${DYLIB_PATH}" ]; then
    if [ "${PROFILE}" = "release" ]; then
        cargo build -p plokplok-macos-saver --release
        DYLIB_PATH="${REPO_ROOT}/target/release/libplokplok_macos_saver.dylib"
    elif [ "${PROFILE}" = "debug" ]; then
        cargo build -p plokplok-macos-saver
        DYLIB_PATH="${REPO_ROOT}/target/debug/libplokplok_macos_saver.dylib"
    else
        echo "error: --profile must be 'release' or 'debug'" >&2
        exit 1
    fi
fi

if [ ! -f "${DYLIB_PATH}" ]; then
    echo "error: compiled dylib not found at '${DYLIB_PATH}'" >&2
    exit 1
fi

if [ -z "${VERSION}" ]; then
    VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "${REPO_ROOT}/Cargo.toml" | head -n 1)"
fi
if [ -z "${VERSION}" ]; then
    VERSION="0.1.0"
fi

BUNDLE_ROOT="${OUT_DIR}/PlokPlok.saver"
CONTENTS_DIR="${BUNDLE_ROOT}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"
RESOURCES_DIR="${CONTENTS_DIR}/Resources"

rm -rf "${BUNDLE_ROOT}"
mkdir -p "${MACOS_DIR}" "${RESOURCES_DIR}"

cp "${DYLIB_PATH}" "${MACOS_DIR}/PlokPlok"
chmod +x "${MACOS_DIR}/PlokPlok"

cp "${REPO_ROOT}/assets/icons/macos/thumbnail.png" "${RESOURCES_DIR}/thumbnail.png"
cp "${REPO_ROOT}/assets/icons/macos/thumbnail@2x.png" "${RESOURCES_DIR}/thumbnail@2x.png"

cat > "${CONTENTS_DIR}/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>PlokPlok</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.keithponcardas.plokplok.saver</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>PlokPlok</string>
    <key>CFBundlePackageType</key>
    <string>BNDL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>Copyright © Keith Poncardas. Dual-licensed under MIT OR Apache-2.0.</string>
    <key>NSPrincipalClass</key>
    <string>PlokPlokSaverView</string>
</dict>
</plist>
EOF

if command -v plutil >/dev/null 2>&1; then
    plutil -lint "${CONTENTS_DIR}/Info.plist"
fi

if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
    echo "Codesigning ${BUNDLE_ROOT} with Developer ID..."
    codesign --force --options runtime --timestamp --sign "${APPLE_SIGNING_IDENTITY}" "${BUNDLE_ROOT}"
else
    echo "Skipping codesign for PlokPlok.saver (APPLE_SIGNING_IDENTITY not set; unsigned open-source build)."
fi

echo "Assembled macOS ScreenSaver bundle: ${BUNDLE_ROOT}"
