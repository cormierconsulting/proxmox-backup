# Standardized PBS plugins

Protocol 1.0 implements signed declarative packages, native configuration and
the full Hello PBS lifecycle. Start with [the installation guide](INSTALL-DEMO.md)
and [the 1.0 specification](../wiki/Plugin-Protocol-1.0.md).

`package-manifest.schema.json` and `signed-package.schema.json` describe the
structural formats. The host also enforces semantic constraints (unique field
and action IDs, enum default membership, valid template references), UTF-8 byte
limits and cryptographic verification. `plugins/hello-pbs/manifest.json` is the
reference example; private signing keys are never part of a package.

Start with [the wiki source](../wiki/Home.md) and
[the management API](../wiki/Plugin-Management.md).
The published documentation target is the
[fork wiki](https://github.com/cormierconsulting/proxmox-backup/wiki).

`manifest.schema.json` and `examples/pbsgui.json` describe the separate legacy
0.1 remote-agent inventory. `pbs-plugin-protocol` supplies both portable contracts.
See [development status](../wiki/Development-Status.md) for what runs today
and the acceptance gates before installation/execution can be enabled.
