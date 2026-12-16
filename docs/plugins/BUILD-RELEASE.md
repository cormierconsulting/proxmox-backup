# Build and qualify the demonstration release

Use a disposable Debian 13 amd64 VM/container, not a serving PBS host. Configure
the signed Proxmox `devel` and `pbs-no-subscription` Trixie repositories using
the official archive key. The manual `plugin-release.yml` workflow contains the
exact repository setup and provides a complete build/installation example.
PBS requires `/run` on tmpfs. A normally booted Debian VM provides this; for a
container use `--tmpfs /run:rw,nosuid,nodev,mode=755`, as in the workflow.

```sh
git clone --branch codex/plugin-protocol --single-branch https://github.com/cormierconsulting/proxmox-backup.git
cd proxmox-backup
export PBS_BUILD_SOURCE="$PWD"
bash scripts/prepare-plugin-build.sh
umask 077
mkdir -p /private-signing
openssl genpkey -algorithm ED25519 -out /private-signing/hello-pbs.pem
export PBS_PLUGIN_SIGNING_KEY=/private-signing/hello-pbs.pem
export PBS_RELEASE_DIR=/release
bash scripts/build-plugin-release.sh
```

The native build uses the packaged Debian/Proxmox Rust dependencies. The release
script retrieves the exact official server base package, replaces the API, proxy,
manager/debug binaries and complete GUI with the fork build, recalculates native
dependencies, updates package checksums/version, and includes protocol docs. It
does not rebuild unrelated vendor clients, firmware or documentation assets.
`BUILD-DEPENDENCIES.txt` records the native package versions used.
`build-provenance.json` records `source_commit` for the binaries/GUI and
`packaging_commit` for the package recipe. They normally match. A packaging-only
revision may reuse the same reviewed binaries with `REPOID` set to their source
SHA and `PBS_PACKAGING_COMMIT` set to the recipe SHA, after verifying that Rust
sources, Cargo manifests and `www` are unchanged between those commits.

Only in the disposable test environment, install and run qualification:

```sh
apt-get install -y /release/*.deb
touch /etc/pbs-plugin-lab
PBS_PLUGIN_LAB=1 PBS_LAB_HOST="$(hostname)" python3 scripts/test-plugin-install.py
cd /release
sha256sum installation-test-report.json >> SHA256SUMS
```

The test creates temporary lab users/passwords, starts the installed daemons,
tests native TLS/authentication and the package lifecycle, restarts the daemons,
then stops them. Supply a lab hostname resolving to the machine and matching its
generated PBS certificate. The test is intended for a fresh isolated root/container
and refuses to run without the explicit lab marker/flag or when datastores are
configured. It does not disable TLS checks.

Publish a candidate only when `installation-test-report.json` says `passed`,
its source SHA matches `build-provenance.json` and the native version response,
its packaging SHA matches the installed `PACKAGING-COMMIT` file,
and relevant code/security reviews and CI pass. Upload only `/release` files;
never upload private signing keys. Preserve the same external signing key for
compatible updates. The manual workflow's ephemeral key is suitable for its
two-version demo, not a persistent publisher identity across workflow runs.
