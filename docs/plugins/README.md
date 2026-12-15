# Standardized PBS plugins (draft)

Start with [the wiki source](../wiki/Home.md) and
[the management API](../wiki/Plugin-Management.md).
The published documentation target is the
[fork wiki](https://github.com/cormierconsulting/proxmox-backup/wiki).

`manifest.schema.json` and `examples/pbsgui.json` define the first protocol
contract. `pbs-plugin-protocol` supplies the portable Rust implementation.
See [development status](../wiki/Development-Status.md) for what runs today
and the acceptance gates before installation/execution can be enabled.
