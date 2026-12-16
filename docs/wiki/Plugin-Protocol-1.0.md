# PBS Plugin Protocol 1.0

Version 1.0 defines the supported **declarative plugin** runtime. A conforming host
implements package verification, installation, configuration, enable/disable,
invocation, rollback and removal below. Executable subprocesses, remote agents,
arbitrary HTML/JavaScript, network destinations and secret fields are not part of
this profile. Unknown runtimes, capabilities, fields and operations are rejected.
The legacy remote-agent 0.1 inventory is a separate experimental API.

## Signed package format

A `.pbsplugin.json` file is a UTF-8 JSON object with exactly these fields:

| Field | Contract |
| --- | --- |
| payload | A string containing the manifest JSON; at most 32 KiB UTF-8 |
| public_key | Raw Ed25519 public key, 32 bytes encoded as 64 hexadecimal digits |
| signature | Ed25519 signature of the exact UTF-8 payload string, 64 bytes encoded as 128 hexadecimal digits |

The serialized envelope is at most 64 KiB. Signatures cover the payload bytes,
not a reserialized object; JSON escaping in the outer envelope must round-trip
to the same string. The host verifies the signature before installing anything.
The publisher fingerprint is SHA-256 of the raw 32-byte public key. An operator
with `Sys.Modify` must independently confirm that fingerprint and explicitly
approve every capability. A self-supplied key alone does not establish trust.
No signing private key is shipped in the repository, package or plugin artifacts.

## Manifest and configuration

The manifest has exactly `protocol`, `id`, `name`, `version`, `description`,
`runtime`, `capabilities`, `configuration` and `actions`.

- `protocol` is exactly `1.0`, `runtime` exactly `declarative`.
- Identity, name and numeric `major.minor.patch` version follow the legacy
  manifest's identity rules: lowercase reverse-domain ID (3–80 ASCII bytes),
  nonblank name (120 Unicode characters maximum), version (64 ASCII bytes maximum,
  no leading zeroes). Description is nonblank plain text, at most 1,000 characters.
- Capabilities are exactly `["ui.message"]` in this profile. It grants only
  a bounded text result, not backup, filesystem, shell or network access.
- Configuration contains at most 16 fields. Field IDs and action IDs are unique,
  1–48 characters from `[a-z0-9_]`; `__proto__`, `prototype` and `constructor`
  are reserved. Labels are nonblank plain text, at most 80
  characters. All display text rejects control characters and is HTML-escaped
  by the UI wherever inserted into markup.
- A field has `id`, `label`, `kind`, `default` and optional `choices`. Supported
  kinds are `string` (256 Unicode characters maximum; no control characters),
  `boolean`, `integer` (−1,000,000 through 1,000,000), and `enum` (1–16 unique,
  nonblank choices of at most 80 characters). Non-enum fields have no choices.
  Defaults must validate against their field. Configuration is a complete JSON
  object with exactly the manifest's fields and native JSON value types.
- The host renders native PBS configuration controls. A package cannot supply
  templates for browser markup or request arbitrary form components.

## Actions and receipts

A manifest contains 1–16 actions, each with `id`, `label`, `operation` and
`template`. The only operation is `ui.message`. Its template is nonblank text
up to 4,096 Unicode characters. `{{field_id}}` inserts a configuration value as
text. Unknown variables, unmatched delimiters, nesting and expressions are
rejected. Inserted text is never interpreted a second time. Output is limited
to 8 KiB UTF-8. There is no shell, code evaluation, file or HTTP operation.

The caller supplies a fresh random 128-bit operation ID as 32 hex digits. The
server records the completed receipt atomically before returning it. A receipt
contains `operation_id`, `action`, authenticated `actor`, `timestamp` (UTC Unix
seconds) and `message`. Retrying an existing ID by the same actor for the same
action returns the original receipt without using a stale configuration digest.
Reusing an ID for another actor/action fails. Disabling a plugin prevents all
invocations, including retries. Clients must never deliberately reuse IDs.

The most recent eight receipts persist across server restarts. This is a bounded
retry window, not permanent exactly-once delivery. Version changes clear receipts.
Actions are synchronous, bounded, side-effect-free text operations; cancellation,
background tasks and arbitrary remote RPC are outside this profile.

## Lifecycle and persistence

The host supports at most 32 installed plugins and 32 retained configurations.
Configuration is stored in `/etc/proxmox-backup/plugin-packages.json` with
root ownership, backup-group read access and an exclusive mutation lock. Every
mutation except replay of a known operation requires the current SHA-256 digest
from GET. Writes are atomic; stale edits fail rather than overwriting changes.

Installation validates the package, approved fingerprint and grants, then stores
it **disabled** with validated defaults or compatible retained settings.
Configuration requires the plugin to be disabled. Enable validates configuration.
Disable stops invocation immediately. A compatible update requires a disabled
plugin, the same public key and a strictly greater numeric version; configuration
must validate unchanged. The previous verified package is retained for explicit
rollback while disabled. Incompatible schema migrations are rejected by 1.0.
Removal requires a disabled plugin and retains configuration for reinstallation
by default. Explicit `forget_configuration=true` discards only that plugin's
settings and permits removal when retained-configuration capacity is full.
When reinstalling an uninstalled plugin, explicit `reset_configuration=true`
discards its retained settings and installs the new manifest's defaults. This
provides recovery when an old retained schema is incompatible. It is rejected
for installed plugins; disabled updates must preserve compatible configuration.
Successful reinstallation consumes the retained entry and frees its slot.
The package cannot name installation paths or mutate backup data.

Authentication and CSRF use native PBS mechanisms. Read requires `Sys.Audit` on
`/`; installation, configuration, lifecycle and invocation require `Sys.Modify`
on `/` and protected API dispatch. Standard PBS access logs record control calls;
action receipts record actor and completion. This profile accepts no secrets.

## API

Base: `/api2/json/config/plugin-packages`. Responses use native PBS wrappers.

| Method | Parameters | Result |
| --- | --- | --- |
| GET | none | installed metadata, configuration, receipts; current `digest` |
| POST | `package` envelope JSON string, `publisher` confirmed fingerprint, `grants` JSON array string, `digest`, optional `reset_configuration` (default false) | install/update, disabled |
| PUT | `id`, `operation` (`configure`, `enable`, `disable`, `rollback`), optional `configuration` JSON object string, `digest` | lifecycle/configuration change |
| DELETE | `id`, `digest`, optional `forget_configuration` (default false) | removal, retaining configuration by default |
| POST `/run` | `id`, `action`, `operation_id`, `digest` | durable completed receipt |

Manifest and payload validation is implemented in the portable
`pbs-plugin-protocol::package` module; cryptographic verification and persistence
are implemented in PBS. Version 1.0 is exact-match: extensions require an
explicitly supported protocol version, never silent acceptance of unknown data.

## Author an integration

Copy `plugins/hello-pbs/manifest.json`, select your own ID, define typed fields
and `ui.message` actions, then sign it:

```sh
umask 077
openssl genpkey -algorithm ED25519 -out signing-key.pem
python3 scripts/sign-plugin.py manifest.json signing-key.pem my-plugin.pbsplugin.json
```

The script prints the public fingerprint. Publish it through your trusted release
channel; keep the private key outside the repository and release. Install the
file through PBS and explicitly approve the fingerprint/capability. Repeat the
conformance, tamper rejection, restart, lifecycle and UI escaping tests for changes.
