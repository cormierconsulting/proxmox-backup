# PBSGui first-generation analysis

Reviewed baseline: [cormierconsulting/pbsgui codex/development](https://github.com/cormierconsulting/pbsgui/tree/f65934451caa6c80998a2545042ef538af6607d5).
Evidence: README, `crates/pbsgui-ipc/src/protocol.rs`,
`crates/pbsgui-web/src/server.rs`, and the architecture/Server Core guides.
This is source analysis, not a device or production certification.

| Existing feature | Standardized integration requirement |
| --- | --- |
| Desktop, web and CLI share privileged Windows engine | Agent lifecycle independent of browser sessions; one typed control API |
| Windows services and Server Core installation | Signed OS-specific artifacts, bootstrap/enrollment, restart and upgrade reporting |
| Named-pipe engine RPC | Allowlisted adapter; never expose unrestricted administrator RPC |
| SQL VDI full/log chains and PITR | SQL inventory, chain health, restore window, destination/overwrite controls |
| Always On/FCI and relay fleet | Stable agent identity, role/topology awareness, distributed deduplication and ownership |
| VSS file backup and selected-file restore | Typed file sources, snapshot browsing, path constraints and restore privileges |
| Scheduled jobs and streamed progress | Durable tasks, operation IDs, reconnect cursors, cancellation and schedules |
| Credential Manager and client encryption keys | Secret references, local key custody, rotation without secret echo |
| TLS, PBS tokens and datastore tests | Certificate trust, constrained datastore/namespace credentials, readiness checks |
| SMTP/webhook notifications and Prometheus metrics | Typed settings, secret redaction, endpoint policies and task-linked diagnostics |
| AD engine exists as a separate crate | Separate future integration; do not claim it supported by the initial SQL/file adapter |

PBSGui advertises twelve draft capabilities. Its existing requests map to the
vocabulary in [the integration guide](https://github.com/cormierconsulting/pbsgui/blob/codex/pbs-plugin-integration/docs/PBS-PLUGIN.md).
The first executable vertical slice should be enrollment plus read-only job
inventory, followed by job dispatch and task reporting. Restore comes after
scope/overwrite authorization and reconnect/idempotency tests.

PBS must retain native backup datastore ownership and permissions. The integration
does not replace the PBS transfer protocol or move Windows VSS/SQL VDI into the
Linux PBS daemon. The framework baseline is official PBS 4.2.15 source at
`c400b4940e640c59815eb120f2eeaee7e97515b6`; the GitHub mirror's old master was
3.2.4 and is not the implementation baseline.
