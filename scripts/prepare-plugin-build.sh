#!/bin/bash
# Run inside the disposable Debian 13 build root, never on a production PBS host.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends devscripts equivs build-essential pkg-config ca-certificates curl git jq clang
cd "${PBS_BUILD_SOURCE:-/src}"
mk-build-deps --install --remove --build-profiles nodoc --tool 'apt-get -y --no-install-recommends' debian/control
apt-get install -y --no-install-recommends proxmox-backup-server=4.2.15-1 iproute2
