# Install the PBS plugin demonstration release

This is an independent PBS 4.2.15 fork for Debian 13 amd64. The release contains
a native `proxmox-backup-server` Debian package and two signed Hello PBS plugin
versions. The server package contains the fork's API, proxy, manager, debug tools
and complete GUI, together with the original vendor package's supporting files.
Use a dedicated test machine or VM with Debian 13 or PBS 4.2; do not replace a
production backup server while evaluating this first release.

## Install the server

On Debian 13, configure the official signed PBS no-subscription repository first
as described in https://pbs.proxmox.com/docs/installation.html. An existing PBS
4.2 installation already has its dependency repositories configured.

Copy the release files to the test machine, then run as root:

```sh
sha256sum -c SHA256SUMS
apt update
apt install ./proxmox-backup-server_4.2.15-1+cormier.plugin1_amd64.deb
systemctl status proxmox-backup proxmox-backup-proxy
```

Open `https://YOUR-PBS-HOST:8007` and sign in using your test server's `root@pam`
account and operating-system password. This release contains no default password.
Use your normal certificate management for browser trust.

## Show and tell: install Hello PBS

1. Open **Configuration > Plugins > Installed Plugins**.
2. Select **Install / Update**, then choose `hello-pbs-1.0.0.pbsplugin.json`.
3. Compare the publisher fingerprint with `PUBLISHER-SHA256.txt` obtained with
   this release. Paste that exact lowercase SHA-256 value into the confirmation
   field. Approve `ui.message`, then select **Install**.
4. Select **Hello PBS**, choose **Configure**, enter your name, choose a greeting,
   change the number or checkbox, and save.
5. Choose **Enable / Disable** to enable the plugin, then **Run Action** and
   **Show my greeting**. PBS displays your configured greeting.
6. **History** shows the durable result, actor and time. API receipts also include
   the operation ID. Reloading
   PBS retains the plugin, settings, enabled state and bounded operation history.

To demonstrate updates, disable the plugin and install the signed `1.1.0` file
with the same publisher approval. **Rollback** restores the previous signed
version while disabled. **Remove** uninstalls a disabled plugin and retains its
settings for reinstallation. No backup datastore permissions are granted by
this plugin; its sole capability is rendering a text result.

When reinstalling after removal, **Discard retained settings** in the install
dialog starts from package defaults. Use this explicit option if a new package's
configuration schema is incompatible with old retained settings. It cannot reset
an installed plugin; remove the disabled plugin first.

## What this protocol supports

Protocol 1.0 is the complete signed **declarative plugin** profile: packages,
explicit publisher/capability approval, configuration, lifecycle, rollback and
bounded synchronous text actions. Plugins carry data rather than executable
code, HTML or JavaScript. The experimental Windows-agent descriptors remain on
the separate **Legacy Agent Descriptors** tab; remote-agent execution is a
different integration milestone and is not advertised by Hello PBS.

The fork package version includes `+cormier.plugin1` so it is distinguishable
from the vendor's package. A future vendor package update can replace the fork's
plugin support; upgrade the test host with a compatible fork release when
continuing this demonstration. Source commit and build information are recorded
in `build-provenance.json` and the package's plugin documentation directory.
