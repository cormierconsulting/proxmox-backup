#!/bin/bash
# Native Debian 13 build; use a disposable builder with the documented Proxmox dependencies.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
revision=${REPOID:-$(git rev-parse HEAD)}
[[ "$revision" =~ ^[0-9a-f]{40}$ ]] || { echo 'REPOID must be the exact source commit SHA' >&2; exit 1; }
export REPOID="$revision"
packaging_revision=${PBS_PACKAGING_COMMIT:-$revision}
[[ "$packaging_revision" =~ ^[0-9a-f]{40}$ ]] || { echo 'PBS_PACKAGING_COMMIT must be the exact packaging source SHA' >&2; exit 1; }
version=4.2.15-1+cormier.plugin1
out=${PBS_RELEASE_DIR:-/release}
mkdir -p "$out"
cargo build --offline --release --bin proxmox-backup-api --bin proxmox-backup-proxy --bin proxmox-backup-manager --bin proxmox-backup-debug
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
cd "$stage"
apt-get download proxmox-backup-server=4.2.15-1
dpkg-deb --raw-extract proxmox-backup-server_4.2.15-1_amd64.deb package
for binary in proxmox-backup-api proxmox-backup-proxy; do
    install -m755 "$root/target/release/$binary" "package/usr/lib/x86_64-linux-gnu/proxmox-backup/$binary"
done
for binary in proxmox-backup-manager proxmox-backup-debug; do
    install -m755 "$root/target/release/$binary" "package/usr/sbin/$binary"
done
# Retain the vendor's generated help index; rebuild every GUI source in Makefile order.
python3 - "$root" "$stage/package" "$revision" <<'PY'
import pathlib, subprocess, sys
root, package = map(pathlib.Path, sys.argv[1:3])
gui = package / 'usr/share/javascript/proxmox-backup/js/proxmox-backup-gui.js'
original = gui.read_text()
marker = original.index("Ext.define(")
help_index = original[:marker]
sources = subprocess.check_output(['make', '-s', '-C', str(root/'www'), '--eval=print-jssrc: ; @echo $(JSSRC)', 'print-jssrc'], text=True).split()
gui.write_text(help_index + '\n' + '\n'.join((root/'www'/source).read_text() for source in sources))
index = package / 'usr/share/javascript/proxmox-backup/index.hbs'
html = index.read_text()
marker = 'src="/js/proxmox-backup-gui.js"'
if html.count(marker) != 1:
    raise SystemExit('Could not identify the PBS GUI script for cache invalidation')
index.write_text(html.replace(marker, 'src="/js/proxmox-backup-gui.js?plugin-build=' + sys.argv[3] + '"'))
PY
sed -i "s/^Version: .*/Version: $version/" package/DEBIAN/control
cd "$root"
dependencies=$(dpkg-shlibdeps -O -e"$stage/package/usr/lib/x86_64-linux-gnu/proxmox-backup/proxmox-backup-api" -e"$stage/package/usr/lib/x86_64-linux-gnu/proxmox-backup/proxmox-backup-proxy" -e"$stage/package/usr/sbin/proxmox-backup-manager" -e"$stage/package/usr/sbin/proxmox-backup-debug" | sed -n 's/^shlibs:Depends=//p')
python3 - "$stage/package/DEBIAN/control" "$dependencies" <<'PY'
import pathlib, re, sys
control = pathlib.Path(sys.argv[1])
text = control.read_text()
def update(match):
    original = re.sub(r'\n[ \t]+', ' ', match.group(1)).strip()
    dependencies = dict.fromkeys(item.strip() for item in (original + ', ' + sys.argv[2]).split(',') if item.strip())
    return 'Depends: ' + ', '.join(dependencies)
text, count = re.subn(r'^Depends:([^\n]*(?:\n[ \t]+[^\n]*)*)', update, text, flags=re.M)
if count != 1:
    raise SystemExit('Could not update native runtime dependencies')
control.write_text(text.rstrip('\n') + '\nX-Cormier-Plugin-Protocol: 1.0\n')
PY
cd "$stage"
mkdir -p package/usr/share/doc/proxmox-backup/plugin-protocol
cp "$root"/docs/wiki/*.md package/usr/share/doc/proxmox-backup/plugin-protocol/
printf '%s\n' "$revision" > package/usr/share/doc/proxmox-backup/plugin-protocol/SOURCE-COMMIT
printf '%s\n' "$packaging_revision" > package/usr/share/doc/proxmox-backup/plugin-protocol/PACKAGING-COMMIT
# dpkg's control format needs literal path names, not md5sum's backslash escaping.
python3 - "$stage/package" <<'PY'
import hashlib, pathlib, sys
root = pathlib.Path(sys.argv[1])
files = sorted(path for base in ('usr', 'etc') for path in (root/base).rglob('*') if path.is_file() and not path.is_symlink())
with (root/'DEBIAN/md5sums').open('w') as output:
    for path in files:
        relative = str(path.relative_to(root))
        if '\n' in relative or '\r' in relative:
            raise SystemExit('A package path cannot be represented in dpkg md5sums')
        output.write(hashlib.md5(path.read_bytes()).hexdigest() + '  ' + relative + '\n')
PY
dpkg-deb --root-owner-group --build package "$out/proxmox-backup-server_${version}_amd64.deb"
signing=${PBS_PLUGIN_SIGNING_KEY:?Set PBS_PLUGIN_SIGNING_KEY to an external Ed25519 private key}
python3 "$root/scripts/sign-plugin.py" "$root/plugins/hello-pbs/manifest.json" "$signing" "$out/hello-pbs-1.0.0.pbsplugin.json" > "$out/PUBLISHER-SHA256.txt"
python3 "$root/scripts/sign-plugin.py" "$root/plugins/hello-pbs/manifest.json" "$signing" "$out/hello-pbs-1.1.0.pbsplugin.json" --version 1.1.0 > /dev/null
cp "$root/docs/plugins/INSTALL-DEMO.md" "$out/INSTALL.md"
printf '{"source_commit":"%s","packaging_commit":"%s","package_version":"%s","protocol":"1.0","architecture":"amd64","distribution":"debian-13"}\n' "$revision" "$packaging_revision" "$version" > "$out/build-provenance.json"
dpkg-query -W -f='${Package}\t${Version}\n' > "$out/BUILD-DEPENDENCIES.txt"
(cd "$out" && sha256sum *.deb *.pbsplugin.json PUBLISHER-SHA256.txt INSTALL.md build-provenance.json BUILD-DEPENDENCIES.txt > SHA256SUMS)
chmod 644 "$out"/*
echo "Release artifacts: $out"
