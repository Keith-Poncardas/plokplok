#!/usr/bin/env sh
# Builds a branded macOS .pkg installer delivering PlokPlok.app (/Applications)
# and PlokPlok.saver (/Library/Screen Savers) via pkgbuild + productbuild.
# Usage:
#   ./scripts/macos/build_pkg.sh [--app <path>] [--saver <path>] [--version <ver>] [--arch universal] [--out target/macos-installer]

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
WORK_DIR="${OUT_DIR}/pkg-work"
FINAL_PKG="${OUT_DIR}/PlokPlok-${VERSION}-macos-${ARCH}.pkg"
UNSIGNED_PKG="${WORK_DIR}/PlokPlok-unsigned.pkg"

cleanup() {
    rm -rf "${WORK_DIR}"
}
trap cleanup EXIT

rm -rf "${WORK_DIR}" "${FINAL_PKG}"
mkdir -p "${WORK_DIR}/app-root" "${WORK_DIR}/saver-root" "${WORK_DIR}/components" "${WORK_DIR}/resources"

cp -R "${APP_PATH}" "${WORK_DIR}/app-root/PlokPlok.app"
cp -R "${SAVER_PATH}" "${WORK_DIR}/saver-root/PlokPlok.saver"

cat > "${WORK_DIR}/app-component.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<array>
    <dict>
        <key>BundleHasStrictIdentifier</key>
        <true/>
        <key>BundleIsRelocatable</key>
        <false/>
        <key>BundleIsVersionChecked</key>
        <true/>
        <key>BundleOverwriteAction</key>
        <string>upgrade</string>
        <key>RootRelativeBundlePath</key>
        <string>PlokPlok.app</string>
    </dict>
</array>
</plist>
EOF

cat > "${WORK_DIR}/saver-component.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<array>
    <dict>
        <key>BundleHasStrictIdentifier</key>
        <true/>
        <key>BundleIsRelocatable</key>
        <false/>
        <key>BundleIsVersionChecked</key>
        <true/>
        <key>BundleOverwriteAction</key>
        <string>upgrade</string>
        <key>RootRelativeBundlePath</key>
        <string>PlokPlok.saver</string>
    </dict>
</array>
</plist>
EOF

pkgbuild \
    --root "${WORK_DIR}/app-root" \
    --component-plist "${WORK_DIR}/app-component.plist" \
    --identifier "io.github.keithponcardas.plokplok.app" \
    --version "${VERSION}" \
    --install-location "/Applications" \
    "${WORK_DIR}/components/plokplok-app.pkg"

pkgbuild \
    --root "${WORK_DIR}/saver-root" \
    --component-plist "${WORK_DIR}/saver-component.plist" \
    --identifier "io.github.keithponcardas.plokplok.saver" \
    --version "${VERSION}" \
    --install-location "/Library/Screen Savers" \
    "${WORK_DIR}/components/plokplok-saver.pkg"

cp "${REPO_ROOT}/packaging/macos/welcome.html" "${WORK_DIR}/resources/welcome.html"
cp "${REPO_ROOT}/packaging/macos/conclusion.html" "${WORK_DIR}/resources/conclusion.html"
cp "${REPO_ROOT}/LICENSE-MIT" "${WORK_DIR}/resources/LICENSE.txt"

sed "s/@VERSION@/${VERSION}/g" "${REPO_ROOT}/packaging/macos/distribution.xml" > "${WORK_DIR}/distribution.xml"

productbuild \
    --distribution "${WORK_DIR}/distribution.xml" \
    --package-path "${WORK_DIR}/components" \
    --resources "${WORK_DIR}/resources" \
    "${UNSIGNED_PKG}"

if [ -n "${APPLE_INSTALLER_IDENTITY:-}" ]; then
    echo "Signing ${FINAL_PKG} with Developer ID Installer certificate..."
    productsign --sign "${APPLE_INSTALLER_IDENTITY}" "${UNSIGNED_PKG}" "${FINAL_PKG}"
else
    echo "Skipping productsign for PKG (APPLE_INSTALLER_IDENTITY not set; unsigned open-source build)."
    cp "${UNSIGNED_PKG}" "${FINAL_PKG}"
fi

if [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_APP_SPECIFIC_PASSWORD:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ] && [ -n "${APPLE_INSTALLER_IDENTITY:-}" ]; then
    echo "Submitting ${FINAL_PKG} for Apple notarization..."
    xcrun notarytool submit "${FINAL_PKG}" \
        --apple-id "${APPLE_ID}" \
        --password "${APPLE_APP_SPECIFIC_PASSWORD}" \
        --team-id "${APPLE_TEAM_ID}" \
        --wait
    xcrun stapler staple "${FINAL_PKG}"
else
    echo "Skipping Apple notarization for PKG (Apple installer signing/notarization credentials not set)."
fi

echo "Built macOS installer package: ${FINAL_PKG}"
