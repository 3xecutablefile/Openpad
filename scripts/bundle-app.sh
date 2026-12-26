#!/bin/bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

CONFIG="${CONFIG:-release}"
MAKE_DMG="${MAKE_DMG:-0}"
SIGN_IDENTITY="${SIGN_IDENTITY:--}"

mkdir -p "$ROOT/dist"

echo "Building OpenPad ($CONFIG)…"
if [[ "$CONFIG" == "release" ]]; then
  cargo build --release --bin OpenPad
  BIN="$ROOT/target/release/OpenPad"
else
  cargo build --bin OpenPad
  BIN="$ROOT/target/debug/OpenPad"
fi

APP="$ROOT/dist/OpenPad.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp "$BIN" "$APP/Contents/MacOS/OpenPad"
cp "$ROOT/Resources/Info.plist" "$APP/Contents/Info.plist"
if [[ -n "${VERSION:-}" ]]; then
  /usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString ${VERSION}" "$APP/Contents/Info.plist"
  if [[ -n "${BUILD_NUMBER:-}" ]]; then
    /usr/libexec/PlistBuddy -c "Set :CFBundleVersion ${BUILD_NUMBER}" "$APP/Contents/Info.plist"
  fi
fi

ICONSET="$ROOT/dist/AppIcon.iconset"
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
for size in 16 32 64 128 256 512; do
  sips -z "$size" "$size" "$ROOT/Resources/AppIcon.png" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" "$ROOT/Resources/AppIcon.png" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

codesign --force --deep --sign "$SIGN_IDENTITY" "$APP"
echo "Built $APP"

detach_openpad_volumes() {
  local line device
  while IFS= read -r line; do
    device="${line%% *}"
    if [[ -n "$device" ]]; then
      hdiutil detach "$device" -quiet >/dev/null 2>&1 || hdiutil detach "$device" -force -quiet >/dev/null 2>&1 || true
    fi
  done < <(hdiutil info | awk '/\/Volumes\/OpenPad/ { print $1 }')
}

if [[ "$MAKE_DMG" == "1" ]]; then
  DMG="$ROOT/dist/OpenPad.dmg"
  ZIP="$ROOT/dist/OpenPad.app.zip"
  SUMS="$ROOT/dist/SHA256SUMS.txt"
  STAGE="$ROOT/dist/dmg-stage"

  rm -f "$DMG" "$ZIP" "$SUMS"
  rm -rf "$STAGE"
  mkdir -p "$STAGE"
  cp -R "$APP" "$STAGE/OpenPad.app"
  ln -s /Applications "$STAGE/Applications"

  detach_openpad_volumes

  created=0
  for attempt in 1 2 3; do
    if hdiutil create \
      -volname "OpenPad" \
      -srcfolder "$STAGE" \
      -ov \
      -fs HFS+ \
      -format UDZO \
      -imagekey zlib-level=9 \
      -quiet \
      "$DMG"; then
      created=1
      break
    fi
    echo "hdiutil create failed (attempt ${attempt}/3); retrying…" >&2
    detach_openpad_volumes
    sleep 2
  done

  rm -rf "$STAGE"

  if [[ "$created" != "1" || ! -f "$DMG" ]]; then
    echo "Failed to create $DMG" >&2
    exit 1
  fi
  echo "Built $DMG"

  ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP"
  echo "Built $ZIP"

  (
    cd "$ROOT/dist"
    shasum -a 256 OpenPad.dmg OpenPad.app.zip > SHA256SUMS.txt
  )
  echo "Wrote $SUMS"
fi

test -d "$APP"
test -x "$APP/Contents/MacOS/OpenPad"
if [[ "$MAKE_DMG" == "1" ]]; then
  test -f "$ROOT/dist/OpenPad.dmg"
  test -f "$ROOT/dist/OpenPad.app.zip"
  test -f "$ROOT/dist/SHA256SUMS.txt"
fi
