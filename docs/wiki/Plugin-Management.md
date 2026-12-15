# Management from PBS

## Implemented UI

Open **Configuration > Plugins**. Install Descriptor accepts manifest JSON,
an agent HTTPS origin and a certificate SHA-256 pin. Configure changes the origin
and pin. Remove deletes the registration only. Refresh reloads configuration.
All entries explicitly show `registered`; there is no activation control yet.
This initial form is intended for developers. Catalog selection and schema-driven
plugin configuration replace manual JSON in the installation milestone.

The first example is `docs/plugins/examples/pbsgui.json`. Its capabilities
describe the planned adapter. No requests are sent to the registered endpoint.

## Implemented API

All routes are under `/api2/json/config/plugins`, authenticated through PBS.

| Method | Permission | Parameters / response |
| --- | --- | --- |
| GET | Sys.Audit on `/` | Registered descriptors in `data`, SHA-256 `digest` |
| POST | Sys.Modify on `/`, protected | `registration` JSON string, required `digest`, `replace` boolean (default false) |
| DELETE | Sys.Modify on `/`, protected | `id`, required `digest` |

Read the current digest before every mutation. Updates reject stale digests,
duplicate installs, nonexistent replacement targets and malformed descriptors.
POST with `replace=true` updates a registration; it does not deploy software.
Maximum 128 registrations. Storage is `/etc/proxmox-backup/plugins.json`, using
PBS privileged atomic configuration replacement, a dedicated lock file and no
credentials. Include this file in PBS configuration backups.

## Planned UI

Catalog with publisher/signature/compatibility details; installation and upgrade
tasks; agent enrollment and certificate rotation; schema-rendered configuration;
job and schedule management; restore wizard; capability approval; health, logs,
notifications and plugin version history. Use native PBS components and routes,
not embedded untrusted plugin HTML or cross-origin administrator sessions.
