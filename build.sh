#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
APP_NAME="${APP_NAME:-mVECTOR}"
BUNDLE_ID="${BUNDLE_ID:-fr.stephan.mvector}"
OUT_DIR="${OUT_DIR:-$HOME/Applications/Applications Personnelles}"
SIGN_SCRIPT="/Volumes/OWC 6To/TAF/DEV/_TOOLS/sign_app.sh"

cd "$ROOT"
cargo build --offline -p mvector-app --release

APP_BUNDLE="$ROOT/dist/${APP_NAME}.app"
rm -rf "$APP_BUNDLE"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"

cp "$ROOT/target/release/mvector-app" "$APP_BUNDLE/Contents/MacOS/mVECTOR"
cp "$ROOT/assets/AppIcon.icns" "$APP_BUNDLE/Contents/Resources/AppIcon.icns"

VERSION="$(awk -F'"' '/^version =/{print $2; exit}' "$ROOT/Cargo.toml")"

cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>${APP_NAME}</string>
  <key>CFBundleDisplayName</key><string>${APP_NAME}</string>
  <key>CFBundleIdentifier</key><string>${BUNDLE_ID}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>mVECTOR</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

if [ -x "$SIGN_SCRIPT" ]; then
  "$SIGN_SCRIPT" "$APP_BUNDLE" --icon "$ROOT/assets/AppIcon.icns"
fi

mkdir -p "$OUT_DIR"
DEST="$OUT_DIR/${APP_NAME}.app"
if [ "$APP_BUNDLE" != "$DEST" ]; then
  rm -rf "$DEST"
  cp -R "$APP_BUNDLE" "$DEST"
fi
echo "Installé : $DEST"
