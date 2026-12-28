#!/usr/bin/env sh
# Deterministic assembler for the macOS PlokPlok.app management bundle.
# Usage:
#   ./scripts/macos/build_app_bundle.sh [--profile release|debug] [--gui-bin <path>] [--screensaver-bin <path>] [--saver-bundle <path>] [--version <ver>] [--out target/macos-bundle]

set -eu

PROFILE="release"
OUT_DIR="target/macos-bundle"
GUI_BIN=""
SCREENSAVER_BIN=""
SAVER_BUNDLE=""
VERSION=""

while [ "$#" -gt 0 ]; do
    case "$1" in
        --profile)
            PROFILE="${2:?missing value for --profile}"
            shift 2
            ;;
        --gui-bin)
            GUI_BIN="${2:?missing value for --gui-bin}"
            shift 2
            ;;
        --screensaver-bin)
            SCREENSAVER_BIN="${2:?missing value for --screensaver-bin}"
            shift 2
            ;;
        --saver-bundle)
            SAVER_BUNDLE="${2:?missing value for --saver-bundle}"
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
            echo "Usage: $0 [--profile release|debug] [--gui-bin <path>] [--screensaver-bin <path>] [--saver-bundle <path>] [--version <ver>] [--out <dir>]"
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

if [ -z "${GUI_BIN}" ] || [ -z "${SCREENSAVER_BIN}" ]; then
    if [ "${PROFILE}" = "release" ]; then
        cargo build -p plokplok-gui -p plokplok-screensaver --release
        DEFAULT_BIN_DIR="${REPO_ROOT}/target/release"
    elif [ "${PROFILE}" = "debug" ]; then
        cargo build -p plokplok-gui -p plokplok-screensaver
        DEFAULT_BIN_DIR="${REPO_ROOT}/target/debug"
    else
        echo "error: --profile must be 'release' or 'debug'" >&2
        exit 1
    fi
    if [ -z "${GUI_BIN}" ]; then
        GUI_BIN="${DEFAULT_BIN_DIR}/plokplok"
    fi
    if [ -z "${SCREENSAVER_BIN}" ]; then
        SCREENSAVER_BIN="${DEFAULT_BIN_DIR}/plokplok-screensaver"
    fi
fi

if [ ! -f "${GUI_BIN}" ]; then
    echo "error: GUI binary not found at '${GUI_BIN}'" >&2
    exit 1
fi
if [ ! -f "${SCREENSAVER_BIN}" ]; then
    echo "error: screensaver binary not found at '${SCREENSAVER_BIN}'" >&2
    exit 1
fi

if [ -z "${SAVER_BUNDLE}" ]; then
    SAVER_BUNDLE="${OUT_DIR}/PlokPlok.saver"
fi
if [ ! -d "${SAVER_BUNDLE}" ]; then
    echo "error: PlokPlok.saver bundle not found at '${SAVER_BUNDLE}'. Run build_saver_bundle.sh first." >&2
    exit 1
fi

if [ -z "${VERSION}" ]; then
    VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "${REPO_ROOT}/Cargo.toml" | head -n 1)"
fi
if [ -z "${VERSION}" ]; then
    VERSION="0.1.0"
fi

APP_ROOT="${OUT_DIR}/PlokPlok.app"
CONTENTS_DIR="${APP_ROOT}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"
RESOURCES_DIR="${CONTENTS_DIR}/Resources"

rm -rf "${APP_ROOT}"
mkdir -p "${MACOS_DIR}" "${RESOURCES_DIR}"

cp "${GUI_BIN}" "${MACOS_DIR}/plokplok"
cp "${SCREENSAVER_BIN}" "${MACOS_DIR}/plokplok-screensaver"
chmod +x "${MACOS_DIR}/plokplok" "${MACOS_DIR}/plokplok-screensaver"

cp "${REPO_ROOT}/assets/icons/macos/PlokPlok.icns" "${RESOURCES_DIR}/PlokPlok.icns"
cp -R "${SAVER_BUNDLE}" "${RESOURCES_DIR}/PlokPlok.saver"

cat > "${CONTENTS_DIR}/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>PlokPlok</string>
    <key>CFBundleExecutable</key>
    <string>plokplok</string>
    <key>CFBundleIconFile</key>
    <string>PlokPlok.icns</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.keithponcardas.plokplok</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>PlokPlok</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.utilities</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>Copyright © Keith Poncardas. Dual-licensed under MIT OR Apache-2.0.</string>
</dict>
</plist>
EOF

if command -v plutil >/dev/null 2>&1; then
    plutil -lint "${CONTENTS_DIR}/Info.plist"
fi

if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
    echo "Codesigning PlokPlok.app components with Developer ID..."
    codesign --force --options runtime --timestamp --sign "${APPLE_SIGNING_IDENTITY}" "${RESOURCES_DIR}/PlokPlok.saver"
    codesign --force --options runtime --timestamp --sign "${APPLE_SIGNING_IDENTITY}" "${MACOS_DIR}/plokplok-screensaver"
    codesign --force --options runtime --timestamp --sign "${APPLE_SIGNING_IDENTITY}" "${MACOS_DIR}/plokplok"
    codesign --force --options runtime --timestamp --sign "${APPLE_SIGNING_IDENTITY}" "${APP_ROOT}"
else
    echo "Skipping codesign for PlokPlok.app (APPLE_SIGNING_IDENTITY not set; unsigned open-source build)."
fi

echo "Assembled macOS application bundle: ${APP_ROOT}"
