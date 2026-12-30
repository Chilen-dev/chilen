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

# dpkg splits at the first hyphen: 1.1.0-nightly would become upstream 1.1.0
# plus revision `nightly`. `~` keeps the whole string as the upstream version
# (and sorts before a plain version, like SemVer pre-releases do).
case "$version" in
  *-*) version=$(printf '%s' "$version" | sed 's/-/~/') ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' 0

"$root/packaging/stage.sh" "$work/usr" "$binary"
mkdir -p "$work/DEBIAN"
sed -e "s/@VERSION@/$version/g" -e "s/@DEB_ARCH@/$deb_arch/g" \
    "$root/packaging/deb/control.in" > "$work/DEBIAN/control"

mkdir -p "$outdir"
dpkg-deb --build --root-owner-group "$work" "$outdir/chilen_${version}_${deb_arch}.deb"
