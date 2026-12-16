# Plugin API macro smoke tests

Run this independent workspace on Linux, outside the PBS Debian Cargo source
configuration (the CI workflow copies the relevant source into a temporary tree).
It compiles the unchanged production `src/api2/config/plugins.rs` against pinned,
real Proxmox API macros and router types. Return-schema and protected-method tests
guard the metadata that portable protocol tests cannot check.

The storage helpers and privilege constants are deliberately stubbed here. Cryptographic verification uses real OpenSSL. Passing
does not validate filesystem permissions, lock behavior, digest enforcement, PBS
authentication/CSRF, packaging, or a complete PBS build. Those still need Debian
integration tests. This independent workspace keeps test-only dependencies out
of the Debian PBS dependency graph.
