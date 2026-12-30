#!/bin/sh
# Build a throwaway package with each packaging script inside a distro container and
# install the result, so the scripts are proven before CI runs them.
#
# usage: packaging/test.sh    (CONTAINER_ENGINE=docker to use docker instead)
set -eu

root=$(CDPATH= cd "$(dirname -- "$0")/.." && pwd)
engine=${CONTAINER_ENGINE:-podman}
out=packaging/.selftest

cd "$root"
rm -rf "$out"
mkdir -p "$out"
printf '#!/bin/sh\nexit 0\n' > "$out/stub"
chmod +x "$out/stub"

# Container blocks run with the repo mounted at /src.
run() {
    "$engine" run --rm -v "$root:/src:z" -w /src "$1" sh -c "$2"
}

echo "== tar =="
./packaging/build-tar.sh "$out/stub" 1.1.0-nightly x86_64 "$out"
tar -tJf "$out/chilen-1.1.0-nightly-linux-x86_64.tar.xz" | grep -q "bin/chilen$"

deb_block=$(cat <<'EOF'
set -eu
export DEBIAN_FRONTEND=noninteractive
arch=$(dpkg --print-architecture)
./packaging/build-deb.sh packaging/.selftest/stub 1.1.0-nightly "$arch" packaging/.selftest
apt-get update -qq
# deb/rpm can't take a hyphen in the version, so build-deb.sh rewrites it to `~`.
apt-get install -y -qq "./packaging/.selftest/chilen_1.1.0~nightly_${arch}.deb"
apt-get install -y -qq desktop-file-utils
test -x /usr/bin/chilen
test -f /usr/share/applications/dev.tpaau.Chilen.desktop
dpkg -L chilen | sort
desktop-file-validate packaging/linux/dev.tpaau.Chilen.desktop
EOF
)

echo "== deb (ubuntu:24.04) =="
run ubuntu:24.04 "$deb_block"

rpm_block=$(cat <<'EOF'
set -eu
dnf -y install rpm-build
./packaging/build-rpm.sh packaging/.selftest/stub 1.1.0-nightly packaging/.selftest
pkg=$(ls packaging/.selftest/chilen-1.1.0~nightly-*.rpm)
rpm -qp --requires "$pkg"
rpm -qp --list "$pkg"
dnf -y install "./$pkg"
test -x /usr/bin/chilen
test -f /usr/share/metainfo/dev.tpaau.Chilen.metainfo.xml
rpm -q --requires chilen | grep -q alsa-lib
dnf -y install desktop-file-utils appstream
desktop-file-validate packaging/linux/dev.tpaau.Chilen.desktop
appstreamcli validate --no-net packaging/linux/dev.tpaau.Chilen.metainfo.xml
EOF
)

echo "== rpm (fedora:latest) =="
run fedora:latest "$rpm_block"

echo "all packaging tests passed"
