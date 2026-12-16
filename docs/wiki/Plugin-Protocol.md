# Plugin protocol 0.1 (draft)

## Architecture

PBS owns the UI, catalog, trust policy, permission decisions, configuration and
task records. Plugins describe functionality using data. Backup execution stays
in an isolated agent service on the source host. No shared libraries, arbitrary
JavaScript, PowerShell or shell installer hooks are loaded into PBS.

The first runtime is `remote-agent`. Local subprocess/container runtimes are
reserved for later specification. The existing PBS data plane remains intact:
agents use scoped PBS datastore credentials to transfer backup chunks directly.

## Manifest (implemented)

`docs/plugins/manifest.schema.json` defines the JSON contract; Rust validation
in `pbs-plugin-protocol` is authoritative at registration. Unknown properties,
unknown capabilities and unsupported protocol/runtime values are rejected.
Manifest input is limited to 16 KiB by the registration API.

| Field | Rule |
| --- | --- |
| protocol | Exact string `0.1`; no implicit version fallback |
| id | Lowercase reverse domain identifier, 3–80 bytes, no path separators |
| name | Nonblank display text, at most 120 Unicode characters, no control characters |
| version | Three numeric components, at most 64 ASCII characters total; no leading zeroes |
| runtime | `remote-agent` |
| capabilities | Unique nonempty array from the protocol capability vocabulary |

Capabilities: `jobs.read`, `jobs.write`, `jobs.run`, `tasks.read`, `tasks.cancel`,
`snapshots.read`, `files.restore`, `sql.discover`, `sql.restore`,
`notifications.configure`, `metrics.read`, `relay.read`.

These advertise intended operations, not grants or proof of a working adapter.
Negotiation intersects requested capabilities with explicit operator grants.
Reject unsupported protocol versions and unknown capabilities. A descriptor
cannot authorize its own permissions.

The registration wraps `manifest`, `endpoint` (HTTPS origin only, without
userinfo, path, query or fragment), and `certificate_sha256` (64 hex digits).
The origin must use canonical URL spelling, optionally with one trailing slash;
port zero, embedded whitespace and paths that normalize to `/` are rejected.
This version stores the operator-provided certificate pin; it does not contact
the endpoint or verify that the agent presents that certificate yet.

## Enrollment and transport (specified, pending)

1. PBS issues a single-use enrollment token, scoped to plugin ID and host with
   a short expiry; redeem atomically and audit issuance/redemption.
2. The operator independently verifies the agent TLS fingerprint. Enrollment
   binds a generated agent key to that plugin, host and PBS instance.
3. Use mutually authenticated TLS. Agents connect outbound to PBS for queued
   work by default, supporting NAT and Windows hosts without public listeners.
   A registered endpoint is inventory for optional direct mode, not permission
   for PBS to probe arbitrary URLs. Direct mode requires an explicit destination
   policy, pinned certificate, no redirects and no user-controlled URL paths.
4. Persist agent identity, certificate expiry, revocation state and granted
   capabilities separately from the public manifest. Offline is not disabled;
   distinguish offline, unhealthy, expired and revoked identities.
5. Negotiate protocol and capabilities per session before accepting operations.
   Never reuse pbsgui browser cookies or its unrestricted engine request bridge.

Proposed operation envelope: `protocol`, `plugin_id`, `agent_id`, `operation_id`
(UUID), `operation`, `deadline` (UTC RFC3339), `config_revision`, `input`.
Retries retain the same operation ID. Persist acceptance and deduplication
before execution. Result events include operation ID, monotonic sequence,
timestamp, state, progress and redacted message. Reconnect resumes after the
last acknowledged sequence. Terminal results are immutable. Cancellation is an
explicit best-effort request with an acknowledged final state, never an assumed
success. Backpressure, retention and maximum message sizes must be finalized
before transport implementation.

## Configuration, secrets and authorization (target contract)

PBS renders typed declarative fields: strings, booleans, bounded numbers, enums,
host selectors, datastore/namespace selectors and write-only secret references.
Each plugin version owns a configuration schema and revision. Validate on both
PBS and agent; updates require a matching revision. Only endpoint/pin settings
are implemented today; arbitrary plugin configuration is not accepted yet.

Secrets use opaque references, never plaintext manifest fields or GET responses.
Keep client encryption keys on the agent; no key export capability is defined.
Backup tokens are restricted to the assigned datastore/namespace. SQL passwords
and destination credentials stay in the agent credential store. Enrollment,
rotation, revocation and configuration changes must be audited with redaction.

Initial registration API uses existing `Sys.Audit` and `Sys.Modify` privileges
at `/`. Before activation, add resource-scoped plugin audit/configure/install,
backup-run, and restore permissions with agent/datastore checks. Restore needs
explicit source, destination, overwrite confirmation and a separate permission
from backup execution. Never grant arbitrary shell, filesystem or engine RPC.

## Installation and lifecycle (target contract)

`available -> verified -> installed -> configured -> enabled`, with `disabled`,
`upgrading`, `failed` and `removing` states. Current descriptors stop at
`registered`; they do not claim any of those package runtime states.

A future catalog entry binds plugin ID/version to supported PBS protocol range,
agent OS/architecture, artifact size, immutable HTTPS URL, SHA-256 digest,
publisher signature and trusted signing key. Verify signatures and digest before
extraction; reject path traversal, symlinks escaping the package, downgrades and
unapproved publisher changes. Display publisher, grants, destinations and restart
impact in PBS before deployment. Windows agents need a trusted bootstrap service
or a downloaded signed installer; PBS cannot install software on an unenrolled
Windows machine without credentials or an existing management channel.

Install/update must use PBS worker tasks, per-plugin locks, staged artifacts,
atomic activation, health checks and rollback to the last verified version.
Retain configuration across updates and uninstall by default. Drain active
operations before disabling/removal. Never delete backup data on uninstall.
Software rollback cannot silently reverse an irreversible data/schema migration.
