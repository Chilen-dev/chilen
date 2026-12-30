#!/bin/sh
# Build Chilen's .rpm. The spec copies whatever stage.sh produced, so this only
# has to pass the stage directory and the version along.
#
# usage: packaging/build-rpm.sh <binary> <version> <outdir>
set -eu

binary=$1
version=$2
outdir=$3
root=$(CDPATH= cd "$(dirname -- "$0")/.." && pwd)

# A hyphen is illegal in an RPM Version tag, so the suffix becomes `~nightly`.
# rpm sorts `~` before a plain version, matching SemVer pre-release order.
case "$version" in
  *-*) version=$(printf '%s' "$version" | sed 's/-/~/') ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' 0

stage="$work/stage"
"$root/packaging/stage.sh" "$stage/usr" "$binary"
mkdir -p "$work/BUILD" "$work/RPMS" "$work/SOURCES" "$work/SPECS" "$work/SRPMS"

rpmbuild -bb "$root/packaging/rpm/chilen.spec" \
    --define "_topdir $work" \
    --define "chilen_version $version" \
    --define "chilen_stage $stage"

mkdir -p "$outdir"
find "$work/RPMS" -name '*.rpm' -exec cp {} "$outdir/" \;
