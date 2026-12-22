#!/bin/sh
# Build Chilen's .deb from a freshly staged prefix.
#
# usage: packaging/build-deb.sh <binary> <version> <deb arch> <outdir>
set -eu

binary=$1
version=$2
deb_arch=$3
outdir=$4
root=$(CDPATH= cd "$(dirname -- "$0")/.." && pwd)

work=$(mktemp -d)
trap 'rm -rf "$work"' 0

"$root/packaging/stage.sh" "$work/usr" "$binary"
mkdir -p "$work/DEBIAN"
sed -e "s/@VERSION@/$version/g" -e "s/@DEB_ARCH@/$deb_arch/g" \
    "$root/packaging/deb/control.in" > "$work/DEBIAN/control"

mkdir -p "$outdir"
dpkg-deb --build --root-owner-group "$work" "$outdir/chilen_${version}_${deb_arch}.deb"
