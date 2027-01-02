#!/bin/sh
# Package Chilen as a macOS app bundle, plus a portable zip and a DMG.
#
# usage: packaging/build-macos.sh <binary> <version> <arch> <outdir>
set -eu

binary=$1
version=$2
arch=$3
outdir=$4
root=$(CDPATH= cd "$(dirname -- "$0")/.." && pwd)
app_id=dev.tpaau.Chilen
name="chilen-$version-macos-$arch"
# App Store style versions are numeric; the pre-release label lives in the file names.
plist_version=${version%%-*}

work=$(mktemp -d)
trap 'rm -rf "$work"' 0

stage="$work/$name"
app="$stage/Chilen.app"
contents="$app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"

install -m755 "$binary" "$contents/MacOS/chilen"

source_icon="$root/packaging/icons/$app_id-1024.png"
iconset="$work/AppIcon.iconset"
mkdir -p "$iconset"
for entry in \
    "16 icon_16x16" \
    "32 icon_16x16@2x" \
    "32 icon_32x32" \
    "64 icon_32x32@2x" \
    "128 icon_128x128" \
    "256 icon_128x128@2x" \
    "256 icon_256x256" \
    "512 icon_256x256@2x" \
    "512 icon_512x512" \
    "1024 icon_512x512@2x"
do
    size=${entry%% *}
    file=${entry#* }
    sips -z "$size" "$size" "$source_icon" --out "$iconset/$file.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$contents/Resources/AppIcon.icns"

sed "s|@VERSION@|$plist_version|g" "$root/packaging/macos/Info.plist" > "$contents/Info.plist"

# Ad-hoc sign the bundle so Apple Silicon accepts it
codesign --force --sign - "$app"

install -m644 "$root/LICENSE" "$stage/LICENSE"
install -m644 "$root/README.md" "$stage/README.md"

mkdir -p "$outdir"
ditto -c -k --sequesterRsrc --keepParent "$stage" "$outdir/$name.zip"

dmg_stage="$work/dmg"
mkdir -p "$dmg_stage"
cp -R "$app" "$dmg_stage/"
ln -s /Applications "$dmg_stage/Applications"
cp "$root/LICENSE" "$root/README.md" "$dmg_stage/"
hdiutil create -volname "Chilen" -srcfolder "$dmg_stage" -ov -format UDZO \
    "$outdir/$name.dmg" >/dev/null
