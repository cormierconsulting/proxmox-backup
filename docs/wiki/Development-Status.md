# Development status

## 2026-12-15 foundation

- Forked Proxmox Backup Server; branch `codex/plugin-protocol` uses an exact
  source snapshot of official `c400b4940e640c59815eb120f2eeaee7e97515b6` (4.2.15).
  Oversized intermediate history cannot be pushed to GitHub; see `UPSTREAM.md`.
- PBS protocol crate: strict manifest/registration validation and capability
  intersection; negative tests cover unknown fields/capabilities, unsafe origins,
  bad certificate pins and incompatible versions.
- PBS API and native UI: persistent descriptor installation/configuration/removal,
  privilege checks, write locks and required concurrent-edit digest.
- PBSGui branch `codex/pbs-plugin-integration` starts exactly from requested
  development baseline `f65934451caa6c80998a2545042ef538af6607d5`; embedded
  manifest and authenticated discovery are the initial adapter foundation.
- Wiki source is reviewed with implementation in `docs/wiki`. A sync script
  publishes pages after the GitHub wiki has been initialized.

## Acceptance gates still open

1. Build the complete PBS fork in Debian with its packaged Proxmox dependencies;
   exercise API authorization, CSRF, conflicting digests and persistence/restart.
2. Validate the ExtJS UI in an actual PBS test server. Syntax checks do not prove
   component rendering or API integration. No PBS service has been deployed.
3. Add resource-scoped privileges and signed catalog packages with installer
   tasks, health checks, upgrade rollback and backup-preserving uninstall.
4. Enroll a Windows lab agent using mTLS and implement read-only job inventory.
5. Add config schemas, secret references, scoped dispatch, durable task events,
   idempotency, cancellation and restore destination approvals.
6. Run PBSGui Windows SQL/VSS/relay and end-to-end restore tests against the same
   immutable candidate. No production backup data or deployed services changed.

The repository CI runs the portable protocol tests and JavaScript syntax checks.
These do not substitute for a full Debian PBS build or a Windows SQL/VSS test.

Local validation: five protocol tests passed; all twelve PBSGui web tests passed,
including authenticated discovery, host/origin rejection and existing CLI/HTTP
regressions. Native PBS JavaScript syntax and Rust formatting checks passed.
Complete PBS compilation and live UI/API validation remain open.
