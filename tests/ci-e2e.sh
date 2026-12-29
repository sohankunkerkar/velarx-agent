#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# The end to end tests on a fresh Fedora machine, as CI starts one:
#
#   tests/ci-e2e.sh setup    # the packages, the toolchain and gVisor
#   tests/ci-e2e.sh velarx   # velarx, at the commit of Cargo.toml
#   tests/ci-e2e.sh test     # make test-e2e; a test that is skipped fails
#
# velarx goes to $VELARX_BIN and gVisor to $GVISOR.
set -euo pipefail
cd "$(dirname "$0")/.."
VELARX_BIN=${VELARX_BIN:-/var/tmp/velarx-bin}
GVISOR=${GVISOR:-/var/tmp/gvisor}
gvisor=release-20261224.0
gvisor_x86_64=be511e7dd51b981c9510ffe35afc4978c2ebd1fd6777c56eac3d6435e988a3cb
gvisor_aarch64=3df13328996a10d7c1a33ff1c51f42ed27886e24ed1213e1833f95114565332d
rust_env () {
    # shellcheck source=/dev/null
    [ ! -f ~/.cargo/env ] || . ~/.cargo/env
}
rust_env

case ${1:-} in
setup)
    sudo dnf -y -q install gcc make pkgconf-pkg-config libzstd-devel sqlite-devel openssl-devel \
        git crun passt rustup bats curl python3 tar bzip2
    sudo dnf -y -q upgrade --refresh crun passt
    command -v rustup > /dev/null || rustup-init -y -q --default-toolchain none
    rust_env
    rustup toolchain install
    rustup target add "$(uname -m)-unknown-linux-musl"
    mkdir -p "$GVISOR"
    tarball=$(mktemp)
    sum=gvisor_$(uname -m)
    curl -fsSL -o "$tarball" "https://github.com/google/gvisor/releases/download/$gvisor/gvisor-$(uname -m).tar.bz2"
    echo "${!sum}  $tarball" | sha256sum -c --quiet
    tar -C "$GVISOR" -xjf "$tarball"
    rm "$tarball"
    find "$GVISOR" -name runsc -type f
    ;;
velarx)
    src=$(mktemp -d /var/tmp/velarx-src.XXXXXX)
    trap 'rm -rf "$src"' EXIT
    rev=$(sed -n 's/^velarx-base = .*\(rev\|branch\) = "\([^"]*\)".*/\2/p' Cargo.toml)
    git clone -q --filter=blob:none https://github.com/velarx-project/velarx "$src"
    git -C "$src" checkout -q "$rev"
    (cd "$src" && rustup toolchain install && make build-shared PROFILE=debug)
    mkdir -p "$VELARX_BIN"
    cp "$src"/target/debug/velarx{,-dir,-monitor} "$VELARX_BIN/"
    ;;
test)
    runsc=$(find "$GVISOR" -name runsc -type f)
    flags=--locked
    # (make velarx-main: Cargo.lock has another commit)
    ! grep -q '^velarx-base = .*branch = ' Cargo.toml || flags=
    PATH=$PATH:$(dirname "$runsc") make test-e2e CARGOFLAGS="$flags" VELARX_BINDIR="$VELARX_BIN" | tee /var/tmp/e2e.log
    if grep '^ok .* # skip' /var/tmp/e2e.log; then
        echo "tests were skipped" >&2
        exit 1
    fi
    ;;
*)
    sed -n '3,9s/^# \{0,1\}//p' "$0" >&2
    exit 2
    ;;
esac
