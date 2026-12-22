#!/bin/sh
# Package Chilen as a portable tar.xz that unpacks into its own directory.
#
# usage: packaging/build-tar.sh <binary> <version> <arch> <outdir>
set -eu

binary=$1
version=$2
arch=$3
outdir=$4
root=$(CDPATH= cd "$(dirname -- "$0")/.." && pwd)
name="chilen-$version-linux-$arch"

work=$(mktemp -d)
trap 'rm -rf "$work"' 0

"$root/packaging/stage.sh" "$work/$name" "$binary"
mkdir -p "$outdir"
tar -C "$work" -cJf "$outdir/$name.tar.xz" "$name"
