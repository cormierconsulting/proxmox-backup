# Development status

## Protocol 1.0 example release

The supported runtime is now signed declarative packages. Hello PBS demonstrates
installation, publisher/capability approval, native typed configuration,
enable/disable, bounded text actions, durable receipts, compatible update,
rollback and removal/reinstallation. The legacy remote-agent 0.1 API remains a
separate experimental inventory; Windows adapter execution is a later milestone,
as selected for this release.

The Debian 13 amd64 candidate package is version
`4.2.15-1+cormier.plugin1`. It rebuilds the fork's API, proxy, manager and debug
binaries and complete GUI, and retains the vendor package's supporting files.
Native shared-library dependencies are recalculated for the rebuilt binaries.
The release includes signed Hello PBS 1.0.0 and 1.1.0 artifacts, publisher
fingerprint, checksums, build/dependency provenance and an installed-server report.

## Qualification gates

A candidate is publishable only when its native build succeeds, its installed
HTTPS API passes `scripts/test-plugin-install.py`, and the report's source SHA
matches the installed `/version` response.
The package must also pass `dpkg --verify`; packaging-only recipe revisions are
recorded independently in `packaging_commit` and the installed `PACKAGING-COMMIT`.
The report records signature tamper, wrong publisher, missing capability approval, native authentication/CSRF,
audit-only access, typed settings, disabled actions, replay, concurrency conflicts,
restart persistence, signed update, rollback and retained configuration.

Portable lifecycle tests, JSON Schema conformance, real OpenSSL signature tests,
API macro/protected-method smoke tests and UI escaping/concurrency tests complement
the installed-server checks. These do not certify real production backup/restore,
load, upgrades from other PBS major versions or Windows SQL/VSS agent operation.
No production deployment is part of this example release.

## Source and maintenance

The framework branch is `codex/plugin-protocol`, based on an exact source snapshot
of official PBS 4.2.15 commit `c400b4940e640c59815eb120f2eeaee7e97515b6`.
`UPSTREAM.md` records the snapshot provenance and GitHub history-size restriction.
The first Windows integration branch started from pbsgui development commit
`f65934451caa6c80998a2545042ef538af6607d5` and remains separate.

Wiki pages are maintained in `docs/wiki` and published after source changes.
Build recipes are `scripts/prepare-plugin-build.sh` and
`scripts/build-plugin-release.sh`; the manual GitHub workflow reproduces the
native package and installed lifecycle test in a disposable Debian container.
Signing keys stay outside both source and release assets.
