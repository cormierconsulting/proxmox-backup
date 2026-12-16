# Hello PBS show and tell

Hello PBS is the reference Plugin Protocol 1.0 package. It declares four typed
settings (name, greeting, integer and checkbox) and one `ui.message` action.
The plugin file contains signed data; the PBS host provides its configuration
form, lifecycle and bounded action interpreter.

## Install the deployable candidate

Use a dedicated Debian 13 amd64/PBS 4.2 test machine. Follow the release's
`INSTALL.md` and verify `SHA256SUMS`, then install:

[Download the server and signed example packages](https://github.com/cormierconsulting/proxmox-backup/releases/tag/v4.2.15-plugin.1).

```sh
apt install ./proxmox-backup-server_4.2.15-1+cormier.plugin1_amd64.deb
```

The full [installation guide](https://github.com/cormierconsulting/proxmox-backup/blob/codex/plugin-protocol/docs/plugins/INSTALL-DEMO.md)
includes repository prerequisites and login instructions. The package contains
the fork's native API, proxy, manager and debug binaries and complete GUI, using
the vendor server package's supporting files and verified native dependencies.

## Demonstrate the plugin

1. Open PBS on port 8007, sign in, and choose **Configuration > Plugins > Installed Plugins**.
2. **Install / Update** `hello-pbs-1.0.0.pbsplugin.json`.
3. Compare and enter the fingerprint from `PUBLISHER-SHA256.txt`. Approve
   `ui.message`, then install. Hello PBS appears **disabled**.
4. **Configure** your name, greeting, favorite number and checkbox. Save.
5. Enable the plugin. **Run Action > Show my greeting** displays your message.
6. Check **History**, refresh, or restart the lab server: configuration and
   the recorded action survive.
7. Disable, install `hello-pbs-1.1.0.pbsplugin.json`, then demonstrate **Rollback**.
8. Remove and reinstall to demonstrate retained settings, or explicitly discard
   configuration in the removal dialog to start again with defaults.
   The install dialog also offers **Discard retained settings** for an uninstalled
   plugin, including when an old schema prevents normal reinstallation.

## Author another plugin

Copy `plugins/hello-pbs/manifest.json`, give it a different ID, edit its fields
and message template, and sign it with `scripts/sign-plugin.py` using your own
external Ed25519 key. Follow the [1.0 contract](Plugin-Protocol-1.0).

## Qualification evidence

Each candidate includes `build-provenance.json`, `BUILD-DEPENDENCIES.txt`,
`installation-test-report.json` and `SHA256SUMS`. The live installed-server test
covers native TLS/authentication, signature/publisher/grant rejection, typed
configuration, disabled actions, durable retries, restart, audit-only permissions,
update, rollback, removal and reinstallation. The report identifies the exact
source commit tested; portable or mocked tests alone do not qualify a candidate.
