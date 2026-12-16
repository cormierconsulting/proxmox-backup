# Plugin management from PBS

Open **Configuration > Plugins > Installed Plugins**. This native PBS page
manages protocol 1.0 signed declarative packages:

- **Install / Update:** choose a `.pbsplugin.json` file, independently confirm
  the publisher's SHA-256 fingerprint and approve `ui.message`. New plugins start
  disabled. Updates require a disabled plugin and the same publisher key.
- **Configure:** native string, integer, boolean and enum controls generated
  from the manifest. Disable before changing settings.
- **Enable / Disable:** controls action availability.
- **Run Action:** choose a declared action and display its escaped text result.
- **History:** the last eight durable action receipts, including actor and time.
- **Rollback:** restore the preceding verified version while disabled.
- **Remove:** uninstall while disabled; configuration is retained unless the
  operator explicitly clears the retention checkbox.

The [Hello PBS guide](Hello-PBS) walks through the full demonstration.
The [protocol specification](Plugin-Protocol-1.0) documents all fields, limits,
permissions and API methods at `/api2/json/config/plugin-packages`.

Persistence uses `/etc/proxmox-backup/plugin-packages.json`, native privileged
atomic writes, an exclusive lock and required SHA-256 concurrency digests. No
secrets or executable payloads are accepted by this runtime.

## Legacy agent inventory

The separate **Legacy Agent Descriptors** tab preserves the original protocol
0.1 inventory at `/api2/json/config/plugins`. Its entries remain `registered`.
It does not deploy Windows services, enroll agents or dispatch agent operations.
Do not confuse that experimental inventory with an enabled protocol 1.0 plugin.
