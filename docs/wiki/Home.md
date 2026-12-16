# PBS standardized plugins

This independent PBS fork implements **Plugin Protocol 1.0** for signed
declarative integrations managed directly from **Configuration > Plugins**.
Install Hello PBS, configure its greeting, enable it and run an action to see
the complete package lifecycle in the native PBS interface.

- [Protocol 1.0 specification](Plugin-Protocol-1.0)
- [Install the example and deployable PBS](Hello-PBS)
- [Management API and UI](Plugin-Management)
- [Development and qualification status](Development-Status)
- [Documentation maintenance](Documentation-Maintenance)
- [PBSGui integration requirements](PBSGui-Requirements)
- [Experimental remote-agent 0.1 design](Plugin-Protocol)

Development source: [codex/plugin-protocol](https://github.com/cormierconsulting/proxmox-backup/tree/codex/plugin-protocol).
The first remote Windows integration remains on
[pbsgui codex/pbs-plugin-integration](https://github.com/cormierconsulting/pbsgui/tree/codex/pbs-plugin-integration).

The deployable candidate is a Debian 13 amd64 server package, accompanied by
signed Hello PBS 1.0.0 and 1.1.0 packages, checksums, publisher fingerprint and
installed-service test evidence. Declarative plugins render bounded text actions;
they do not execute third-party code or access backup data. The legacy remote-agent
adapter is a separate milestone. This fork is not an official Proxmox product.
