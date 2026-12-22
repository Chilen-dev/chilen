#!/bin/sh
# Stage Chilen's installed files into a prefix that stands in for /usr.
#
# usage: packaging/stage.sh <prefix> <binary>
set -eu

prefix=$1
binary=$2
root=$(CDPATH= cd "$(dirname -- "$0")/.." && pwd)
app_id=dev.tpaau.Chilen

install -Dm755 "$binary" "$prefix/bin/chilen"
install -Dm644 "$root/packaging/linux/$app_id.desktop" \
    "$prefix/share/applications/$app_id.desktop"
install -Dm644 "$root/packaging/icons/$app_id.svg" \
    "$prefix/share/icons/hicolor/scalable/apps/$app_id.svg"
install -Dm644 "$root/packaging/linux/$app_id.metainfo.xml" \
    "$prefix/share/metainfo/$app_id.metainfo.xml"
install -Dm644 "$root/LICENSE" "$prefix/share/doc/chilen/LICENSE"
install -Dm644 "$root/README.md" "$prefix/share/doc/chilen/README.md"
